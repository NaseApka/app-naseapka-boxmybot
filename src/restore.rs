//! Obnova ze zálohy nastavení (spec features/backup/settings.md §Obnova,
//! `backup/R5`). Without the recovery code: passwords and secrets are named
//! for entering by hand. Network exceptions and servers from the backup do
//! not apply until the user confirms them.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::settings_backup::{Hub, Listed, ProjectRecord};
use crate::store::{self, ProjectConfig};

/// What the restore did and what is left for the user.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Settings from the backup, applied by the window.
    pub settings: Value,
    /// `root_dir` of the backup, offered for confirmation.
    pub root_dir: Option<PathBuf>,
    /// Repositories to download as projects (`github/R6`).
    pub downloads: Vec<String>,
    /// Projects without a backup whose folder is missing.
    pub missing: Vec<String>,
    /// Secrets and passwords to enter by hand: name and project.
    pub to_enter: Vec<(String, String)>,
    /// Templates restored.
    pub templates: usize,
    /// Passwords and secrets written to the credential store.
    pub restored_secrets: usize,
}

/// The recovery code for the passwords: its identity and where they go.
pub struct Code<'a> {
    pub identity: &'a age::x25519::Identity,
    pub secrets: &'a crate::project_secrets::ProjectSecrets,
}

/// Exceptions and servers of a restored project waiting for the user,
/// by folder name (`backup/R5` point 3).
pub type Offers = BTreeMap<String, ProjectConfig>;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct TemplatesFile {
    templates: Vec<crate::templates::ProjectTemplate>,
}

fn json<T: serde::de::DeserializeOwned>(bytes: Option<Vec<u8>>, name: &str) -> Result<T, String> {
    let bytes = bytes.ok_or_else(|| format!("the backup has no {name}"))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{name}: {e}"))
}

/// Restores the chosen backup into this computer. `root` is the folder of
/// projects now (the backup's own is only offered).
pub fn restore(
    hub: &Hub,
    repository: &str,
    chosen: &Listed,
    root: Option<&Path>,
    state: &Path,
    templates: &crate::templates::Templates,
    code: Option<Code<'_>>,
) -> Result<Outcome, String> {
    let folder = format!("backups/{}", chosen.entry.backup_id);
    let settings: Value = json(
        hub.read(repository, &format!("{folder}/settings.json"))?,
        "settings.json",
    )?;
    let projects: Vec<ProjectRecord> = json(
        hub.read(repository, &format!("{folder}/projects.json"))?,
        "projects.json",
    )?;
    let template_list: TemplatesFile = hub
        .read(repository, &format!("{folder}/templates.json"))?
        .map(|b| serde_json::from_slice(&b).unwrap_or_default())
        .unwrap_or_default();
    let mut outcome = Outcome {
        root_dir: settings["root_dir"].as_str().map(PathBuf::from),
        settings,
        ..Outcome::default()
    };
    let mut offers = Offers::new();
    for project in &projects {
        for name in &project.secret_names {
            outcome
                .to_enter
                .push((name.clone(), project.folder.clone()));
        }
        for server in &project.config.remote_servers {
            outcome
                .to_enter
                .push((server.name.clone(), project.folder.clone()));
        }
        let config = &project.config;
        if !(config.allowed_domains.is_empty()
            && config.allowed_sets.is_empty()
            && config.remote_servers.is_empty())
        {
            offers.insert(project.folder.clone(), config.clone());
        }
        match (&project.repository, root) {
            (Some(repository), _) => outcome.downloads.push(repository.clone()),
            (None, Some(root)) if root.join(&project.folder).is_dir() => {
                let path = root.join(&project.folder);
                store::change_state(state, |s| s.project_mut(&path).map(drop))?;
            }
            (None, _) => outcome.missing.push(project.folder.clone()),
        }
    }
    if let (Some(code), Some(root)) = (&code, root)
        && let Some(sealed) = hub.read(repository, &format!("{folder}/secrets.age"))?
    {
        let plain = crate::backup_crypto::decrypt(code.identity, &sealed).map_err(|_| {
            "the recovery code does not open the passwords of this backup".to_owned()
        })?;
        let all: serde_json::Value = serde_json::from_slice(&plain).map_err(|e| e.to_string())?;
        let mut restored: Vec<(String, String)> = Vec::new();
        for project in &projects {
            let Some(saved) = all.get(&project.folder) else {
                continue;
            };
            let path = root.join(&project.folder);
            let id = store::change_state(state, |s| Ok(s.project_mut(&path)?.project_id.clone()))?;
            for (name, value) in saved["secrets"].as_object().into_iter().flatten() {
                if let Some(value) = value.as_str()
                    && code.secrets.set(&id, name, value).is_ok()
                {
                    restored.push((name.clone(), project.folder.clone()));
                }
            }
            for server in &project.config.remote_servers {
                if let Some(value) = saved["servers"][&server.server_id].as_str()
                    && code
                        .secrets
                        .vault()
                        .set(&server.secret_item(&id), value.as_bytes())
                        .is_ok()
                {
                    restored.push((server.name.clone(), project.folder.clone()));
                }
            }
        }
        outcome.to_enter.retain(|e| !restored.contains(e));
        outcome.restored_secrets = restored.len();
    }
    store::change_state(state, |s| {
        s.restore_offers.extend(offers);
        s.settings_backup = crate::settings_backup::Local {
            enabled: true,
            repository: Some(repository.to_owned()),
            backup_id: Some(chosen.entry.backup_id.clone()),
            offered: true,
            ..Default::default()
        };
        Ok(())
    })?;
    for template in template_list.templates {
        let path = format!("templates/{}/{}.zip", template.id, template.version);
        if let Some(zip) = hub.read(repository, &path)? {
            templates.restore(template, &zip)?;
            outcome.templates += 1;
        }
    }
    Ok(outcome)
}

