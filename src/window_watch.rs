//! Draws the window again only when what it shows has changed (spec
//! runtime.md §Zátěž v klidu). The window reads files
//! of the app by itself; the system tells when they change. A frame without a
//! graphics card takes a lot of it.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use eframe::egui;

use crate::file_watch::FileWatch;

const TOGETHER: Duration = Duration::from_millis(100);
/// Times such as "před 5 min" go on without any change.
const MINUTE: Duration = Duration::from_secs(60);

/// Folders the window shows now, next to the files of the app.
static FOLDERS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static WAKE: OnceLock<Sender<()>> = OnceLock::new();
static CHANGES: AtomicU64 = AtomicU64::new(0);

fn folders() -> MutexGuard<'static, Vec<PathBuf>> {
    // The list is replaced whole, a panic elsewhere cannot leave it broken.
    FOLDERS.lock().unwrap_or_else(|e| e.into_inner())
}

/// What the window shows besides the files of the app.
pub fn show(wanted: Vec<PathBuf>) {
    let mut folders = folders();
    if *folders != wanted {
        *folders = wanted;
        if let Some(wake) = WAKE.get() {
            let _ = wake.send(());
        }
    }
}

/// When something was read, and whether it is to be read again.
#[derive(Debug, Clone, Copy)]
pub struct Reading {
    at: Instant,
    changes: u64,
}

impl Reading {
    pub fn now() -> Self {
        Self {
            at: Instant::now(),
            changes: CHANGES.load(Ordering::Relaxed),
        }
    }

    /// After a change, or in a frame drawn for another reason later than
    /// `limit`.
    pub fn is_old(&self, limit: Duration) -> bool {
        self.at.elapsed() >= limit || self.changes != CHANGES.load(Ordering::Relaxed)
    }
}

type Stamp = Option<(u64, Option<SystemTime>)>;

fn stamp(path: &Path) -> Stamp {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.len(), meta.modified().ok()))
}

fn look(files: &[PathBuf]) -> Vec<(PathBuf, Stamp)> {
    let mut paths = files.to_vec();
    for folder in folders().iter() {
        // A project gets its `.git` (`github/R10`).
        paths.push(folder.join(".git"));
        paths.push(folder.clone());
    }
    paths
        .into_iter()
        .map(|path| {
            let stamp = stamp(&path);
            (path, stamp)
        })
        .collect()
}

/// Files of the app the window reads.
fn files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    files.extend(crate::store::state_path());
    files.extend(crate::store::projects_path());
    if let Some(data) = crate::linux_sizes::linux_data() {
        files.push(crate::linux_sizes::Sizes::path(&data));
    }
    if let Ok(dir) = crate::paths::dir(crate::paths::Kind::LocalData) {
        files.push(dir.join("templates"));
    }
    files
}

/// Watches until the window ends with its process.
pub fn start(ctx: &egui::Context) {
    let ctx = ctx.clone();
    let (send, told) = std::sync::mpsc::channel();
    let _ = WAKE.set(send.clone());
    std::thread::spawn(move || {
        let files = files();
        let mut shown = folders().clone();
        let mut watch = watch(&files, &shown, &send);
        let mut before = look(&files);
        while told.recv().is_ok() {
            // One change makes several events.
            std::thread::sleep(TOGETHER);
            while told.try_recv().is_ok() {}
            let wanted = folders().clone();
            if wanted != shown {
                shown = wanted;
                drop(watch);
                watch = self::watch(&files, &shown, &send);
            }
            let now = look(&files);
            if now != before {
                before = now;
                CHANGES.fetch_add(1, Ordering::Relaxed);
                ctx.request_repaint();
            }
        }
    });
}

fn watch(files: &[PathBuf], folders: &[PathBuf], told: &Sender<()>) -> FileWatch {
    let told = told.clone();
    FileWatch::new(&[files, folders].concat(), move || {
        let _ = told.send(());
    })
}

/// The next frame when nothing changes: for the times on the screen, sooner
/// when an agent stops counting as working meanwhile.
pub fn draw_again(ctx: &egui::Context, sooner: Option<Duration>) {
    // Nobody sees a minimized window; showing it draws it.
    if ctx.input(|i| i.viewport().minimized) == Some(true) {
        return;
    }
    ctx.request_repaint_after(sooner.map_or(MINUTE, |s| s.min(MINUTE)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_of_files_and_folders_are_seen() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("state.yaml");
        let files = [file.clone()];
        let before = look(&files);
        assert_eq!(before, look(&files));
        std::fs::write(&file, "a").unwrap();
        let written = look(&files);
        assert_ne!(before, written);
        std::fs::write(&file, "ab").unwrap();
        assert_ne!(written, look(&files));
    }

    #[test]
    fn a_reading_gets_old_by_time() {
        let reading = Reading::now();
        assert!(reading.is_old(Duration::ZERO));
        assert!(!Reading::now().is_old(Duration::from_secs(600)));
    }
}
