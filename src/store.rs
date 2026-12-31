//! YAML files of the core (spec entities.md): atomic writes, the
//! user-editable `projects.yaml` and the app's own `state.yaml`.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::domains::{self, BlockedList, Permission, Protocol, Reason, SetRef};
use crate::i18n::{tr, tr_args};
use crate::project_access::{self, ProjectGrant};
use crate::projects::{self, ProjectError, fold};
use crate::secrets::random_hex;

/// Writes through a temporary file in the same directory and a rename, so a
/// crash leaves either the old or the new content.
pub fn write_atomic(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| std::io::Error::other("path has no parent directory"))?;
    std::fs::create_dir_all(dir)?;
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{:016x}.tmp", random_u64()?));
    let temp = dir.join(name);
    let result = (|| {
        let mut file = std::fs::File::create_new(&temp)?;
        file.write_all(content)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

pub(crate) fn random_u64() -> std::io::Result<u64> {
    getrandom::u64().map_err(std::io::Error::other)
}

pub fn read_yaml<T: DeserializeOwned + Default>(path: &Path) -> Result<T, String> {
    // Notepad may save UTF-8 with a byte order mark.
    let read = std::fs::read_to_string(path);
    match read.map(|t| t.strip_prefix('\u{feff}').map(str::to_owned).unwrap_or(t)) {
        Ok(text) if text.trim().is_empty() => Ok(T::default()),
        // The message of serde_yaml_ng carries the line and column.
        Ok(text) => serde_yaml_ng::from_str(&text).map_err(|e| format!("{}: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Like `read_yaml` for the files with a format version (`format`,
/// `crate::data_format`); the version itself is checked at startup.
pub fn read_versioned<T: DeserializeOwned + Default>(path: &Path) -> Result<T, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
            crate::data_format::parse(text).map_err(|e| format!("{}: {e}", path.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Writes a file with a format version as its first key.
pub fn write_versioned<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let text = crate::data_format::render(value)?;
    write_atomic(path, text.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn write_yaml<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let text = serde_yaml_ng::to_string(value).map_err(|e| e.to_string())?;
    write_atomic(path, text.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
}

/// User-editable settings of one project (`network/R6`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProjectConfig {
    pub allowed_domains: Vec<Permission>,
    pub allowed_sets: Vec<SetRef>,
    /// Remote servers (`remote/R2`); passwords and keys are in the
    /// credential store.
    #[cfg(feature = "mcp")]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub remote_servers: Vec<crate::remote::RemoteServer>,
}

/// Key: full path of the project folder (`projects/R17`).
pub type ProjectConfigs = BTreeMap<PathBuf, ProjectConfig>;

/// Whether two paths name the same folder, the way Windows compares them.
pub fn same_folder(a: &Path, b: &Path) -> bool {
    let key = |p: &Path| {
        p.components()
            .map(|c| fold(&c.as_os_str().to_string_lossy()))
            .collect::<Vec<_>>()
    };
    key(a) == key(b)
}

/// `projects.yaml` with the last valid content. An invalid file grants
/// nothing new and is never overwritten.
#[derive(Debug)]
pub struct ProjectsFile {
    path: PathBuf,
    valid: ProjectConfigs,
    error: Option<String>,
}

/// What this process has written last to each file.
static OWN: std::sync::Mutex<BTreeMap<PathBuf, ProjectConfigs>> =
    std::sync::Mutex::new(BTreeMap::new());

impl ProjectsFile {
    pub fn open(path: PathBuf) -> Self {
        let mut file = Self {
            path,
            valid: ProjectConfigs::new(),
            error: None,
        };
        file.reload();
        file
    }

    /// Reads the file again after a change on disk.
    pub fn reload(&mut self) {
        match read_versioned(&self.path).and_then(|c| check_keys(&self.path, c)) {
            Ok(configs) => {
                self.valid = configs;
                self.error = None;
            }
            Err(e) => self.error = Some(e),
        }
    }

    pub fn configs(&self) -> &ProjectConfigs {
        &self.valid
    }

    /// Whether the app itself wrote this content, not the user by hand.
    pub fn is_own(&self) -> bool {
        OWN.lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&self.path)
            .is_some_and(|own| *own == self.valid)
    }

    /// Why the file on disk is invalid, with the line.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn get(&self, folder: &Path) -> ProjectConfig {
        self.find(folder).cloned().unwrap_or_default()
    }

    fn find(&self, folder: &Path) -> Option<&ProjectConfig> {
        self.valid
            .iter()
            .find(|(path, _)| same_folder(path, folder))
            .map(|(_, config)| config)
    }

    /// Changes one project and saves.
    pub fn update(
        &mut self,
        folder: &Path,
        change: impl FnOnce(&mut ProjectConfig),
    ) -> Result<(), String> {
        self.edit(|configs| {
            let key = configs
                .keys()
                .find(|path| same_folder(path, folder))
                .cloned()
                .unwrap_or_else(|| folder.to_owned());
            change(configs.entry(key).or_default());
        })
    }

    /// Reads the file first, so an edit made by the user a moment ago is
    /// kept; fails when the file is invalid.
    fn edit(&mut self, change: impl FnOnce(&mut ProjectConfigs)) -> Result<(), String> {
        self.reload();
        if let Some(e) = &self.error {
            return Err(e.clone());
        }
        let mut next = self.valid.clone();
        change(&mut next);
        if next != self.valid {
            // Before writing: whoever watches the file sees it at once.
            OWN.lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(self.path.clone(), next.clone());
            write_versioned(&self.path, &next)?;
            self.valid = next;
        }
        Ok(())
    }

    /// Takes the settings of a folder out of the file.
    fn remove(&mut self, folder: &Path) -> Result<(), String> {
        self.edit(|configs| configs.retain(|path, _| !same_folder(path, folder)))
    }

    /// The settings of `from` now belong to `to`.
    fn rename(&mut self, from: &Path, to: &Path) -> Result<(), String> {
        self.edit(|configs| {
            let key = configs.keys().find(|p| same_folder(p, from)).cloned();
            if let Some(config) = key.and_then(|key| configs.remove(&key)) {
                configs.insert(to.to_owned(), config);
            }
        })
    }
}

/// A key must be a full path and name each folder once.
fn check_keys(file: &Path, configs: ProjectConfigs) -> Result<ProjectConfigs, String> {
    let problem = |folder: &Path, duplicate: bool| {
        let path = file.display().to_string();
        let name = folder.display().to_string();
        if duplicate {
            tr_args(
                "projects-duplicate",
                &[("path", path.into()), ("name", name.into())],
            )
        } else {
            tr_args(
                "projects-not-full-path",
                &[("path", path.into()), ("name", name.into())],
            )
        }
    };
    let keys: Vec<&PathBuf> = configs.keys().collect();
    for (i, folder) in keys.iter().enumerate() {
        if !folder.is_absolute() {
            return Err(problem(folder, false));
        }
        if keys[..i].iter().any(|other| same_folder(other, folder)) {
            return Err(problem(folder, true));
        }
    }
    Ok(configs)
}

/// State of one project the user does not edit. A project has data in the
/// app exactly when it has this record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectState {
    /// Random; secrets in the credential store are kept under it.
    pub project_id: String,
    /// Full path of the folder the data belong to.
    pub path: PathBuf,
    #[serde(default)]
    pub linux_user: Option<String>,
    #[serde(default)]
    pub ports: Vec<u16>,
    #[serde(default)]
    pub blocked_connections: BlockedList,
    /// Exceptions whose name came from the agent: `request_domain`, also
    /// when confirmed by the user, and a ticked blocked connection.
    #[serde(default)]
    pub agent_originated_domains: Vec<Permission>,
    /// Linux has made the home of the project at least once.
    #[serde(default, skip_serializing_if = "is_false")]
    pub home_made: bool,
    /// Remote servers the user confirmed: `server_id` and the fingerprint of
    /// the confirmed settings (`remote/R2`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub remote_confirmed: BTreeMap<String, String>,
    /// The home was made again empty; cleared by the first successful
    /// `run_command` (`projects/R17`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub home_recreated: bool,
    /// Bytes of the home in Linux at the last measurement (`sandbox/R13`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_size: Option<u64>,
    /// When it was measured, seconds since 1970.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_size_measured_at: Option<u64>,
    /// The backup on GitHub (`github/R3`, entities.md §Backup).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup: Option<Backup>,
    /// Změny a verze as last read for the window (`github/R15`).
    #[cfg(feature = "mcp")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub git_view: Option<crate::git_changes::View>,
    /// Protected files from GitHub left out of the folder until the user
    /// adds them: path and git object id (`github/R11`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub withheld_files: BTreeMap<String, String>,
    /// The template the project came from (entities.md
    /// §ProjectTemplateLink, `templates/R1`, `templates/R13`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<TemplateLink>,
}

/// `ProjectTemplateLink`: `template_id` and `applied_version` are shared by
/// the settings backup, the rest belongs to this computer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateLink {
    pub template_id: String,
    pub applied_version: String,
    /// The name of the template when it was last applied, shown after the
    /// template is removed (`templates/R8`, §Detail projektu).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub template_name: String,
    /// Versions confirmed for the migration, lowest first; empty: none in
    /// progress (`templates/R12`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_versions: Vec<String>,
    /// How many versions were confirmed when the migration began; 0: none
    /// in progress (§Zapracování, "zapracováno x z n").
    #[serde(default, skip_serializing_if = "is_zero")]
    pub confirmed_count: usize,
    /// The user confirmed the protected files of the pending versions.
    #[serde(default, skip_serializing_if = "is_false")]
    pub protected_confirmed: bool,
    /// The commit saved before the migration, to return to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved_state: Option<String>,
    /// Protected files not taken because the user changed them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<TemplateNote>,
}

/// A protected file whose new version was not taken (`templates/R12`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateNote {
    pub path: String,
    pub version: String,
}

/// The repository a project is backed up to (`github/R3`, `github/R9`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Backup {
    /// Off after Vypnout zálohu; the binding stays for the record.
    pub enabled: bool,
    /// `<owner>/<name>` on GitHub.
    pub repository: String,
    /// Name of the remote in the project's git (`origin`, `backup`, …).
    pub remote: String,
    /// Seconds since 1970 of the last successful push.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_pushed_at: Option<u64>,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

fn is_false(value: &bool) -> bool {
    !value
}

/// Who chose the name of an exception (entities.md §DomainException).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    User,
    Agent,
}

/// `state.yaml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct State {
    pub projects: Vec<ProjectState>,
    /// Linux users whose homes are to be removed at the next start of Linux.
    pub pending_home_removals: BTreeSet<String>,
    pub installed_packages: BTreeSet<String>,
    /// Add-ons installed in the system part (`addons/R3`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub installed_addons: Vec<crate::addons::InstalledAddon>,
    /// Add-ons the user did not allow; never asked about again (`addons/R2`).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub denied_addons: BTreeSet<String>,
    /// Id of the image `system.qcow2` was made for (`sandbox/R16`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_image_id: Option<String>,
    /// Agents that have connected, the last one first.
    #[cfg(feature = "mcp")]
    pub agent_clients: Vec<crate::agents::AgentClient>,
    /// Start after sign-in was turned on once after the installation.
    pub autostart_initialized: bool,
    /// The tray icon was made visible in the taskbar once (`ui/R6`).
    pub tray_promoted: bool,
    /// Projects the user allowed to agents (`mcp/R22`).
    pub project_grants: Vec<ProjectGrant>,
    /// The user stopped all work; holds over a restart (`ui/R14`).
    pub work_stopped: Option<project_access::WorkStopped>,
    /// When Pokračovat on the welcome screen accepted the licence; `None`
    /// shows it (`ui/R11`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_license_accepted_at: Option<String>,
    /// The user knows that Linux runs slower without KVM (spec ubuntu.md).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub slow_linux_noted: bool,
    /// The connected GitHub account, without the token (`github/R2`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub github_account: Option<crate::github::GithubAccount>,
    /// Záloha nastavení of this computer (`backup/R1`, `backup/R6`).
    #[cfg(feature = "mcp")]
    #[serde(default)]
    pub settings_backup: crate::settings_backup::Local,
    /// Exceptions and servers of restored projects waiting for the user,
    /// by folder name (`backup/R5`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub restore_offers: BTreeMap<String, ProjectConfig>,
    /// Profiles of the browser (`browser/R10`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub browser_profiles: Vec<crate::browser_profiles::BrowserProfile>,
    /// Deleted profiles whose data wait for Linux: `profile_id` → user.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pending_profile_removals: BTreeMap<String, String>,
    /// Operations running now; one left over was interrupted (`repair/R1`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_operations: Vec<crate::repair::PendingOperation>,
    /// Unix seconds since the system part is written without flushing during
    /// an add-on installation (spec features/app/addons.md §Instalace).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_disk_unsafe_since: Option<u64>,
}

/// Whether the user has passed the welcome screen; unreadable state counts
/// as not (`ui/R11`).
pub fn setup_finished() -> bool {
    state_path()
        .and_then(|p| State::load(&p))
        .is_ok_and(|s| s.app_license_accepted_at.is_some())
}

/// `projects.yaml` is with the settings the user may edit (`network/R6`).
pub fn projects_path() -> Result<PathBuf, String> {
    crate::paths::dir(crate::paths::Kind::Config)
        .map(|dir| dir.join("projects.yaml"))
        .map_err(|e| e.to_string())
}

/// `state.yaml` belongs to the Linux disks of this computer.
pub fn state_path() -> Result<PathBuf, String> {
    crate::paths::dir(crate::paths::Kind::LocalData)
        .map(|dir| dir.join("state.yaml"))
        .map_err(|e| e.to_string())
}

/// Changes the saved state. All writers of the core go through here, so
/// none overwrites what another has just saved.
pub fn change_state<T>(
    path: &Path,
    change: impl FnOnce(&mut State) -> Result<T, String>,
) -> Result<T, String> {
    static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _writing = WRITING.lock().expect("state lock");
    let mut state = State::load(path)?;
    let before = state.clone();
    let result = change(&mut state)?;
    if state != before {
        state.save(path)?;
    }
    Ok(result)
}

impl State {
    pub fn load(path: &Path) -> Result<Self, String> {
        let state: Self = read_versioned(path)?;
        for (i, project) in state.projects.iter().enumerate() {
            let same = |p: &ProjectState| same_folder(&p.path, &project.path);
            if state.projects[..i].iter().any(same) {
                return Err(format!(
                    "{}: {} is there twice",
                    path.display(),
                    project.path.display()
                ));
            }
        }
        Ok(state)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        write_versioned(path, self)
    }

    pub fn project(&self, folder: &Path) -> Option<&ProjectState> {
        self.projects.iter().find(|p| same_folder(&p.path, folder))
    }

    /// Creates the record on the first use or the first saved setting.
    pub fn project_mut(&mut self, folder: &Path) -> Result<&mut ProjectState, String> {
        let at = self
            .projects
            .iter()
            .position(|p| same_folder(&p.path, folder));
        let at = match at {
            Some(at) => at,
            None => {
                self.projects.push(ProjectState {
                    project_id: random_hex().map_err(|e| e.to_string())?,
                    path: folder.to_owned(),
                    linux_user: None,
                    ports: Vec::new(),
                    blocked_connections: BlockedList::default(),
                    home_made: false,
                    home_recreated: false,
                    home_size: None,
                    home_size_measured_at: None,
                    agent_originated_domains: Vec::new(),
                    remote_confirmed: BTreeMap::new(),
                    backup: None,
                    withheld_files: BTreeMap::new(),
                    template: None,
                    #[cfg(feature = "mcp")]
                    git_view: None,
                });
                self.projects.len() - 1
            }
        };
        Ok(&mut self.projects[at])
    }

    /// Users of Linux that belong to projects with data (`projects/R17`).
    pub fn linux_users(&self) -> std::collections::BTreeSet<String> {
        self.projects
            .iter()
            .filter_map(|p| p.linux_user.clone())
            .collect()
    }

    /// Linux user of the project, assigned on first use and then fixed. The
    /// name of a user still waiting for removal is not given out.
    pub fn linux_user(&mut self, folder: &Path) -> Result<String, String> {
        if let Some(user) = self.project(folder).and_then(|p| p.linux_user.clone()) {
            return Ok(user);
        }
        let taken = self
            .projects
            .iter()
            .filter_map(|p| p.linux_user.clone())
            .chain(self.pending_home_removals.iter().cloned())
            .collect();
        let name = folder.file_name().unwrap_or_default().to_string_lossy();
        let user = projects::linux_user(&name, &taken);
        self.project_mut(folder)?.linux_user = Some(user.clone());
        Ok(user)
    }

    /// Records a blocked connection; never causes a question (`network/R11`).
    pub fn record_blocked(
        &mut self,
        folder: &Path,
        domain: &str,
        port: u16,
        protocol: Option<Protocol>,
        reason: Reason,
        now: u64,
    ) -> Result<(), String> {
        self.project_mut(folder)?
            .blocked_connections
            .record(domain, port, protocol, reason, now);
        Ok(())
    }

    /// Allows the project to an agent; returns the new token. The project
    /// gets its record in the app, so that the grant follows its id.
    pub fn grant(&mut self, folder: &Path, client: &str, now: u64) -> Result<String, String> {
        let project_id = self.project_mut(folder)?.project_id.clone();
        let token = project_access::new_token()?;
        self.project_grants.push(ProjectGrant {
            grant_id: random_hex().map_err(|e| e.to_string())?[..16].to_owned(),
            project_id,
            token_sha256: project_access::token_hash(&token),
            client_name: client.to_owned(),
            granted_at: now,
            last_used_at: now,
        });
        Ok(token)
    }

    /// The project of a token, also of one that has expired meanwhile.
    pub fn project_of_token(&self, token: &str) -> Option<&str> {
        let hash = project_access::token_hash(token);
        let grant = self
            .project_grants
            .iter()
            .find(|g| g.token_sha256 == hash)?;
        Some(&grant.project_id)
    }

    /// The folder a valid token belongs to. Drops expired grants. Returns
    /// whether the state changed and needs saving.
    /// Whether `token` has a valid permission now; only reads.
    pub fn token_valid(&self, token: &str, now: u64) -> bool {
        let hash = project_access::token_hash(token);
        self.project_grants
            .iter()
            .any(|g| g.token_sha256 == hash && g.is_valid(now))
    }

    pub fn use_token(&mut self, token: &str, now: u64) -> (Option<PathBuf>, bool) {
        let before = self.project_grants.len();
        self.project_grants.retain(|g| g.is_valid(now));
        let mut changed = before != self.project_grants.len();
        let hash = project_access::token_hash(token);
        let Some(grant) = self
            .project_grants
            .iter_mut()
            .find(|g| g.token_sha256 == hash)
        else {
            return (None, changed);
        };
        if now >= grant.last_used_at + project_access::USE_PRECISION_SECONDS {
            grant.last_used_at = now;
            changed = true;
        }
        let project_id = grant.project_id.clone();
        let folder = self
            .projects
            .iter()
            .find(|p| p.project_id == project_id)
            .map(|p| p.path.clone());
        (folder, changed)
    }

    /// Folder of a project by its id.
    pub fn folder_of(&self, project_id: &str) -> Option<&Path> {
        self.projects
            .iter()
            .find(|p| p.project_id == project_id)
            .map(|p| p.path.as_path())
    }

    /// Removes all grants of the project for the agent, named as in the
    /// window (`agents::display_name`); returns the folder of the project when there were any.
    pub fn revoke(&mut self, project_id: &str, agent: &str) -> Option<PathBuf> {
        let before = self.project_grants.len();
        self.project_grants.retain(|g| {
            g.project_id != project_id || crate::agents::display_name(&g.client_name) != agent
        });
        if self.project_grants.len() == before {
            return None;
        }
        self.folder_of(project_id).map(Path::to_owned)
    }

    /// Drops expired grants; returns the folders of projects left without any
    /// valid grant by it.
    pub fn expire(&mut self, now: u64) -> Vec<PathBuf> {
        let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.project_grants)
            .into_iter()
            .partition(|g| !g.is_valid(now));
        self.project_grants = kept;
        let mut folders: Vec<PathBuf> = gone
            .iter()
            .filter(|g| !self.is_granted_id(&g.project_id))
            .filter_map(|g| self.folder_of(&g.project_id).map(Path::to_owned))
            .collect();
        folders.dedup();
        folders
    }

    fn is_granted_id(&self, project_id: &str) -> bool {
        self.project_grants
            .iter()
            .any(|g| g.project_id == project_id)
    }

    /// Whether any agent may work in the project.
    pub fn is_granted(&self, folder: &Path) -> bool {
        self.project(folder)
            .is_some_and(|p| self.is_granted_id(&p.project_id))
    }

    /// Whether the client has a grant for the project (`list_projects`).
    pub fn is_granted_to(&self, folder: &Path, client: &str) -> bool {
        self.project(folder).is_some_and(|p| {
            self.project_grants
                .iter()
                .any(|g| g.project_id == p.project_id && g.client_name == client)
        })
    }

    /// Projects of this root with data in the app but without a folder
    /// (`projects/R17`). An unavailable root is an error, not missing
    /// projects; records from other roots are left out.
    pub fn missing(&self, root: &Path) -> Result<Vec<PathBuf>, ProjectError> {
        let names = projects::list(root)?;
        Ok(self
            .projects
            .iter()
            .filter(|p| p.path.parent().is_some_and(|dir| same_folder(dir, root)))
            .filter(|p| !names.iter().any(|n| same_folder(&root.join(n), &p.path)))
            .map(|p| p.path.clone())
            .collect())
    }

    /// The project an agent named. A missing one has its own error.
    pub fn find_project(&self, root: &Path, name: &str) -> Result<(String, PathBuf), ProjectError> {
        projects::find(root, name).map_err(|e| match e {
            ProjectError::Unknown(name)
                if projects::name_problem(&name).is_none()
                    && self.project(&root.join(&name)).is_some() =>
            {
                ProjectError::FolderMissing(name)
            }
            e => e,
        })
    }
}

