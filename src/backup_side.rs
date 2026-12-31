//! Synchronizace zálohy nastavení (spec features/backup/settings.md
//! §Vrstvy a slučování, `backup/R6`, `backup/R7`): this computer's items, the
//! merge with the repository and the thread of the core that does it after
//! every change and once a minute.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::backup_sync::{self as bs, Base};
use crate::i18n::{tr, tr_args};
use crate::settings_backup::{
    self as sb, BlobCache, CommitError, Hub, MachineRecord, Notice, Secrets, Status,
};

/// This computer, as the synchronization sees it.
pub trait Side {
    fn machine_id(&self) -> &str;
    /// Scopes this computer has an opinion about (`app`, its downloaded
    /// projects and, with passwords, their secrets).
    fn scopes(&self) -> BTreeSet<String>;
    /// Current values of the items of its scopes.
    fn values(&self) -> Result<BTreeMap<String, Value>, String>;
    /// An item of an owned scope this computer leaves as it came.
    fn owns(&self, key: &str) -> bool;
    /// Bytes of the file of an item changed here.
    fn file(&self, key: &str) -> Option<Vec<u8>>;
    /// Applies a merged value (`None` deletes); `file` is its file.
    fn apply(
        &mut self,
        key: &str,
        value: Option<&Value>,
        file: Option<Vec<u8>>,
    ) -> Result<(), String>;
    /// The file of an item reached the repository.
    fn uploaded(&mut self, _key: &str) {}
    /// The layer of this computer.
    fn machine(&self, now: u64) -> MachineRecord;
    /// Name of the item and its value for the notice; no value for
    /// passwords and secrets.
    fn label(&self, key: &str, value: Option<&Value>) -> (String, Option<String>);
}

/// Items only told about, never applied: the name and repository of a
/// project are of the folder on each computer, secret names follow the
/// secrets.
pub fn informational(key: &str) -> bool {
    let Some(rest) = key.strip_prefix("project/") else {
        return false;
    };
    let mut parts = rest.splitn(3, '/');
    let _id = parts.next();
    matches!(parts.next(), Some("name" | "repository" | "secret"))
}

/// The result of one synchronization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Synced {
    pub base: Base,
    pub notices: Vec<Notice>,
    /// A commit was made.
    pub wrote: bool,
    /// Another computer made a new code; passwords stop here (`backup/R4`).
    pub locked: bool,
    /// Items that could not be applied here, with the reason.
    pub failed: Vec<(String, String)>,
}

/// Reads the repository, merges, writes what changed and applies the rest
/// here (`backup/R7`). A commit of another computer in the meantime makes it
/// read and merge again.
pub fn sync(
    hub: &Hub,
    repository: &str,
    base: Option<&Base>,
    side: &mut dyn Side,
    identity: Option<&age::x25519::Identity>,
    now: u64,
    cache: &mut BlobCache,
) -> Result<Synced, CommitError> {
    for _ in 0..5 {
        let remote = sb::read_remote(hub, repository, identity, cache)?;
        let mut items = remote.items.clone();
        let (secrets_owned, locked) = match &remote.secrets {
            Secrets::Opened(s) => {
                items.extend(s.clone());
                (true, false)
            }
            Secrets::Empty => (true, false),
            Secrets::NotRead => (false, false),
            Secrets::Locked => (false, true),
        };
        let mut scopes = side.scopes();
        if !secrets_owned {
            scopes.retain(|s| !s.starts_with("secrets:"));
        }
        let values: BTreeMap<String, Value> = side
            .values()?
            .into_iter()
            .filter(|(k, _)| scopes.contains(&bs::scope(k)))
            .collect();
        let pepper = identity
            .filter(|_| secrets_owned)
            .map(crate::backup_crypto::identity_text)
            .unwrap_or_default();
        let owns = |k: &str| side.owns(k);
        let mut merged = bs::merge(
            base,
            &items,
            &bs::Local {
                values: &values,
                scopes: &scopes,
                owns: &owns,
                informational: &informational,
                pepper: &pepper,
                machine_id: side.machine_id(),
                now,
            },
        );
        let secret_part = |all: &bs::Items| -> bs::Items {
            all.iter()
                .filter(|(k, _)| bs::is_secret(k))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect()
        };
        let secrets = match (identity, secrets_owned) {
            (Some(identity), true) => {
                let before = match &remote.secrets {
                    Secrets::Opened(s) => s.clone(),
                    _ => bs::Items::new(),
                };
                Some((identity, secret_part(&merged.items) != before))
            }
            _ => None,
        };
        let mut files = sb::shared_files(&merged.items, &remote, secrets, cache)?;
        let mut uploads = Vec::new();
        for key in &merged.upload {
            if let (Some(path), Some(bytes)) = (bs::file_path(key), side.file(key)) {
                files.insert(path, Some(bytes));
                uploads.push(key.clone());
            }
        }
        let machine = side.machine(now);
        let machine_path = format!("machines/{}/machine.json", side.machine_id());
        let same = remote
            .machines
            .get(side.machine_id())
            .is_some_and(|m| m.same_content(&machine));
        if !same {
            let mut text = serde_json::to_vec_pretty(&machine).map_err(|e| e.to_string())?;
            text.push(b'\n');
            files.insert(machine_path, Some(text));
        }
        let commit = match hub.commit_on(
            repository,
            &remote.snapshot,
            &files,
            "BoxMyBot: settings backup",
        ) {
            Ok(commit) => commit,
            Err(CommitError::Conflict) => continue,
            Err(e) => return Err(e),
        };
        let mut failed = Vec::new();
        for key in merged.apply.clone() {
            let value = merged.items.get(&key).and_then(bs::Item::current).cloned();
            let file = match (&value, bs::file_path(&key)) {
                (Some(_), Some(path)) => match remote.snapshot.files.get(&path) {
                    Some(sha) => hub.blob(repository, sha).ok(),
                    None => None,
                },
                _ => None,
            };
            if let Err(e) = side.apply(&key, value.as_ref(), file) {
                // Not applied: next time it is still the repository's change.
                let p = if bs::is_secret(&key) {
                    pepper.as_str()
                } else {
                    ""
                };
                merged
                    .seen
                    .insert(key.clone(), bs::hash(values.get(&key), p));
                failed.push((key, e));
            }
        }
        for key in &uploads {
            side.uploaded(key);
        }
        let notices = merged
            .overwritten
            .iter()
            .map(|o| {
                let (item, value) = side.label(&o.key, o.value.as_ref());
                Notice {
                    item,
                    computer: remote
                        .machines
                        .get(&o.by)
                        .map(|m| m.name.clone())
                        .unwrap_or_else(|| o.by.clone()),
                    value: if bs::is_secret(&o.key) { None } else { value },
                }
            })
            .collect();
        return Ok(Synced {
            base: merged.base(&commit, &scopes, &pepper),
            notices,
            wrote: commit != remote.snapshot.commit,
            locked,
            failed,
        });
    }
    Err(CommitError::Other(
        "other computers kept writing; try again later".into(),
    ))
}

