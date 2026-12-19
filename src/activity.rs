//! Work on projects as the window shows it (spec ui.md §Stav práce na
//! projektu, ui/R13, entities.md §ProjectActivity). Only in the memory of
//! the core; it starts empty after a restart.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use serde::{Deserialize, Serialize};

use crate::agents::display_name;

/// An agent works on a project while its last request is this recent.
pub const WORKING_SECONDS: u64 = 5 * 60;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinuxState {
    #[default]
    Stopped,
    Starting,
    /// Only of a project: Linux runs without its user logged in.
    RunningUnused,
    Running,
}

impl LinuxState {
    pub fn text(self) -> String {
        use crate::i18n::tr;
        match self {
            Self::Running => tr("activity-linux-running"),
            Self::RunningUnused => tr("activity-linux-unused"),
            Self::Starting => tr("activity-linux-starting"),
            Self::Stopped => tr("activity-linux-stopped"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentOnProject {
    /// As the user sees it: conversations of one agent are one agent (U-38).
    pub agent: String,
    pub last_request_at: u64,
    /// Its connection is open and the user has not removed its access.
    pub connected: bool,
}

/// One project in the window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectActivity {
    pub folder: PathBuf,
    pub agents: Vec<AgentOnProject>,
    pub linux_state: LinuxState,
    pub background_command_count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub projects: Vec<ProjectActivity>,
    /// Open connections of connectors (`ui/R6`).
    pub connected_agents: usize,
    pub linux: LinuxState,
}

impl Snapshot {
    pub fn project(&self, folder: &Path) -> Option<&ProjectActivity> {
        self.projects.iter().find(|p| p.folder == folder)
    }
}

/// An open connection of an agent; the session holds it.
pub type Connection = Arc<Session>;

/// Writes the end of the connection into the records (`logging/R4`).
#[derive(Default)]
pub struct Session(Mutex<Option<(String, String)>>);

impl Session {
    fn known(&self) -> MutexGuard<'_, Option<(String, String)>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Both among operations and among decisions about security.
fn note(name: &'static str, client: &str, version: &str) {
    use crate::logbook::{Actor, Component, event, security};
    event(Component::Mcp, name).client(client, version).log();
    security(Component::Mcp, name, Actor::Agent)
        .client(client, version)
        .log();
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some((client, version)) = self.known().take() {
            note("agent_disconnected", &client, &version);
            crate::pulse::changed();
        }
    }
}

#[derive(Default)]
struct Seen {
    /// Agents of projects: when the last request came and whether the user
    /// has removed the access since.
    requests: BTreeMap<PathBuf, BTreeMap<String, (u64, bool)>>,
    connections: Vec<(Weak<Session>, String)>,
}

/// Requests of agents by project, and their connections.
#[derive(Clone, Default)]
pub struct Activity(Arc<Mutex<Seen>>);

impl Activity {
    fn lock(&self) -> MutexGuard<'_, Seen> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// An agent introduced itself on this connection.
    pub fn connected(&self, connection: &Connection, client: &str, version: &str) {
        let introduced = (client.to_owned(), version.to_owned());
        if connection.known().replace(introduced).is_none() {
            note("agent_connected", client, version);
        }
        let connection = Arc::downgrade(connection);
        let agent = display_name(client).to_owned();
        let mut seen = self.lock();
        seen.connections.retain(|(c, _)| c.strong_count() > 0);
        match seen
            .connections
            .iter_mut()
            .find(|(c, _)| c.ptr_eq(&connection))
        {
            Some(known) => known.1 = agent,
            None => seen.connections.push((connection, agent)),
        }
        crate::pulse::changed();
    }

    /// A request with a valid access to the project.
    pub fn record(&self, folder: &Path, client: &str, now: u64) {
        self.lock()
            .requests
            .entry(folder.to_owned())
            .or_default()
            .insert(display_name(client).to_owned(), (now, false));
        crate::pulse::changed();
    }

    /// The user removed the access of the agent: it no longer works on the
    /// project (U-39).
    pub fn revoked(&self, folder: &Path, agent: &str) {
        if let Some(seen) = self
            .lock()
            .requests
            .get_mut(folder)
            .and_then(|agents| agents.get_mut(agent))
        {
            seen.1 = true;
            crate::pulse::changed();
        }
    }

    /// Agents seen on projects since the start of the core.
    pub fn agents(&self) -> BTreeMap<PathBuf, Vec<AgentOnProject>> {
        let seen = self.lock();
        let open = |agent: &String| {
            seen.connections
                .iter()
                .any(|(c, a)| a == agent && c.strong_count() > 0)
        };
        let agents = |all: &BTreeMap<String, (u64, bool)>| {
            all.iter()
                .map(|(agent, (at, revoked))| AgentOnProject {
                    agent: agent.clone(),
                    last_request_at: *at,
                    connected: !revoked && open(agent),
                })
                .collect()
        };
        seen.requests
            .iter()
            .map(|(folder, all)| (folder.clone(), agents(all)))
            .collect()
    }
}

impl Snapshot {
    /// Background commands of agents run, e.g. a web server.
    pub fn commands_run(&self) -> bool {
        self.projects.iter().any(|p| p.background_command_count > 0)
    }
}

/// Builds what the window shows from requests, Linux and commands.
pub fn snapshot(
    mut agents: BTreeMap<PathBuf, Vec<AgentOnProject>>,
    linux: LinuxState,
    logged_in: &[PathBuf],
    background: &[PathBuf],
    connected_agents: usize,
) -> Snapshot {
    let mut folders: Vec<PathBuf> = agents.keys().cloned().collect();
    for f in logged_in.iter().chain(background) {
        if !folders.contains(f) {
            folders.push(f.clone());
        }
    }
    let projects = folders
        .into_iter()
        .map(|folder| {
            let agents = agents.remove(&folder).unwrap_or_default();
            let linux_state = match linux {
                LinuxState::Running if !logged_in.contains(&folder) => LinuxState::RunningUnused,
                other => other,
            };
            ProjectActivity {
                background_command_count: background.iter().filter(|f| **f == folder).count(),
                folder,
                agents,
                linux_state,
            }
        })
        .collect();
    Snapshot {
        projects,
        connected_agents,
        linux,
    }
}

/// "Pracuje Claude", or "naposledy před …".
pub fn is_working(agent: &AgentOnProject, now: u64) -> bool {
    agent.connected && now.saturating_sub(agent.last_request_at) < WORKING_SECONDS
}

/// When the first agent stops counting as working without another event.
pub fn next_change(snapshot: &Snapshot, now: u64) -> Option<std::time::Duration> {
    let agents = snapshot.projects.iter().flat_map(|p| &p.agents);
    agents
        .filter(|a| is_working(a, now))
        .map(|a| (a.last_request_at + WORKING_SECONDS).saturating_sub(now))
        .min()
        .map(|seconds| std::time::Duration::from_secs(seconds.max(1)))
}

/// The state of Linux in the window; `stopped` by Zastavit práci (`ui/R14`).
pub fn linux_text(state: LinuxState, stopped: bool) -> String {
    if stopped && state == LinuxState::Stopped {
        crate::i18n::tr("activity-linux-work-stopped")
    } else {
        state.text()
    }
}

/// Lines for the row of a project and the head of its detail; the same in
/// both modes of the window (`ui/R13`). Nobody works once the user `stopped`
/// the work (U-51).
pub fn lines(snapshot: &Snapshot, folder: &Path, now: u64, stopped: bool) -> Vec<String> {
    use crate::i18n::{tr, tr_args};
    let activity = snapshot.project(folder);
    let mut out = Vec::new();
    let agents = activity.map(|a| a.agents.as_slice()).unwrap_or_default();
    if agents.is_empty() {
        out.push(tr("activity-idle"));
    }
    for agent in agents {
        let client = agent.agent.clone();
        out.push(if !stopped && is_working(agent, now) {
            tr_args("activity-working", &[("client", client.into())])
        } else {
            tr_args(
                "activity-last",
                &[
                    ("client", client.into()),
                    (
                        "ago",
                        crate::project_access::ago(agent.last_request_at, now).into(),
                    ),
                ],
            )
        });
    }
    // A project nobody worked on yet has no activity; its state never
    // contradicts the one of Linux elsewhere in the window.
    let linux = activity.map_or(
        match snapshot.linux {
            LinuxState::Running => LinuxState::RunningUnused,
            other => other,
        },
        |a| a.linux_state,
    );
    out.push(linux_text(linux, stopped));
    if let Some(count) = activity
        .map(|a| a.background_command_count)
        .filter(|c| *c > 0)
    {
        out.push(tr_args("activity-background", &[("count", count.into())]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_has_agents_linux_and_commands() {
        let a = Activity::default();
        let web = PathBuf::from("/r/web");
        a.record(&web, "claude-ai", 1000);
        a.record(&web, "codex", 1100);
        let claude = Connection::default();
        a.connected(&claude, "claude-ai", "1");
        let api = PathBuf::from("/r/api");
        let s = snapshot(
            a.agents(),
            LinuxState::Running,
            std::slice::from_ref(&web),
            &[web.clone(), web.clone(), api.clone()],
            2,
        );
        let w = s.project(&web).unwrap();
        assert_eq!(w.agents.len(), 2);
        assert_eq!(w.linux_state, LinuxState::Running);
        assert_eq!(w.background_command_count, 2);
        // Linux runs, but the user of api is not logged in.
        assert_eq!(
            s.project(&api).unwrap().linux_state,
            LinuxState::RunningUnused
        );
        // Neither for a project without any activity (ui.md criterion 10).
        let unused = LinuxState::RunningUnused.text();
        for folder in [&api, &PathBuf::from("/r/new")] {
            assert!(lines(&s, folder, 2000, false).contains(&unused));
        }
        let off = Snapshot::default();
        assert!(lines(&off, &web, 2000, false).contains(&LinuxState::Stopped.text()));
        // U-51: after Zastavit práci nobody works and Linux waits for
        // Pokračovat, not for an agent.
        let said = lines(&s, &web, 1101, false);
        assert!(said.contains(&crate::i18n::tr_args(
            "activity-working",
            &[("client", "Claude".into())]
        )));
        let mut off = s.clone();
        off.projects[0].linux_state = LinuxState::Stopped;
        let said = lines(&off, &web, 1101, true).join("\n");
        assert!(!said.contains("Pracuje"), "{said}");
        assert!(said.contains(&linux_text(LinuxState::Stopped, true)));
        assert!(!said.contains(&LinuxState::Stopped.text()));
        let left = next_change(&s, 1000 + WORKING_SECONDS - 7).unwrap();
        assert_eq!(left.as_secs(), 7);
        assert!(is_working(&w.agents[0], 1000 + WORKING_SECONDS - 1));
        assert!(!is_working(&w.agents[0], 1000 + WORKING_SECONDS));
    }

    #[test]
    fn agent_is_listed_once_and_works_only_connected_and_allowed() {
        let a = Activity::default();
        let web = PathBuf::from("/r/web");
        // The chat and the Code tab of Claude Desktop are one agent (U-38).
        let (chat, code) = (Connection::default(), Connection::default());
        a.connected(&chat, "claude-ai", "1");
        a.connected(&code, "local-agent-mode-boxmybot", "1");
        let shown = |a: &Activity| {
            let s = snapshot(a.agents(), LinuxState::Stopped, &[], &[], 0);
            let mut shown = lines(&s, &web, 1010, false);
            shown.pop(); // Linux
            shown
        };
        a.record(&web, "claude-ai", 1000);
        a.record(&web, "local-agent-mode-boxmybot", 1005);
        let working = crate::i18n::tr_args("activity-working", &[("client", "Claude".into())]);
        assert_eq!(shown(&a), [working.as_str()]);
        // U-39: removed access, then a new one.
        a.revoked(&web, "Claude");
        assert!(shown(&a).len() == 1 && shown(&a)[0] != working);
        a.record(&web, "claude-ai", 1006);
        assert_eq!(shown(&a), [working.as_str()]);
        // U-39: all its connections ended.
        drop(chat);
        assert_eq!(shown(&a), [working.as_str()]);
        drop(code);
        assert!(shown(&a).len() == 1 && shown(&a)[0] != working);
    }
}
