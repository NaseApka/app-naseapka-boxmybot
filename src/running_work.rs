//! What agents do right now and Zastavit práci interrupts (spec ui.md
//! §Zastavit práci, `ui/R14`): commands in the foreground, transfers to
//! remote servers and pushes to GitHub. Background commands are known to
//! `linux`.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use tokio::sync::watch;

use crate::project_access::{Interrupted, InterruptedKind};

/// How much of a transfer is done.
#[derive(Clone, Default)]
pub struct Progress(Arc<(AtomicU64, AtomicU64)>);

impl Progress {
    pub fn file(&self, bytes: usize) {
        self.0.0.fetch_add(1, Ordering::Relaxed);
        self.bytes(bytes);
    }

    /// Files and bytes.
    pub fn done(&self) -> (u64, u64) {
        let (files, bytes) = &*self.0;
        (files.load(Ordering::Relaxed), bytes.load(Ordering::Relaxed))
    }

    pub fn bytes(&self, bytes: usize) {
        self.0.1.fetch_add(bytes as u64, Ordering::Relaxed);
    }
}

struct Item {
    folder: PathBuf,
    kind: InterruptedKind,
    text: String,
    started: Instant,
    progress: Progress,
}

#[derive(Default)]
struct Inner {
    items: Mutex<BTreeMap<u64, Item>>,
    next: AtomicU64,
    /// Requests of agents working in projects now, for records of blocked
    /// connections (`logging/R1`).
    requests: Mutex<BTreeMap<u64, (PathBuf, String)>>,
    /// Number of presses of Zastavit práci.
    stops: watch::Sender<u64>,
}

#[derive(Clone, Default)]
pub struct Work(Arc<Inner>);

impl Work {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<u64, Item>> {
        self.0.items.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Runs until the returned job is dropped. `text` is the command or the
    /// target of the transfer.
    pub fn start(&self, folder: &Path, kind: InterruptedKind, text: &str) -> Job {
        let stops = self.0.stops.subscribe();
        let at_start = *stops.borrow();
        let id = self.0.next.fetch_add(1, Ordering::Relaxed);
        let progress = Progress::default();
        let item = Item {
            folder: folder.to_owned(),
            kind,
            text: text.to_owned(),
            started: Instant::now(),
            progress: progress.clone(),
        };
        self.lock().insert(id, item);
        Job {
            work: self.clone(),
            id,
            stops,
            at_start,
            progress,
        }
    }

    /// Until the returned guard is dropped, what happens in the project may
    /// belong to this request.
    pub fn attribute(&self, folder: &Path, request: Option<String>) -> Attributed {
        let id = self.0.next.fetch_add(1, Ordering::Relaxed);
        if let Some(request) = request {
            let mut requests = self.0.requests.lock().unwrap_or_else(|e| e.into_inner());
            requests.insert(id, (folder.to_owned(), request));
        }
        Attributed {
            work: self.clone(),
            id,
        }
    }

    pub fn requests(&self, folder: &Path) -> Vec<String> {
        let requests = self.0.requests.lock().unwrap_or_else(|e| e.into_inner());
        let of_folder = requests.values().filter(|(f, _)| f == folder);
        of_folder.map(|(_, request)| request.clone()).collect()
    }

    /// What runs now, for the window.
    pub fn running(&self) -> Vec<Interrupted> {
        let items = self.lock();
        let shown = items.values().map(|i| Interrupted {
            kind: i.kind,
            files: i.progress.0.0.load(Ordering::Relaxed),
            bytes: i.progress.0.1.load(Ordering::Relaxed),
            ..Interrupted::command(&i.folder, &i.text, i.started.elapsed())
        });
        shown.collect()
    }

    /// Texts of what runs now in the project (`projects/R19`).
    pub fn running_in(&self, folder: &Path) -> Vec<String> {
        let items = self.lock();
        let of_folder = items.values().filter(|i| i.folder == folder);
        of_folder.map(|i| i.text.clone()).collect()
    }

    /// Ends everything that runs; work started later is not affected.
    pub fn stop_all(&self) {
        self.0.stops.send_modify(|n| *n += 1);
    }
}

pub struct Attributed {
    work: Work,
    id: u64,
}

impl Drop for Attributed {
    fn drop(&mut self) {
        let mut requests = self
            .work
            .0
            .requests
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        requests.remove(&self.id);
    }
}

pub struct Job {
    work: Work,
    id: u64,
    stops: watch::Receiver<u64>,
    at_start: u64,
    pub progress: Progress,
}

impl Job {
    pub fn is_stopped(&self) -> bool {
        *self.stops.borrow() != self.at_start
    }

    /// Waits until the user stops the work.
    pub async fn stopped(&self) {
        let mut stops = self.stops.clone();
        // The sender lives at least as long as `self.work`.
        let _ = stops.wait_for(|n| *n != self.at_start).await;
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.work.lock().remove(&self.id);
    }
}

/// A reader that fails once `stopped` says so: ends a blocking transfer.
pub struct Stoppable<R, F, G> {
    pub inner: R,
    pub stopped: F,
    /// Told the number of bytes read.
    pub read: G,
}

impl<R: Read, F: Fn() -> bool, G: Fn(usize)> Read for Stoppable<R, F, G> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if (self.stopped)() {
            return Err(std::io::Error::other("stopped by the user"));
        }
        let n = self.inner.read(buf)?;
        (self.read)(n);
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn stop_ends_what_runs_and_tells_how_far_it_was() {
        let work = Work::default();
        let folder = Path::new("projekty").join("web");
        let job = work.start(&folder, InterruptedKind::Transfer, "hosting: /www");
        job.progress.file(10);
        job.progress.file(5);
        drop(work.start(&folder, InterruptedKind::Command, "finished"));
        let running = work.running();
        assert_eq!(running.len(), 1);
        assert_eq!(running[0].project, "web");
        assert_eq!((running[0].files, running[0].bytes), (2, 15));
        assert!(!job.is_stopped());
        let mut reader = Stoppable {
            inner: std::io::repeat(1),
            stopped: || job.is_stopped(),
            read: |_| {},
        };
        let mut buf = [0; 4];
        assert_eq!(reader.read(&mut buf).unwrap(), 4);
        work.stop_all();
        job.stopped().await;
        assert!(reader.read(&mut buf).is_err());
        // After Pokračovat new work runs.
        assert!(!work.start(&folder, InterruptedKind::Push, "x").is_stopped());
        drop(job);
        assert!(work.running().is_empty());
    }
}