/// Folders of the root a missing project can be attached to: those without
/// their own data.
pub fn attachable(
    projects: &ProjectsFile,
    state: &State,
    root: &Path,
) -> Result<Vec<PathBuf>, ProjectError> {
    Ok(projects::list(root)?
        .into_iter()
        .map(|name| root.join(name))
        .filter(|f| state.project(f).is_none() && projects.find(f).is_none())
        .collect())
}

/// Moves the data of a missing project to another folder of the same root;
/// the Linux user, home and secrets stay. Saves both files, or neither.
pub fn attach(
    projects: &mut ProjectsFile,
    state: &mut State,
    state_path: &Path,
    missing: &Path,
    folder: &Path,
) -> Result<(), String> {
    let root = missing.parent().unwrap_or(missing);
    let is_in = |list: Vec<PathBuf>, path: &Path| list.iter().any(|p| same_folder(p, path));
    projects.reload();
    let gone = state.missing(root).map_err(|e| e.to_string())?;
    let free = attachable(projects, state, root).map_err(|e| e.to_string())?;
    if !is_in(gone, missing) || !is_in(free, folder) {
        return Err(tr("project-attach-changed"));
    }
    projects.rename(missing, folder)?;
    let mut next = state.clone();
    next.project_mut(missing)?.path = folder.to_owned();
    if let Err(e) = next.save(state_path) {
        // Nothing else has changed: give the settings back to the old path.
        return Err(match projects.rename(folder, missing) {
            Ok(()) => e,
            Err(second) => format!("{e}; {second}"),
        });
    }
    *state = next;
    Ok(())
}