/// The settings shared by all computers (`backup/R7`): no paths.
pub const SHARED_SETTINGS: [&str; 4] = ["update_check", "theme", "language", "vm_memory_mb"];

/// This computer from its files.
pub struct RealSide {
    pub machine_id: String,
    pub state: PathBuf,
    pub projects: PathBuf,
    pub settings: PathBuf,
    pub templates: crate::templates::Templates,
    pub secrets: Option<crate::project_secrets::ProjectSecrets>,
    /// Passwords are backed up here.
    pub secrets_on: bool,
    /// Encrypted profiles waiting to be sent (`browser/R12`).
    pub pending_profiles: PathBuf,
    /// Profiles of the browser are kept by this computer (part E).
    pub profiles: bool,
}

fn folder_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

impl RealSide {
    fn loaded(&self) -> Result<crate::store::State, String> {
        crate::store::State::load(&self.state)
    }

    /// Projects whose folder is on this computer.
    fn present(&self) -> Result<Vec<crate::store::ProjectState>, String> {
        Ok(self
            .loaded()?
            .projects
            .into_iter()
            .filter(|p| p.path.is_dir())
            .collect())
    }

    fn folder_of(&self, project_id: &str) -> Result<PathBuf, String> {
        self.present()?
            .into_iter()
            .find(|p| p.project_id == project_id)
            .map(|p| p.path)
            .ok_or_else(|| format!("project {project_id} is not on this computer"))
    }

    fn template_value(&self, t: &crate::templates::ProjectTemplate) -> Value {
        let sha = self
            .templates
            .latest_zip(t)
            .and_then(|p| std::fs::read(p).ok())
            .map(|b| crate::template_source::sha256_hex(&b))
            .unwrap_or_default();
        t.backup_value(&sha)
    }

    /// Keys of exceptions and servers waiting for confirmation after a
    /// restore: they are not applied nor deleted (`backup/R5`).
    fn offered(&self) -> BTreeSet<String> {
        let Ok(state) = self.loaded() else {
            return BTreeSet::new();
        };
        let mut out = BTreeSet::new();
        for p in &state.projects {
            let Some(offer) = state.restore_offers.get(&folder_name(&p.path)) else {
                continue;
            };
            let id = &p.project_id;
            out.extend(
                offer
                    .allowed_domains
                    .iter()
                    .map(|d| sb::key_of("domain", id, d)),
            );
            out.extend(offer.allowed_sets.iter().map(|s| sb::key_of("set", id, s)));
            out.extend(
                offer
                    .remote_servers
                    .iter()
                    .map(|s| format!("project/{id}/server/{}", s.server_id)),
            );
        }
        out
    }
}

impl Side for RealSide {
    fn machine_id(&self) -> &str {
        &self.machine_id
    }

    fn scopes(&self) -> BTreeSet<String> {
        let mut out: BTreeSet<String> = ["app".to_owned()].into();
        if self.secrets_on {
            out.insert(bs::TEMPLATE_LINKS.to_owned());
        }
        for p in self.present().unwrap_or_default() {
            out.insert(format!("project:{}", p.project_id));
            if self.secrets_on {
                out.insert(format!("secrets:{}", p.project_id));
            }
        }
        out
    }

