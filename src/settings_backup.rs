//! Záloha nastavení do servisního repozitáře (spec
//! features/backup/settings.md, `backup/R1`, `backup/R6`, `backup/R7`,
//! `templates/R4`). Only the core writes it, through the API of GitHub;
//! Linux and agents never see it. Passwords (`secrets.age`) wait for the
//! decision about encryption and are not written yet.

use std::collections::BTreeMap;
use std::path::Path;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::github::Http;

pub const REPO_NAME: &str = "boxmybot-settings";
pub const MARKER: &str = "boxmybot-backup.json";
const API: &str = "https://api.github.com";
pub const NAME_LIMIT: usize = 60;

/// `boxmybot-backup.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub backups: Vec<BackupEntry>,
    /// Check value of the recovery code (`backup/R3`), age in base64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_check: Option<String>,
    /// Salt of the identity of the code (`backup/R2`), base64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kdf_salt: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupEntry {
    pub backup_id: String,
    pub name: String,
    pub created_at: u64,
}

/// `backups/<id>/backup.json`: who wrote last.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupInfo {
    pub name: String,
    pub computer: String,
    pub system: String,
    pub app_version: String,
    pub updated_at: u64,
}

/// A backup of the repository as the window lists it (`backup/R7`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    pub entry: BackupEntry,
    pub info: Option<BackupInfo>,
}

/// One project in `projects.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRecord {
    /// Name of the folder in the root.
    pub folder: String,
    /// `<owner>/<name>` of the project's backup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    pub config: crate::store::ProjectConfig,
    pub secret_names: Vec<String>,
}

/// What this computer backs up, file by file of its folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Content {
    /// Paths inside `backups/<id>/` and their bytes.
    pub files: BTreeMap<String, Vec<u8>>,
    /// Zips of templates at the root of the repository.
    pub templates: BTreeMap<String, Vec<u8>>,
    /// Passwords and secrets before encryption; `None` while the backup of
    /// passwords is off (`backup/R2`, `backup/R3`).
    pub secrets: Option<Vec<u8>>,
}