/// Permanently removes the data of a project: after its folder went to the
/// recycle bin, or of a missing one. The home waits for Linux in
/// `pending_home_removals`. Returns the id whose secrets the caller deletes;
/// `None` when the project has no data. Safe to repeat after a failure.
pub fn delete_data(
    projects: &mut ProjectsFile,
    state: &mut State,
    state_path: &Path,
    folder: &Path,
) -> Result<Option<String>, String> {
    projects.remove(folder)?;
    let mut next = state.clone();
    let Some(at) = next
        .projects
        .iter()
        .position(|p| same_folder(&p.path, folder))
    else {
        return Ok(None);
    };
    let removed = next.projects.remove(at);
    next.project_grants
        .retain(|g| g.project_id != removed.project_id);
    next.pending_home_removals.extend(removed.linux_user);
    next.save(state_path)?;
    *state = next;
    Ok(Some(removed.project_id))
}

/// Permissions of the project for a connection to `host` (normalized).
pub fn project_grants(
    projects: &ProjectsFile,
    project: &Path,
    host: &str,
    port: u16,
) -> Vec<domains::Grant> {
    let config = projects.get(project);
    domains::grants(host, port, &config.allowed_domains, &config.allowed_sets)
}

/// Whether `permission` may lead to the local network: an exact name the
/// user entered, not one the agent proposed (entities.md §DomainException).
pub fn local_network_allowed(state: &State, project: &Path, permission: &Permission) -> bool {
    !permission.pattern().is_wildcard()
        && !state
            .project(project)
            .is_some_and(|p| p.agent_originated_domains.contains(permission))
}

