//! Decisions about security for the records (spec features/app/logging.md
//! §Bezpečnostní záznamy, `logging/R4`): what was decided and by whom.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::domain_requests::{Choice, Decision};
use crate::domains::Permission;
use crate::logbook::{self, Actor, Component, Record};
use crate::remote::{Access, Protocol, RemoteServer};
use crate::store::{NetworkChange, ProjectConfigs, State};

fn domain(name: &'static str, actor: Actor, project: Option<&str>, p: &Permission) -> Record {
    logbook::security(Component::Network, name, actor)
        .project(project)
        .address(
            &p.pattern().display(),
            Some(p.protocol().as_str()),
            p.port(),
        )
}

fn set(name: &'static str, actor: Actor, project: Option<&str>, id: &str) -> Record {
    logbook::security(Component::Network, name, actor)
        .project(project)
        .id("set", id)
}

fn project_id(state: &Path, folder: &Path) -> Option<String> {
    Some(State::load(state).ok()?.project(folder)?.project_id.clone())
}

/// The user answered a request of an agent.
pub fn requested_domain(state: &Path, decision: &Decision) {
    let project = project_id(state, &decision.folder);
    let project = project.as_deref();
    match &decision.choice {
        Choice::Allow => domain("domain_allowed", Actor::User, project, &decision.permission),
        Choice::Deny => domain("domain_denied", Actor::User, project, &decision.permission),
        Choice::AllowSet(id) => set("domain_set_allowed", Actor::User, project, id),
    }
    .tag("requested_by", "agent")
    .log();
}

/// The user changed addresses in the detail of the project.
pub fn network(state: &Path, folder: &Path, change: &NetworkChange) {
    let project = project_id(state, folder);
    let project = project.as_deref();
    let user = Actor::User;
    match change {
        NetworkChange::Allow(p) => {
            domain("domain_allowed", user, project, p).tag("requested_by", "user")
        }
        NetworkChange::AllowBlocked(p) => {
            domain("domain_allowed", user, project, p).tag("requested_by", "agent")
        }
        NetworkChange::Remove(p) => domain("domain_removed", user, project, p),
        NetworkChange::AddSet(id) => {
            set("domain_set_allowed", user, project, id).tag("requested_by", "user")
        }
        NetworkChange::RemoveSet(id) => set("domain_set_removed", user, project, id),
    }
    .log();
}

pub fn server(name: &'static str, actor: Actor, project: Option<&str>, s: &RemoteServer) {
    server_record(name, actor, project, s).log();
}

fn server_record(
    name: &'static str,
    actor: Actor,
    project: Option<&str>,
    s: &RemoteServer,
) -> Record {
    let protocol = match s.protocol {
        Protocol::Sftp => "sftp",
        Protocol::Ftps => "ftps",
    };
    let permission = match s.permission {
        Access::Read => "read",
        Access::ReadWrite => "read_write",
        Access::ReadWriteDelete => "read_write_delete",
    };
    logbook::security(Component::Remote, name, actor)
        .project(project)
        .id("server_id", &s.server_id)
        .address(&s.host, Some(protocol), s.port())
        .tag("permission", permission)
}

pub fn project_backup(state: &Path, folder: &Path, on: bool, actor: Actor) {
    let name = if on {
        "project_backup_turned_on"
    } else {
        "project_backup_turned_off"
    };
    logbook::security(Component::Github, name, actor)
        .project_at(state, folder)
        .log();
}

/// Notices decisions made outside of the core: in the window process (the
/// GitHub account, the backup of settings) and by hand in `projects.yaml`.
pub struct Outside {
    state: PathBuf,
    projects: PathBuf,
    seen: (Option<SystemTime>, Option<SystemTime>),
    account: bool,
    settings_backup: bool,
    configs: ProjectConfigs,
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).ok()?.modified().ok()
}

impl Outside {
    pub fn new(state: &Path, projects: &Path) -> Self {
        let mut outside = Self {
            state: state.to_owned(),
            projects: projects.to_owned(),
            seen: (None, None),
            account: false,
            settings_backup: false,
            configs: ProjectConfigs::new(),
        };
        // How it is at the start is no decision.
        outside.changes();
        outside
    }

    pub fn look(&mut self) {
        for record in self.changes() {
            record.log();
        }
    }

