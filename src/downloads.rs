//! Stažení projektů z GitHubu (spec features/github/backup.md §Stažení
//! projektů, `github/R6`). Each repository goes into a temporary folder
//! outside the root, git in Linux fetches it through the relay of the core
//! (so protected files stay out, `github/R11`), and only a whole download
//! is moved into the root with its data and a turned-on backup.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::store::{self, Backup};

/// Where one repository is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    Waiting,
    Running,
    Done,
    /// A folder of the name exists; nothing changed.
    Exists,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    /// `<owner>/<name>`.
    pub repository: String,
    pub step: Step,
}

/// Target folders of downloads that are waiting or running: their record
/// may exist before the folder, which is not a missing folder (U-134).
static DOWNLOADING: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

/// Marks the target folder as being downloaded until the guard goes.
pub fn mark(target: PathBuf) -> Downloading {
    DOWNLOADING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(target.clone());
    Downloading(target)
}

/// Whether the folder is being downloaded.
pub fn is_downloading(folder: &Path) -> bool {
    DOWNLOADING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .any(|f| store::same_folder(f, folder))
}

/// Ends the mark of one target folder.
pub struct Downloading(PathBuf);

impl Drop for Downloading {
    fn drop(&mut self) {
        let mut list = DOWNLOADING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(at) = list.iter().position(|f| f == &self.0) {
            list.remove(at);
        }
    }
}

/// The name of the folder: the name of the repository.
pub fn folder_name(repository: &str) -> &str {
    repository.rsplit('/').next().unwrap_or(repository)
}