/// Adds an exception and keeps the origin and blocked connections
/// consistent. The caller saves `state`.
pub fn allow_domain(
    projects: &mut ProjectsFile,
    state: &mut State,
    project: &Path,
    permission: &Permission,
    origin: Origin,
) -> Result<(), String> {
    // Reads the file again, so it sees an edit the user made a moment ago.
    projects.reload();
    let existed = projects.get(project).allowed_domains.contains(permission);
    // The origin goes first: if saving the file fails, nothing is allowed.
    let agent = &mut state.project_mut(project)?.agent_originated_domains;
    match origin {
        Origin::User => agent.retain(|d| d != permission),
        Origin::Agent if !existed && !agent.contains(permission) => agent.push(permission.clone()),
        // Already entered by the user: the agent does not take it over.
        Origin::Agent => {}
    }
    if !existed {
        projects.update(project, |c| c.allowed_domains.push(permission.clone()))?;
    }
    sync_domains(projects, state, project)
}

/// Removes an exception; the caller saves `state`.
pub fn remove_domain(
    projects: &mut ProjectsFile,
    state: &mut State,
    project: &Path,
    permission: &Permission,
) -> Result<(), String> {
    projects.update(project, |c| c.allowed_domains.retain(|d| d != permission))?;
    sync_domains(projects, state, project)
}

