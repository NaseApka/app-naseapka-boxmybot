//! Agent's requests for a project (spec features/mcp/project-access.md §Žádost
//! o projekt). Requests live only in memory; only the user in the window
//! decides. An allowed request gives the waiting calls the token.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// How long one call waits for the user.
pub const WAIT: Duration = Duration::from_secs(60);
/// After a denial the same client's request for the project is refused
/// without asking for this long.
pub const DENIED_QUIET: Duration = Duration::from_secs(600);
/// Longest reason of the agent.
pub const REASON_LIMIT: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Granted(String),
    Denied,
    /// Not decided yet; the agent calls again with the same arguments.
    Pending(u64),
}

/// Client and the full path of the project folder.
type Key = (String, PathBuf);

struct Request {
    id: u64,
    create: bool,
    template: Option<String>,
    template_label: Option<String>,
    reason: String,
    /// `Some(Some(token))` allowed, `Some(None)` denied.
    decision: Option<Option<String>>,
    waiting: usize,
}

/// A request waiting for the user, as the window shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub id: u64,
    pub client: String,
    pub folder: PathBuf,
    pub create: bool,
    /// Id of the template; the project is made from it (U-69).
    pub template: Option<String>,
    /// Name and version of the template, as the window shows it (U-67).
    #[serde(default)]
    pub template_label: Option<String>,
    /// Text of the agent, shown as its words.
    pub reason: String,
}

