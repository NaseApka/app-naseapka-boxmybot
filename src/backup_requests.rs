//! Requests of agents to turn on the backup of a project with its own git;
//! only the user turns it on (spec features/github/backup.md §Projekt
//! s vlastním gitem, `github/R10`). Like a request for a domain: the icon
//! and a notice, the agent waits at most [`WAIT`], then gets `pending`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How long an agent waits for the user.
pub const WAIT: Duration = Duration::from_secs(45);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Enabled,
    Denied,
    Pending,
}

type Listener = Box<dyn Fn(Vec<PathBuf>) + Send + Sync>;

#[derive(Default)]
struct Entry {
    /// `Some` once the user decided; kept until the waiting agents read it.
    decision: Option<bool>,
    waiting: u32,
}

#[derive(Default)]
pub struct BackupRequests {
    entries: Mutex<BTreeMap<PathBuf, Entry>>,
    changed: Condvar,
    listener: Mutex<Option<Listener>>,
}

impl BackupRequests {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<PathBuf, Entry>> {
        self.entries.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Told every change of the open requests (window, icon).
    pub fn set_listener(&self, listener: impl Fn(Vec<PathBuf>) + Send + Sync + 'static) {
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

    /// Projects waiting for the user.
    pub fn open(&self) -> Vec<PathBuf> {
        self.lock()
            .iter()
            .filter(|(_, e)| e.decision.is_none())
            .map(|(f, _)| f.clone())
            .collect()
    }

    /// Joins or opens the request of the project and waits for the user.
    pub fn ask(&self, project: &Path, wait: Duration) -> Answer {
        let deadline = Instant::now() + wait;
        let mut entries = self.lock();
        let is_new = !entries.get(project).is_some_and(|e| e.decision.is_none());
        let entry = entries.entry(project.to_owned()).or_default();
        if entry.decision.is_some() && entry.waiting == 0 {
            // An old decision no one read: a new request.
            entry.decision = None;
        }
        entry.waiting += 1;
        if is_new {
            drop(entries);
            self.tell();
            entries = self.lock();
        }
        loop {
            let Some(entry) = entries.get_mut(project) else {
                return Answer::Pending;
            };
            if let Some(enabled) = entry.decision {
                entry.waiting -= 1;
                if entry.waiting == 0 {
                    entries.remove(project);
                }
                return if enabled {
                    Answer::Enabled
                } else {
                    Answer::Denied
                };
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                entry.waiting -= 1;
                return Answer::Pending;
            }
            entries = self
                .changed
                .wait_timeout(entries, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }

    /// The user turned the backup on (`true`) or refused it; nothing when no
    /// request is open.
    pub fn decide(&self, project: &Path, enabled: bool) {
        {
            let mut entries = self.lock();
            match entries.get_mut(project) {
                Some(entry) if entry.waiting == 0 => {
                    entries.remove(project);
                }
                Some(entry) => entry.decision = Some(enabled),
                None => return,
            }
        }
        self.changed.notify_all();
        self.tell();
    }

    /// Refuses everything open (`ui/R14`).
    pub fn deny_all(&self) {
        for project in self.open() {
            self.decide(&project, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn agent_waits_for_the_user_then_gets_pending() {
        let requests = Arc::new(BackupRequests::default());
        let told = Arc::new(Mutex::new(Vec::new()));
        let seen = told.clone();
        requests.set_listener(move |open| seen.lock().unwrap().push(open.len()));
        let folder = Path::new("/p/web");
        assert_eq!(
            requests.ask(folder, Duration::from_millis(20)),
            Answer::Pending
        );
        assert_eq!(requests.open(), vec![folder.to_owned()], "stays open");

        let (r, f) = (requests.clone(), folder.to_owned());
        let agent = std::thread::spawn(move || r.ask(&f, Duration::from_secs(5)));
        std::thread::sleep(Duration::from_millis(50));
        requests.decide(folder, true);
        assert_eq!(agent.join().unwrap(), Answer::Enabled);
        assert!(requests.open().is_empty());

        let (r, f) = (requests.clone(), folder.to_owned());
        let agent = std::thread::spawn(move || r.ask(&f, Duration::from_secs(5)));
        std::thread::sleep(Duration::from_millis(50));
        requests.decide(folder, false);
        assert_eq!(agent.join().unwrap(), Answer::Denied);
        assert_eq!(*told.lock().unwrap().last().unwrap(), 0);
    }

    #[test]
    fn deciding_without_a_waiting_agent_closes_the_request() {
        let requests = BackupRequests::default();
        let folder = Path::new("/p/web");
        requests.ask(folder, Duration::ZERO);
        requests.decide(folder, false);
        assert!(requests.open().is_empty());
        requests.decide(folder, true);
        assert!(requests.open().is_empty());
    }
}