/// Adds a set in its current version, or accepts its newer version.
pub fn allow_set(
    projects: &mut ProjectsFile,
    state: &mut State,
    project: &Path,
    id: &str,
) -> Result<(), String> {
    let set = SetRef::current(id).ok_or_else(|| format!("unknown set {id}"))?;
    projects.reload();
    projects.update(project, |c| {
        c.allowed_sets.retain(|s| s.id() != set.id());
        c.allowed_sets.push(set);
    })?;
    sync_domains(projects, state, project)
}

/// Removes a set; addresses allowed on their own stay (`network/R18`).
pub fn remove_set(
    projects: &mut ProjectsFile,
    state: &mut State,
    project: &Path,
    id: &str,
) -> Result<(), String> {
    projects.update(project, |c| c.allowed_sets.retain(|s| s.id() != id))?;
    sync_domains(projects, state, project)
}

/// A change of allowed addresses made by the user in the project detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NetworkChange {
    /// Entered by the user.
    Allow(Permission),
    /// A blocked connection ticked: the name came from the agent.
    AllowBlocked(Permission),
    Remove(Permission),
    /// Adds the set or accepts its newer version.
    AddSet(String),
    RemoveSet(String),
}

/// Applies a change from the window; the core is the only writer of `state`.
pub fn apply_network_change(
    projects: &Path,
    state: &Path,
    folder: &Path,
    change: &NetworkChange,
) -> Result<(), String> {
    let mut file = ProjectsFile::open(projects.to_owned());
    change_state(state, |s| match change {
        NetworkChange::Allow(p) => allow_domain(&mut file, s, folder, p, Origin::User),
        NetworkChange::AllowBlocked(p) => allow_domain(&mut file, s, folder, p, Origin::Agent),
        NetworkChange::Remove(p) => remove_domain(&mut file, s, folder, p),
        NetworkChange::AddSet(id) => allow_set(&mut file, s, folder, id),
        NetworkChange::RemoveSet(id) => remove_set(&mut file, s, folder, id),
    })
}