/// The user confirmed `picked` of the offer for the project at `folder`:
/// written to `projects.yaml`, servers confirmed; the rest stays offered.
pub fn confirm(
    projects: &Path,
    state: &Path,
    remote: &crate::remote_service::Remote,
    folder: &Path,
    picked: &ProjectConfig,
) -> Result<(), String> {
    let name = folder
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut file = store::ProjectsFile::open(projects.to_owned());
    file.update(folder, |c| {
        for d in &picked.allowed_domains {
            if !c.allowed_domains.contains(d) {
                c.allowed_domains.push(d.clone());
            }
        }
        for s in &picked.allowed_sets {
            if !c.allowed_sets.contains(s) {
                c.allowed_sets.push(s.clone());
            }
        }
    })?;
    for server in &picked.remote_servers {
        remote.save_confirmed(folder, server.clone())?;
    }
    store::change_state(state, |s| {
        if let Some(offer) = s.restore_offers.get_mut(&name) {
            offer
                .allowed_domains
                .retain(|d| !picked.allowed_domains.contains(d));
            offer
                .allowed_sets
                .retain(|x| !picked.allowed_sets.contains(x));
            offer.remote_servers.retain(|x| {
                !picked
                    .remote_servers
                    .iter()
                    .any(|p| p.server_id == x.server_id)
            });
            if offer.allowed_domains.is_empty()
                && offer.allowed_sets.is_empty()
                && offer.remote_servers.is_empty()
            {
                s.restore_offers.remove(&name);
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::{Permission, Protocol};
    use crate::github::Http;
    use crate::settings_backup::{BackupEntry, content, projects_json};
    use base64::Engine;
    use serde_json::json;

    struct Files(BTreeMap<String, Vec<u8>>);

    impl Http for Files {
        fn send(
            &self,
            _: &str,
            url: &str,
            _: Option<&str>,
            _: Option<&Value>,
        ) -> Result<(u16, String), String> {
            let path = url.split("/contents/").nth(1).unwrap_or_default();
            match self.0.get(path) {
                Some(b) => Ok((
                    200,
                    json!({"content": base64::engine::general_purpose::STANDARD.encode(b)})
                        .to_string(),
                )),
                None => Ok((404, "{}".into())),
            }
        }
    }

    #[test]
    fn projects_come_back_and_exceptions_wait_for_the_user() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        std::fs::create_dir_all(root.join("notes")).unwrap();
        // The computer that backed up.
        let old_state = {
            let mut s = store::State::default();
            for name in ["web", "notes", "gone"] {
                s.project_mut(&Path::new("/old").join(name)).unwrap();
            }
            s.project_mut(Path::new("/old/web")).unwrap().backup = Some(store::Backup {
                enabled: true,
                repository: "jan/web".into(),
                remote: "origin".into(),
                last_pushed_at: None,
            });
            s
        };
        let old_projects = dir.path().join("old-projects.yaml");
        let mut file = store::ProjectsFile::open(old_projects.clone());
        file.update(Path::new("/old/web"), |c| {
            c.allowed_domains
                .push(Permission::new("api.example.com", Protocol::Https, None).unwrap());
        })
        .unwrap();
        let records = projects_json(
            &old_state,
            &store::ProjectsFile::open(old_projects),
            &|_| vec!["API_KEY".into()],
        );
        let backup = content(
            json!({"root_dir": "/old", "theme": "dark"}),
            &records,
            &[],
            &|_| None,
        );
        let files: BTreeMap<String, Vec<u8>> = backup
            .files
            .iter()
            .map(|(k, v)| (format!("backups/b1/{k}"), v.clone()))
            .collect();
        let hub_http = Files(files);
        let hub = Hub {
            http: &hub_http,
            token: "t",
        };
        let chosen = Listed {
            entry: BackupEntry {
                backup_id: "b1".into(),
                name: "Main".into(),
                created_at: 0,
            },
            info: None,
        };
        let state = dir.path().join("state.yaml");
        let templates = crate::templates::Templates {
            dir: dir.path().join("templates"),
        };
        let got = restore(
            &hub,
            "jan/boxmybot-settings",
            &chosen,
            Some(&root),
            &state,
            &templates,
            None,
        )
        .unwrap();
        assert_eq!(got.downloads, vec!["jan/web".to_owned()]);
        assert_eq!(got.missing, vec!["gone".to_owned()]);
        assert_eq!(got.root_dir, Some(PathBuf::from("/old")));
        assert_eq!(got.settings["theme"], "dark");
        assert_eq!(got.to_enter.len(), 3);
        let saved = store::State::load(&state).unwrap();
        assert!(saved.project(&root.join("notes")).is_some());
        assert!(saved.settings_backup.enabled);
        assert_eq!(saved.restore_offers.len(), 1, "web waits for confirmation");

        // Confirming applies it and the offer goes.
        let projects = dir.path().join("projects.yaml");
        let remote = crate::remote_service::Remote {
            projects: projects.clone(),
            state: state.clone(),
            secrets: None,
            progress: Default::default(),
        };
        let offer = saved.restore_offers["web"].clone();
        let web = root.join("web");
        confirm(&projects, &state, &remote, &web, &offer).unwrap();
        let applied = store::ProjectsFile::open(projects).get(&web);
        assert_eq!(applied.allowed_domains.len(), 1);
        assert!(
            store::State::load(&state)
                .unwrap()
                .restore_offers
                .is_empty()
        );
    }
}