/// The sentence of the request, the same in the window and the notice
/// (U-41, U-67).
pub fn title(client: &str, project: &str, create: bool, template: Option<&str>) -> String {
    use crate::i18n::tr_args;
    let client = crate::agents::display_name(client);
    let project = project.to_owned();
    match (create, template) {
        (true, Some(template)) => tr_args(
            "project-request-create-template",
            &[
                ("client", client.into()),
                ("project", project.into()),
                ("template", template.to_owned().into()),
            ],
        ),
        (true, None) => tr_args(
            "project-request-create",
            &[("client", client.into()), ("project", project.into())],
        ),
        (false, _) => tr_args(
            "project-request-open",
            &[("client", client.into()), ("project", project.into())],
        ),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    pub id: u64,
    pub allow: bool,
}

type Listener = Box<dyn Fn(Vec<View>) + Send + Sync>;

#[derive(Default)]
struct Entries {
    open: BTreeMap<Key, Request>,
    denied: BTreeMap<Key, Instant>,
    next_id: u64,
}

#[derive(Default)]
pub struct ProjectRequests {
    entries: Mutex<Entries>,
    changed: Condvar,
    listener: Mutex<Option<Listener>>,
}

impl ProjectRequests {
    fn lock(&self) -> MutexGuard<'_, Entries> {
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
    #[allow(clippy::too_many_arguments)]
    pub fn ask(
        &self,
        client: &str,
        folder: &Path,
        create: bool,
        template: Option<&str>,
        template_label: Option<&str>,
        reason: &str,
        wait: Duration,
    ) -> Answer {
        let key = (client.to_owned(), folder.to_owned());
        let deadline = Instant::now() + wait;
        let mut entries = self.lock();
        entries.denied.retain(|_, at| at.elapsed() < DENIED_QUIET);
        if entries.denied.contains_key(&key) && !entries.open.contains_key(&key) {
            return Answer::Denied;
        }
        let is_new = !entries.open.contains_key(&key);
        if is_new {
            entries.next_id += 1;
            let id = entries.next_id;
            entries.open.insert(
                key.clone(),
                Request {
                    id,
                    create,
                    template: template.map(str::to_owned),
                    template_label: template_label.map(str::to_owned),
                    reason: reason.to_owned(),
                    decision: None,
                    waiting: 0,
                },
            );
        }
        entries.open.get_mut(&key).expect("just inserted").waiting += 1;
        if is_new {
            drop(entries);
            self.tell();
            entries = self.lock();
        }
        loop {
            let Some(request) = entries.open.get_mut(&key) else {
                return Answer::Denied; // cancelled with its project
            };
            if let Some(decision) = &request.decision {
                let answer = match decision {
                    Some(token) => Answer::Granted(token.clone()),
                    None => Answer::Denied,
                };
                request.waiting -= 1;
                if request.waiting == 0 {
                    entries.open.remove(&key);
                }
                return answer;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                request.waiting -= 1;
                return Answer::Pending(request.id);
            }
            entries = self
                .changed
                .wait_timeout(entries, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }

    /// The open request with this id.
    pub fn find(&self, id: u64) -> Option<View> {
        self.open().into_iter().find(|v| v.id == id)
    }

    /// Records the user's decision; `token` when allowed. A decision nobody
    /// waits for stays for the next call of the agent. `false` when there is
    /// no such open request.
    pub fn decide(&self, id: u64, token: Option<String>) -> bool {
        let decided = {
            let mut entries = self.lock();
            let entries = &mut *entries;
            let found = entries
                .open
                .iter_mut()
                .find(|(_, r)| r.id == id && r.decision.is_none());
            match found {
                Some((key, request)) => {
                    if token.is_none() {
                        entries.denied.insert(key.clone(), Instant::now());
                    }
                    request.decision = Some(token);
                    self.changed.notify_all();
                    true
                }
                None => false,
            }
        };
        if decided {
            self.tell();
        }
        decided
    }

    /// Requests waiting for the user.
    pub fn open(&self) -> Vec<View> {
        self.lock()
            .open
            .iter()
            .filter(|(_, r)| r.decision.is_none())
            .map(|((client, folder), r)| View {
                id: r.id,
                client: client.clone(),
                folder: folder.clone(),
                create: r.create,
                template: r.template.clone(),
                template_label: r.template_label.clone(),
                reason: r.reason.clone(),
            })
            .collect()
    }

    /// Denies everything open, without the quiet period (`ui/R14`).
    pub fn deny_all(&self) {
        {
            let mut entries = self.lock();
            for request in entries.open.values_mut() {
                if request.decision.is_none() {
                    request.decision = Some(None);
                }
            }
            self.changed.notify_all();
        }
        self.tell();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn folder() -> PathBuf {
        PathBuf::from("/root/web")
    }

    #[test]
    fn undecided_request_is_pending_and_the_next_call_joins_it() {
        let requests = ProjectRequests::default();
        let wait = Duration::from_millis(10);
        let first = requests.ask("claude", &folder(), false, None, None, "why", wait);
        let Answer::Pending(id) = first else {
            panic!("{first:?}")
        };
        assert_eq!(requests.open().len(), 1);
        let again = requests.ask("claude", &folder(), false, None, None, "why", wait);
        assert_eq!(again, Answer::Pending(id));
        assert_eq!(requests.open().len(), 1);
    }

    /// U-69: the project is made from the id, the window shows the name.
    #[test]
    fn request_keeps_the_id_and_the_name_of_the_template() {
        let requests = ProjectRequests::default();
        requests.ask(
            "claude",
            &folder(),
            true,
            Some("web-v-pythonu"),
            Some("Jednoduchý web v Pythonu 1.1.0"),
            "",
            Duration::ZERO,
        );
        let open = requests.open();
        assert_eq!(open[0].template.as_deref(), Some("web-v-pythonu"));
        assert_eq!(
            open[0].template_label.as_deref(),
            Some("Jednoduchý web v Pythonu 1.1.0")
        );
    }

    #[test]
    fn allowed_request_gives_the_waiting_call_the_token() {
        let requests = Arc::new(ProjectRequests::default());
        let r = requests.clone();
        let waiting = std::thread::spawn(move || {
            r.ask(
                "claude",
                &folder(),
                false,
                None,
                None,
                "",
                Duration::from_secs(10),
            )
        });
        while requests.open().is_empty() {
            std::thread::sleep(Duration::from_millis(5));
        }
        let id = requests.open()[0].id;
        assert!(requests.decide(id, Some("bmb_x".into())));
        assert_eq!(waiting.join().unwrap(), Answer::Granted("bmb_x".into()));
        assert!(requests.open().is_empty());
    }

    #[test]
    fn decision_without_a_waiting_call_is_kept_for_the_next_one() {
        let requests = ProjectRequests::default();
        let wait = Duration::from_millis(5);
        let Answer::Pending(id) = requests.ask("c", &folder(), false, None, None, "", wait) else {
            panic!()
        };
        requests.decide(id, Some("bmb_y".into()));
        assert_eq!(
            requests.ask("c", &folder(), false, None, None, "", wait),
            Answer::Granted("bmb_y".into())
        );
    }

    #[test]
    fn denied_project_is_refused_without_asking_for_a_while() {
        let requests = ProjectRequests::default();
        let wait = Duration::from_millis(5);
        let Answer::Pending(id) = requests.ask("c", &folder(), false, None, None, "", wait) else {
            panic!()
        };
        requests.decide(id, None);
        assert_eq!(
            requests.ask("c", &folder(), false, None, None, "", wait),
            Answer::Denied
        );
        assert_eq!(
            requests.ask("c", &folder(), false, None, None, "", wait),
            Answer::Denied
        );
        assert!(requests.open().is_empty());
        // Another client still asks.
        assert!(matches!(
            requests.ask("codex", &folder(), false, None, None, "", wait),
            Answer::Pending(_)
        ));
    }
}
