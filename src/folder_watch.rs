//! Changes made on the computer are told to programs in Linux (spec
//! features/projects/files.md §Změny provedené na počítači, `projects/R12`).
//! `sshfs` passes no events, so the core watches the folder and touches the
//! changed files in Linux. [`Known`] holds how the folder looked last: what
//! Linux itself has changed is already there and is not told back.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use notify::{Event, RecursiveMode, Watcher};
use tokio::sync::mpsc;

/// A burst of events (saving a file makes several) is handled at once.
const QUIET: Duration = Duration::from_millis(100);
const AT_MOST: Duration = Duration::from_millis(300);
/// Limits of one command line.
const FILES: usize = 400;
const BYTES: usize = 60_000;

/// What tells a change of a file; a folder changes only by its files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stamp {
    Folder,
    File(u64, Option<SystemTime>),
}

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    Some(if meta.is_dir() {
        Stamp::Folder
    } else {
        Stamp::File(meta.len(), meta.modified().ok())
    })
}

/// What programs in Linux should hear of. Paths are relative to the project,
/// with `/`; the project folder itself is empty.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// Existing files with another content.
    pub files: BTreeSet<String>,
    /// Folders where something appeared or disappeared.
    pub folders: BTreeSet<String>,
}

impl Changes {
    fn is_empty(&self) -> bool {
        self.files.is_empty() && self.folders.is_empty()
    }
}

#[derive(Default)]
struct State {
    seen: HashMap<String, Stamp>,
    /// Files Linux has open for writing, with the number of handles.
    writing: HashMap<String, usize>,
}

pub struct Known {
    root: std::path::PathBuf,
    project_id: Option<String>,
    state: Mutex<State>,
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(parent, _)| parent)
}

fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

impl Known {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
            project_id: None,
            state: Mutex::default(),
        }
    }

    /// The project for the records of refused attempts.
    pub fn of_project(mut self, project_id: Option<String>) -> Self {
        self.project_id = project_id;
        self
    }

    pub fn project_id(&self) -> Option<&str> {
        self.project_id.as_deref()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Linux opens the file for writing: until [`Known::written`] its events
    /// are its own.
    pub fn writes(&self, path: &str) {
        *self.lock().writing.entry(path.to_owned()).or_default() += 1;
    }

    /// Linux has closed the file.
    pub fn written(&self, path: &str) {
        {
            let mut state = self.lock();
            if let Some(count) = state.writing.get_mut(path) {
                *count -= 1;
                if *count == 0 {
                    state.writing.remove(path);
                }
            }
        }
        self.changed_by_linux(path);
    }

    /// Linux has created, removed or renamed the path.
    pub fn changed_by_linux(&self, path: &str) {
        self.compare(path, &mut Changes::default());
    }

    /// Compares the path, with everything in it when it is a new folder,
    /// with what was seen last, and remembers it.
    fn compare(&self, path: &str, changes: &mut Changes) {
        let mut todo = vec![path.to_owned()];
        while let Some(path) = todo.pop() {
            let now = if path.is_empty() {
                Some(Stamp::Folder)
            } else {
                stamp(&self.root.join(&path))
            };
            let before = {
                let mut state = self.lock();
                if state.writing.contains_key(&path) {
                    continue;
                }
                let before = match now {
                    Some(now) => state.seen.insert(path.clone(), now),
                    None => state.seen.remove(&path),
                };
                if before == Some(Stamp::Folder) && now != before {
                    let inside = format!("{path}/");
                    state.seen.retain(|p, _| !p.starts_with(&inside));
                }
                before
            };
            if before == now {
                continue;
            }
            match (before, now) {
                (Some(Stamp::File(..)), Some(Stamp::File(..))) => {
                    changes.files.insert(path.clone());
                }
                _ if path.is_empty() => {}
                _ => {
                    changes.folders.insert(parent(&path).to_owned());
                }
            }
            if now == Some(Stamp::Folder) {
                todo.extend(self.names(&path));
            }
        }
    }

    fn names(&self, folder: &str) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(self.root.join(folder)) else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter_map(|e| Some(join(folder, e.file_name().to_str()?)))
            .collect()
    }

    /// The whole folder: at the start and when the system lost some events.
    fn compare_all(&self) -> Changes {
        let mut changes = Changes::default();
        let mut paths: Vec<String> = self.lock().seen.keys().cloned().collect();
        paths.push(String::new());
        for path in paths {
            self.compare(&path, &mut changes);
            // `compare` goes only into folders it has not seen.
            if stamp(&self.root.join(&path)) == Some(Stamp::Folder) {
                for name in self.names(&path) {
                    self.compare(&name, &mut changes);
                }
            }
        }
        changes
    }

    fn relative(&self, path: &Path) -> Option<String> {
        let parts: Option<Vec<&str>> = path
            .strip_prefix(&self.root)
            .ok()?
            .components()
            .map(|c| c.as_os_str().to_str())
            .collect();
        Some(parts?.join("/"))
    }

    /// `None` of paths: the system lost some events.
    fn after(&self, paths: Option<BTreeSet<String>>) -> Changes {
        let Some(paths) = paths else {
            return self.compare_all();
        };
        let mut changes = Changes::default();
        for path in paths {
            self.compare(&path, &mut changes);
        }
        changes
    }
}

