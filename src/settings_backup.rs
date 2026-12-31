//! Záloha nastavení do servisního repozitáře (spec
//! features/backup/settings.md, `backup/R1`–`backup/R7`, `templates/R4`).
//! Only the core writes it, through the API of GitHub; Linux and agents never
//! see it. The repository has three layers: `machines/<machine_id>/` of each
//! computer and `shared/` common to all, merged item by item
//! ([`crate::backup_sync`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub use crate::backup_side::{
    Poke, pending_profile, pending_profiles_dir, poke_changed, queue_profile, serve,
};
use crate::backup_sync::{self as bs, Item, Items};
use crate::github::Http;

pub const REPO_NAME: &str = "boxmybot-settings";
pub const MARKER: &str = "boxmybot-backup.json";
pub const FORMAT: u32 = 2;
const API: &str = "https://api.github.com";
pub const APP_FILE: &str = "shared/app.json";
pub const SECRETS_FILE: &str = "shared/secrets.age";
const PROJECTS_DIR: &str = "shared/projects/";

/// `boxmybot-backup.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    /// Check value of the recovery code (`backup/R3`), age in base64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_check: Option<String>,
    /// Salt of the identity of the code (`backup/R2`), base64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kdf_salt: Option<String>,
}

impl Manifest {
    pub fn new() -> Self {
        Self {
            format: FORMAT,
            code_check: None,
            kdf_salt: None,
        }
    }
}

impl Default for Manifest {
    fn default() -> Self {
        Self::new()
    }
}

/// `machines/<machine_id>/machine.json`: the layer of one computer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineRecord {
    pub name: String,
    pub system: String,
    pub app_version: String,
    pub updated_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root_dir: Option<PathBuf>,
    /// Downloaded projects: `project_id` → folder name in `root_dir`.
    #[serde(default)]
    pub projects: BTreeMap<String, String>,
    /// Attached profiles: `profile_id` → `project_id`.
    #[serde(default)]
    pub profiles: BTreeMap<String, String>,
}

impl MachineRecord {
    /// Equal apart from the time of writing.
    pub fn same_content(&self, other: &Self) -> bool {
        Self {
            updated_at: 0,
            ..self.clone()
        } == Self {
            updated_at: 0,
            ..other.clone()
        }
    }
}

/// State of the backup for the window (`backup/R7`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    #[default]
    BackedUp,
    PendingUpload,
    Error,
}

/// A local value another computer's newer change replaced, until the user
/// closes the notice (`backup/R7`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub item: String,
    pub computer: String,
    /// The overwritten value; never for passwords and secrets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// This computer's part of `state.yaml` (`backup/R6`, `backup/R7`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Local {
    pub enabled: bool,
    pub repository: Option<String>,
    /// Random id of this computer in the repository.
    pub machine_id: Option<String>,
    /// Passwords are backed up: the identity of the code is in the
    /// credential store (`backup/R3`).
    pub secrets_enabled: bool,
    /// Commit of the last synchronization (the last common version).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synced_commit: Option<String>,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_success_at: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<Notice>,
    /// The window offered the backup after connecting GitHub.
    pub offered: bool,
}

/// A new random id (`machine_id`, `project_id` of the backup).
pub fn new_id() -> Result<String, String> {
    let id = crate::secrets::random_hex().map_err(|e| e.to_string())?;
    Ok(id.chars().take(16).collect())
}

fn pretty(value: &impl Serialize) -> Vec<u8> {
    let mut text = serde_json::to_vec_pretty(value).unwrap_or_default();
    text.push(b'\n');
    text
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
    /// Another computer wrote first: read again, merge, write.
    Conflict,
    Other(String),
}

impl From<String> for CommitError {
    fn from(e: String) -> Self {
        CommitError::Other(e)
    }
}

