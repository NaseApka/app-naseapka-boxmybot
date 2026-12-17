//! Turning on the backup on GitHub (spec features/github/backup.md §Zapnutí
//! zálohy, `github/R3`). Every step may be repeated: the repository is made
//! once and remembered in `state.yaml`, git is started only when missing and
//! the first state is saved only when there is none.

use std::path::Path;

use crate::git_changes::Git;
use crate::github::{self, Http};
use crate::project_fs::ProjectFs;
use crate::store::{self, Backup};

/// Told the agent when no account is connected.
pub const NOT_CONNECTED: &str =
    "GitHub is not connected; ask the user to connect it in the BoxMyBot window, then try again";

/// What turning on found.
#[derive(Debug, PartialEq, Eq)]
pub enum Prepared {
    /// Backed up already; nothing changed.
    AlreadyOn,
    /// Git with the remote is ready; the first state is to be sent to it.
    Push { remote: String },
    /// The project has its own git or the user turned the backup off: only
    /// the user may turn it on (`github/R9`, `github/R10`).
    NeedsUser,
}

/// The part outside Linux: the repository, git of the project and the
/// record. `name` is the name of the project.
pub fn prepare(
    http: &dyn Http,
    token: Option<&str>,
    state_path: &Path,
    folder: &Path,
    name: &str,
    fs: &ProjectFs,
) -> Result<Prepared, String> {
    let state = store::State::load(state_path)?;
    let backup = state.project(folder).and_then(|p| p.backup.clone());
    match &backup {
        Some(b) if b.enabled => return Ok(Prepared::AlreadyOn),
        Some(_) => return Ok(Prepared::NeedsUser),
        None => {}
    }
    let (Some(token), Some(_)) = (token, &state.github_account) else {
        return Err(NOT_CONNECTED.to_owned());
    };
    if fs.has_git().map_err(|e| e.to_string())? {
        return Ok(Prepared::NeedsUser);
    }
    let repo = github::create_private_repo(http, token, name).map_err(|e| e.to_string())?;
    // Remembered before anything else: a repeated call uses this repository.
    store::change_state(state_path, |s| {
        s.project_mut(folder)?.backup = Some(Backup {
            enabled: true,
            repository: repo.full_name.clone(),
            remote: "origin".to_owned(),
            last_pushed_at: None,
        });
        Ok(())
    })?;
    let url = format!("https://github.com/{}.git", repo.full_name);
    fs.init_git_with(Some(&url)).map_err(|e| e.to_string())?;
    Ok(Prepared::Push {
        remote: "origin".to_owned(),
    })
}

/// Message of the first saved state.
const FIRST_STATE: &str = "Initial state";

/// In Linux under the user of the project: saves the first state when
/// there is none and sends the current branch (step 4).
pub async fn first_push(git: &dyn Git, remote: &str) -> Result<(), String> {
    let has_state = git
        .git(vec![
            "rev-parse".into(),
            "--verify".into(),
            "-q".into(),
            "HEAD".into(),
        ])
        .await?
        .code
        == Some(0);
    if !has_state {
        run(git, &["add", "-A"]).await?;
        run(git, &["commit", "-q", "--allow-empty", "-m", FIRST_STATE]).await?;
    }
    run(git, &["push", "-u", remote, "HEAD"]).await
}

async fn run(git: &dyn Git, args: &[&str]) -> Result<(), String> {
    let out = git
        .git(args.iter().map(|a| (*a).to_owned()).collect())
        .await?;
    if out.code == Some(0) {
        Ok(())
    } else {
        Err(format!(
            "git {} failed: {}",
            args.first().copied().unwrap_or_default(),
            out.stderr.trim()
        ))
    }
}

/// Why the project's own git cannot be backed up, read without Linux
/// (`github/R10`).
pub fn refusal(facts: &crate::project_fs::GitFacts) -> Option<&'static str> {
    if facts.is_file {
        Some("the .git of the project is a file (a worktree or a submodule)")
    } else if facts.shallow || facts.partial {
        Some("the history is incomplete (a shallow or partial clone)")
    } else if facts.alternates {
        Some("the history uses objects stored elsewhere (alternates)")
    } else if facts.lfs {
        Some("the project uses Git LFS, which the backup does not support")
    } else {
        None
    }
}

