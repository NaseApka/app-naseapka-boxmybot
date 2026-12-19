//! Tells when one of a few files or folders changes, by events of the system
//! (spec runtime.md §Zátěž v klidu).

use std::collections::BTreeSet;
use std::path::PathBuf;

use notify::{RecursiveMode, Watcher};

/// Watches while it lives.
pub struct FileWatch(Option<notify::RecommendedWatcher>);

impl FileWatch {
    /// `told` runs on a thread of the watcher after a change, a creation or
    /// a removal of any of `paths`; they need not exist. What cannot be
    /// watched is only not told.
    pub fn new(paths: &[PathBuf], told: impl Fn() + Send + 'static) -> Self {
        let wanted: BTreeSet<PathBuf> = paths.iter().cloned().collect();
        // Files are replaced whole, so their folders are watched. The same
        // folder has other files too, e.g. the disk of Linux.
        let folders: BTreeSet<PathBuf> = paths
            .iter()
            .flat_map(|p| {
                p.parent()
                    .into_iter()
                    .chain(p.is_dir().then_some(p.as_path()))
            })
            .map(PathBuf::from)
            .collect();
        let dirs: BTreeSet<PathBuf> = paths.iter().filter(|p| p.is_dir()).cloned().collect();
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            let matters = match event {
                Ok(event) if event.kind.is_access() => false,
                Ok(event) => {
                    event.need_rescan()
                        || event.paths.iter().any(|p| {
                            wanted.contains(p)
                                // Something appeared in a folder or is gone;
                                // writing into it does not matter.
                                || (!event.kind.is_modify()
                                    || matches!(
                                        event.kind,
                                        notify::EventKind::Modify(notify::event::ModifyKind::Name(_))
                                    ))
                                    && p.parent().is_some_and(|p| dirs.contains(p))
                        })
                }
                Err(_) => true,
            };
            if matters {
                told();
            }
        });
        let mut watcher = watcher.ok();
        if let Some(watcher) = &mut watcher {
            for folder in folders {
                let _ = watcher.watch(&folder, RecursiveMode::NonRecursive);
            }
        }
        Self(watcher)
    }

    pub fn works(&self) -> bool {
        self.0.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn replaced_files_and_new_entries_are_told_and_nothing_else() {
        let dir = tempfile::tempdir().unwrap();
        // The system tells real paths.
        let root = dir.path().canonicalize().unwrap();
        let (state, projects) = (root.join("data/state.yaml"), root.join("projects"));
        std::fs::create_dir_all(&projects).unwrap();
        std::fs::create_dir_all(root.join("data")).unwrap();
        let (send, told) = std::sync::mpsc::channel();
        let watch = FileWatch::new(&[state.clone(), projects.clone()], move || {
            let _ = send.send(());
        });
        assert!(watch.works());
        let soon = || told.recv_timeout(Duration::from_secs(5)).is_ok();
        let quiet = || {
            while told.recv_timeout(Duration::from_millis(300)).is_ok() {}
        };
        std::fs::write(root.join("data/new"), "a").unwrap();
        std::fs::rename(root.join("data/new"), &state).unwrap();
        assert!(soon());
        quiet();
        std::fs::write(root.join("data/data.qcow2"), "x").unwrap();
        assert!(told.recv_timeout(Duration::from_millis(300)).is_err());
        std::fs::create_dir(projects.join("web")).unwrap();
        assert!(soon());
    }
}