/// The repository at one commit: paths and blob ids.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub commit: String,
    pub branch: String,
    pub files: BTreeMap<String, String>,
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
            (200, value) => decode(&value).map(Some),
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

    /// Makes the private repository (`backup/R1`).
    pub fn create(&self) -> Result<(String, Manifest), String> {
        let repo = crate::github::create_private_repo(self.http, self.token, REPO_NAME)
            .map_err(|e| e.to_string())?;
        let manifest = Manifest::new();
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

    /// `boxmybot-backup.json`.
    pub fn manifest(&self, repository: &str) -> Result<Manifest, String> {
        let bytes = self
            .read(repository, MARKER)?
            .ok_or("the repository has no backup marker")?;
        serde_json::from_slice(&bytes).map_err(|e| format!("{MARKER}: {e}"))
    }

    /// The newest commit of the default branch and its files.
    pub fn snapshot(&self, repository: &str) -> Result<Snapshot, CommitError> {
        let (status, repo) = self.call("GET", &format!("/repos/{repository}"), None)?;
        if status == 404 {
            return Err(CommitError::Gone);
        }
        let branch = repo["default_branch"].as_str().unwrap_or("main").to_owned();
        let head = self.ok(
            "GET",
            &format!("/repos/{repository}/git/ref/heads/{branch}"),
            None,
        )?;
        let commit = head["object"]["sha"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let files = self.files_at(repository, &commit)?;
        Ok(Snapshot {
            commit,
            branch,
            files,
        })
    }

    fn files_at(&self, repository: &str, commit: &str) -> Result<BTreeMap<String, String>, String> {
        let c = self.ok(
            "GET",
            &format!("/repos/{repository}/git/commits/{commit}"),
            None,
        )?;
        let tree = c["tree"]["sha"].as_str().unwrap_or_default();
        let listed = self.ok(
            "GET",
            &format!("/repos/{repository}/git/trees/{tree}?recursive=1"),
            None,
        )?;
        Ok(listed["tree"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|e| e["type"] == "blob")
            .filter_map(|e| {
                Some((
                    e["path"].as_str()?.to_owned(),
                    e["sha"].as_str()?.to_owned(),
                ))
            })
            .collect())
    }

    /// Bytes of a blob.
    pub fn blob(&self, repository: &str, sha: &str) -> Result<Vec<u8>, String> {
        let value = self.ok("GET", &format!("/repos/{repository}/git/blobs/{sha}"), None)?;
        decode(&value)
    }

    /// One commit with `files` (path → bytes, `None` deletes) on top of
    /// `on`; returns the new commit. A commit of another computer in the
    /// meantime gives [`CommitError::Conflict`] (`backup/R1`).
    pub fn commit_on(
        &self,
        repository: &str,
        on: &Snapshot,
        files: &BTreeMap<String, Option<Vec<u8>>>,
        message: &str,
    ) -> Result<String, CommitError> {
        if files.is_empty() {
            return Ok(on.commit.clone());
        }
        let commit = self.ok(
            "GET",
            &format!("/repos/{repository}/git/commits/{}", on.commit),
            None,
        )?;
        let mut tree = Vec::new();
        for (path, bytes) in files {
            let sha = match bytes {
                Some(bytes) => self.ok(
                    "POST",
                    &format!("/repos/{repository}/git/blobs"),
                    Some(&json!({
                        "content": base64::engine::general_purpose::STANDARD.encode(bytes),
                        "encoding": "base64",
                    })),
                )?["sha"]
                    .clone(),
                None if on.files.contains_key(path) => Value::Null,
                None => continue,
            };
            tree.push(json!({"path": path, "mode": "100644", "type": "blob", "sha": sha}));
        }
        if tree.is_empty() {
            return Ok(on.commit.clone());
        }
        let new_tree = self.ok(
            "POST",
            &format!("/repos/{repository}/git/trees"),
            Some(&json!({"base_tree": commit["tree"]["sha"], "tree": tree})),
        )?;
        if new_tree["sha"] == commit["tree"]["sha"] {
            return Ok(on.commit.clone());
        }
        let made = self.ok(
            "POST",
            &format!("/repos/{repository}/git/commits"),
            Some(&json!({"message": message, "tree": new_tree["sha"], "parents": [on.commit]})),
        )?;
        let (status, _) = self.call(
            "PATCH",
            &format!("/repos/{repository}/git/refs/heads/{}", on.branch),
            Some(&json!({"sha": made["sha"], "force": false})),
        )?;
        match status {
            200 => Ok(made["sha"].as_str().unwrap_or_default().to_owned()),
            409 | 422 => Err(CommitError::Conflict),
            404 => Err(CommitError::Gone),
            status => Err(CommitError::Other(format!(
                "GitHub answered {status} moving {}",
                on.branch
            ))),
        }
    }

    /// Every version a file ever had (`backup/R4`, Kód unikl).
    pub fn history(&self, repository: &str, path: &str) -> Result<Vec<Vec<u8>>, String> {
        let (status, commits) = self.call(
            "GET",
            &format!("/repos/{repository}/commits?path={path}&per_page=100"),
            None,
        )?;
        let mut out = Vec::new();
        if status != 200 {
            return Ok(out);
        }
        for commit in commits.as_array().into_iter().flatten() {
            let Some(sha) = commit["sha"].as_str() else {
                continue;
            };
            if let Some(bytes) = self.read(repository, &format!("{path}?ref={sha}"))? {
                out.push(bytes);
            }
        }
        Ok(out)
    }
}

fn decode(value: &Value) -> Result<Vec<u8>, String> {
    let text: String = value["content"]
        .as_str()
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    base64::engine::general_purpose::STANDARD
        .decode(text)
        .map_err(|e| e.to_string())
}

/// Items of one file of `shared/`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemsFile {
    pub items: Items,
}

