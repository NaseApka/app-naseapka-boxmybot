//! Obnova ze zálohy nastavení (spec features/backup/settings.md §Obnova,
//! `backup/R5`, `backup/R7`). The computer gets a new `machine_id` and the
//! shared layer; the user picks the projects to download. Without the
//! recovery code passwords and secrets are named for entering by hand.
//! Network exceptions and servers of restored projects do not apply until
//! the user confirms them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use crate::settings_backup::{self as sb, BlobCache, Hub, Secrets, SharedProject};
use crate::store::{self, ProjectConfig};

/// What the repository offers to restore.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Offer {
    pub repository: String,
    pub has_code: bool,
    pub projects: Vec<SharedProject>,
}

/// What the restore did and what is left for the user.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Shared settings of the app, applied by the window.
    pub settings: Value,
    /// Repositories to download as projects (`github/R6`).
    pub downloads: Vec<String>,
    /// Picked projects without a backup whose folder is missing.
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

/// The service repository of the account and its projects; `None` without
/// one.
pub fn look(hub: &Hub, login: &str) -> Result<Option<Offer>, String> {
    let Some((repository, manifest)) = hub.find(login)? else {
        return Ok(None);
    };
    let remote = sb::read_remote(hub, &repository, None, &mut BlobCache::new())
        .map_err(|e| format!("{e:?}"))?;
    Ok(Some(Offer {
        repository,
        has_code: manifest.code_check.is_some(),
        projects: sb::shared_projects(&remote.items),
    }))
}

/// Projects of the shared layer not on this computer, for Stáhnout projekt
/// ze zálohy (`backup/R5` point 2).
pub fn not_here(hub: &Hub, repository: &str, state: &Path) -> Result<Vec<SharedProject>, String> {
    let remote = sb::read_remote(hub, repository, None, &mut BlobCache::new())
        .map_err(|e| format!("{e:?}"))?;
    let loaded = store::State::load(state)?;
    Ok(sb::shared_projects(&remote.items)
        .into_iter()
        .filter(|p| {
            !loaded
                .projects
                .iter()
                .any(|l| l.project_id == p.project_id && l.path.is_dir())
        })
        .collect())
}

/// Binds the folder of a project of the shared layer to its `project_id`:
/// the record keeps the id, so the shared settings pair with it.
fn bind(state: &Path, folder: &Path, project_id: &str) -> Result<(), String> {
    store::change_state(state, |s| {
        s.projects
            .retain(|p| p.project_id != project_id || store::same_folder(&p.path, folder));
        s.project_mut(folder)?.project_id = project_id.to_owned();
        Ok(())
    })
}

/// Downloads or binds the picked projects; returns repositories to
/// download and names whose folder is missing.
pub fn take_projects(
    projects: &[SharedProject],
    root: Option<&Path>,
    state: &Path,
) -> Result<(Vec<String>, Vec<String>), String> {
    let mut downloads = Vec::new();
    let mut missing = Vec::new();
    for p in projects {
        let folder = root.map(|r| r.join(&p.name));
        match (&p.repository, &folder) {
            (Some(repository), Some(folder)) => {
                bind(state, folder, &p.project_id)?;
                downloads.push(repository.clone());
            }
            (None, Some(folder)) if folder.is_dir() => bind(state, folder, &p.project_id)?,
            _ => missing.push(p.name.clone()),
        }
    }
    Ok((downloads, missing))
}