/// The record of a temporary folder before git runs: the backup is on, so
/// the relay serves exactly this repository.
pub fn prepare(state: &Path, temporary: &Path, repository: &str) -> Result<(), String> {
    std::fs::create_dir_all(temporary).map_err(|e| e.to_string())?;
    store::change_state(state, |s| {
        s.project_mut(temporary)?.backup = Some(Backup {
            enabled: true,
            repository: repository.to_owned(),
            remote: "origin".to_owned(),
            last_pushed_at: None,
        });
        Ok(())
    })?;
    let fs = crate::project_fs::ProjectFs::open(temporary).map_err(|e| e.to_string())?;
    fs.init_git_with(Some(&format!("https://github.com/{repository}.git")))
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// The fetch of git in Linux, in the temporary folder.
pub fn fetch() -> Vec<String> {
    [
        "fetch",
        "-q",
        "--tags",
        "origin",
        "+refs/heads/*:refs/remotes/origin/*",
    ]
    .iter()
    .map(|w| (*w).to_owned())
    .collect()
}

/// Asks git whether the fetched repository has `main`.
pub fn has_main() -> Vec<String> {
    ["rev-parse", "--verify", "-q", "refs/remotes/origin/main"]
        .iter()
        .map(|w| (*w).to_owned())
        .collect()
}

/// The branch to check out: the main branch `main` (spec
/// features/github/changes.md), not the default branch of GitHub, which
/// is the first pushed one and can be a change; without `main` the default
/// branch. `None`: an empty repository.
pub fn branch(has_main: bool, default_branch: &str) -> Option<&str> {
    if has_main {
        Some("main")
    } else if default_branch.is_empty() {
        None
    } else {
        Some(default_branch)
    }
}

/// The checkout of the branch.
pub fn checkout(branch: &str) -> Vec<String> {
    let remote = format!("origin/{branch}");
    ["checkout", "-q", "-B", branch, "--track", &remote]
        .iter()
        .map(|w| (*w).to_owned())
        .collect()
}

/// Moves the finished folder into the root and the record with it.
pub fn finish(state: &Path, temporary: &Path, target: &Path) -> Result<(), String> {
    if target.exists() {
        return Err(format!("{} exists", target.display()));
    }
    if std::fs::rename(temporary, target).is_err() {
        // Another disk: copied whole, then the temporary one goes.
        copy_dir(temporary, target).map_err(|e| {
            let _ = std::fs::remove_dir_all(target);
            e.to_string()
        })?;
        std::fs::remove_dir_all(temporary).map_err(|e| e.to_string())?;
    }
    store::change_state(state, |s| {
        let at = s
            .projects
            .iter()
            .position(|p| store::same_folder(&p.path, temporary))
            .ok_or("the download has no record")?;
        // A restore may have made the record of the folder already, with
        // the secrets under its id: it stays and takes the backup.
        if let Some(existing) = s
            .projects
            .iter()
            .position(|p| store::same_folder(&p.path, target))
        {
            let downloaded = s.projects.remove(at);
            let existing = if existing > at {
                existing - 1
            } else {
                existing
            };
            let record = &mut s.projects[existing];
            record.backup = downloaded.backup;
            record.withheld_files = downloaded.withheld_files;
        } else {
            s.projects[at].path = target.to_owned();
        }
        Ok(())
    })
}

/// A failed download leaves no project; its Linux user goes with the next
/// comparison of users.
pub fn forget(state: &Path, temporary: &Path) {
    let _ = std::fs::remove_dir_all(temporary);
    let _ = store::change_state(state, |s| {
        s.projects
            .retain(|p| !store::same_folder(&p.path, temporary));
        Ok(())
    });
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir(to)?;
    for item in std::fs::read_dir(from)? {
        let item = item?;
        let kind = item.file_type()?;
        let target = to.join(item.file_name());
        if kind.is_dir() {
            copy_dir(&item.path(), &target)?;
        } else if kind.is_file() {
            std::fs::copy(item.path(), &target)?;
        }
    }
    Ok(())
}

/// A new temporary folder in the local data of the app.
pub fn temporary(base: &Path, repository: &str) -> Result<PathBuf, String> {
    let id = crate::secrets::random_hex().map_err(|e| e.to_string())?;
    Ok(base
        .join("downloads")
        .join(&id[..12.min(id.len())])
        .join(folder_name(repository)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_download_moves_into_the_root_with_its_record() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state.yaml");
        let temporary = temporary(&dir.path().join("data"), "jan/web").unwrap();
        prepare(&state, &temporary, "jan/web").unwrap();
        std::fs::write(temporary.join("index.html"), "<p>").unwrap();
        let target = dir.path().join("root").join("web");
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        finish(&state, &temporary, &target).unwrap();
        assert!(target.join("index.html").exists());
        assert!(target.join(".git/HEAD").exists());
        assert!(!temporary.exists());
        let saved = store::State::load(&state).unwrap();
        let backup = saved.project(&target).unwrap().backup.clone().unwrap();
        assert_eq!(backup.repository, "jan/web");
        assert!(backup.enabled);
        assert!(saved.project(&temporary).is_none());
    }

    #[test]
    fn record_made_by_a_restore_keeps_its_id() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state.yaml");
        let target = dir.path().join("root").join("web");
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        let id = store::change_state(&state, |s| Ok(s.project_mut(&target)?.project_id.clone()))
            .unwrap();
        let temporary = temporary(&dir.path().join("data"), "jan/web").unwrap();
        prepare(&state, &temporary, "jan/web").unwrap();
        finish(&state, &temporary, &target).unwrap();
        let saved = store::State::load(&state).unwrap();
        assert_eq!(saved.projects.len(), 1);
        let p = saved.project(&target).unwrap();
        assert_eq!(p.project_id, id);
        assert_eq!(p.backup.as_ref().unwrap().repository, "jan/web");
    }

    #[test]
    fn existing_folder_is_never_touched() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state.yaml");
        let temporary = temporary(&dir.path().join("data"), "jan/web").unwrap();
        prepare(&state, &temporary, "jan/web").unwrap();
        let target = dir.path().join("web");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("mine.txt"), "x").unwrap();
        assert!(finish(&state, &temporary, &target).is_err());
        assert_eq!(std::fs::read_dir(&target).unwrap().count(), 1);
        forget(&state, &temporary);
        assert!(!temporary.exists());
        assert!(
            store::State::load(&state)
                .unwrap()
                .project(&temporary)
                .is_none()
        );
    }

    #[test]
    fn a_marked_folder_is_downloading_until_the_guard_goes() {
        let folder = PathBuf::from("/root/u134-project");
        assert!(!is_downloading(&folder));
        let guard = mark(folder.clone());
        assert!(is_downloading(&folder));
        drop(guard);
        assert!(!is_downloading(&folder));
    }

    #[test]
    fn git_fetches_all_and_checks_out_main_before_the_default_branch() {
        assert_eq!(fetch()[0], "fetch");
        assert!(fetch().contains(&"--tags".to_owned()));
        assert_eq!(
            checkout("main").join(" "),
            "checkout -q -B main --track origin/main"
        );
        // U-135: GitHub's default branch was the first pushed change.
        assert_eq!(branch(true, "change/2026-12-27-uvod"), Some("main"));
        assert_eq!(branch(false, "master"), Some("master"));
        assert_eq!(branch(false, ""), None, "an empty repository");
    }
}