    fn values(&self) -> Result<BTreeMap<String, Value>, String> {
        let mut out = BTreeMap::new();
        let settings = serde_json::to_value(crate::settings::load_from(&self.settings)?)
            .map_err(|e| e.to_string())?;
        for name in SHARED_SETTINGS {
            out.insert(format!("setting/{name}"), settings[name].clone());
        }
        for t in self.templates.list()? {
            out.insert(
                format!("template/{}", t.template_id),
                self.template_value(&t),
            );
            // The link only in secrets.age (`templates/R10`).
            if let (true, Some(secrets)) = (self.secrets_on, &self.secrets)
                && let Ok(Some(link)) = secrets
                    .vault()
                    .get(&crate::templates::link_item(&t.template_id))
            {
                out.insert(
                    format!("template-link/{}", t.template_id),
                    json!({"name": t.name, "value": String::from_utf8_lossy(&link)}),
                );
            }
        }
        if self.profiles {
            for p in &self.loaded()?.browser_profiles {
                if p.backup_sha256.is_some() {
                    out.insert(
                        format!("profile/{}", p.profile_id),
                        crate::browser_profiles::backup_item(p),
                    );
                }
            }
        }
        let projects = crate::store::ProjectsFile::open(self.projects.clone());
        for p in self.present()? {
            let id = &p.project_id;
            out.insert(format!("project/{id}/name"), json!(folder_name(&p.path)));
            if let Some(b) = &p.backup {
                out.insert(format!("project/{id}/repository"), json!(b.repository));
            }
            // The template and the applied version (`templates/R13`).
            if let Some(t) = &p.template {
                out.insert(
                    format!("project/{id}/template"),
                    json!({"template_id": t.template_id, "applied_version": t.applied_version}),
                );
            }
            let config = projects.get(&p.path);
            for d in &config.allowed_domains {
                out.insert(sb::key_of("domain", id, d), json!(d));
            }
            for s in &config.allowed_sets {
                out.insert(sb::key_of("set", id, s), json!(s));
            }
            for s in &config.remote_servers {
                out.insert(format!("project/{id}/server/{}", s.server_id), json!(s));
            }
            let Some(secrets) = &self.secrets else {
                continue;
            };
            for name in secrets.names(id).unwrap_or_default() {
                out.insert(format!("project/{id}/secret/{name}"), json!(true));
            }
            if !self.secrets_on {
                continue;
            }
            for (name, value) in secrets.values(id).unwrap_or_default() {
                out.insert(format!("secret/{id}/{name}"), json!(value));
            }
            for s in &config.remote_servers {
                if let Ok(Some(bytes)) = secrets.vault().get(&s.secret_item(id)) {
                    out.insert(
                        format!("password/{id}/{}", s.server_id),
                        json!({"name": s.name, "value": String::from_utf8_lossy(&bytes)}),
                    );
                }
            }
        }
        Ok(out)
    }

    fn owns(&self, key: &str) -> bool {
        if key.starts_with("profile/") {
            return self.profiles;
        }
        !self.offered().contains(key)
    }

    fn file(&self, key: &str) -> Option<Vec<u8>> {
        if let Some(id) = key.strip_prefix("template/") {
            let template = self.templates.get(id)?;
            return std::fs::read(self.templates.latest_zip(&template)?).ok();
        }
        let id = key.strip_prefix("profile/")?;
        std::fs::read(pending_profile(&self.pending_profiles, id)).ok()
    }

    fn uploaded(&mut self, key: &str) {
        if let Some(id) = key.strip_prefix("profile/") {
            let _ = std::fs::remove_file(pending_profile(&self.pending_profiles, id));
            let now = crate::project_access::now();
            let _ = crate::store::change_state(&self.state, |s| {
                if let Some(p) = s.browser_profiles.iter_mut().find(|p| p.profile_id == id) {
                    p.backup_state = crate::browser_profiles::BackupState::BackedUp;
                    p.backed_up_at = Some(now);
                }
                Ok(())
            });
        }
    }

    fn apply(
        &mut self,
        key: &str,
        value: Option<&Value>,
        file: Option<Vec<u8>>,
    ) -> Result<(), String> {
        if let Some(name) = key.strip_prefix("setting/") {
            let mut all = serde_json::to_value(crate::settings::load_from(&self.settings)?)
                .map_err(|e| e.to_string())?;
            all[name] = value.cloned().unwrap_or(Value::Null);
            let settings = serde_json::from_value(all).map_err(|e| e.to_string())?;
            return crate::settings::save_to(&self.settings, &settings);
        }
        if let Some(id) = key.strip_prefix("template/") {
            let Some(value) = value else {
                let vault = self.secrets.as_ref().map(|s| s.vault().as_ref());
                self.templates.remove(id, vault)?;
                return crate::template_updates::removed_in(&self.state, id);
            };
            let zip = file.ok_or("the template has no zip in the backup")?;
            let mut template =
                crate::templates::ProjectTemplate::from_backup(id, value, zip.len() as u64);
            // The state of the last check belongs to this computer.
            if let Some(old) = self.templates.get(id) {
                template.source_state = old.source_state;
                template.checked_at = old.checked_at;
            }
            return self.templates.restore(template, &zip);
        }
        if let Some(id) = key.strip_prefix("template-link/") {
            let secrets = self.secrets.as_ref().ok_or("no credential store")?;
            let item = crate::templates::link_item(id);
            return match value.and_then(|v| v["value"].as_str()) {
                Some(v) => secrets.vault().set(&item, v.as_bytes()),
                None => secrets.vault().delete(&item),
            };
        }
        if let Some(id) = key.strip_prefix("profile/") {
            return crate::browser_profile_ops::apply_backup(&self.state, id, value, file);
        }
        let mut parts = key.splitn(3, '/');
        let (Some(kind), Some(id), Some(rest)) = (parts.next(), parts.next(), parts.next()) else {
            return Err(format!("unknown item {key}"));
        };
        match kind {
            "secret" => {
                let secrets = self.secrets.as_ref().ok_or("no credential store")?;
                match value.and_then(Value::as_str) {
                    Some(v) => secrets.set(id, rest, v).map_err(|e| e.to_string()),
                    None => secrets.delete(id, rest),
                }
            }
            "password" => {
                let secrets = self.secrets.as_ref().ok_or("no credential store")?;
                let item = format!("project/{id}/remote/{rest}");
                match value.and_then(|v| v["value"].as_str()) {
                    Some(v) => secrets.vault().set(&item, v.as_bytes()),
                    None => secrets.vault().delete(&item),
                }
            }
            "project" => {
                let mut sub = rest.splitn(2, '/');
                let what = sub.next().unwrap_or_default();
                let folder = self.folder_of(id)?;
                let mut file = crate::store::ProjectsFile::open(self.projects.clone());
                match (what, value) {
                    ("template", v) => {
                        let shared = v.and_then(|v| {
                            Some((
                                v["template_id"].as_str()?.to_owned(),
                                v["applied_version"].as_str()?.to_owned(),
                            ))
                        });
                        crate::store::change_state(&self.state, |s| {
                            let project = s.project_mut(&folder)?;
                            project.template = crate::template_updates::merged_link(
                                project.template.take(),
                                shared,
                            );
                            Ok(())
                        })
                    }
                    ("domain", Some(v)) => {
                        let d: crate::domains::Permission =
                            serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
                        file.update(&folder, |c| {
                            if !c.allowed_domains.contains(&d) {
                                c.allowed_domains.push(d);
                            }
                        })
                    }
                    ("set", Some(v)) => {
                        let s: crate::domains::SetRef =
                            serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
                        file.update(&folder, |c| {
                            if !c.allowed_sets.contains(&s) {
                                c.allowed_sets.push(s);
                            }
                        })
                    }
                    ("domain" | "set", None) => {
                        let wanted = key.to_owned();
                        file.update(&folder, |c| {
                            c.allowed_domains
                                .retain(|d| sb::key_of("domain", id, d) != wanted);
                            c.allowed_sets
                                .retain(|s| sb::key_of("set", id, s) != wanted);
                        })
                    }
                    ("server", Some(v)) => {
                        let server: crate::remote::RemoteServer =
                            serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
                        server.check()?;
                        let sid = server.server_id.clone();
                        let fingerprint = server.fingerprint();
                        file.update(&folder, |c| {
                            c.remote_servers.retain(|s| s.server_id != sid);
                            c.remote_servers.push(server);
                        })?;
                        // Synchronized servers apply at once (`backup/R7`).
                        crate::store::change_state(&self.state, |s| {
                            s.project_mut(&folder)?
                                .remote_confirmed
                                .insert(sid, fingerprint);
                            Ok(())
                        })
                    }
                    ("server", None) => {
                        let sid = sub.next().unwrap_or_default().to_owned();
                        file.update(&folder, |c| c.remote_servers.retain(|s| s.server_id != sid))
                    }
                    _ => Ok(()),
                }
            }
            _ => Err(format!("unknown item {key}")),
        }
    }