impl Content {
    /// Changes only when what is backed up changes.
    pub fn fingerprint(&self) -> String {
        let mut data = Vec::new();
        let secrets = self
            .secrets
            .iter()
            .map(|b| ("secrets.age".to_owned(), b.clone()));
        let all: Vec<(String, Vec<u8>)> = secrets.collect();
        for (path, bytes) in self
            .files
            .iter()
            .chain(self.templates.iter())
            .chain(all.iter().map(|(p, b)| (p, b)))
        {
            data.extend_from_slice(path.as_bytes());
            data.push(0);
            data.extend_from_slice(ring::digest::digest(&ring::digest::SHA256, bytes).as_ref());
        }
        let digest = ring::digest::digest(&ring::digest::SHA256, &data);
        digest.as_ref().iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// The settings without paths of this computer except `root_dir`.
pub fn settings_json(settings: &crate::settings::Settings) -> Value {
    json!({
        "root_dir": settings.root_dir,
        "update_check": settings.update_check,
        "theme": settings.theme,
        "language": settings.language,
        "ui_mode": settings.ui_mode,
        "vm_memory_mb": settings.vm_memory_mb,
    })
}

/// Projects with data: their folder name, backup, network and servers
/// without passwords, names of secrets.
pub fn projects_json(
    state: &crate::store::State,
    projects: &crate::store::ProjectsFile,
    secret_names: &dyn Fn(&str) -> Vec<String>,
) -> Vec<ProjectRecord> {
    state
        .projects
        .iter()
        .map(|p| ProjectRecord {
            folder: p
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            repository: p.backup.as_ref().map(|b| b.repository.clone()),
            config: projects.get(&p.path),
            secret_names: secret_names(&p.project_id),
        })
        .collect()
}

fn pretty(value: &impl Serialize) -> Vec<u8> {
    let mut text = serde_json::to_vec_pretty(value).unwrap_or_default();
    text.push(b'\n');
    text
}

/// The content of this computer's folder. `info` is written as is.
pub fn content(
    settings: Value,
    projects: &[ProjectRecord],
    templates: &[crate::templates::ProjectTemplate],
    template_zip: &dyn Fn(&crate::templates::ProjectTemplate) -> Option<Vec<u8>>,
) -> Content {
    let mut out = Content::default();
    out.files.insert("settings.json".into(), pretty(&settings));
    out.files.insert("projects.json".into(), pretty(&projects));
    out.files.insert(
        "templates.json".into(),
        pretty(&json!({ "templates": templates })),
    );
    for t in templates {
        if let Some(zip) = template_zip(t) {
            out.templates
                .insert(format!("templates/{}/{}.zip", t.id, t.version), zip);
        }
    }
    out
}

/// GitHub of the connected account.
pub struct Hub<'a> {
    pub http: &'a dyn Http,
    pub token: &'a str,
}

/// Why a commit did not happen.
#[derive(Debug, PartialEq, Eq)]
pub enum CommitError {
    /// The repository is gone; it is not made again without the user.
    Gone,
    Other(String),
}

impl Hub<'_> {
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<(u16, Value), String> {
        let url = format!("{API}{path}");
        let (status, text) = self.http.send(method, &url, Some(self.token), body)?;
        let value = if text.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text).unwrap_or(Value::String(text))
        };
        Ok((status, value))
    }

    fn ok(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
        match self.call(method, path, body)? {
            (200..=299, value) => Ok(value),
            (status, value) => Err(format!(
                "GitHub answered {status} to {method} {path}: {}",
                value
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
            )),
        }
    }

    /// A file of the default branch; `None` when it or the repository is
    /// missing.
    pub fn read(&self, repository: &str, path: &str) -> Result<Option<Vec<u8>>, String> {
        match self.call("GET", &format!("/repos/{repository}/contents/{path}"), None)? {
            (200, value) => {
                let text: String = value["content"]
                    .as_str()
                    .unwrap_or_default()
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect();
                base64::engine::general_purpose::STANDARD
                    .decode(text)
                    .map(Some)
                    .map_err(|e| e.to_string())
            }
            (404, _) => Ok(None),
            (status, _) => Err(format!("GitHub answered {status} for {path}")),
        }
    }

    /// The service repository of the account: the first of
    /// `boxmybot-settings`, `boxmybot-settings-2`, … with the marker.
    pub fn find(&self, login: &str) -> Result<Option<(String, Manifest)>, String> {
        for n in 1..=10 {
            let name = if n == 1 {
                REPO_NAME.to_owned()
            } else {
                format!("{REPO_NAME}-{n}")
            };
            let repository = format!("{login}/{name}");
            match self.call("GET", &format!("/repos/{repository}"), None)? {
                (404, _) => return Ok(None),
                (200, _) => {}
                (status, _) => return Err(format!("GitHub answered {status} for {repository}")),
            }
            if let Some(bytes) = self.read(&repository, MARKER)? {
                let manifest =
                    serde_json::from_slice(&bytes).map_err(|e| format!("{MARKER}: {e}"))?;
                return Ok(Some((repository, manifest)));
            }
        }
        Ok(None)
    }

    /// Makes the private repository with Hlavní záloha (`backup/R1`).
    pub fn create(&self, now: u64) -> Result<(String, Manifest), String> {
        let repo = crate::github::create_private_repo(self.http, self.token, REPO_NAME)
            .map_err(|e| e.to_string())?;
        let manifest = Manifest {
            format: 1,
            backups: vec![BackupEntry {
                backup_id: new_id()?,
                name: crate::i18n::tr("settings-backup-main"),
                created_at: now,
            }],
            code_check: None,
            kdf_salt: None,
        };
        let body = json!({
            "message": "BoxMyBot: settings backup",
            "content": base64::engine::general_purpose::STANDARD.encode(pretty(&manifest)),
        });
        self.ok(
            "PUT",
            &format!("/repos/{}/contents/{MARKER}", repo.full_name),
            Some(&body),
        )?;
        Ok((repo.full_name, manifest))
    }

    /// The list of backups, `boxmybot-backup.json`.
    pub fn manifest(&self, repository: &str) -> Result<Manifest, String> {
        let bytes = self
            .read(repository, MARKER)?
            .ok_or("the repository has no list of backups")?;
        serde_json::from_slice(&bytes).map_err(|e| format!("{MARKER}: {e}"))
    }

    /// Writes the list of backups.
    pub fn save_manifest(&self, repository: &str, manifest: &Manifest) -> Result<(), String> {
        let mut files = BTreeMap::new();
        files.insert(MARKER.to_owned(), Some(pretty(manifest)));
        self.commit(repository, &files, "BoxMyBot: recovery code")
            .map_err(|e| format!("{e:?}"))
    }

    /// Every `secrets.age` the repository ever had, of all backups
    /// (`backup/R4`, Kód unikl).
    pub fn secrets_history(
        &self,
        repository: &str,
        manifest: &Manifest,
    ) -> Result<Vec<Vec<u8>>, String> {
        let mut out = Vec::new();
        for backup in &manifest.backups {
            let path = format!("backups/{}/secrets.age", backup.backup_id);
            let (status, commits) = self.call(
                "GET",
                &format!("/repos/{repository}/commits?path={path}&per_page=100"),
                None,
            )?;
            if status != 200 {
                continue;
            }
            for commit in commits.as_array().into_iter().flatten() {
                let Some(sha) = commit["sha"].as_str() else {
                    continue;
                };
                if let Some(bytes) = self.read(repository, &format!("{path}?ref={sha}"))? {
                    out.push(bytes);
                }
            }
        }
        Ok(out)
    }

    /// Backups with who wrote them last (`backup/R7`).
    pub fn list(&self, repository: &str, manifest: &Manifest) -> Result<Vec<Listed>, String> {
        let mut out = Vec::new();
        for entry in &manifest.backups {
            let info = self
                .read(
                    repository,
                    &format!("backups/{}/backup.json", entry.backup_id),
                )?
                .and_then(|b| serde_json::from_slice(&b).ok());
            out.push(Listed {
                entry: entry.clone(),
                info,
            });
        }
        Ok(out)
    }

    /// One commit with `files` (path → bytes, `None` deletes) on top of the
    /// newest one; a concurrent commit of another computer makes it read
    /// the new state and try again (`backup/R1`).
    pub fn commit(
        &self,
        repository: &str,
        files: &BTreeMap<String, Option<Vec<u8>>>,
        message: &str,
    ) -> Result<(), CommitError> {
        let other = CommitError::Other;
        let (status, repo) = self
            .call("GET", &format!("/repos/{repository}"), None)
            .map_err(other)?;
        if status == 404 {
            return Err(CommitError::Gone);
        }
        let branch = repo["default_branch"].as_str().unwrap_or("main").to_owned();
        for _ in 0..5 {
            let head = self
                .ok(
                    "GET",
                    &format!("/repos/{repository}/git/ref/heads/{branch}"),
                    None,
                )
                .map_err(other)?;
            let parent = head["object"]["sha"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            let commit = self
                .ok(
                    "GET",
                    &format!("/repos/{repository}/git/commits/{parent}"),
                    None,
                )
                .map_err(other)?;
            let mut tree = Vec::new();
            for (path, bytes) in files {
                match bytes {
                    Some(bytes) => {
                        let blob = self
                            .ok(
                                "POST",
                                &format!("/repos/{repository}/git/blobs"),
                                Some(&json!({
                                    "content": base64::engine::general_purpose::STANDARD.encode(bytes),
                                    "encoding": "base64",
                                })),
                            )
                            .map_err(other)?;
                        tree.push(json!({"path": path, "mode": "100644", "type": "blob", "sha": blob["sha"]}));
                    }
                    None => {
                        tree.push(json!({"path": path, "mode": "100644", "type": "blob", "sha": Value::Null}));
                    }
                }
            }
            let new_tree = self
                .ok(
                    "POST",
                    &format!("/repos/{repository}/git/trees"),
                    Some(&json!({"base_tree": commit["tree"]["sha"], "tree": tree})),
                )
                .map_err(other)?;
            if new_tree["sha"] == commit["tree"]["sha"] {
                return Ok(()); // nothing changed
            }
            let new_commit = self
                .ok(
                    "POST",
                    &format!("/repos/{repository}/git/commits"),
                    Some(
                        &json!({"message": message, "tree": new_tree["sha"], "parents": [parent]}),
                    ),
                )
                .map_err(other)?;
            let (status, _) = self
                .call(
                    "PATCH",
                    &format!("/repos/{repository}/git/refs/heads/{branch}"),
                    Some(&json!({"sha": new_commit["sha"], "force": false})),
                )
                .map_err(other)?;
            match status {
                200 => return Ok(()),
                // Another computer was faster: again on top of its commit.
                409 | 422 => continue,
                404 => return Err(CommitError::Gone),
                status => return Err(other(format!("GitHub answered {status} moving {branch}"))),
            }
        }
        Err(other(
            "other computers kept writing; try again later".into(),
        ))
    }
}