/// What `shared/secrets.age` gave this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Secrets {
    /// Not read: the backup of passwords is off here.
    NotRead,
    /// No file, or one of an older code this computer replaced.
    Empty,
    Opened(Items),
    /// The repository has a code this computer's identity does not fit:
    /// another computer made a new code (`backup/R4`).
    Locked,
}

/// The shared layer and the computers, as read from one snapshot.
#[derive(Debug, Clone)]
pub struct Remote {
    pub snapshot: Snapshot,
    pub manifest: Manifest,
    pub items: Items,
    pub secrets: Secrets,
    pub machines: BTreeMap<String, MachineRecord>,
}

/// Blobs read before, by id: unchanged files are not read again.
pub type BlobCache = BTreeMap<String, Vec<u8>>;

fn blob_cached(
    hub: &Hub,
    repository: &str,
    sha: &str,
    cache: &mut BlobCache,
) -> Result<Vec<u8>, String> {
    if let Some(bytes) = cache.get(sha) {
        return Ok(bytes.clone());
    }
    let bytes = hub.blob(repository, sha)?;
    cache.insert(sha.to_owned(), bytes.clone());
    Ok(bytes)
}

/// Reads `shared/` and `machines/` of the newest commit.
pub fn read_remote(
    hub: &Hub,
    repository: &str,
    identity: Option<&age::x25519::Identity>,
    cache: &mut BlobCache,
) -> Result<Remote, CommitError> {
    let snapshot = hub.snapshot(repository)?;
    let mut get = |path: &str| -> Result<Option<Vec<u8>>, String> {
        match snapshot.files.get(path) {
            Some(sha) => blob_cached(hub, repository, sha, cache).map(Some),
            None => Ok(None),
        }
    };
    let manifest: Manifest = match get(MARKER)? {
        Some(b) => serde_json::from_slice(&b).map_err(|e| format!("{MARKER}: {e}"))?,
        None => {
            return Err(CommitError::Other(
                "the repository has no backup marker".into(),
            ));
        }
    };
    let mut items = Items::new();
    let mut add = |bytes: Vec<u8>, name: &str| -> Result<(), String> {
        let file: ItemsFile = serde_json::from_slice(&bytes).map_err(|e| format!("{name}: {e}"))?;
        items.extend(file.items);
        Ok(())
    };
    if let Some(b) = get(APP_FILE)? {
        add(b, APP_FILE)?;
    }
    let project_files: Vec<String> = snapshot
        .files
        .keys()
        .filter(|p| p.starts_with(PROJECTS_DIR) && p.ends_with(".json"))
        .cloned()
        .collect();
    for path in &project_files {
        if let Some(b) = get(path)? {
            add(b, path)?;
        }
    }
    let secrets = match identity {
        None => Secrets::NotRead,
        Some(identity) => match get(SECRETS_FILE)? {
            None => Secrets::Empty,
            Some(sealed) => match crate::backup_crypto::decrypt(identity, &sealed) {
                Ok(plain) => {
                    let file: ItemsFile = serde_json::from_slice(&plain)
                        .map_err(|e| format!("{SECRETS_FILE}: {e}"))?;
                    Secrets::Opened(file.items)
                }
                Err(_) if fits(&manifest, identity) => Secrets::Empty,
                Err(_) => Secrets::Locked,
            },
        },
    };
    let mut machines = BTreeMap::new();
    let records: Vec<(String, String)> = snapshot
        .files
        .keys()
        .filter_map(|p| {
            let id = p.strip_prefix("machines/")?.strip_suffix("/machine.json")?;
            Some((id.to_owned(), p.clone()))
        })
        .collect();
    for (id, path) in records {
        if let Some(b) = get(&path)?
            && let Ok(record) = serde_json::from_slice::<MachineRecord>(&b)
        {
            machines.insert(id, record);
        }
    }
    Ok(Remote {
        snapshot,
        manifest,
        items,
        secrets,
        machines,
    })
}