/// Restores the shared layer and the `picked` projects into this computer.
#[allow(clippy::too_many_arguments)]
pub fn restore(
    hub: &Hub,
    repository: &str,
    picked: &BTreeSet<String>,
    root: Option<&Path>,
    state: &Path,
    templates: &crate::templates::Templates,
    code: Option<Code<'_>>,
) -> Result<Outcome, String> {
    let mut cache = BlobCache::new();
    let remote = sb::read_remote(
        hub,
        repository,
        code.as_ref().map(|c| c.identity),
        &mut cache,
    )
    .map_err(|e| format!("{e:?}"))?;
    if code.is_some() && matches!(remote.secrets, Secrets::Locked) {
        return Err("the recovery code does not open the passwords of this backup".into());
    }
    let mut outcome = Outcome {
        settings: Value::Object(Default::default()),
        ..Outcome::default()
    };
    for (key, item) in &remote.items {
        if let (Some(name), Some(value)) = (key.strip_prefix("setting/"), item.current()) {
            outcome.settings[name] = value.clone();
        }
    }
    let chosen: Vec<SharedProject> = sb::shared_projects(&remote.items)
        .into_iter()
        .filter(|p| picked.contains(&p.project_id))
        .collect();
    let (downloads, missing) = take_projects(&chosen, root, state)?;
    outcome.downloads = downloads;
    outcome.missing = missing;
    let mut offers = Offers::new();
    for p in &chosen {
        for name in &p.secret_names {
            outcome.to_enter.push((name.clone(), p.name.clone()));
        }
        for server in &p.servers {
            outcome.to_enter.push((server.name.clone(), p.name.clone()));
        }
        if !(p.domains.is_empty() && p.sets.is_empty() && p.servers.is_empty()) {
            let config = ProjectConfig {
                allowed_domains: p.domains.clone(),
                allowed_sets: p.sets.clone(),
                remote_servers: p.servers.clone(),
            };
            offers.insert(p.name.clone(), config);
        }
    }
    if let (Some(code), Secrets::Opened(items)) = (&code, &remote.secrets) {
        let mut restored: Vec<(String, String)> = Vec::new();
        for (key, item) in items {
            let Some(value) = item.current() else {
                continue;
            };
            let mut parts = key.splitn(3, '/');
            let (Some(kind), Some(id), Some(rest)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let Some(p) = chosen.iter().find(|p| p.project_id == id) else {
                continue;
            };
            let done = match kind {
                "secret" => value
                    .as_str()
                    .is_some_and(|v| code.secrets.set(id, rest, v).is_ok())
                    .then(|| (rest.to_owned(), p.name.clone())),
                "password" => value["value"]
                    .as_str()
                    .is_some_and(|v| {
                        code.secrets
                            .vault()
                            .set(&format!("project/{id}/remote/{rest}"), v.as_bytes())
                            .is_ok()
                    })
                    .then(|| {
                        let name = value["name"].as_str().unwrap_or(rest);
                        (name.to_owned(), p.name.clone())
                    }),
                _ => None,
            };
            restored.extend(done);
        }
        outcome.to_enter.retain(|e| !restored.contains(e));
        outcome.restored_secrets = restored.len();
    }
    let machine_id = sb::new_id()?;
    store::change_state(state, |s| {
        s.restore_offers.extend(offers);
        s.settings_backup = sb::Local {
            enabled: true,
            repository: Some(repository.to_owned()),
            machine_id: Some(machine_id.clone()),
            secrets_enabled: code.is_some(),
            offered: true,
            ..sb::Local::default()
        };
        Ok(())
    })?;
    // The template and the applied version of the projects (`templates/R13`).
    store::change_state(state, |s| {
        for p in &chosen {
            let key = format!("project/{}/template", p.project_id);
            let Some(v) = remote.items.get(&key).and_then(|i| i.current()) else {
                continue;
            };
            let shared = v["template_id"]
                .as_str()
                .zip(v["applied_version"].as_str())
                .map(|(t, a)| (t.to_owned(), a.to_owned()));
            let Some(folder) = s.folder_of(&p.project_id).map(Path::to_owned) else {
                continue;
            };
            let project = s.project_mut(&folder)?;
            project.template =
                crate::template_updates::merged_link(project.template.take(), shared);
        }
        Ok(())
    })?;
    if let (Some(code), Secrets::Opened(items)) = (&code, &remote.secrets) {
        for (key, item) in items {
            if let (Some(id), Some(v)) = (key.strip_prefix("template-link/"), item.current())
                && let Some(link) = v["value"].as_str()
            {
                code.secrets
                    .vault()
                    .set(&crate::templates::link_item(id), link.as_bytes())?;
            }
        }
    }
    for (key, item) in &remote.items {
        let Some(id) = key.strip_prefix("template/") else {
            continue;
        };
        let Some(value) = item.current() else {
            continue;
        };
        let path = format!("shared/templates/{id}.zip");
        let Some(sha) = remote.snapshot.files.get(&path) else {
            continue;
        };
        let zip = hub.blob(repository, sha)?;
        let template = template_of(id, value, zip.len());
        // Without a valid id or version it would not be listed anyway.
        if template.latest().is_none() || crate::templates::uuid(id).is_none() {
            continue;
        }
        templates.restore(template, &zip)?;
        outcome.templates += 1;
    }
    Ok(outcome)
}

fn template_of(id: &str, value: &Value, size: usize) -> crate::templates::ProjectTemplate {
    crate::templates::ProjectTemplate::from_backup(id, value, size as u64)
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
    use crate::settings_backup::{ItemsFile, fake, item};
    use serde_json::json;

    fn put_items(repo: &fake::Repo, path: &str, items: &[(&str, Value)]) {
        let file = ItemsFile {
            items: items
                .iter()
                .map(|(k, v)| ((*k).to_owned(), item(v.clone(), "old", 1)))
                .collect(),
        };
        repo.put(path, serde_json::to_vec(&file).unwrap());
    }

    fn sample() -> fake::Repo {
        let repo = fake::Repo::with_marker();
        let domain = Permission::new("api.example.com", Protocol::Https, None).unwrap();
        let domain_key = sb::key_of("domain", "p1", &domain);
        put_items(
            &repo,
            "shared/app.json",
            &[
                ("setting/theme", json!("dark")),
                (
                    "template/0f5e2a4c-1b3d-4e6f-8a9b-0c1d2e3f4a5b",
                    json!({"name": "web", "version": "1", "size": 3}),
                ),
            ],
        );
        repo.put(
            "shared/templates/0f5e2a4c-1b3d-4e6f-8a9b-0c1d2e3f4a5b.zip",
            b"zip".to_vec(),
        );
        put_items(
            &repo,
            "shared/projects/p1.json",
            &[
                ("project/p1/name", json!("web")),
                ("project/p1/repository", json!("jan/web")),
                (domain_key.as_str(), json!(domain)),
                ("project/p1/secret/API_KEY", json!(true)),
            ],
        );
        put_items(
            &repo,
            "shared/projects/p2.json",
            &[("project/p2/name", json!("notes"))],
        );
        put_items(
            &repo,
            "shared/projects/p3.json",
            &[("project/p3/name", json!("gone"))],
        );
        repo
    }

    #[test]
    fn picked_projects_come_back_and_exceptions_wait_for_the_user() {
        // Criteria 6 and 11.
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        std::fs::create_dir_all(root.join("notes")).unwrap();
        let repo = sample();
        let hub = Hub {
            http: &repo,
            token: "t",
        };
        let state = dir.path().join("state.yaml");
        let templates = crate::templates::Templates {
            dir: dir.path().join("templates"),
        };
        let offer = look(&hub, "jan").unwrap().unwrap();
        assert_eq!(offer.projects.len(), 3);
        let picked: BTreeSet<String> = ["p1".to_owned(), "p3".to_owned()].into();
        let got = restore(
            &hub,
            "jan/boxmybot-settings",
            &picked,
            Some(&root),
            &state,
            &templates,
            None,
        )
        .unwrap();
        assert_eq!(got.downloads, vec!["jan/web".to_owned()]);
        assert_eq!(got.missing, vec!["gone".to_owned()]);
        assert_eq!(got.settings["theme"], "dark");
        assert_eq!(got.templates, 1);
        assert_eq!(got.to_enter, vec![("API_KEY".to_owned(), "web".to_owned())]);
        let saved = store::State::load(&state).unwrap();
        assert_eq!(saved.project(&root.join("web")).unwrap().project_id, "p1");
        assert!(saved.project(&root.join("notes")).is_none(), "not picked");
        assert!(saved.settings_backup.enabled);
        assert!(saved.settings_backup.machine_id.is_some());
        assert_eq!(saved.restore_offers.len(), 1, "web waits for confirmation");
        // The project not picked can be downloaded later.
        let later = not_here(&hub, "jan/boxmybot-settings", &state).unwrap();
        assert!(later.iter().any(|p| p.name == "notes"));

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