fn new_id() -> Result<String, String> {
    let id = crate::secrets::random_hex().map_err(|e| e.to_string())?;
    Ok(id.chars().take(12).collect())
}

/// A new backup of the repository (`backup/R7`): a non-empty, unique name of
/// at most [`NAME_LIMIT`] characters.
pub fn add_backup(manifest: &mut Manifest, name: &str, now: u64) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > NAME_LIMIT {
        return Err(format!("the name must have 1 to {NAME_LIMIT} characters"));
    }
    if manifest
        .backups
        .iter()
        .any(|b| b.name.to_lowercase() == name.to_lowercase())
    {
        return Err(format!("a backup named {name} exists"));
    }
    let id = new_id()?;
    manifest.backups.push(BackupEntry {
        backup_id: id.clone(),
        name: name.to_owned(),
        created_at: now,
    });
    Ok(id)
}

/// Files of one write of this computer: its folder, the zips and, when
/// the list of backups changed, the marker.
pub fn changes(
    backup_id: &str,
    content: &Content,
    info: &BackupInfo,
    manifest: Option<&Manifest>,
) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut out: BTreeMap<String, Option<Vec<u8>>> = content
        .files
        .iter()
        .map(|(name, bytes)| (format!("backups/{backup_id}/{name}"), Some(bytes.clone())))
        .collect();
    out.insert(
        format!("backups/{backup_id}/backup.json"),
        Some(pretty(info)),
    );
    for (path, bytes) in &content.templates {
        out.insert(path.clone(), Some(bytes.clone()));
    }
    if let Some(manifest) = manifest {
        out.insert(MARKER.to_owned(), Some(pretty(manifest)));
    }
    out
}

