//! Agent's requests for a domain (spec features/network/domains.md §Žádost
//! agenta). Requests live only in memory; an app restart drops them. Only
//! the user in the window decides; no tool or file can.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::domains::Permission;
use crate::store::{self, Origin, ProjectsFile};

/// How long one call waits for the user.
pub const WAIT: Duration = Duration::from_secs(45);
/// Longest reason of the agent.
pub const REASON_LIMIT: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Allowed,
    Denied,
    /// Not decided yet; the agent should call again.
    Pending,
}

/// Full path of the project folder, so that a request never moves to a
/// project of the same name in another root.
type Key = (PathBuf, Permission);

struct Request {
    reason: String,
    decision: Option<bool>,
    /// Calls blocked on this request; each of them gets the decision.
    waiting: usize,
}

/// A request waiting for the user, as the window shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub folder: PathBuf,
    pub permission: Permission,
    /// Text of the agent, shown as its words, not the app's.
    pub reason: String,
}

/// What the user chose in the window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Choice {
    Allow,
    /// Allow the whole set with this id, which contains the address.
    AllowSet(String),
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    pub folder: PathBuf,
    pub permission: Permission,
    pub choice: Choice,
}

type Listener = Box<dyn Fn(Vec<View>) + Send + Sync>;

#[derive(Default)]
pub struct DomainRequests {
    entries: Mutex<BTreeMap<Key, Request>>,
    changed: Condvar,
    /// Told about every change of the open requests (window, icon).
    listener: Mutex<Option<Listener>>,
}

impl DomainRequests {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<Key, Request>> {
        self.entries.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn set_listener(&self, listener: impl Fn(Vec<View>) + Send + Sync + 'static) {
        *self.listener.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(listener));
        self.tell();
    }

    fn tell(&self) {
        // Read under the lock of the listener: the last call tells the newest.
        if let Some(listener) = &*self.listener.lock().unwrap_or_else(|e| e.into_inner()) {
            let open = self.open();
            listener(open);
        }
    }