/// Repositories of the project the user may choose besides a new one:
/// private ones the connected account owns (`github/R10`).
pub fn own_private(
    http: &dyn Http,
    token: &str,
    account_id: u64,
    remotes: &[(String, String)],
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (_, url) in remotes {
        let Some(full_name) = github::full_name_of(url) else {
            continue;
        };
        if out.contains(&full_name) {
            continue;
        }
        match github::repo(http, token, &full_name) {
            Ok(repo) if repo.private && repo.owner.id == account_id => out.push(repo.full_name),
            _ => {}
        }
    }
    out
}

/// Largest file GitHub accepts.
const FILE_LIMIT: u64 = 100 * 1024 * 1024;

/// Checks of the history in Linux before anything is made (`github/R10`).
pub async fn check_history(git: &dyn Git) -> Result<(), String> {
    let fsck = git
        .git(vec![
            "fsck".into(),
            "--no-progress".into(),
            "--no-dangling".into(),
        ])
        .await?;
    if fsck.code != Some(0) {
        return Err(format!("the history is damaged: {}", fsck.stderr.trim()));
    }
    let sizes = git
        .git(vec![
            "-c".into(),
            "core.quotePath=false".into(),
            "cat-file".into(),
            "--batch-all-objects".into(),
            "--batch-check=%(objecttype) %(objectsize)".into(),
        ])
        .await?;
    let big = sizes.stdout.lines().any(|line| {
        line.strip_prefix("blob ")
            .and_then(|n| n.trim().parse::<u64>().ok())
            .is_some_and(|n| n > FILE_LIMIT)
    });
    if big {
        return Err("the history contains a file over 100 MB, which GitHub refuses".to_owned());
    }
    Ok(())
}

/// The user turns on the backup of a project with its own git, to a new
/// private repository (`existing` is `None`) or to a chosen one; records
/// it and adds the remote. Returns the name of the remote.
#[allow(clippy::too_many_arguments)]
pub fn prepare_own(
    http: &dyn Http,
    token: &str,
    state_path: &Path,
    folder: &Path,
    name: &str,
    fs: &ProjectFs,
    existing: Option<&str>,
) -> Result<String, String> {
    let facts = fs.git_facts().map_err(|e| e.to_string())?;
    if let Some(why) = refusal(&facts) {
        return Err(why.to_owned());
    }
    let full_name = match existing {
        Some(full_name) => full_name.to_owned(),
        None => {
            github::create_private_repo(http, token, name)
                .map_err(|e| e.to_string())?
                .full_name
        }
    };
    let url = format!("https://github.com/{full_name}.git");
    let remote = match facts
        .remotes
        .iter()
        .find(|(_, u)| github::full_name_of(u).as_deref() == Some(full_name.as_str()))
    {
        Some((remote, _)) => remote.clone(),
        None => fs
            .add_backup_remote(&url, facts.head.as_deref())
            .map_err(|e| e.to_string())?,
    };
    store::change_state(state_path, |s| {
        s.project_mut(folder)?.backup = Some(Backup {
            enabled: true,
            repository: full_name.clone(),
            remote: remote.clone(),
            last_pushed_at: None,
        });
        Ok(())
    })?;
    Ok(remote)
}

/// Sends all branches and tags; git without a saved state is a new
/// project (`github/R10`).
pub async fn push_all(git: &dyn Git, remote: &str) -> Result<(), String> {
    let has_state = git
        .git(vec![
            "rev-parse".into(),
            "--verify".into(),
            "-q".into(),
            "HEAD".into(),
        ])
        .await?
        .code
        == Some(0);
    if !has_state {
        return first_push(git, remote).await;
    }
    run(git, &["push", remote, "--all"]).await?;
    run(git, &["push", remote, "--tags"]).await
}

/// Vypnout zálohu (`github/R9`): the binding stays, pushes are refused.
pub fn turn_off(state_path: &Path, folder: &Path) -> Result<(), String> {
    store::change_state(state_path, |s| {
        if let Some(b) = s.project_mut(folder)?.backup.as_mut() {
            b.enabled = false;
        }
        Ok(())
    })
}