/// This computer's part of `state.yaml` (`backup/R6`, `backup/R7`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Local {
    pub enabled: bool,
    pub repository: Option<String>,
    pub backup_id: Option<String>,
    /// Fingerprint of the last written content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_success_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    /// The window offered the backup after connecting GitHub.
    #[serde(default)]
    pub offered: bool,
    /// Passwords are backed up: the identity of the code is in the
    /// credential store (`backup/R3`).
    #[serde(default)]
    pub passwords: bool,
}

/// Minutes to the next try after `failures` failures in a row.
pub fn retry_after(failures: u32) -> u64 {
    match failures {
        0 => 0,
        1 => 60,
        2 => 5 * 60,
        _ => 30 * 60,
    }
}

/// Name of this computer for `backup.json`.
pub fn computer_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .ok()
        .filter(|n| !n.trim().is_empty())
        .or_else(|| {
            std::fs::read_to_string("/etc/hostname")
                .ok()
                .map(|n| n.trim().to_owned())
        })
        .unwrap_or_else(|| "?".to_owned())
}

/// The credential store item of the identity of the code (`backup/R2`).
pub const IDENTITY_ITEM: &str = "settings-backup/identity";

/// Why a typed code does not open the passwords of the repository.
#[derive(Debug, PartialEq, Eq)]
pub enum CodeError {
    /// A mistake the check of the code finds (`backup/R5`).
    Typo(crate::recovery_code::Wrong),
    /// A valid code, but not the one of this repository.
    NotThis,
    /// The repository has no code yet.
    NoCode,
    Other(String),
}

/// The identity of `code` for the repository, verified against its check
/// value (`backup/R3`).
pub fn identity_for(manifest: &Manifest, code: &str) -> Result<age::x25519::Identity, CodeError> {
    let normalized = crate::recovery_code::parse(code).map_err(CodeError::Typo)?;
    let (Some(salt), Some(check)) = (&manifest.kdf_salt, &manifest.code_check) else {
        return Err(CodeError::NoCode);
    };
    let decode = |t: &str| {
        base64::engine::general_purpose::STANDARD
            .decode(t)
            .map_err(|e| CodeError::Other(e.to_string()))
    };
    let identity =
        crate::backup_crypto::identity(&normalized, &decode(salt)?).map_err(CodeError::Other)?;
    if crate::backup_crypto::verifies(&identity, &decode(check)?) {
        Ok(identity)
    } else {
        Err(CodeError::NotThis)
    }
}

/// A new code for the repository: new salt, identity and check value
/// (`backup/R3`, `backup/R4`). The manifest is changed in place.
pub fn set_code(manifest: &mut Manifest, code: &str) -> Result<age::x25519::Identity, String> {
    let salt = crate::backup_crypto::new_salt()?;
    let identity = crate::backup_crypto::identity(code, &salt)?;
    let check = crate::backup_crypto::check_value(&identity)?;
    let b64 = base64::engine::general_purpose::STANDARD;
    manifest.kdf_salt = Some(b64.encode(salt));
    manifest.code_check = Some(b64.encode(check));
    Ok(identity)
}

/// Names of passwords and secrets in `secrets.age` files the identity
/// opens: secret (project) pairs, without duplicates.
pub fn names_in(identity: &age::x25519::Identity, files: &[Vec<u8>]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for file in files {
        let Ok(plain) = crate::backup_crypto::decrypt(identity, file) else {
            continue;
        };
        let Ok(all) = serde_json::from_slice::<Value>(&plain) else {
            continue;
        };
        for (folder, saved) in all.as_object().into_iter().flatten() {
            for kind in ["secrets", "servers"] {
                for name in saved[kind]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(n, _)| n)
                {
                    let pair = (name.clone(), folder.clone());
                    if !out.contains(&pair) {
                        out.push(pair);
                    }
                }
            }
        }
    }
    out
}