    /// Joins or creates the request and waits for the decision.
    pub fn ask(
        &self,
        project: &Path,
        permission: &Permission,
        reason: &str,
        wait: Duration,
    ) -> Answer {
        let key = (project.to_owned(), permission.clone());
        let deadline = Instant::now() + wait;
        let mut entries = self.lock();
        let is_new = !entries.contains_key(&key);
        entries
            .entry(key.clone())
            .or_insert_with(|| Request {
                reason: reason.to_owned(),
                decision: None,
                waiting: 0,
            })
            .waiting += 1;
        if is_new {
            drop(entries);
            self.tell();
            entries = self.lock();
        }
        loop {
            let Some(request) = entries.get_mut(&key) else {
                return Answer::Pending; // cancelled with its project
            };
            let left = deadline.saturating_duration_since(Instant::now());
            if let Some(allowed) = request.decision {
                request.waiting -= 1;
                if request.waiting == 0 {
                    entries.remove(&key);
                }
                return if allowed {
                    Answer::Allowed
                } else {
                    Answer::Denied
                };
            }
            if left.is_zero() {
                request.waiting -= 1;
                return Answer::Pending;
            }
            entries = self
                .changed
                .wait_timeout(entries, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }

    /// The user's decision. `false` when there is no such open request.
    pub fn decide(&self, project: &Path, permission: &Permission, allowed: bool) -> bool {
        let decided = {
            let mut entries = self.lock();
            let key = (project.to_owned(), permission.clone());
            match entries.get_mut(&key) {
                Some(request) if request.decision.is_none() => {
                    request.decision = Some(allowed);
                    // Nobody waits now: the next call takes the decision.
                    self.changed.notify_all();
                    true
                }
                _ => false,
            }
        };
        if decided {
            self.tell();
        }
        decided
    }

    /// Carries out the user's choice: saves the permission, then answers.
    pub fn apply(&self, projects: &Path, state: &Path, decision: &Decision) -> Result<(), String> {
        let Decision {
            folder,
            permission,
            choice,
        } = decision;
        if !self
            .open()
            .iter()
            .any(|v| &v.folder == folder && &v.permission == permission)
        {
            return Err("the request is no longer open".to_owned());
        }
        let mut file = ProjectsFile::open(projects.to_owned());
        match choice {
            Choice::Deny => {}
            Choice::Allow => store::change_state(state, |s| {
                store::allow_domain(&mut file, s, folder, permission, Origin::Agent)
            })?,
            Choice::AllowSet(id) => {
                let contains = crate::domains::sets_with(permission.pattern().as_str())
                    .iter()
                    .any(|s| s.id == id);
                if !contains {
                    return Err(format!("set {id} does not contain the address"));
                }
                store::change_state(state, |s| store::allow_set(&mut file, s, folder, id))?;
            }
        }
        self.decide(folder, permission, *choice != Choice::Deny);
        Ok(())
    }

    /// Requests waiting for the user.
    pub fn open(&self) -> Vec<View> {
        self.lock()
            .iter()
            .filter(|(_, r)| r.decision.is_none())
            .map(|((folder, permission), r)| View {
                folder: folder.clone(),
                permission: permission.clone(),
                reason: r.reason.clone(),
            })
            .collect()
    }

    /// Denies everything open (`ui/R14`).
    pub fn deny_all(&self) {
        {
            let mut entries = self.lock();
            for request in entries.values_mut() {
                if request.decision.is_none() {
                    request.decision = Some(false);
                }
            }
            self.changed.notify_all();
        }
        self.tell();
    }

    /// Drops the requests of a deleted project.
    pub fn cancel_project(&self, project: &Path) {
        self.lock().retain(|(folder, _), _| folder != project);
        self.changed.notify_all();
        self.tell();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn d() -> Permission {
        Permission::https("example.com").unwrap()
    }

    #[test]
    fn one_question_for_joined_calls_and_all_get_the_answer() {
        let requests = Arc::new(DomainRequests::default());
        let told = Arc::new(AtomicUsize::new(0));
        let t = told.clone();
        requests.set_listener(move |open| {
            if !open.is_empty() {
                t.fetch_add(1, Ordering::SeqCst);
            }
        });
        let calls: Vec<_> = (0..3)
            .map(|_| {
                let r = requests.clone();
                std::thread::spawn(move || {
                    r.ask(Path::new("web"), &d(), "npm", Duration::from_secs(20))
                })
            })
            .collect();
        let joined = || requests.lock().values().map(|r| r.waiting).sum::<usize>();
        // The first call tells about the request after it joined.
        while joined() < 3 || told.load(Ordering::SeqCst) == 0 {
            std::thread::yield_now();
        }
        assert_eq!(requests.open()[0].reason, "npm");
        assert!(requests.decide(Path::new("web"), &d(), true));
        for call in calls {
            assert_eq!(call.join().unwrap(), Answer::Allowed);
        }
        assert_eq!(told.load(Ordering::SeqCst), 1, "one question");
        assert!(requests.open().is_empty());
    }

    #[test]
    fn late_decision_is_delivered_once_then_asked_again() {
        let requests = DomainRequests::default();
        let ask = || requests.ask(Path::new("web"), &d(), "x", Duration::ZERO);
        assert_eq!(ask(), Answer::Pending);
        assert_eq!(ask(), Answer::Pending);
        assert!(requests.decide(Path::new("web"), &d(), false));
        assert_eq!(ask(), Answer::Denied);
        assert_eq!(ask(), Answer::Pending);
        assert_eq!(requests.open().len(), 1);
    }

    #[test]
    fn projects_are_separate() {
        let requests = DomainRequests::default();
        requests.ask(Path::new("a"), &d(), "x", Duration::ZERO);
        requests.ask(Path::new("b"), &d(), "x", Duration::ZERO);
        assert!(requests.decide(Path::new("a"), &d(), true));
        let open = requests.open();
        assert_eq!((open.len(), open[0].folder.as_path()), (1, Path::new("b")));
        assert!(!requests.decide(Path::new("c"), &d(), true));
        requests.cancel_project(Path::new("b"));
        assert!(requests.open().is_empty());
    }

    #[test]
    fn allowing_saves_the_permission_as_the_agent_s() {
        let dir = tempfile::tempdir().unwrap();
        let (projects, state) = (
            dir.path().join("projects.yaml"),
            dir.path().join("state.yaml"),
        );
        let folder = dir.path().join("web");
        let requests = DomainRequests::default();
        let npm = Permission::https("registry.npmjs.org").unwrap();
        requests.ask(&folder, &d(), "x", Duration::ZERO);
        requests.ask(&folder, &npm, "x", Duration::ZERO);
        let decide = |permission: &Permission, choice| Decision {
            folder: folder.clone(),
            permission: permission.clone(),
            choice,
        };
        requests
            .apply(&projects, &state, &decide(&d(), Choice::Allow))
            .unwrap();
        assert!(
            requests
                .apply(&projects, &state, &decide(&d(), Choice::Allow))
                .is_err()
        );
        assert!(
            requests
                .apply(
                    &projects,
                    &state,
                    &decide(&npm, Choice::AllowSet("github".into()))
                )
                .is_err()
        );
        requests
            .apply(
                &projects,
                &state,
                &decide(&npm, Choice::AllowSet("npm".into())),
            )
            .unwrap();
        let config = ProjectsFile::open(projects).get(&folder);
        assert_eq!(config.allowed_domains, vec![d()]);
        assert_eq!(config.allowed_sets[0].id(), "npm");
        let saved = store::State::load(&state).unwrap();
        assert_eq!(
            saved.project(&folder).unwrap().agent_originated_domains,
            vec![d()]
        );
        assert!(!store::local_network_allowed(&saved, &folder, &d()));
    }
}