/// Watches the folder while it lives.
pub struct Watching {
    _watcher: notify::RecommendedWatcher,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Watching {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// `tell` runs the command as the user of the project in Linux; `false` ends
/// the watching.
pub fn watch<F: Future<Output = bool> + Send>(
    known: std::sync::Arc<Known>,
    tell: impl Fn(String) -> F + Send + Sync + 'static,
) -> Result<Watching, String> {
    let (sender, mut events) = mpsc::unbounded_channel::<Option<Event>>();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        let event = match event {
            // Reading a file is no change.
            Ok(event) if event.kind.is_access() => return,
            Ok(event) if event.need_rescan() => None,
            Ok(event) => Some(event),
            Err(_) => None,
        };
        let _ = sender.send(event);
    })
    .map_err(|e| e.to_string())?;
    watcher
        .watch(&known.root, RecursiveMode::Recursive)
        .map_err(|e| e.to_string())?;
    let task = tokio::spawn(async move {
        let first = known.clone();
        let _ = tokio::task::spawn_blocking(move || first.compare_all()).await;
        while let Some(event) = events.recv().await {
            let mut paths = Some(BTreeSet::new());
            let mut add = |event: Option<Event>| match event {
                Some(event) => {
                    if let Some(paths) = &mut paths {
                        paths.extend(event.paths.iter().filter_map(|p| known.relative(p)));
                    }
                }
                None => paths = None,
            };
            add(event);
            let until = tokio::time::Instant::now() + AT_MOST;
            while let Ok(Some(event)) = tokio::time::timeout_at(
                until.min(tokio::time::Instant::now() + QUIET),
                events.recv(),
            )
            .await
            {
                add(event);
            }
            let compared = known.clone();
            let changes = tokio::task::spawn_blocking(move || compared.after(paths)).await;
            let Ok(changes) = changes else {
                return;
            };
            for command in commands(&changes) {
                if !tell(command).await {
                    return;
                }
            }
        }
    });
    Ok(Watching {
        _watcher: watcher,
        task,
    })
}

/// Commands that make an event over every changed path without changing it:
/// rights nobody can take away, and for files also opening for writing, which
/// never creates them.
fn commands(changes: &Changes) -> Vec<String> {
    if changes.is_empty() {
        return Vec::new();
    }
    let quoted = |path: &String| crate::linux::quoted(&format!("./{path}"));
    let folders: Vec<String> = changes.folders.iter().map(quoted).collect();
    let files: Vec<String> = changes.files.iter().map(quoted).collect();
    let mut out: Vec<String> = groups(&folders)
        .into_iter()
        .map(|g| format!("cd ~/project && chmod u+r -- {g}"))
        .collect();
    // `dd` of the image cannot open without creating.
    let open = crate::linux::quoted(OPEN);
    out.extend(
        groups(&files)
            .into_iter()
            .map(|g| format!("cd ~/project && chmod u+r -- {g}; python3 -c {open} {g}")),
    );
    out
}

const OPEN: &str = "\
import os, sys
for path in sys.argv[1:]:
    try:
        os.close(os.open(path, os.O_WRONLY))
    except OSError:
        pass
";