    fn changes(&mut self) -> Vec<Record> {
        let now = (modified(&self.state), modified(&self.projects));
        let mut out = Vec::new();
        if now.0 != self.seen.0
            && let Ok(state) = State::load(&self.state)
        {
            self.seen.0 = now.0;
            let account = state.github_account.is_some();
            if account != self.account {
                let name = if account {
                    "account_connected"
                } else {
                    "account_disconnected"
                };
                out.push(logbook::security(Component::Github, name, Actor::User));
            }
            self.account = account;
            let on = state.settings_backup.enabled;
            if on != self.settings_backup {
                let name = if on {
                    "settings_backup_turned_on"
                } else {
                    "settings_backup_turned_off"
                };
                out.push(logbook::security(
                    Component::SettingsBackup,
                    name,
                    Actor::User,
                ));
            }
            self.settings_backup = on;
        }
        if now.1 != self.seen.1 {
            self.seen.1 = now.1;
            let file = crate::store::ProjectsFile::open(self.projects.clone());
            if file.error().is_none() {
                let configs = file.configs().clone();
                // What the app wrote itself already has its records.
                if !file.is_own() {
                    out.extend(self.by_hand(&configs));
                }
                self.configs = configs;
            }
        }
        out
    }

    fn by_hand(&self, configs: &ProjectConfigs) -> Vec<Record> {
        let empty = Default::default();
        let mut out = Vec::new();
        let folders = configs.keys().chain(self.configs.keys());
        for folder in folders.collect::<std::collections::BTreeSet<_>>() {
            let old = self.configs.get(folder).unwrap_or(&empty);
            let new = configs.get(folder).unwrap_or(&empty);
            let id = project_id(&self.state, folder);
            let id = id.as_deref();
            let user = Actor::User;
            for p in &new.allowed_domains {
                if !old.allowed_domains.contains(p) {
                    out.push(domain("domain_allowed", user, id, p));
                }
            }
            for p in &old.allowed_domains {
                if !new.allowed_domains.contains(p) {
                    out.push(domain("domain_removed", user, id, p));
                }
            }
            for s in &new.allowed_sets {
                if !old.allowed_sets.contains(s) {
                    out.push(set("domain_set_allowed", user, id, s.id()));
                }
            }
            for s in &old.allowed_sets {
                if !new.allowed_sets.contains(s) {
                    out.push(set("domain_set_removed", user, id, s.id()));
                }
            }
            for s in &new.remote_servers {
                if !old.remote_servers.contains(s) {
                    out.push(server_record("server_changed", user, id, s));
                }
            }
            for s in &old.remote_servers {
                if !new
                    .remote_servers
                    .iter()
                    .any(|n| n.server_id == s.server_id)
                {
                    out.push(server_record("server_deleted", user, id, s));
                }
            }
        }
        out.into_iter().map(|r| r.tag("source", "file")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{ProjectsFile, change_state};

    #[test]
    fn decisions_outside_of_the_core_are_noticed() {
        let dir = tempfile::tempdir().unwrap();
        let (state, projects) = (dir.path().join("s.yaml"), dir.path().join("p.yaml"));
        change_state(&state, |s| {
            s.settings_backup.enabled = true;
            Ok(())
        })
        .unwrap();
        let mut outside = Outside::new(&state, &projects);
        assert!(outside.changes().is_empty());
        change_state(&state, |s| {
            s.settings_backup.enabled = false;
            s.github_account = Some(crate::github::GithubAccount {
                id: 7,
                login: "jan".into(),
                name: None,
            });
            Ok(())
        })
        .unwrap();
        let shown = |records: Vec<Record>| format!("{records:?}");
        let found = shown(outside.changes());
        assert!(
            found.contains("account_connected") && found.contains("settings_backup_turned_off")
        );
        assert!(!found.contains("jan"), "{found}");
        // The app writes the file itself, then the user edits it.
        let folder = dir.path().join("web");
        let allow = |name: &str| Permission::https(name).unwrap();
        let mut file = ProjectsFile::open(projects.clone());
        file.update(&folder, |c| c.allowed_domains.push(allow("a.example")))
            .unwrap();
        assert!(outside.changes().is_empty());
        let text = std::fs::read_to_string(&projects).unwrap();
        std::fs::write(&projects, text.replace("a.example", "b.example")).unwrap();
        let records = outside.changes();
        assert_eq!(records.len(), 2);
        let found = shown(records);
        for part in ["domain_allowed", "b.example", "domain_removed", "file"] {
            assert!(found.contains(part), "{part} in {found}");
        }
    }
}