/// Undoes the record when the first push of a chosen repository failed.
pub fn forget(state_path: &Path, folder: &Path) -> Result<(), String> {
    store::change_state(state_path, |s| {
        s.project_mut(folder)?.backup = None;
        Ok(())
    })
}

/// Records a successful push (`github/R5`).
pub fn pushed(state_path: &Path, folder: &Path, at: u64) -> Result<(), String> {
    store::change_state(state_path, |s| {
        if let Some(b) = s.project_mut(folder)?.backup.as_mut() {
            b.last_pushed_at = Some(at);
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git_changes::{Out, Running};
    use std::cell::RefCell;
    use std::sync::Mutex;

    struct Api {
        calls: RefCell<Vec<String>>,
    }

    impl Http for Api {
        fn send(
            &self,
            method: &str,
            url: &str,
            _token: Option<&str>,
            body: Option<&serde_json::Value>,
        ) -> Result<(u16, String), String> {
            self.calls.borrow_mut().push(format!("{method} {url}"));
            let name = body.and_then(|b| b["name"].as_str()).unwrap_or("x");
            assert_eq!(body.unwrap()["private"], true);
            Ok((
                201,
                serde_json::json!({
                    "name": name, "full_name": format!("jan/{name}"), "private": true,
                    "clone_url": "", "owner": {"id": 7, "login": "jan"}
                })
                .to_string(),
            ))
        }
    }

    fn setup(account: bool) -> (tempfile::TempDir, std::path::PathBuf, ProjectFs) {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state.yaml");
        let folder = dir.path().join("Můj web");
        std::fs::create_dir(&folder).unwrap();
        if account {
            store::change_state(&state, |s| {
                s.github_account = Some(github::GithubAccount {
                    id: 7,
                    login: "jan".into(),
                    name: None,
                });
                Ok(())
            })
            .unwrap();
        }
        let fs = ProjectFs::open(&folder).unwrap();
        (dir, folder, fs)
    }

    #[test]
    fn new_project_gets_a_private_repository_once() {
        let (dir, folder, fs) = setup(true);
        let state = dir.path().join("state.yaml");
        let api = Api {
            calls: RefCell::default(),
        };
        let got = prepare(&api, Some("t"), &state, &folder, "Můj web", &fs).unwrap();
        assert_eq!(
            got,
            Prepared::Push {
                remote: "origin".into()
            }
        );
        assert_eq!(api.calls.borrow().len(), 1);
        let saved = store::State::load(&state).unwrap();
        let backup = saved.project(&folder).unwrap().backup.clone().unwrap();
        assert!(backup.enabled);
        assert_eq!(
            backup.repository,
            format!("jan/{}", github::repo_name("Můj web"))
        );
        assert!(fs.has_git().unwrap());
        assert!(folder.join(".gitignore").exists());
        // Repeating changes nothing.
        let again = prepare(&api, Some("t"), &state, &folder, "Můj web", &fs).unwrap();
        assert_eq!(again, Prepared::AlreadyOn);
        assert_eq!(api.calls.borrow().len(), 1);
    }

    #[test]
    fn without_account_nothing_happens() {
        let (dir, folder, fs) = setup(false);
        let state = dir.path().join("state.yaml");
        let api = Api {
            calls: RefCell::default(),
        };
        let err = prepare(&api, Some("t"), &state, &folder, "web", &fs).unwrap_err();
        assert_eq!(err, NOT_CONNECTED);
        assert!(api.calls.borrow().is_empty());
        assert!(!fs.has_git().unwrap());
    }

    #[test]
    fn own_git_or_turned_off_backup_waits_for_the_user() {
        let (dir, folder, fs) = setup(true);
        let state = dir.path().join("state.yaml");
        let api = Api {
            calls: RefCell::default(),
        };
        fs.init_git().unwrap();
        let got = prepare(&api, Some("t"), &state, &folder, "web", &fs).unwrap();
        assert_eq!(got, Prepared::NeedsUser);
        assert!(api.calls.borrow().is_empty());

        let (dir, folder, fs) = setup(true);
        let state = dir.path().join("state.yaml");
        store::change_state(&state, |s| {
            s.project_mut(&folder)?.backup = Some(Backup {
                enabled: false,
                repository: "jan/web".into(),
                remote: "origin".into(),
                last_pushed_at: None,
            });
            Ok(())
        })
        .unwrap();
        let got = prepare(&api, Some("t"), &state, &folder, "web", &fs).unwrap();
        assert_eq!(got, Prepared::NeedsUser, "github/R9");
    }

    #[test]
    fn own_git_goes_to_a_new_repository_and_keeps_origin() {
        let (dir, folder, fs) = setup(true);
        let state = dir.path().join("state.yaml");
        let api = Api {
            calls: RefCell::default(),
        };
        std::process::Command::new("git")
            .args(["init", "-q", "-b", "main"])
            .current_dir(&folder)
            .status()
            .unwrap();
        std::process::Command::new("git")
            .args([
                "remote",
                "add",
                "origin",
                "https://github.com/someone/public.git",
            ])
            .current_dir(&folder)
            .status()
            .unwrap();
        let remote = prepare_own(&api, "t", &state, &folder, "web", &fs, None).unwrap();
        assert_eq!(remote, "backup");
        let facts = fs.git_facts().unwrap();
        assert_eq!(facts.remotes[0].1, "https://github.com/someone/public.git");
        let saved = store::State::load(&state).unwrap();
        assert_eq!(
            saved
                .project(&folder)
                .unwrap()
                .backup
                .as_ref()
                .unwrap()
                .remote,
            "backup"
        );
    }

    #[test]
    fn incomplete_history_is_refused_before_a_repository_is_made() {
        let (dir, folder, fs) = setup(true);
        let state = dir.path().join("state.yaml");
        let api = Api {
            calls: RefCell::default(),
        };
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&folder)
            .status()
            .unwrap();
        std::fs::write(folder.join(".git/shallow"), "").unwrap();
        let err = prepare_own(&api, "t", &state, &folder, "web", &fs, None).unwrap_err();
        assert!(err.contains("incomplete"), "{err}");
        assert!(api.calls.borrow().is_empty(), "nothing on GitHub");
        assert!(
            store::State::load(&state)
                .unwrap()
                .project(&folder)
                .is_none()
        );
    }

    #[tokio::test]
    async fn history_with_a_big_file_is_refused() {
        struct Sizes;
        impl Git for Sizes {
            fn git(&self, args: Vec<String>) -> Running<'_> {
                Box::pin(async move {
                    let stdout = if args.iter().any(|a| a == "cat-file") {
                        format!("commit 200\nblob {}\n", FILE_LIMIT + 1)
                    } else {
                        String::new()
                    };
                    Ok(Out {
                        code: Some(0),
                        stdout,
                        stderr: String::new(),
                    })
                })
            }
        }
        let err = check_history(&Sizes).await.unwrap_err();
        assert!(err.contains("100 MB"));
    }

    /// Records commands; `HEAD` exists as told.
    struct FakeGit {
        has_head: bool,
        seen: Mutex<Vec<String>>,
    }

    impl Git for FakeGit {
        fn git(&self, args: Vec<String>) -> Running<'_> {
            Box::pin(async move {
                let line = args.join(" ");
                let code = if line.starts_with("rev-parse") && !self.has_head {
                    1
                } else {
                    0
                };
                self.seen.lock().unwrap().push(line);
                Ok(Out {
                    code: Some(code),
                    ..Out::default()
                })
            })
        }
    }

    #[tokio::test]
    async fn first_state_is_saved_only_when_there_is_none() {
        for (has_head, commits) in [(false, 1), (true, 0)] {
            let git = FakeGit {
                has_head,
                seen: Mutex::default(),
            };
            first_push(&git, "origin").await.unwrap();
            let seen = git.seen.lock().unwrap();
            let count = seen.iter().filter(|l| l.starts_with("commit")).count();
            assert_eq!(count, commits);
            assert_eq!(seen.last().unwrap(), "push -u origin HEAD");
        }
    }
}