fn groups(paths: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut count = 0;
    for path in paths {
        match out.last_mut() {
            Some(last) if count < FILES && last.len() + path.len() < BYTES => {
                last.push(' ');
                last.push_str(path);
                count += 1;
            }
            _ => {
                out.push(path.clone());
                count = 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> (tempfile::TempDir, Known) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/a"), "1").unwrap();
        let known = Known::new(dir.path());
        known.compare_all();
        (dir, known)
    }

    fn set(paths: &[&str]) -> BTreeSet<String> {
        paths.iter().map(|p| (*p).to_owned()).collect()
    }

    #[test]
    fn changes_of_the_computer_are_told_once() {
        let (dir, known) = folder();
        let at = |p: &str| dir.path().join(p);
        std::fs::write(at("src/a"), "22").unwrap();
        let changes = known.after(Some(set(&["src", "src/a"])));
        assert_eq!(changes.files, set(&["src/a"]));
        assert!(changes.folders.is_empty());
        assert!(known.after(Some(set(&["src/a"]))).is_empty());
        // Created, with a new folder whose content has no events of its own.
        std::fs::create_dir_all(at("new/deep")).unwrap();
        std::fs::write(at("new/deep/b"), "1").unwrap();
        let changes = known.after(Some(set(&["new"])));
        assert_eq!(changes.folders, set(&["", "new", "new/deep"]));
        // Renamed between folders: both of them.
        std::fs::rename(at("new/deep/b"), at("src/b")).unwrap();
        let changes = known.after(Some(set(&["new/deep/b", "src/b"])));
        assert_eq!(changes.folders, set(&["new/deep", "src"]));
        // Deleted.
        std::fs::remove_dir_all(at("new")).unwrap();
        assert_eq!(known.after(Some(set(&["new"]))).folders, set(&[""]));
    }

    #[test]
    fn own_changes_of_linux_do_not_return() {
        let (dir, known) = folder();
        let at = |p: &str| dir.path().join(p);
        known.writes("src/a");
        std::fs::write(at("src/a"), "by Linux").unwrap();
        assert!(known.after(Some(set(&["src/a"]))).is_empty());
        known.written("src/a");
        assert!(known.after(Some(set(&["src/a"]))).is_empty());
        std::fs::rename(at("src/a"), at("src/c")).unwrap();
        known.changed_by_linux("src/a");
        known.changed_by_linux("src/c");
        assert!(known.compare_all().is_empty());
        // The computer changes the same file right after.
        std::fs::write(at("src/c"), "by the user").unwrap();
        let changes = known.after(Some(set(&["src/c"])));
        assert_eq!(changes.files, set(&["src/c"]));
    }

    #[test]
    fn nothing_is_lost_when_the_system_lost_events() {
        // files.md criterion 4: ten thousand changes at once.
        let (dir, known) = folder();
        for i in 0..10_000 {
            std::fs::write(dir.path().join(format!("src/f{i}")), "1").unwrap();
        }
        assert_eq!(known.after(None).folders, set(&["src"]));
        for i in 0..10_000 {
            std::fs::write(dir.path().join(format!("src/f{i}")), "22").unwrap();
        }
        let changes = known.after(None);
        assert_eq!(changes.files.len(), 10_000);
        let commands = commands(&changes);
        assert!(commands.iter().all(|c| c.len() < 128 * 1024));
        let all: usize = commands
            .iter()
            .map(|c| c.matches(" './src/f").count())
            .sum();
        // Each twice: the rights and the opening.
        assert_eq!(all, 20_000, "{}", &commands[0][..200]);
    }

    #[cfg(unix)]
    #[test]
    fn touching_changes_and_creates_nothing() {
        let home = tempfile::tempdir().unwrap();
        let project = home.path().join("project");
        std::fs::create_dir_all(project.join("s")).unwrap();
        let odd = "it's a $(touch x) \"ž\"";
        std::fs::write(project.join(odd), "text").unwrap();
        let before = stamp(&project.join(odd));
        for files in [
            vec![odd.to_owned(), "gone".to_owned()],
            (0..20).map(|i| format!("gone{i}")).collect(),
        ] {
            let changes = Changes {
                files: files.into_iter().collect(),
                folders: set(&["", "s"]),
            };
            for command in commands(&changes) {
                let status = std::process::Command::new("bash")
                    .args(["-c", &command])
                    .env("HOME", home.path())
                    .stderr(std::process::Stdio::null())
                    .status();
                status.unwrap();
            }
        }
        assert_eq!(stamp(&project.join(odd)), before);
        assert_eq!(std::fs::read_dir(&project).unwrap().count(), 2);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn watching_tells_of_a_saved_file_within_a_second() {
        let (dir, known) = folder();
        // The system gives events of the real path.
        let known = Known::new(&known.root.canonicalize().unwrap());
        let (sender, mut told) = mpsc::unbounded_channel();
        let _watching = watch(std::sync::Arc::new(known), move |command| {
            std::future::ready(sender.send(command).is_ok())
        })
        .unwrap();
        tokio::time::sleep(Duration::from_millis(500)).await;
        std::fs::write(dir.path().join("src/a"), "saved").unwrap();
        let command = tokio::time::timeout(Duration::from_secs(1), told.recv())
            .await
            .unwrap()
            .unwrap();
        assert!(command.contains("./src/a"), "{command}");
        let more = tokio::time::timeout(Duration::from_millis(600), told.recv()).await;
        assert!(more.is_err(), "told once: {more:?}");
    }
}