/// The identity this computer keeps, when passwords are backed up.
pub fn kept_identity() -> Option<age::x25519::Identity> {
    crate::vault::open()
        .ok()
        .and_then(|v| v.get(IDENTITY_ITEM).ok().flatten())
        .and_then(|t| String::from_utf8(t).ok())
        .and_then(|t| crate::backup_crypto::parse_identity(&t).ok())
}

/// Vypnutí: the identity goes from the credential store (`backup/R6`).
pub fn forget_identity() -> Result<(), String> {
    crate::vault::open()?.delete(IDENTITY_ITEM)
}

/// Keeps the identity in the credential store; the code is never kept.
pub fn keep_identity(identity: &age::x25519::Identity) -> Result<(), String> {
    crate::vault::open()?.set(
        IDENTITY_ITEM,
        crate::backup_crypto::identity_text(identity).as_bytes(),
    )
}

/// Passwords and secrets of all projects as JSON: by folder name, values of
/// secrets and of passwords and keys of servers (`backup/R2`).
pub fn secrets_json(
    state: &crate::store::State,
    projects: &crate::store::ProjectsFile,
    secrets: &crate::project_secrets::ProjectSecrets,
) -> Vec<u8> {
    let mut all = serde_json::Map::new();
    for p in &state.projects {
        let folder = p
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let values: serde_json::Map<String, Value> = secrets
            .values(&p.project_id)
            .unwrap_or_default()
            .into_iter()
            .map(|(n, v)| (n, Value::String(v)))
            .collect();
        let mut servers = serde_json::Map::new();
        for server in projects.get(&p.path).remote_servers {
            let item = server.secret_item(&p.project_id);
            if let Ok(Some(bytes)) = secrets.vault().get(&item) {
                servers.insert(
                    server.server_id.clone(),
                    Value::String(String::from_utf8_lossy(&bytes).into_owned()),
                );
            }
        }
        if !values.is_empty() || !servers.is_empty() {
            all.insert(folder, json!({"secrets": values, "servers": servers}));
        }
    }
    serde_json::to_vec(&Value::Object(all)).unwrap_or_default()
}

/// Writes the backup of this computer when its content changed since the
/// last success. Returns the new fingerprint, or `None` when nothing was
/// written.
pub fn write(
    hub: &Hub,
    local: &Local,
    content: &Content,
    identity: Option<&age::x25519::Identity>,
    now: u64,
) -> Result<Option<String>, CommitError> {
    let (Some(repository), Some(backup_id)) = (&local.repository, &local.backup_id) else {
        return Err(CommitError::Other("the backup is not set up".into()));
    };
    let fingerprint = content.fingerprint();
    if local.written.as_deref() == Some(fingerprint.as_str()) {
        return Ok(None);
    }
    let info = BackupInfo {
        name: String::new(),
        computer: computer_name(),
        system: std::env::consts::OS.to_owned(),
        app_version: crate::VERSION.to_owned(),
        updated_at: now,
    };
    let mut files = changes(backup_id, content, &info, None);
    if let (Some(plain), Some(identity)) = (&content.secrets, identity) {
        let sealed = crate::backup_crypto::encrypt(identity, plain).map_err(CommitError::Other)?;
        files.insert(format!("backups/{backup_id}/secrets.age"), Some(sealed));
    }
    hub.commit(repository, &files, "BoxMyBot: settings backup")?;
    Ok(Some(fingerprint))
}

/// The record of this computer in `state.yaml`.
pub fn load_local(state: &Path) -> Local {
    crate::store::State::load(state)
        .map(|s| s.settings_backup)
        .unwrap_or_default()
}

/// What this computer backs up now, read from its files.
pub fn current_content(state: &Path) -> Result<Content, String> {
    let settings = crate::settings::load()?;
    let loaded = crate::store::State::load(state)?;
    let projects = crate::store::ProjectsFile::open(crate::store::projects_path()?);
    let secrets = crate::project_secrets::ProjectSecrets::open();
    let names = |id: &str| {
        secrets
            .as_ref()
            .and_then(|s| s.names(id).ok())
            .unwrap_or_default()
    };
    let records = projects_json(&loaded, &projects, &names);
    let templates = crate::templates::Templates {
        dir: crate::access::templates_dir()?,
    };
    let list = templates.list()?;
    let mut all = content(settings_json(&settings), &records, &list, &|t| {
        std::fs::read(templates.zip_path(&t.id, &t.version)).ok()
    });
    if loaded.settings_backup.passwords
        && let Some(secrets) = &secrets
    {
        all.secrets = Some(secrets_json(&loaded, &projects, secrets));
    }
    Ok(all)
}