/// Drops origins of removed exceptions and blocked connections allowed
/// since. Call also after `projects.yaml` was changed by the user.
pub fn sync_domains(
    projects: &ProjectsFile,
    state: &mut State,
    project: &Path,
) -> Result<(), String> {
    if projects.error().is_some() {
        return Ok(()); // the last valid content is not what the user will end up with
    }
    // Settings written by hand are data of the project too; a project
    // without any gets no record.
    let Some(config) = projects.find(project) else {
        if let Some(i) = state
            .projects
            .iter()
            .position(|p| same_folder(&p.path, project))
        {
            state.projects[i].agent_originated_domains.clear();
        }
        return Ok(());
    };
    let state = state.project_mut(project)?;
    state
        .agent_originated_domains
        .retain(|d| config.allowed_domains.contains(d));
    state
        .blocked_connections
        .forget_allowed(&config.allowed_domains, &config.allowed_sets);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    const ROOT: &str = "/root";
    #[cfg(windows)]
    const ROOT: &str = "C:/root";

    /// Folder of a project that need not exist.
    fn f(name: &str) -> PathBuf {
        Path::new(ROOT).join(name)
    }

    fn d(s: &str) -> Permission {
        Permission::https(s).unwrap()
    }

    fn project_allows(file: &ProjectsFile, project: &Path, host: &str) -> bool {
        !project_grants(file, project, host, 443).is_empty()
    }

    #[test]
    fn byte_order_mark_of_notepad_is_accepted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("list.yaml");
        std::fs::write(&path, "\u{feff}- a\n").unwrap();
        assert_eq!(read_yaml::<Vec<String>>(&path).unwrap(), ["a"]);
        std::fs::write(&path, "\u{feff}").unwrap();
        assert!(read_yaml::<Vec<String>>(&path).unwrap().is_empty());
    }

    #[test]
    fn exception_of_one_project_does_not_apply_to_another() {
        let dir = tempfile::tempdir().unwrap();
        let mut file = ProjectsFile::open(dir.path().join("projects.yaml"));
        file.update(&f("A"), |c| c.allowed_domains.push(d("github.com")))
            .unwrap();
        assert!(project_allows(&file, &f("a"), "github.com"));
        assert!(!project_allows(&file, &f("B"), "github.com"));
        assert!(project_allows(&file, &f("B"), "pypi.org"));
    }

    #[test]
    fn user_edit_applies_and_broken_file_grants_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("projects.yaml");
        let mut file = ProjectsFile::open(path.clone());
        std::fs::write(
            &path,
            format!(
                "{ROOT}/Web:\n  allowed_domains: [{{pattern: '*.Example.com', protocol: https}}]\n"
            ),
        )
        .unwrap();
        file.reload();
        assert!(project_allows(&file, &f("web"), "www.example.com"));

        let broken = format!(
            "{ROOT}/Web:\n  allowed_domains: [{{pattern: '*.example.com', protocol: https}}, {{pattern: '*', protocol: https}}]\n"
        );
        std::fs::write(&path, &broken).unwrap();
        file.reload();
        assert!(file.error().unwrap().contains("line"), "{:?}", file.error());
        assert!(project_allows(&file, &f("web"), "www.example.com"));
        assert!(!project_allows(&file, &f("web"), "evil.org"));
        // The app does not overwrite what the user is editing.
        assert!(file.update(&f("web"), |_| {}).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);

        // Started with a broken file: only the default domains.
        let fresh = ProjectsFile::open(path);
        assert!(!project_allows(&fresh, &f("web"), "www.example.com"));
        assert!(project_allows(&fresh, &f("web"), "pypi.org"));
    }

    #[test]
    fn unknown_key_and_duplicate_project_are_errors() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("projects.yaml");
        for text in ["{ROOT}/Web:\n  allow: []\n", "{ROOT}/Web: {}\nweb: {}\n"] {
            std::fs::write(&path, text).unwrap();
            assert!(ProjectsFile::open(path.clone()).error().is_some(), "{text}");
        }
    }

    #[test]
    fn update_keeps_concurrent_user_edit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("projects.yaml");
        let mut file = ProjectsFile::open(path.clone());
        std::fs::write(
            &path,
            format!("{ROOT}/X:\n  allowed_sets: [{{id: npm, version: 1}}]\n"),
        )
        .unwrap();
        file.update(&f("Y"), |c| c.allowed_domains.push(d("a.cz")))
            .unwrap();
        let again = ProjectsFile::open(path);
        assert!(project_allows(&again, &f("x"), "registry.npmjs.org"));
        assert!(project_allows(&again, &f("Y"), "a.cz"));
    }

    #[test]
    fn state_round_trip_and_stable_user() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.yaml");
        let mut state = State::load(&path).unwrap();
        assert_eq!(state.linux_user(&f("Můj web")).unwrap(), "muj-web");
        assert_eq!(state.linux_user(&f("muj web")).unwrap(), "muj-web-2");
        assert_eq!(state.linux_user(&f("MŮJ WEB")).unwrap(), "muj-web");
        state
            .record_blocked(
                &f("Můj web"),
                "evil.org",
                443,
                Some(Protocol::Https),
                Reason::NotAllowed,
                5,
            )
            .unwrap();
        state.project_mut(&f("můj web")).unwrap().ports.push(6020);
        state.save(&path).unwrap();
        assert_eq!(State::load(&path).unwrap(), state);
        assert_eq!(state.projects.len(), 2);
    }

    #[test]
    fn local_network_only_for_exact_name_entered_by_user() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("projects.yaml");
        let mut file = ProjectsFile::open(path.clone());
        let mut state = State::default();
        let nas = d("nas.home.cz");
        state
            .record_blocked(
                &f("Web"),
                "nas.home.cz",
                443,
                Some(Protocol::Https),
                Reason::NotAllowed,
                1,
            )
            .unwrap();

        allow_domain(&mut file, &mut state, &f("Web"), &nas, Origin::Agent).unwrap();
        assert!(project_allows(&file, &f("Web"), "nas.home.cz"));
        assert!(!local_network_allowed(&state, &f("web"), &nas));
        assert!(
            state
                .project_mut(&f("Web"))
                .unwrap()
                .blocked_connections
                .is_empty()
        );

        // Entering the same name by the user takes the origin over for good.
        allow_domain(&mut file, &mut state, &f("Web"), &nas, Origin::User).unwrap();
        assert!(local_network_allowed(&state, &f("web"), &nas));
        allow_domain(&mut file, &mut state, &f("Web"), &nas, Origin::Agent).unwrap();
        assert!(local_network_allowed(&state, &f("web"), &nas));
        assert_eq!(file.get(&f("Web")).allowed_domains.len(), 1);

        allow_domain(
            &mut file,
            &mut state,
            &f("Web"),
            &d("*.lan.cz"),
            Origin::User,
        )
        .unwrap();
        assert!(!local_network_allowed(&state, &f("Web"), &d("*.lan.cz")));
    }

    #[test]
    fn origin_disappears_with_the_exception() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("projects.yaml");
        let mut file = ProjectsFile::open(path.clone());
        let mut state = State::default();
        let nas = d("nas.home.cz");
        allow_domain(&mut file, &mut state, &f("Web"), &nas, Origin::Agent).unwrap();
        remove_domain(&mut file, &mut state, &f("Web"), &nas).unwrap();
        assert!(!project_allows(&file, &f("Web"), "nas.home.cz"));
        assert!(
            state
                .project_mut(&f("Web"))
                .unwrap()
                .agent_originated_domains
                .is_empty()
        );
        // Written to the file by hand it counts as entered by the user.
        std::fs::write(
            &path,
            format!(
                "{ROOT}/Web:\n  allowed_domains: [{{pattern: nas.home.cz, protocol: https}}]\n"
            ),
        )
        .unwrap();
        file.reload();
        sync_domains(&file, &mut state, &f("Web")).unwrap();
        assert!(local_network_allowed(&state, &f("Web"), &nas));
    }

    #[test]
    fn failed_atomic_write_leaves_no_temp_file() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("occupied");
        std::fs::create_dir_all(target.join("child")).unwrap();
        assert!(write_atomic(&target, b"x").is_err());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    struct Files {
        dir: tempfile::TempDir,
        projects: ProjectsFile,
        state: State,
    }

    impl Files {
        /// Root with the folder `web` holding data of every kind.
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let projects = ProjectsFile::open(dir.path().join("projects.yaml"));
            let mut files = Self {
                dir,
                projects,
                state: State::default(),
            };
            let web = files.folder("web");
            std::fs::create_dir_all(&web).unwrap();
            let (projects, state) = (&mut files.projects, &mut files.state);
            allow_domain(projects, state, &web, &d("nas.home.cz"), Origin::Agent).unwrap();
            state.linux_user(&web).unwrap();
            state
                .record_blocked(&web, "evil.org", 443, None, Reason::NotAllowed, 1)
                .unwrap();
            state.project_mut(&web).unwrap().ports.push(6020);
            files
        }

        fn root(&self) -> PathBuf {
            self.dir.path().join("root")
        }

        fn folder(&self, name: &str) -> PathBuf {
            self.root().join(name)
        }

        fn state_path(&self) -> PathBuf {
            self.dir.path().join("state.yaml")
        }

        fn attach(&mut self, from: &str, to: &str) -> Result<(), String> {
            let (from, to, path) = (self.folder(from), self.folder(to), self.state_path());
            attach(&mut self.projects, &mut self.state, &path, &from, &to)
        }
    }

    #[test]
    fn renamed_folder_has_no_data_until_attached() {
        let mut f = Files::new();
        let (web, new) = (f.folder("web"), f.folder("Nový web"));
        assert!(f.attach("web", "web").is_err(), "the folder still exists");
        std::fs::rename(&web, &new).unwrap();

        assert!(!project_allows(&f.projects, &new, "nas.home.cz"));
        assert!(f.state.project(&new).is_none());
        assert_eq!(
            f.state.missing(&f.root()).unwrap(),
            std::slice::from_ref(&web)
        );
        assert!(matches!(
            f.state.find_project(&f.root(), "WEB"),
            Err(ProjectError::FolderMissing(_))
        ));

        let before = f.state.project(&web).unwrap().clone();
        f.attach("web", "Nový web").unwrap();
        assert!(project_allows(&f.projects, &new, "nas.home.cz"));
        assert!(!local_network_allowed(&f.state, &new, &d("nas.home.cz")));
        let after = State::load(&f.state_path()).unwrap();
        let expected = ProjectState {
            path: new.clone(),
            ..before
        };
        assert_eq!(after.projects, [expected]);
        assert!(f.state.missing(&f.root()).unwrap().is_empty());
        assert!(f.projects.find(&web).is_none());
    }

    #[test]
    fn grant_follows_the_attached_folder() {
        let mut f = Files::new();
        let (web, new) = (f.folder("web"), f.folder("new"));
        let token = f.state.grant(&web, "Claude", 10).unwrap();
        std::fs::rename(&web, &new).unwrap();
        f.attach("web", "new").unwrap();

        assert!(f.state.is_granted(&new));
        assert!(f.state.is_granted_to(&new, "Claude"));
        assert!(!f.state.is_granted(&web));
        assert_eq!(f.state.use_token(&token, 11).0, Some(new.clone()));
        let saved = State::load(&f.state_path()).unwrap();
        assert!(saved.is_granted(&new));
    }

    /// project-access.md kritérium 6.
    #[test]
    fn revoking_takes_every_grant_of_the_agent_in_the_project() {
        let mut f = Files::new();
        let (web, api) = (f.folder("web"), f.folder("api"));
        let claude: Vec<_> = ["claude-ai", "local-agent-mode-boxmybot", "claude-ai"]
            .iter()
            .map(|client| f.state.grant(&web, client, 2).unwrap())
            .collect();
        let codex = f.state.grant(&web, "codex", 3).unwrap();
        let other = f.state.grant(&api, "claude-ai", 4).unwrap();
        let id = f.state.project(&web).unwrap().project_id.clone();

        assert_eq!(f.state.revoke(&id, "Claude"), Some(web.clone()));

        for token in &claude {
            assert_eq!(f.state.use_token(token, 5).0, None);
        }
        assert_eq!(f.state.use_token(&codex, 5).0, Some(web));
        assert_eq!(f.state.use_token(&other, 5).0, Some(api));
        assert_eq!(f.state.revoke(&id, "Claude"), None);
    }

    /// U-154: a running call of a revoked token sees it, also when another
    /// agent keeps its permission for the project.
    #[test]
    fn a_revoked_token_is_not_valid_while_another_agent_keeps_the_project() {
        let mut f = Files::new();
        let web = f.folder("web");
        let claude = f.state.grant(&web, "claude-ai", 2).unwrap();
        let codex = f.state.grant(&web, "codex", 3).unwrap();
        let id = f.state.project(&web).unwrap().project_id.clone();
        assert!(f.state.token_valid(&claude, 4));
        f.state.revoke(&id, "Claude");
        assert!(!f.state.token_valid(&claude, 4));
        assert!(f.state.token_valid(&codex, 4));
        assert!(!f.state.token_valid("unknown", 4));
    }

    #[test]
    fn folder_with_its_own_data_cannot_take_over_another() {
        let mut f = Files::new();
        for name in ["used", "by-hand", "free"] {
            std::fs::create_dir(f.folder(name)).unwrap();
        }
        f.state.linux_user(&f.folder("used")).unwrap();
        let by_hand = f.folder("by-hand");
        f.projects.update(&by_hand, |_| {}).unwrap();
        std::fs::remove_dir(f.folder("web")).unwrap();
        assert_eq!(
            attachable(&f.projects, &f.state, &f.root()).unwrap(),
            [f.folder("free")]
        );
        for name in ["used", "by-hand", "nowhere"] {
            assert!(f.attach("web", name).is_err(), "{name}");
        }
        assert!(project_allows(&f.projects, &f.folder("web"), "nas.home.cz"));
    }

    #[test]
    fn failed_attach_changes_nothing() {
        let mut f = Files::new();
        std::fs::rename(f.folder("web"), f.folder("new")).unwrap();
        // A folder in place of the file: saving the state fails.
        std::fs::create_dir_all(f.state_path().join("x")).unwrap();
        let before = f.state.clone();
        assert!(f.attach("web", "new").is_err());
        assert_eq!(f.state, before);
        let again = ProjectsFile::open(f.dir.path().join("projects.yaml"));
        assert!(project_allows(&again, &f.folder("web"), "nas.home.cz"));
        assert!(!project_allows(&again, &f.folder("new"), "nas.home.cz"));
    }

    #[test]
    fn deleted_data_do_not_return_with_the_folder() {
        let mut f = Files::new();
        let (web, path) = (f.folder("web"), f.state_path());
        let id = f.state.project(&web).unwrap().project_id.clone();
        let mut delete = || delete_data(&mut f.projects, &mut f.state, &path, &web);
        assert_eq!(delete().unwrap(), Some(id.clone()));
        assert_eq!(delete().unwrap(), None);

        assert!(!project_allows(&f.projects, &web, "nas.home.cz"));
        let mut state = State::load(&path).unwrap();
        assert!(state.projects.is_empty());
        assert!(state.pending_home_removals.contains("web"));
        // The old home may still exist, so its user is not given out again.
        assert_eq!(state.linux_user(&web).unwrap(), "web-2");
        let new = state.project(&web).unwrap();
        assert!(new.ports.is_empty() && new.project_id != id);
    }

    #[test]
    fn data_of_another_root_are_kept_and_not_shown() {
        let f = Files::new();
        let other = f.dir.path().join("other");
        std::fs::create_dir_all(other.join("web")).unwrap();
        assert!(f.state.missing(&other).unwrap().is_empty());
        assert!(!project_allows(
            &f.projects,
            &other.join("web"),
            "nas.home.cz"
        ));
        assert!(f.state.missing(&f.root()).unwrap().is_empty());
        assert!(project_allows(&f.projects, &f.folder("web"), "nas.home.cz"));
        // An unavailable root does not make its projects missing.
        assert!(matches!(
            f.state.missing(&f.dir.path().join("gone")),
            Err(ProjectError::RootUnavailable(_))
        ));
    }

    #[test]
    fn changes_from_the_window_keep_the_origin() {
        let dir = tempfile::tempdir().unwrap();
        let (projects, state) = (
            dir.path().join("projects.yaml"),
            dir.path().join("state.yaml"),
        );
        let web = f("Web");
        let nas = d("nas.home.cz");
        apply_network_change(
            &projects,
            &state,
            &web,
            &NetworkChange::AllowBlocked(nas.clone()),
        )
        .unwrap();
        let saved = State::load(&state).unwrap();
        assert!(!local_network_allowed(&saved, &web, &nas));
        apply_network_change(&projects, &state, &web, &NetworkChange::Allow(nas.clone())).unwrap();
        assert!(local_network_allowed(
            &State::load(&state).unwrap(),
            &web,
            &nas
        ));
        apply_network_change(
            &projects,
            &state,
            &web,
            &NetworkChange::AddSet("npm".into()),
        )
        .unwrap();
        let file = ProjectsFile::open(projects.clone());
        assert!(project_allows(&file, &web, "registry.npmjs.org"));
        for change in [
            NetworkChange::RemoveSet("npm".into()),
            NetworkChange::Remove(nas),
        ] {
            apply_network_change(&projects, &state, &web, &change).unwrap();
        }
        let config = ProjectsFile::open(projects).get(&web);
        assert!(config.allowed_domains.is_empty() && config.allowed_sets.is_empty());
        assert!(
            apply_network_change(
                &dir.path().join("p2"),
                &state,
                &web,
                &NetworkChange::AddSet("x".into())
            )
            .is_err()
        );
    }

    #[test]
    fn looking_at_a_project_creates_no_record() {
        let dir = tempfile::tempdir().unwrap();
        let file = ProjectsFile::open(dir.path().join("projects.yaml"));
        let mut state = State::default();
        sync_domains(&file, &mut state, &f("Web")).unwrap();
        assert!(local_network_allowed(&state, &f("Web"), &d("a.cz")));
        assert!(state.projects.is_empty());
    }
}