    fn machine(&self, now: u64) -> MachineRecord {
        let root_dir = crate::settings::load_from(&self.settings)
            .ok()
            .and_then(|s| s.root_dir);
        MachineRecord {
            name: sb::computer_name(),
            system: std::env::consts::OS.to_owned(),
            app_version: crate::VERSION.to_owned(),
            updated_at: now,
            root_dir,
            projects: self
                .present()
                .unwrap_or_default()
                .into_iter()
                .map(|p| (p.project_id.clone(), folder_name(&p.path)))
                .collect(),
            profiles: self
                .loaded()
                .map(|s| {
                    s.browser_profiles
                        .iter()
                        .filter_map(|p| {
                            Some((p.profile_id.clone(), p.attached_project_id.clone()?))
                        })
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    fn label(&self, key: &str, value: Option<&Value>) -> (String, Option<String>) {
        label(key, value, &|id| {
            self.loaded()
                .ok()
                .and_then(|s| {
                    s.projects
                        .into_iter()
                        .find(|p| p.project_id == id)
                        .map(|p| folder_name(&p.path))
                })
                .unwrap_or_else(|| id.to_owned())
        })
    }
}

/// Name of an item and its value in the language of the window.
pub fn label(
    key: &str,
    value: Option<&Value>,
    project: &dyn Fn(&str) -> String,
) -> (String, Option<String>) {
    let shown = |v: Option<&Value>| match v {
        None => tr("backup-value-deleted"),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) => tr("backup-value-default"),
        Some(v) => v.to_string(),
    };
    if let Some(name) = key.strip_prefix("setting/") {
        let item = match name {
            "update_check" => tr("backup-item-update-check"),
            "theme" => tr("backup-item-theme"),
            "language" => tr("backup-item-language"),
            _ => tr("backup-item-vm-memory-mb"),
        };
        return (item, Some(shown(value)));
    }
    if let Some(id) = key.strip_prefix("template/") {
        let name = value
            .and_then(|v| v["name"].as_str())
            .unwrap_or(id)
            .to_owned();
        let item = tr_args("backup-item-template", &[("name", name.into())]);
        let present = value.map(|_| tr("backup-value-present"));
        return (item, Some(present.unwrap_or_else(|| shown(None))));
    }
    if let Some(id) = key.strip_prefix("template-link/") {
        let name = value
            .and_then(|v| v["name"].as_str())
            .unwrap_or(id)
            .to_owned();
        return (
            tr_args("backup-item-template-link", &[("name", name.into())]),
            None,
        );
    }
    if let Some(id) = key.strip_prefix("profile/") {
        let name = value
            .and_then(|v| v["name"].as_str())
            .unwrap_or(id)
            .to_owned();
        let item = tr_args("backup-item-profile", &[("name", name.into())]);
        return (item, value.map(|v| v["agent_mode"].to_string()));
    }
    let mut parts = key.splitn(3, '/');
    let (kind, id, rest) = (
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
    );
    let project = project(id);
    match kind {
        "secret" => (
            tr_args(
                "backup-item-secret",
                &[("name", rest.into()), ("project", project.into())],
            ),
            None,
        ),
        "password" => (
            tr_args(
                "backup-item-password",
                &[("name", rest.into()), ("project", project.into())],
            ),
            None,
        ),
        _ => {
            let (what, detail) = rest.split_once('/').unwrap_or((rest, ""));
            let text = match what {
                "domain" => serde_json::from_str::<crate::domains::Permission>(detail)
                    .map(|d| d.to_string())
                    .unwrap_or_else(|_| detail.to_owned()),
                "server" => value
                    .and_then(|v| v["name"].as_str())
                    .unwrap_or(detail)
                    .to_owned(),
                _ => detail.to_owned(),
            };
            if what == "template" {
                let version = value.and_then(|v| v["applied_version"].as_str());
                let item = tr_args(
                    "backup-item-project-template",
                    &[("project", project.into())],
                );
                return (
                    item,
                    Some(version.map_or_else(|| shown(None), str::to_owned)),
                );
            }
            let item = match what {
                "domain" => tr_args(
                    "backup-item-domain",
                    &[("name", text.into()), ("project", project.into())],
                ),
                "set" => tr_args(
                    "backup-item-set",
                    &[("name", text.into()), ("project", project.into())],
                ),
                _ => tr_args(
                    "backup-item-server",
                    &[("name", text.into()), ("project", project.into())],
                ),
            };
            let present = value.map(|_| tr("backup-value-present"));
            (item, Some(present.unwrap_or_else(|| shown(None))))
        }
    }
}

/// Where an encrypted profile waits to be sent; it lives in the data of the
/// app and outlasts a restart (`browser/R12`).
pub fn pending_profile(dir: &Path, profile_id: &str) -> PathBuf {
    dir.join(format!("{profile_id}.tar.zst.age"))
}

/// Keeps an encrypted profile archive until the next synchronization
/// sends it (`browser/R12`).
pub fn queue_profile(dir: &Path, profile_id: &str, sealed: &[u8]) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = pending_profile(dir, profile_id);
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, sealed).map_err(|e| e.to_string())?;
    std::fs::rename(&temporary, &path).map_err(|e| e.to_string())
}

/// Data of the app for the synchronization.
pub fn base_path() -> Result<PathBuf, String> {
    crate::paths::dir(crate::paths::Kind::LocalData)
        .map(|d| d.join("settings-backup-base.json"))
        .map_err(|e| e.to_string())
}

pub fn pending_profiles_dir() -> Result<PathBuf, String> {
    crate::paths::dir(crate::paths::Kind::LocalData)
        .map(|d| d.join("profile-uploads"))
        .map_err(|e| e.to_string())
}

/// The base of the last synchronization, when it belongs to `commit`.
pub fn load_base(path: &Path, commit: Option<&str>) -> Option<Base> {
    let base: Base = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    (Some(base.commit.as_str()) == commit).then_some(base)
}

pub fn save_base(path: &Path, base: &Base) -> Result<(), String> {
    let text = serde_json::to_vec(base).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, text).map_err(|e| e.to_string())?;
    std::fs::rename(&temporary, path).map_err(|e| e.to_string())
}