/// Whether the identity opens the check value of the repository.
pub fn fits(manifest: &Manifest, identity: &age::x25519::Identity) -> bool {
    manifest
        .code_check
        .as_deref()
        .and_then(|c| base64::engine::general_purpose::STANDARD.decode(c).ok())
        .is_some_and(|c| crate::backup_crypto::verifies(identity, &c))
}

/// The files of `shared/` for the merged items; only those that differ
/// from the snapshot. Secrets are written when given.
pub fn shared_files(
    merged: &Items,
    remote: &Remote,
    secrets: Option<(&age::x25519::Identity, bool)>,
    cache: &BlobCache,
) -> Result<BTreeMap<String, Option<Vec<u8>>>, String> {
    let mut wanted: BTreeMap<String, Items> = BTreeMap::new();
    let mut secret_items = Items::new();
    for (key, item) in merged {
        if bs::is_secret(key) {
            secret_items.insert(key.clone(), item.clone());
            continue;
        }
        let file = match key.strip_prefix("project/") {
            Some(rest) => format!(
                "{PROJECTS_DIR}{}.json",
                rest.split('/').next().unwrap_or_default()
            ),
            None => APP_FILE.to_owned(),
        };
        wanted
            .entry(file)
            .or_default()
            .insert(key.clone(), item.clone());
    }
    let mut out = BTreeMap::new();
    let existing = |path: &str| {
        remote
            .snapshot
            .files
            .get(path)
            .and_then(|sha| cache.get(sha))
            .cloned()
    };
    for (path, items) in &wanted {
        let bytes = pretty(&ItemsFile {
            items: items.clone(),
        });
        if existing(path).as_deref() != Some(bytes.as_slice()) {
            out.insert(path.clone(), Some(bytes));
        }
    }
    for path in remote.snapshot.files.keys() {
        let shared_file = path == APP_FILE || path.starts_with(PROJECTS_DIR);
        if shared_file && !wanted.contains_key(path) {
            out.insert(path.clone(), None);
        }
    }
    if let Some((identity, changed)) = secrets
        && changed
    {
        let plain = serde_json::to_vec(&ItemsFile {
            items: secret_items,
        })
        .map_err(|e| e.to_string())?;
        out.insert(
            SECRETS_FILE.to_owned(),
            Some(crate::backup_crypto::encrypt(identity, &plain)?),
        );
    }
    // Files of deleted templates and profiles go too.
    for (key, item) in merged {
        if let Some(path) = bs::file_path(key)
            && item.deleted
            && remote.snapshot.files.contains_key(&path)
        {
            out.insert(path, None);
        }
    }
    for path in remote.snapshot.files.keys() {
        let attached =
            path.starts_with("shared/templates/") || path.starts_with("shared/profiles/");
        let known = merged
            .keys()
            .any(|k| bs::file_path(k).as_deref() == Some(path.as_str()));
        if attached && !known {
            out.insert(path.clone(), None);
        }
    }
    Ok(out)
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

/// Name of this computer for `machine.json`.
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
    let (Some(salt), Some(_)) = (&manifest.kdf_salt, &manifest.code_check) else {
        return Err(CodeError::NoCode);
    };
    let salt = base64::engine::general_purpose::STANDARD
        .decode(salt)
        .map_err(|e| CodeError::Other(e.to_string()))?;
    let identity = crate::backup_crypto::identity(&normalized, &salt).map_err(CodeError::Other)?;
    if fits(manifest, &identity) {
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

/// A new code: the marker, `secrets.age` and the profiles encrypted again
/// for the new identity in one commit (`backup/R4`). Without the old
/// identity the passwords are written by the next synchronization.
pub fn replace_code(
    hub: &Hub,
    repository: &str,
    code: &str,
    old: Option<&age::x25519::Identity>,
) -> Result<age::x25519::Identity, CommitError> {
    for _ in 0..5 {
        let snapshot = hub.snapshot(repository)?;
        let mut manifest = hub.manifest(repository)?;
        let identity = set_code(&mut manifest, code)?;
        let mut files = BTreeMap::new();
        files.insert(MARKER.to_owned(), Some(pretty(&manifest)));
        if let Some(old) = old {
            for (path, sha) in &snapshot.files {
                let sealed = path == SECRETS_FILE || path.starts_with("shared/profiles/");
                if !sealed {
                    continue;
                }
                let bytes = hub.blob(repository, sha)?;
                if let Ok(plain) = crate::backup_crypto::decrypt(old, &bytes) {
                    files.insert(
                        path.clone(),
                        Some(crate::backup_crypto::encrypt(&identity, &plain)?),
                    );
                }
            }
        }
        match hub.commit_on(repository, &snapshot, &files, "BoxMyBot: recovery code") {
            Ok(_) => return Ok(identity),
            Err(CommitError::Conflict) => continue,
            Err(e) => return Err(e),
        }
    }
    Err(CommitError::Other(
        "other computers kept writing; try again later".into(),
    ))
}

/// Passwords `(name, project)` and profile names after a leak.
pub type Leaked = (Vec<(String, String)>, Vec<String>);

/// Names of passwords and secrets and of profiles in every version of the
/// backup the identity opens (`backup/R4`, Kód unikl): `(name, project)`
/// pairs and profile names, without duplicates.
pub fn leaked(
    hub: &Hub,
    repository: &str,
    identity: &age::x25519::Identity,
) -> Result<Leaked, String> {
    let mut projects: BTreeMap<String, String> = BTreeMap::new();
    let mut profiles: Vec<String> = Vec::new();
    let mut files = hub.history(repository, APP_FILE)?;
    let snapshot = hub.snapshot(repository).map_err(|e| format!("{e:?}"))?;
    for path in snapshot
        .files
        .keys()
        .filter(|p| p.starts_with(PROJECTS_DIR))
    {
        files.extend(hub.history(repository, path)?);
    }
    for bytes in files {
        let Ok(file) = serde_json::from_slice::<ItemsFile>(&bytes) else {
            continue;
        };
        for (key, item) in file.items {
            if let Some(rest) = key.strip_prefix("project/")
                && let Some((id, "name")) = rest.split_once('/')
                && let Some(name) = item.value.as_str()
            {
                projects.insert(id.to_owned(), name.to_owned());
            }
            if key.starts_with("profile/")
                && let Some(name) = item.value["name"].as_str()
                && !profiles.iter().any(|p| p == name)
            {
                profiles.push(name.to_owned());
            }
        }
    }
    let mut names = Vec::new();
    for sealed in hub.history(repository, SECRETS_FILE)? {
        let Ok(plain) = crate::backup_crypto::decrypt(identity, &sealed) else {
            continue;
        };
        let Ok(file) = serde_json::from_slice::<ItemsFile>(&plain) else {
            continue;
        };
        for (key, item) in file.items {
            let mut parts = key.splitn(3, '/');
            let (Some(kind), Some(id), Some(rest)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let name = match kind {
                "password" => item.value["name"].as_str().unwrap_or(rest).to_owned(),
                _ => rest.to_owned(),
            };
            let project = projects.get(id).cloned().unwrap_or_else(|| id.to_owned());
            let pair = (name, project);
            if !names.contains(&pair) {
                names.push(pair);
            }
        }
    }
    Ok((names, profiles))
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

/// Items of one project of the shared layer, for the restore and for
/// Stáhnout projekt ze zálohy (`backup/R5`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SharedProject {
    pub project_id: String,
    pub name: String,
    pub repository: Option<String>,
    pub domains: Vec<crate::domains::Permission>,
    pub sets: Vec<crate::domains::SetRef>,
    pub servers: Vec<crate::remote::RemoteServer>,
    pub secret_names: Vec<String>,
}

/// The projects of the shared items.
pub fn shared_projects(items: &Items) -> Vec<SharedProject> {
    let mut out: BTreeMap<String, SharedProject> = BTreeMap::new();
    for (key, item) in items {
        let Some(value) = item.current() else {
            continue;
        };
        let Some(rest) = key.strip_prefix("project/") else {
            continue;
        };
        let mut parts = rest.splitn(3, '/');
        let (Some(id), Some(kind)) = (parts.next(), parts.next()) else {
            continue;
        };
        let p = out.entry(id.to_owned()).or_insert_with(|| SharedProject {
            project_id: id.to_owned(),
            ..SharedProject::default()
        });
        match kind {
            "name" => p.name = value.as_str().unwrap_or_default().to_owned(),
            "repository" => p.repository = value.as_str().map(str::to_owned),
            "domain" => p.domains.extend(serde_json::from_value(value.clone()).ok()),
            "set" => p.sets.extend(serde_json::from_value(value.clone()).ok()),
            "server" => p.servers.extend(serde_json::from_value(value.clone()).ok()),
            "secret" => p.secret_names.extend(parts.next().map(str::to_owned)),
            _ => {}
        }
    }
    out.into_values().filter(|p| !p.name.is_empty()).collect()
}

/// Key of an item (`backup/R7`).
pub fn key_of(kind: &str, id: &str, value: &impl Serialize) -> String {
    let suffix = serde_json::to_string(value).unwrap_or_default();
    format!("project/{id}/{kind}/{suffix}")
}

/// The scopes of the items of a project.
pub fn project_scopes(project_id: &str) -> BTreeSet<String> {
    [format!("project:{project_id}")].into()
}

/// A new item made here.
pub fn item(value: Value, machine_id: &str, now: u64) -> Item {
    Item {
        value,
        updated_at: now,
        updated_by: machine_id.to_owned(),
        deleted: false,
    }
}

#[cfg(test)]
pub mod fake {
    //! GitHub in memory: one repository with commits, trees and blobs.
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    pub struct Repo {
        /// Commits, the newest last: their files.
        pub commits: RefCell<Vec<BTreeMap<String, Vec<u8>>>>,
        blobs: RefCell<BTreeMap<String, Vec<u8>>>,
        trees: RefCell<BTreeMap<String, BTreeMap<String, Vec<u8>>>>,
        made: RefCell<BTreeMap<String, (String, String)>>,
        /// Moving the branch fails this many times.
        pub races: RefCell<u32>,
        pub gone: RefCell<bool>,
    }

    fn sha(bytes: &[u8]) -> String {
        let d = ring::digest::digest(&ring::digest::SHA256, bytes);
        d.as_ref()
            .iter()
            .take(10)
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    impl Repo {
        pub fn with_marker() -> Self {
            let repo = Self::default();
            let mut files = BTreeMap::new();
            files.insert(MARKER.to_owned(), pretty(&Manifest::new()));
            repo.commits.borrow_mut().push(files);
            repo
        }

        pub fn files(&self) -> BTreeMap<String, Vec<u8>> {
            self.commits.borrow().last().cloned().unwrap_or_default()
        }

        /// Another computer changes a file directly.
        pub fn put(&self, path: &str, bytes: Vec<u8>) {
            let mut files = self.files();
            files.insert(path.to_owned(), bytes);
            self.commits.borrow_mut().push(files);
        }

        fn head(&self) -> String {
            format!("c{}", self.commits.borrow().len() - 1)
        }

        fn at(&self, commit: &str) -> BTreeMap<String, Vec<u8>> {
            let n: usize = commit.trim_start_matches('c').parse().unwrap_or(0);
            self.commits.borrow()[n].clone()
        }
    }

    impl Http for Repo {
        fn send(
            &self,
            method: &str,
            url: &str,
            _: Option<&str>,
            body: Option<&Value>,
        ) -> Result<(u16, String), String> {
            let path = url.trim_start_matches(API);
            let ok = |v: Value| Ok((200, v.to_string()));
            let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
            let r = "/repos/jan/boxmybot-settings";
            if *self.gone.borrow() {
                return Ok((404, "{}".into()));
            }
            let Some(rest) = path.strip_prefix(r) else {
                return Ok((404, "{}".into()));
            };
            match (method, rest) {
                ("GET", "") => ok(json!({"default_branch": "main"})),
                ("GET", "/git/ref/heads/main") => ok(json!({"object": {"sha": self.head()}})),
                ("GET", p) if p.starts_with("/git/commits/") => {
                    let c = p.trim_start_matches("/git/commits/");
                    let tree = format!("t{c}");
                    self.trees.borrow_mut().insert(tree.clone(), self.at(c));
                    ok(json!({"tree": {"sha": tree}}))
                }
                ("GET", p) if p.starts_with("/git/trees/") => {
                    let t = p
                        .trim_start_matches("/git/trees/")
                        .trim_end_matches("?recursive=1");
                    let files = self.trees.borrow()[t].clone();
                    let mut list = Vec::new();
                    for (path, bytes) in files {
                        let s = sha(&bytes);
                        self.blobs.borrow_mut().insert(s.clone(), bytes);
                        list.push(json!({"path": path, "type": "blob", "sha": s}));
                    }
                    ok(json!({"tree": list}))
                }
                ("GET", p) if p.starts_with("/git/blobs/") => {
                    let s = p.trim_start_matches("/git/blobs/");
                    ok(json!({"content": b64(&self.blobs.borrow()[s])}))
                }
                ("GET", p) if p.starts_with("/contents/") => {
                    let (file, commit) =
                        match p.trim_start_matches("/contents/").split_once("?ref=") {
                            Some((f, c)) => (f.to_owned(), c.to_owned()),
                            None => (p.trim_start_matches("/contents/").to_owned(), self.head()),
                        };
                    match self.at(&commit).get(&file) {
                        Some(b) => ok(json!({"content": b64(b)})),
                        None => Ok((404, "{}".into())),
                    }
                }
                ("GET", p) if p.starts_with("/commits?path=") => {
                    let file = p
                        .trim_start_matches("/commits?path=")
                        .split('&')
                        .next()
                        .unwrap_or_default();
                    let list: Vec<Value> = (0..self.commits.borrow().len())
                        .filter(|n| self.commits.borrow()[*n].contains_key(file))
                        .map(|n| json!({"sha": format!("c{n}")}))
                        .collect();
                    ok(Value::Array(list))
                }
                ("POST", "/git/blobs") => {
                    let bytes = base64::engine::general_purpose::STANDARD
                        .decode(body.unwrap()["content"].as_str().unwrap())
                        .unwrap();
                    let s = sha(&bytes);
                    self.blobs.borrow_mut().insert(s.clone(), bytes);
                    Ok((201, json!({"sha": s}).to_string()))
                }
                ("POST", "/git/trees") => {
                    let body = body.unwrap();
                    let base = body["base_tree"].as_str().unwrap();
                    let mut files = self.trees.borrow()[base].clone();
                    for item in body["tree"].as_array().unwrap() {
                        let p = item["path"].as_str().unwrap().to_owned();
                        match item["sha"].as_str() {
                            Some(s) => files.insert(p, self.blobs.borrow()[s].clone()),
                            None => files.remove(&p),
                        };
                    }
                    let name = format!("t{}", sha(format!("{files:?}").as_bytes()));
                    let same = self.trees.borrow()[base] == files;
                    let name = if same { base.to_owned() } else { name };
                    self.trees.borrow_mut().insert(name.clone(), files);
                    Ok((201, json!({"sha": name}).to_string()))
                }
                ("POST", "/git/commits") => {
                    let body = body.unwrap();
                    let id = format!("n{}", self.made.borrow().len());
                    self.made.borrow_mut().insert(
                        id.clone(),
                        (
                            body["parents"][0].as_str().unwrap().to_owned(),
                            body["tree"].as_str().unwrap().to_owned(),
                        ),
                    );
                    Ok((201, json!({"sha": id}).to_string()))
                }
                ("PATCH", "/git/refs/heads/main") => {
                    let body = body.unwrap();
                    assert_eq!(body["force"], false);
                    if *self.races.borrow() > 0 {
                        *self.races.borrow_mut() -= 1;
                        let files = self.files();
                        self.commits.borrow_mut().push(files);
                        return Ok((422, "{}".into()));
                    }
                    let id = body["sha"].as_str().unwrap();
                    let (parent, tree) = self.made.borrow()[id].clone();
                    if parent != self.head() {
                        return Ok((422, "{}".into()));
                    }
                    let files = self.trees.borrow()[&tree].clone();
                    self.commits.borrow_mut().push(files);
                    ok(json!({}))
                }
                _ => Ok((404, "{}".into())),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hub(repo: &fake::Repo) -> Hub<'_> {
        Hub {
            http: repo,
            token: "t",
        }
    }

    #[test]
    fn code_is_checked_against_the_repository() {
        let mut manifest = Manifest::new();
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
    fn a_commit_on_an_old_snapshot_is_a_conflict() {
        let repo = fake::Repo::with_marker();
        let h = hub(&repo);
        let snapshot = h.snapshot("jan/boxmybot-settings").unwrap();
        repo.put("shared/app.json", b"{}".to_vec());
        let mut files = BTreeMap::new();
        files.insert("x".to_owned(), Some(b"1".to_vec()));
        assert_eq!(
            h.commit_on("jan/boxmybot-settings", &snapshot, &files, "m"),
            Err(CommitError::Conflict)
        );
        let fresh = h.snapshot("jan/boxmybot-settings").unwrap();
        h.commit_on("jan/boxmybot-settings", &fresh, &files, "m")
            .unwrap();
        assert_eq!(repo.files()["x"], b"1");
        assert!(repo.files().contains_key("shared/app.json"));
    }

    #[test]
    fn a_missing_repository_is_gone() {
        let repo = fake::Repo::with_marker();
        *repo.gone.borrow_mut() = true;
        assert_eq!(
            hub(&repo).snapshot("jan/boxmybot-settings"),
            Err(CommitError::Gone)
        );
    }

    #[test]
    fn a_new_code_encrypts_the_passwords_again_and_the_old_one_does_not_open_them() {
        let repo = fake::Repo::with_marker();
        let h = hub(&repo);
        let old_code = crate::recovery_code::generate().unwrap();
        let old = replace_code(&h, "jan/boxmybot-settings", &old_code, None).unwrap();
        let plain = serde_json::to_vec(&ItemsFile::default()).unwrap();
        repo.put(
            SECRETS_FILE,
            crate::backup_crypto::encrypt(&old, &plain).unwrap(),
        );
        let new_code = crate::recovery_code::generate().unwrap();
        let new = replace_code(&h, "jan/boxmybot-settings", &new_code, Some(&old)).unwrap();
        let sealed = repo.files()[SECRETS_FILE].clone();
        assert!(crate::backup_crypto::decrypt(&new, &sealed).is_ok());
        assert!(crate::backup_crypto::decrypt(&old, &sealed).is_err());
        let manifest: Manifest = serde_json::from_slice(&repo.files()[MARKER]).unwrap();
        assert!(fits(&manifest, &new));
        assert!(!fits(&manifest, &old));
    }

    #[test]
    fn retries_after_one_five_then_thirty_minutes() {
        assert_eq!([1, 2, 3, 9].map(retry_after), [60, 300, 1800, 1800]);
    }

    #[test]
    fn projects_of_the_shared_items() {
        let mut items = Items::new();
        items.insert("project/p1/name".into(), item(json!("web"), "a", 1));
        items.insert(
            "project/p1/repository".into(),
            item(json!("jan/web"), "a", 1),
        );
        items.insert("project/p1/secret/API".into(), item(json!(true), "a", 1));
        let mut gone = item(json!("old"), "a", 1);
        gone.deleted = true;
        items.insert("project/p2/name".into(), gone);
        let got = shared_projects(&items);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].repository.as_deref(), Some("jan/web"));
        assert_eq!(got[0].secret_names, vec!["API".to_owned()]);
    }
}