/// How often a change that waits is looked at; it waits [`MERGE`] for more of
/// them and is written within 30 s (`backup/R6`).
const TICK: std::time::Duration = std::time::Duration::from_secs(5);
const MERGE: u64 = 20;
/// Otherwise: files tell of their changes, passwords in the keychain do not.
const REST: std::time::Duration = std::time::Duration::from_secs(60);

/// Why to look at the backup.
pub enum Poke {
    /// Zkusit znovu.
    Now,
    /// A file has changed.
    Changed,
}

/// Writes the backup of this computer after changes, in a thread of its
/// own, for the whole life of the core. `poke` asks for a try right now
/// (Zkusit znovu).
pub fn serve(state: std::path::PathBuf) -> std::sync::mpsc::Sender<Poke> {
    let (poke, wait) = std::sync::mpsc::channel::<Poke>();
    let changed = poke.clone();
    std::thread::spawn(move || {
        let mut dirty_since: Option<(u64, String)> = None;
        let mut failures = 0u32;
        let mut next_try = 0u64;
        let mut tried: Option<String> = None;
        let files: Vec<_> = [
            Ok(state.clone()),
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
            let pause = match &dirty_since {
                None => REST,
                Some((at, _)) => {
                    let now = crate::project_access::now();
                    // After a failure nothing is due before the next try.
                    let due = next_try.max(at + MERGE).saturating_sub(now);
                    std::time::Duration::from_secs(due).clamp(TICK, REST)
                }
            };
            let forced = match wait.recv_timeout(pause) {
                Ok(Poke::Now) => true,
                Ok(Poke::Changed) => {
                    // One change makes several events.
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    wait.try_iter().any(|p| matches!(p, Poke::Now))
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => false,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
            };
            let now = crate::project_access::now();
            let local = load_local(&state);
            let account = crate::store::State::load(&state)
                .ok()
                .and_then(|s| s.github_account);
            if !local.enabled || account.is_none() {
                dirty_since = None;
                continue;
            }
            let content = match current_content(&state) {
                Ok(c) => c,
                Err(e) => {
                    crate::logbook::warning(
                        crate::logbook::Component::SettingsBackup,
                        "content_not_read",
                        "settings_backup/read_failed",
                    )
                    .detail(&e)
                    .log();
                    continue;
                }
            };
            let fingerprint = content.fingerprint();
            if local.written.as_deref() == Some(fingerprint.as_str()) && !forced {
                dirty_since = None;
                continue;
            }
            // A new change is tried at once after merging, a failed one
            // after the pause.
            let since = match &dirty_since {
                Some((at, fp)) if *fp == fingerprint => *at,
                _ => {
                    dirty_since = Some((now, fingerprint.clone()));
                    now
                }
            };
            let changed_since_try = tried.as_deref() != Some(fingerprint.as_str());
            let due = forced || (now >= since + MERGE && (changed_since_try || now >= next_try));
            if !due {
                continue;
            }
            tried = Some(fingerprint.clone());
            let token = crate::vault::open()
                .and_then(|v| v.get(crate::github::TOKEN_ITEM))
                .ok()
                .flatten()
                .and_then(|t| String::from_utf8(t).ok());
            let result = match &token {
                None => Err(CommitError::Other("GitHub is not connected".into())),
                Some(token) => {
                    let http = crate::github::Ureq::default();
                    let hub = Hub { http: &http, token };
                    let identity = crate::vault::open()
                        .ok()
                        .and_then(|v| v.get(IDENTITY_ITEM).ok().flatten())
                        .and_then(|t| String::from_utf8(t).ok())
                        .and_then(|t| crate::backup_crypto::parse_identity(&t).ok());
                    write(&hub, &local, &content, identity.as_ref(), now)
                }
            };
            let saved = crate::store::change_state(&state, |s| {
                let b = &mut s.settings_backup;
                match &result {
                    Ok(written) => {
                        if let Some(fp) = written {
                            b.written = Some(fp.clone());
                        }
                        b.last_success_at = Some(now);
                        b.last_error = None;
                    }
                    Err(CommitError::Gone) => b.last_error = Some("gone".into()),
                    Err(CommitError::Other(e)) => b.last_error = Some(e.clone()),
                }
                Ok(())
            });
            if let Err(e) = saved {
                crate::logbook::warning(
                    crate::logbook::Component::SettingsBackup,
                    "result_not_saved",
                    "settings_backup/state_write",
                )
                .detail(&e)
                .log();
            }
            let code = match &result {
                Ok(_) => Ok(()),
                Err(CommitError::Gone) => Err("settings_backup/repository_gone"),
                Err(CommitError::Other(_)) => Err("settings_backup/write_failed"),
            };
            crate::logbook::event(crate::logbook::Component::SettingsBackup, "written")
                .result(code)
                .log();
            match result {
                Ok(_) => {
                    failures = 0;
                    dirty_since = None;
                }
                Err(_) => {
                    failures += 1;
                    next_try = now + retry_after(failures);
                }
            }
        }
    });
    poke
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// GitHub in memory: one repository, its files and commits.
    #[derive(Default)]
    struct Fake {
        files: RefCell<BTreeMap<String, Vec<u8>>>,
        commits: RefCell<u32>,
        /// Moving the branch fails this many times (another computer).
        races: RefCell<u32>,
        calls: RefCell<Vec<String>>,
        blobs: RefCell<BTreeMap<String, Vec<u8>>>,
        pending: RefCell<BTreeMap<String, Option<Vec<u8>>>>,
    }

    impl Http for Fake {
        fn send(
            &self,
            method: &str,
            url: &str,
            _: Option<&str>,
            body: Option<&Value>,
        ) -> Result<(u16, String), String> {
            let path = url.trim_start_matches(API);
            self.calls.borrow_mut().push(format!("{method} {path}"));
            let ok = |v: Value| Ok((200, v.to_string()));
            if method == "GET" && path == "/repos/jan/boxmybot-settings" {
                return ok(json!({"default_branch": "main"}));
            }
            if method == "GET" && path.starts_with("/repos/jan/boxmybot-settings/contents/") {
                let file = path.trim_start_matches("/repos/jan/boxmybot-settings/contents/");
                return match self.files.borrow().get(file) {
                    Some(b) => {
                        ok(json!({"content": base64::engine::general_purpose::STANDARD.encode(b)}))
                    }
                    None => Ok((404, "{}".into())),
                };
            }
            if method == "GET" && path.ends_with("/git/ref/heads/main") {
                return ok(json!({"object": {"sha": format!("c{}", self.commits.borrow())}}));
            }
            if method == "GET" && path.contains("/git/commits/") {
                return ok(json!({"tree": {"sha": "t-old"}}));
            }
            if method == "POST" && path.ends_with("/git/blobs") {
                let body = body.unwrap();
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(body["content"].as_str().unwrap())
                    .unwrap();
                let sha = format!("b{}", self.blobs.borrow().len());
                self.blobs.borrow_mut().insert(sha.clone(), bytes);
                return Ok((201, json!({"sha": sha}).to_string()));
            }
            if method == "POST" && path.ends_with("/git/trees") {
                let mut pending = self.pending.borrow_mut();
                pending.clear();
                for item in body.unwrap()["tree"].as_array().unwrap() {
                    let content = item["sha"].as_str().map(|s| self.blobs.borrow()[s].clone());
                    pending.insert(item["path"].as_str().unwrap().to_owned(), content);
                }
                return Ok((201, json!({"sha": "t-new"}).to_string()));
            }
            if method == "POST" && path.ends_with("/git/commits") {
                assert_eq!(
                    body.unwrap()["parents"][0],
                    format!("c{}", self.commits.borrow())
                );
                return Ok((201, json!({"sha": "new"}).to_string()));
            }
            if method == "PATCH" {
                assert_eq!(body.unwrap()["force"], false);
                if *self.races.borrow() > 0 {
                    *self.races.borrow_mut() -= 1;
                    *self.commits.borrow_mut() += 1;
                    return Ok((422, "{}".into()));
                }
                *self.commits.borrow_mut() += 1;
                for (path, content) in self.pending.borrow().iter() {
                    match content {
                        Some(b) => self.files.borrow_mut().insert(path.clone(), b.clone()),
                        None => self.files.borrow_mut().remove(path),
                    };
                }
                return ok(json!({}));
            }
            Ok((404, "{}".into()))
        }
    }

    fn local() -> Local {
        Local {
            enabled: true,
            repository: Some("jan/boxmybot-settings".into()),
            backup_id: Some("abc".into()),
            ..Local::default()
        }
    }

    fn sample() -> Content {
        content(json!({"root_dir": "/p"}), &[], &[], &|_| None)
    }

    #[test]
    fn content_is_written_once_until_it_changes() {
        let fake = Fake::default();
        let hub = Hub {
            http: &fake,
            token: "t",
        };
        let mut local = local();
        let first = write(&hub, &local, &sample(), None, 10).unwrap();
        assert!(first.is_some());
        let saved = fake
            .files
            .borrow()
            .get("backups/abc/settings.json")
            .cloned()
            .unwrap();
        assert!(String::from_utf8(saved).unwrap().contains("/p"));
        let info: BackupInfo =
            serde_json::from_slice(&fake.files.borrow()["backups/abc/backup.json"]).unwrap();
        assert_eq!(info.updated_at, 10);
        local.written = first;
        assert_eq!(write(&hub, &local, &sample(), None, 20).unwrap(), None);
        assert_eq!(*fake.commits.borrow(), 1);
    }

    #[test]
    fn a_concurrent_commit_is_written_over_again() {
        let fake = Fake::default();
        *fake.races.borrow_mut() = 2;
        let hub = Hub {
            http: &fake,
            token: "t",
        };
        write(&hub, &local(), &sample(), None, 10).unwrap();
        assert!(
            fake.files
                .borrow()
                .contains_key("backups/abc/settings.json")
        );
    }

    #[test]
    fn nothing_secret_is_in_the_content() {
        let mut state = crate::store::State::default();
        let folder = Path::new("/root/web");
        state.project_mut(folder).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let projects = crate::store::ProjectsFile::open(dir.path().join("projects.yaml"));
        let records = projects_json(&state, &projects, &|_| vec!["API_KEY".into()]);
        assert_eq!(records[0].folder, "web");
        let all = content(json!({}), &records, &[], &|_| None);
        let text = String::from_utf8(all.files["projects.json"].clone()).unwrap();
        assert!(text.contains("API_KEY"), "only the name");
        assert!(!all.files.contains_key("secrets.age"));
    }

    #[test]
    fn code_is_checked_against_the_repository() {
        let mut manifest = Manifest {
            format: 1,
            backups: Vec::new(),
            code_check: None,
            kdf_salt: None,
        };
        let code = crate::recovery_code::generate().unwrap();
        assert_eq!(
            identity_for(&manifest, &code).err().unwrap(),
            CodeError::NoCode
        );
        let made = set_code(&mut manifest, &code).unwrap();
        let again = identity_for(&manifest, &code.to_lowercase()).unwrap();
        assert_eq!(
            crate::backup_crypto::identity_text(&made),
            crate::backup_crypto::identity_text(&again)
        );
        let other = crate::recovery_code::generate().unwrap();
        assert_eq!(
            identity_for(&manifest, &other).err().unwrap(),
            CodeError::NotThis
        );
        assert!(matches!(
            identity_for(&manifest, "ABC"),
            Err(CodeError::Typo(_))
        ));
        // A new code: the old one no longer opens (criterion 5).
        let old = manifest.clone();
        set_code(&mut manifest, &other).unwrap();
        assert_eq!(
            identity_for(&manifest, &code).err().unwrap(),
            CodeError::NotThis
        );
        assert_ne!(old.kdf_salt, manifest.kdf_salt);
    }

    #[test]
    fn backup_names_are_checked() {
        let mut manifest = Manifest {
            format: 1,
            backups: vec![BackupEntry {
                backup_id: "a".into(),
                name: "Main".into(),
                created_at: 0,
            }],
            code_check: None,
            kdf_salt: None,
        };
        assert!(add_backup(&mut manifest, "  ", 1).is_err());
        assert!(add_backup(&mut manifest, "main", 1).is_err());
        assert!(add_backup(&mut manifest, &"x".repeat(61), 1).is_err());
        add_backup(&mut manifest, "Pracovní počítač", 1).unwrap();
        assert_eq!(manifest.backups.len(), 2);
    }

    #[test]
    fn missing_repository_is_not_made_again() {
        struct Gone;
        impl Http for Gone {
            fn send(
                &self,
                _: &str,
                _: &str,
                _: Option<&str>,
                _: Option<&Value>,
            ) -> Result<(u16, String), String> {
                Ok((404, "{}".into()))
            }
        }
        let hub = Hub {
            http: &Gone,
            token: "t",
        };
        assert_eq!(
            write(&hub, &local(), &sample(), None, 1),
            Err(CommitError::Gone)
        );
    }

    #[test]
    fn retries_after_one_five_then_thirty_minutes() {
        assert_eq!([1, 2, 3, 9].map(retry_after), [60, 300, 1800, 1800]);
    }
}