/// How often the core looks at the shared layer (`backup/R7`).
const REST: std::time::Duration = std::time::Duration::from_secs(60);
/// Changes are merged for this long and written within 30 s (`backup/R6`).
const MERGE: std::time::Duration = std::time::Duration::from_secs(20);

/// Why to look at the backup.
pub enum Poke {
    /// Zkusit znovu, or the backup was just set up.
    Now,
    /// A file has changed.
    Changed,
}

/// One synchronization of this computer with its files and the keychain.
fn run_once(state: &Path, cache: &mut BlobCache) -> Result<(), String> {
    let local = crate::store::State::load(state)?.settings_backup;
    let repository = local.repository.clone().ok_or("no repository")?;
    let machine_id = match &local.machine_id {
        Some(id) => id.clone(),
        None => {
            let id = sb::new_id()?;
            crate::store::change_state(state, |s| {
                s.settings_backup.machine_id = Some(id.clone());
                Ok(())
            })?;
            id
        }
    };
    let token = crate::vault::open()
        .and_then(|v| v.get(crate::github::TOKEN_ITEM))
        .ok()
        .flatten()
        .and_then(|t| String::from_utf8(t).ok())
        .ok_or("GitHub is not connected")?;
    let identity = if local.secrets_enabled {
        sb::kept_identity()
    } else {
        None
    };
    let base_file = base_path()?;
    let base = load_base(&base_file, local.synced_commit.as_deref());
    let mut side = RealSide {
        machine_id,
        state: state.to_owned(),
        projects: crate::store::projects_path()?,
        settings: crate::settings::file_path()?,
        templates: crate::templates::Templates {
            dir: crate::access::templates_dir()?,
        },
        secrets: crate::project_secrets::ProjectSecrets::open(),
        secrets_on: identity.is_some(),
        pending_profiles: pending_profiles_dir()?,
        // Profiles go only with the backup of passwords (`browser/R12`).
        profiles: identity.is_some(),
    };
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    let now = crate::project_access::now();
    let result = sync(
        &hub,
        &repository,
        base.as_ref(),
        &mut side,
        identity.as_ref(),
        now,
        cache,
    );
    let synced = match result {
        Ok(synced) => synced,
        Err(e) => {
            let text = match e {
                CommitError::Gone => "gone".to_owned(),
                CommitError::Conflict => "conflict".to_owned(),
                CommitError::Other(e) => e,
            };
            crate::store::change_state(state, |s| {
                s.settings_backup.status = Status::Error;
                s.settings_backup.last_error = Some(text.clone());
                Ok(())
            })?;
            return Err(text);
        }
    };
    save_base(&base_file, &synced.base)?;
    for (key, e) in &synced.failed {
        crate::logbook::warning(
            crate::logbook::Component::SettingsBackup,
            "item_not_applied",
            "settings_backup/apply_failed",
        )
        .detail(format!("{key}: {e}"))
        .log();
    }
    if synced.locked {
        // A new code elsewhere: passwords wait for it here (`backup/R4`).
        let _ = sb::forget_identity();
    }
    crate::store::change_state(state, |s| {
        let b = &mut s.settings_backup;
        b.synced_commit = Some(synced.base.commit.clone());
        if synced.wrote || b.status != Status::BackedUp || b.last_success_at.is_none() {
            b.last_success_at = Some(now);
        }
        b.status = Status::BackedUp;
        b.last_error = synced.locked.then(|| "code_changed".to_owned());
        if synced.locked {
            b.secrets_enabled = false;
        }
        b.notices.extend(synced.notices.iter().cloned());
        Ok(())
    })
}

