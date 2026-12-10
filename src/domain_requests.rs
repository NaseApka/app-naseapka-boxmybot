//! Agent's requests for a domain (spec features/network/domains.md §Žádost
//! agenta). Requests live only in memory; an app restart drops them.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::domains::DomainPattern;

/// How long one call waits for the user.
pub const WAIT: Duration = Duration::from_secs(45);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Allowed,
    Denied,
    /// Not decided yet; the agent should call again.
    Pending,
}

/// Full path of the project folder, so that a request never moves to a
/// project of the same name in another root.
type Key = (PathBuf, DomainPattern);

#[derive(Default)]
struct Request {
    decision: Option<bool>,
    /// Calls blocked on this request; each of them gets the decision.
    waiting: usize,
}

#[derive(Default)]
pub struct DomainRequests {
    entries: Mutex<BTreeMap<Key, Request>>,
    changed: Condvar,
}

impl DomainRequests {
    /// Joins or creates the request and waits for the decision. `on_new` runs
    /// once per request shown to the user (icon, notification).
    pub fn ask(
        &self,
        project: &Path,
        pattern: &DomainPattern,
        wait: Duration,
        on_new: impl FnOnce(),
    ) -> Answer {
        let key = (project.to_owned(), pattern.clone());
        let deadline = Instant::now() + wait;
        let mut entries = self.entries.lock().expect("requests lock");
        let is_new = !entries.contains_key(&key);
        entries.entry(key.clone()).or_default().waiting += 1;
        if is_new {
            on_new();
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
                .expect("requests lock")
                .0;
        }
    }

    /// The user's decision. `false` when there is no such open request.
    pub fn decide(&self, project: &Path, pattern: &DomainPattern, allowed: bool) -> bool {
        let mut entries = self.entries.lock().expect("requests lock");
        let key = (project.to_owned(), pattern.clone());
        match entries.get_mut(&key) {
            Some(request) if request.decision.is_none() => {
                request.decision = Some(allowed);
                self.changed.notify_all();
                true
            }
            _ => false,
        }
    }

    /// Requests waiting for the user.
    pub fn open(&self) -> Vec<(PathBuf, DomainPattern)> {
        self.entries
            .lock()
            .expect("requests lock")
            .iter()
            .filter(|(_, r)| r.decision.is_none())
            .map(|(key, _)| key.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn d() -> DomainPattern {
        DomainPattern::parse("example.com").unwrap()
    }

    #[test]
    fn one_question_for_joined_calls_and_all_get_the_answer() {
        let requests = Arc::new(DomainRequests::default());
        let asked = Arc::new(AtomicUsize::new(0));
        let calls: Vec<_> = (0..3)
            .map(|_| {
                let (r, a) = (requests.clone(), asked.clone());
                std::thread::spawn(move || {
                    r.ask(Path::new("web"), &d(), Duration::from_secs(20), || {
                        a.fetch_add(1, Ordering::SeqCst);
                    })
                })
            })
            .collect();
        let joined = || {
            let entries = requests.entries.lock().unwrap();
            entries.values().map(|r| r.waiting).sum::<usize>()
        };
        while joined() < 3 {
            std::thread::yield_now();
        }
        assert!(requests.decide(Path::new("web"), &d(), true));
        for call in calls {
            assert_eq!(call.join().unwrap(), Answer::Allowed);
        }
        assert_eq!(asked.load(Ordering::SeqCst), 1);
        assert!(requests.open().is_empty());
    }

    #[test]
    fn late_decision_is_delivered_once_then_asked_again() {
        let requests = DomainRequests::default();
        let mut asked = 0;
        let mut ask = || requests.ask(Path::new("web"), &d(), Duration::ZERO, || asked += 1);
        assert_eq!(ask(), Answer::Pending);
        assert_eq!(ask(), Answer::Pending);
        assert!(requests.decide(Path::new("web"), &d(), false));
        assert_eq!(ask(), Answer::Denied);
        assert_eq!(ask(), Answer::Pending);
        assert_eq!(asked, 2);
    }

    #[test]
    fn projects_are_separate() {
        let requests = DomainRequests::default();
        requests.ask(Path::new("a"), &d(), Duration::ZERO, || {});
        requests.ask(Path::new("b"), &d(), Duration::ZERO, || {});
        assert!(requests.decide(Path::new("a"), &d(), true));
        assert_eq!(requests.open(), [("b".into(), d())]);
        assert!(!requests.decide(Path::new("c"), &d(), true));
    }
}