static POKE: std::sync::OnceLock<std::sync::Mutex<std::sync::mpsc::Sender<Poke>>> =
    std::sync::OnceLock::new();

/// Something not watched as a file changed (a profile waits to be sent).
pub fn poke_changed() {
    if let Some(poke) = POKE.get() {
        let _ = poke
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .send(Poke::Changed);
    }
}

/// Synchronizes the backup of this computer after changes and once a
/// minute, in a thread of its own, for the whole life of the core.
pub fn serve(state: PathBuf) -> std::sync::mpsc::Sender<Poke> {
    let (poke, wait) = std::sync::mpsc::channel::<Poke>();
    let changed = poke.clone();
    let _ = POKE.set(std::sync::Mutex::new(poke.clone()));
    std::thread::spawn(move || {
        let mut failures = 0u32;
        let mut next_try = 0u64;
        let mut cache = BlobCache::new();
        // `state.yaml` is not watched: the thread writes it itself, and
        // projects found or gone are seen by the minute.
        let files: Vec<_> = [
            crate::store::projects_path(),
            crate::settings::file_path(),
            crate::access::templates_dir().map(|dir| dir.join("templates")),
        ]
        .into_iter()
        .flatten()
        .collect();
        let _watch = crate::file_watch::FileWatch::new(&files, move || {
            let _ = changed.send(Poke::Changed);
        });
        loop {
            let event = wait.recv_timeout(REST);
            let enabled = crate::store::State::load(&state)
                .ok()
                .filter(|s| s.github_account.is_some())
                .is_some_and(|s| s.settings_backup.enabled);
            let forced = match event {
                Ok(Poke::Now) => true,
                Ok(Poke::Changed) => {
                    if enabled {
                        let _ = crate::store::change_state(&state, |s| {
                            if s.settings_backup.status == Status::BackedUp {
                                s.settings_backup.status = Status::PendingUpload;
                            }
                            Ok(())
                        });
                    }
                    // More changes in a while make one commit.
                    std::thread::sleep(MERGE);
                    let _ = wait.try_iter().count();
                    true
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => false,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
            };
            if !enabled {
                continue;
            }
            let now = crate::project_access::now();
            if failures > 0 && !forced && now < next_try {
                continue;
            }
            let result = run_once(&state, &mut cache);
            let code = match &result {
                Ok(()) => Ok(()),
                Err(e) if e == "gone" => Err("settings_backup/repository_gone"),
                Err(_) => Err("settings_backup/write_failed"),
            };
            crate::logbook::event(crate::logbook::Component::SettingsBackup, "synchronized")
                .result(code)
                .log();
            match result {
                Ok(()) => failures = 0,
                Err(_) => {
                    failures += 1;
                    next_try = now + sb::retry_after(failures);
                }
            }
        }
    });
    poke
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings_backup::fake;

    const REPO: &str = "jan/boxmybot-settings";

    /// A computer in memory.
    struct Mem {
        id: String,
        name: String,
        values: BTreeMap<String, Value>,
        projects: Vec<String>,
        root: PathBuf,
        files: BTreeMap<String, Vec<u8>>,
        base: Option<Base>,
        cache: BlobCache,
        notices: Vec<Notice>,
    }

    impl Mem {
        fn new(id: &str, name: &str) -> Self {
            Self {
                id: id.into(),
                name: name.into(),
                values: BTreeMap::new(),
                projects: Vec::new(),
                root: PathBuf::from(format!("/root-{id}")),
                files: BTreeMap::new(),
                base: None,
                cache: BlobCache::new(),
                notices: Vec::new(),
            }
        }

        fn sync(&mut self, repo: &fake::Repo, now: u64) -> Synced {
            let hub = Hub {
                http: repo,
                token: "t",
            };
            let base = self.base.clone();
            let mut cache = std::mem::take(&mut self.cache);
            let got = sync(&hub, REPO, base.as_ref(), self, None, now, &mut cache).unwrap();
            self.cache = cache;
            self.base = Some(got.base.clone());
            self.notices.extend(got.notices.clone());
            got
        }
    }

    impl Side for Mem {
        fn machine_id(&self) -> &str {
            &self.id
        }
        fn scopes(&self) -> BTreeSet<String> {
            let mut out: BTreeSet<String> = ["app".to_owned()].into();
            out.extend(self.projects.iter().map(|p| format!("project:{p}")));
            out
        }
        fn values(&self) -> Result<BTreeMap<String, Value>, String> {
            Ok(self.values.clone())
        }
        fn owns(&self, _: &str) -> bool {
            true
        }
        fn file(&self, key: &str) -> Option<Vec<u8>> {
            self.files.get(key).cloned()
        }
        fn apply(
            &mut self,
            key: &str,
            value: Option<&Value>,
            file: Option<Vec<u8>>,
        ) -> Result<(), String> {
            if informational(key) {
                return Ok(());
            }
            match value {
                Some(v) => self.values.insert(key.into(), v.clone()),
                None => self.values.remove(key),
            };
            if let Some(f) = file {
                self.files.insert(key.into(), f);
            }
            Ok(())
        }
        fn machine(&self, now: u64) -> MachineRecord {
            MachineRecord {
                name: self.name.clone(),
                updated_at: now,
                root_dir: Some(self.root.clone()),
                projects: self
                    .projects
                    .iter()
                    .map(|p| (p.clone(), p.clone()))
                    .collect(),
                ..MachineRecord::default()
            }
        }
        fn label(&self, key: &str, value: Option<&Value>) -> (String, Option<String>) {
            (key.to_owned(), value.map(|v| v.to_string()))
        }
    }

    fn domain(project: &str, name: &str) -> (String, Value) {
        let d =
            crate::domains::Permission::new(name, crate::domains::Protocol::Https, None).unwrap();
        (sb::key_of("domain", project, &d), json!(d))
    }

    #[test]
    fn a_domain_added_on_one_computer_applies_on_the_other_without_changing_its_layer() {
        // Criterion 8.
        let repo = fake::Repo::with_marker();
        let mut a = Mem::new("a", "Notebook");
        let mut b = Mem::new("b", "Desktop");
        a.projects.push("p1".into());
        a.values.insert("project/p1/name".into(), json!("web"));
        a.sync(&repo, 10);
        // b has the project downloaded too (restored earlier).
        b.projects.push("p1".into());
        b.values.insert("project/p1/name".into(), json!("web"));
        b.sync(&repo, 11);
        let (key, value) = domain("p1", "api.example.com");
        a.values.insert(key.clone(), value.clone());
        a.sync(&repo, 20);
        b.sync(&repo, 21);
        assert_eq!(b.values.get(&key), Some(&value));
        let files = repo.files();
        let b_layer: MachineRecord =
            serde_json::from_slice(&files["machines/b/machine.json"]).unwrap();
        assert_eq!(b_layer.root_dir, Some(PathBuf::from("/root-b")));
        let a_layer: MachineRecord =
            serde_json::from_slice(&files["machines/a/machine.json"]).unwrap();
        assert_eq!(a_layer.root_dir, Some(PathBuf::from("/root-a")));
        assert!(files.contains_key("shared/projects/p1.json"));
    }

    #[test]
    fn the_same_item_on_two_computers_keeps_the_newer_and_tells_the_other() {
        // Criterion 9.
        let repo = fake::Repo::with_marker();
        let mut a = Mem::new("a", "Notebook");
        let mut b = Mem::new("b", "Desktop");
        a.values.insert("setting/theme".into(), json!("light"));
        a.sync(&repo, 1);
        b.sync(&repo, 2);
        a.values.insert("setting/theme".into(), json!("dark"));
        a.values.insert("setting/language".into(), json!("cs"));
        a.sync(&repo, 30);
        b.values.insert("setting/theme".into(), json!("system"));
        b.values.insert("setting/update_check".into(), json!(false));
        b.sync(&repo, 20);
        assert_eq!(b.values["setting/theme"], json!("dark"));
        assert_eq!(b.values["setting/language"], json!("cs"));
        assert_eq!(b.notices.len(), 1);
        assert_eq!(b.notices[0].computer, "Notebook");
        assert_eq!(b.notices[0].value.as_deref(), Some("\"system\""));
        a.sync(&repo, 40);
        assert_eq!(a.values["setting/update_check"], json!(false));
        assert!(a.notices.is_empty());
    }

    #[test]
    fn a_deleted_template_stays_deleted_and_its_zip_goes() {
        // Criterion 10, templates/R8.
        let repo = fake::Repo::with_marker();
        let mut a = Mem::new("a", "Notebook");
        let mut b = Mem::new("b", "Desktop");
        a.values
            .insert("template/web".into(), json!({"name": "web"}));
        a.files.insert("template/web".into(), b"zip".to_vec());
        a.sync(&repo, 1);
        assert_eq!(repo.files()["shared/templates/web.zip"], b"zip");
        b.sync(&repo, 2);
        assert_eq!(b.files["template/web"], b"zip");
        a.values.remove("template/web");
        a.sync(&repo, 3);
        assert!(!repo.files().contains_key("shared/templates/web.zip"));
        // b still has it from before; its older state does not bring it back.
        b.sync(&repo, 4);
        assert!(!b.values.contains_key("template/web"));
        a.sync(&repo, 5);
        assert!(!a.values.contains_key("template/web"));
    }

    #[test]
    fn nothing_new_makes_no_commit() {
        let repo = fake::Repo::with_marker();
        let mut a = Mem::new("a", "Notebook");
        a.values.insert("setting/theme".into(), json!("dark"));
        assert!(a.sync(&repo, 1).wrote);
        let commits = repo.commits.borrow().len();
        assert!(!a.sync(&repo, 100).wrote);
        assert_eq!(repo.commits.borrow().len(), commits);
    }

    #[test]
    fn a_concurrent_commit_is_merged_and_written_again() {
        let repo = fake::Repo::with_marker();
        *repo.races.borrow_mut() = 2;
        let mut a = Mem::new("a", "Notebook");
        a.values.insert("setting/theme".into(), json!("dark"));
        a.sync(&repo, 1);
        assert!(repo.files().contains_key("shared/app.json"));
    }

    #[test]
    fn passwords_are_encrypted_and_open_with_the_code_identity() {
        // Criterion 2: no password in readable form; age opens secrets.age.
        let repo = fake::Repo::with_marker();
        let hub = Hub {
            http: &repo,
            token: "t",
        };
        let code = crate::recovery_code::generate().unwrap();
        let identity = sb::replace_code(&hub, REPO, &code, None).unwrap();
        let mut a = Mem::new("a", "Notebook");
        a.projects.push("p1".into());
        a.values
            .insert("secret/p1/API_KEY".into(), json!("tajne-heslo"));
        struct WithSecrets<'a>(&'a mut Mem);
        impl Side for WithSecrets<'_> {
            fn machine_id(&self) -> &str {
                self.0.machine_id()
            }
            fn scopes(&self) -> BTreeSet<String> {
                let mut s = self.0.scopes();
                s.insert("secrets:p1".into());
                s
            }
            fn values(&self) -> Result<BTreeMap<String, Value>, String> {
                self.0.values()
            }
            fn owns(&self, k: &str) -> bool {
                self.0.owns(k)
            }
            fn file(&self, k: &str) -> Option<Vec<u8>> {
                self.0.file(k)
            }
            fn apply(
                &mut self,
                k: &str,
                v: Option<&Value>,
                f: Option<Vec<u8>>,
            ) -> Result<(), String> {
                self.0.apply(k, v, f)
            }
            fn machine(&self, now: u64) -> MachineRecord {
                self.0.machine(now)
            }
            fn label(&self, k: &str, v: Option<&Value>) -> (String, Option<String>) {
                self.0.label(k, v)
            }
        }
        let mut cache = BlobCache::new();
        sync(
            &hub,
            REPO,
            None,
            &mut WithSecrets(&mut a),
            Some(&identity),
            5,
            &mut cache,
        )
        .unwrap();
        for (path, bytes) in repo.files() {
            assert!(
                !String::from_utf8_lossy(&bytes).contains("tajne-heslo"),
                "{path} has the password"
            );
        }
        let sealed = repo.files()[sb::SECRETS_FILE].clone();
        let plain = crate::backup_crypto::decrypt(&identity, &sealed).unwrap();
        assert!(String::from_utf8(plain).unwrap().contains("tajne-heslo"));
        // A computer whose identity no longer fits stops with passwords.
        let other_code = crate::recovery_code::generate().unwrap();
        sb::replace_code(&hub, REPO, &other_code, Some(&identity)).unwrap();
        let mut b = Mem::new("b", "Desktop");
        let got = sync(&hub, REPO, None, &mut b, Some(&identity), 6, &mut cache).unwrap();
        assert!(got.locked);
    }

    #[test]
    fn labels_say_what_the_item_is() {
        let (name, value) = label("setting/theme", Some(&json!("dark")), &|_| String::new());
        assert!(!name.is_empty());
        assert_eq!(value.as_deref(), Some("dark"));
        let (_, value) = label("secret/p/API", Some(&json!("x")), &|_| "web".into());
        assert_eq!(value, None);
        assert!(informational("project/p/name"));
        assert!(informational("project/p/secret/API"));
        assert!(!informational("project/p/domain/x"));
    }

    #[test]
    fn a_queued_profile_is_kept_until_sent() {
        let dir = tempfile::tempdir().unwrap();
        queue_profile(dir.path(), "x", b"sealed").unwrap();
        assert_eq!(
            std::fs::read(pending_profile(dir.path(), "x")).unwrap(),
            b"sealed"
        );
    }

    /// Criteria 6, 11, 12 and 14 of features/templates/templates.md: a
    /// template from a link and a project from it go to another computer,
    /// the link only among the encrypted passwords.
    #[test]
    fn a_template_its_link_and_the_project_link_move_to_another_computer() {
        use crate::template_updates::tests::{LINK, World};
        use crate::templates::{Source, testing::ID};
        let a = World::new(Source::Url, &[("a.txt", "1")]);
        let side = |w: &World, on: bool| RealSide {
            machine_id: "m".into(),
            state: w.ctx.state.clone(),
            projects: w.dir.path().join("projects.yaml"),
            settings: w.dir.path().join("settings.yaml"),
            templates: w.ctx.templates(),
            secrets: Some(crate::project_secrets::ProjectSecrets::new(
                w.ctx.vault.clone().unwrap(),
            )),
            secrets_on: on,
            pending_profiles: w.dir.path().join("profiles"),
            profiles: false,
        };
        let values = side(&a, true).values().unwrap();
        let pid = crate::store::State::load(&a.ctx.state)
            .unwrap()
            .project(&a.project)
            .unwrap()
            .project_id
            .clone();
        let link_key = format!("template-link/{ID}");
        assert_eq!(values[&link_key]["value"], LINK);
        assert!(bs::is_secret(&link_key));
        assert_eq!(bs::scope(&link_key), bs::TEMPLATE_LINKS);
        for (key, value) in &values {
            if !bs::is_secret(key) {
                assert!(!value.to_string().contains("TAJNY"), "{key}: {value}");
            }
        }
        assert_eq!(
            values[&format!("project/{pid}/template")]["applied_version"],
            "1.0"
        );
        // Without the backup of passwords the link is not in the backup.
        assert!(!side(&a, false).values().unwrap().contains_key(&link_key));
        // The other computer: the same project downloaded, empty data.
        let b = World::new(Source::File, &[("x", "y")]);
        let templates = b.ctx.templates();
        templates.remove(ID, None).unwrap();
        crate::store::change_state(&b.ctx.state, |s| {
            let p = s.project_mut(&b.project)?;
            p.project_id = pid.clone();
            p.template = None;
            Ok(())
        })
        .unwrap();
        let mut other = side(&b, true);
        let key = format!("template/{ID}");
        other
            .apply(&key, Some(&values[&key]), side(&a, true).file(&key))
            .unwrap();
        other
            .apply(&link_key, Some(&values[&link_key]), None)
            .unwrap();
        let pkey = format!("project/{pid}/template");
        other.apply(&pkey, Some(&values[&pkey]), None).unwrap();
        let t = templates.get(ID).unwrap();
        assert_eq!((t.source, t.version.as_str()), (Source::Url, "1.0"));
        assert_eq!(b.ctx.link(ID).as_deref(), Some(LINK));
        assert_eq!(b.link().applied_version, "1.0");
        // And it gets the next version there.
        b.publish(&[
            ("1.0", &[("a.txt", "1")], None),
            ("1.1", &[("a.txt", "2")], None),
        ]);
        assert_eq!(
            b.updates.check(&b.ctx, &b.project),
            crate::template_updates::Status::AwaitingUser
        );
        // Removed on the first computer: gone here with its link.
        other.apply(&key, None, None).unwrap();
        assert!(templates.get(ID).is_none());
        assert!(b.ctx.link(ID).is_none());
        assert_eq!(b.link().applied_version, "1.0");
    }
}
