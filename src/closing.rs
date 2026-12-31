//! Uzavření projektu (spec features/projects/closing.md, `projects/R19`):
//! ends the work of one project in Linux without taking the agent's access.
//! Nothing is saved or pushed in git (`github/R9`).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

/// Error text for calls that would run something while the project closes.
pub const PROJECT_CLOSING: &str =
    "project_closing: the project is being closed; wait for the user, then call again";

static CLOSING: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

fn closing() -> std::sync::MutexGuard<'static, Option<HashSet<PathBuf>>> {
    CLOSING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether the project is being closed now: calls that run commands or the
/// browser are refused (step 1).
pub fn is_closing(folder: &Path) -> bool {
    closing().as_ref().is_some_and(|s| s.contains(folder))
}

/// Marks the project closing for its life; `None` when it already closes.
pub struct Mark(PathBuf);

impl Mark {
    pub fn new(folder: &Path) -> Option<Self> {
        let mut set = closing();
        set.get_or_insert_with(HashSet::new)
            .insert(folder.to_owned())
            .then(|| Mark(folder.to_owned()))
    }
}

impl Drop for Mark {
    fn drop(&mut self) {
        if let Some(set) = closing().as_mut() {
            set.remove(&self.0);
        }
    }
}

/// What happened to the profile attached to the project (step 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Profile {
    /// No profile was attached.
    None,
    SavedAndDetached {
        name: String,
    },
    /// Detached; the backup is off or saving failed.
    Detached {
        name: String,
        why: Option<String>,
    },
}

/// State of git when closing (step 4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Git {
    Read {
        unsaved_files: u32,
        unpushed_states: Option<u32>,
    },
    NoGit,
    Unknown(String),
    /// The project did not run: the last state the window read, at `at`
    /// (Unix seconds); files may have changed since outside of Linux.
    LastKnown {
        unsaved_files: u32,
        unpushed_states: Option<u32>,
        at: u64,
    },
    /// Not running and never read: found out at the next work.
    NotKnown,
}

/// Result of closing, for `close_project` and the detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Closed {
    pub folder: PathBuf,
    /// Commands that were ended, background ones included.
    pub commands: Vec<String>,
    /// Ports of servers whose address ended.
    pub published: Vec<u16>,
    pub browser: bool,
    pub profile: Profile,
    pub git: Git,
    /// An agent has a permission for the project, so it uses it again.
    #[serde(default)]
    pub agent_access: bool,
}

impl Closed {
    /// The answer of `close_project`.
    pub fn answer(&self) -> serde_json::Value {
        let mut a = serde_json::json!({
            "status": "closed",
            "ended_commands": self.commands,
            "ended_published_servers": self.published,
            "browser_ended": self.browser,
            "access": "kept: the same token works, the next call uses the project again",
        });
        a["profile"] = match &self.profile {
            Profile::None => serde_json::json!({"attached": false}),
            Profile::SavedAndDetached { name } => {
                serde_json::json!({"name": name, "saved": true, "detached": true})
            }
            Profile::Detached { name, why } => {
                serde_json::json!({"name": name, "saved": false, "detached": true, "why": why})
            }
        };
        a["git"] = match &self.git {
            Git::Read {
                unsaved_files,
                unpushed_states,
            } => serde_json::json!({
                "unsaved_files": unsaved_files,
                "unpushed_states": unpushed_states,
            }),
            Git::NoGit => serde_json::json!({"git": false}),
            Git::Unknown(e) => serde_json::json!({"not_known": e}),
            Git::LastKnown {
                unsaved_files,
                unpushed_states,
                at,
            } => serde_json::json!({
                "unsaved_files": unsaved_files,
                "unpushed_states": unpushed_states,
                "last_known_at": at,
                "last_known": format!(
                    "last known state from {} (Unix time); the project did not run, files may have changed since",
                    at
                ),
            }),
            Git::NotKnown => serde_json::json!({
                "git_status": "unknown",
                "note": "the project did not run and its git was never read; it is found out at the next work in the project",
            }),
        };
        if self.has_unsaved_work() {
            a["git"]["note"] =
                "BoxMyBot does not save or push these changes; save them yourself if they matter"
                    .into();
        }
        a
    }

    pub fn has_unsaved_work(&self) -> bool {
        matches!(self.git, Git::Read { unsaved_files, unpushed_states }
            | Git::LastKnown { unsaved_files, unpushed_states, .. }
            if unsaved_files > 0 || unpushed_states.unwrap_or(0) > 0)
    }

    /// The text in the detail of the project, in the language of the window.
    pub fn text(&self) -> String {
        use crate::i18n::{tr, tr_args};
        let mut lines = vec![if self.agent_access {
            tr("close-project-done")
        } else {
            tr("close-project-done-no-agent")
        }];
        lines.push(if self.commands.is_empty() {
            tr("close-project-no-commands")
        } else {
            tr_args(
                "close-project-commands",
                &[
                    ("count", (self.commands.len() as i64).into()),
                    ("list", self.commands.join(", ").into()),
                ],
            )
        });
        if !self.published.is_empty() {
            let ports: Vec<String> = self.published.iter().map(u16::to_string).collect();
            lines.push(tr_args(
                "close-project-published",
                &[("ports", ports.join(", ").into())],
            ));
        }
        if self.browser {
            lines.push(tr("close-project-browser"));
        }
        match &self.profile {
            Profile::None => {}
            Profile::SavedAndDetached { name } => lines.push(tr_args(
                "close-project-profile-saved",
                &[("name", name.as_str().into())],
            )),
            Profile::Detached { name, .. } => lines.push(tr_args(
                "close-project-profile-detached",
                &[("name", name.as_str().into())],
            )),
        }
        lines.push(match &self.git {
            Git::Read {
                unsaved_files,
                unpushed_states,
            } => git_line(*unsaved_files, *unpushed_states),
            Git::NoGit => tr("close-project-no-git"),
            Git::Unknown(_) => tr("close-project-git-unknown"),
            Git::LastKnown {
                unsaved_files,
                unpushed_states,
                at,
            } => format!(
                "{} {}",
                tr_args(
                    "close-project-git-last-known",
                    &[(
                        "when",
                        crate::project_access::ago(*at, crate::project_access::now()).into()
                    )],
                ),
                git_line(*unsaved_files, *unpushed_states)
            ),
            Git::NotKnown => tr("close-project-git-not-known"),
        });
        if self.has_unsaved_work() {
            lines.push(tr("close-project-not-saved"));
        }
        lines.join("\n")
    }
}

/// Unsaved files and states not pushed; without a backup to GitHub nothing
/// is pushed at all, so no count of it is told (U-148).
fn git_line(unsaved: u32, unpushed: Option<u32>) -> String {
    use crate::i18n::tr_args;
    match unpushed {
        Some(unpushed) => tr_args(
            "close-project-git",
            &[
                ("unsaved", (unsaved as i64).into()),
                ("unpushed", (unpushed as i64).into()),
            ],
        ),
        None => tr_args(
            "close-project-git-no-backup",
            &[("unsaved", (unsaved as i64).into())],
        ),
    }
}

/// Reads the state of git from the status (step 4).
pub fn git_of(status: Result<crate::git_changes::Status, String>) -> Git {
    match status {
        Ok(s) => Git::Read {
            unsaved_files: s.unsaved_files,
            unpushed_states: s.unpushed_states,
        },
        Err(e) if e == crate::git_changes::NO_GIT => Git::NoGit,
        Err(e) => Git::Unknown(e),
    }
}

/// Closes the project (spec features/projects/closing.md §Uzavření
/// projektu): refuses new calls, ends commands, the browser and the
/// published servers, reads git and ends the connection with Linux.
pub async fn close(
    linux: &crate::linux::Linux,
    published: &crate::published::Published,
    state: &Path,
    folder: &Path,
) -> Result<Closed, String> {
    // 1. New calls that run something get `project_closing`.
    let Some(_mark) = Mark::new(folder) else {
        return Err(PROJECT_CLOSING.to_owned());
    };
    let call = linux.current();
    let running = call
        .as_ref()
        .is_some_and(|c| c.logged_in().iter().any(|f| f == folder));
    // 2. Commands, background ones included, and servers (they run over the
    // connection that ends).
    let mut commands: Vec<String> = call
        .as_ref()
        .map(|c| c.running_commands())
        .unwrap_or_default()
        .into_iter()
        .filter(|(f, _, _)| f == folder)
        .map(|(_, command, _)| command)
        .collect();
    commands.extend(linux.work().running_in(folder));
    commands.sort();
    commands.dedup();
    let mut ports: Vec<u16> = published
        .list()
        .into_iter()
        .filter(|l| l.folder == folder)
        .map(|l| l.linux_port)
        .collect();
    ports.sort_unstable();
    published.unpublish_project(folder);
    // 3. The browser of the project ends; its profile is saved and
    // detached (`browser/R10`, `browser/R12`).
    let browser = crate::browser_session::end_project(folder).await;
    let profile = close_profile(call.as_ref(), state, folder).await;
    // 4. Git, read only while the project runs; otherwise the last known.
    let git = match (&call, running) {
        (Some(call), true) => live_git(call, state, folder).await,
        _ => last_known_git(state, folder),
    };
    // 5. The connection with Linux and ~/project.
    if let Some(call) = &call {
        call.end_project(folder).await?;
    }
    let agent_access = crate::store::State::load(state).is_ok_and(|s| {
        s.project(folder).is_some_and(|p| {
            s.project_grants
                .iter()
                .any(|g| g.project_id == p.project_id)
        })
    });
    Ok(Closed {
        folder: folder.to_owned(),
        commands,
        published: ports,
        browser,
        profile,
        git,
        agent_access,
    })
}

/// Step 3: the attached profile is saved now (a save waiting after the end
/// of the browser is done at once) and detached.
async fn close_profile(call: Option<&crate::linux::Call>, state: &Path, folder: &Path) -> Profile {
    let Some(profile) = crate::browser_session::profile_of(folder) else {
        return Profile::None;
    };
    let id = profile.profile_id.clone();
    crate::browser_session::take_save(&id);
    // Not running: Linux does not start, the profile is only detached.
    let saved = match call {
        Some(call) => crate::browser_profile_ops::save(call, state, &id).await,
        None => Err(
            "Linux did not run, so nothing changed in the profile since its last save".to_owned(),
        ),
    };
    let _ = crate::store::change_state(state, |s| {
        crate::browser_profiles::detach(&mut s.browser_profiles, &id).map(|_| ())
    });
    crate::settings_backup::poke_changed();
    use crate::browser_profile_ops::Saved;
    match saved {
        Ok(Saved::Uploading | Saved::Unchanged) => Profile::SavedAndDetached { name: profile.name },
        Ok(Saved::LocalOnly) => Profile::Detached {
            name: profile.name,
            why: Some("the backup of the settings with passwords is off: the profile stays only on this computer".into()),
        },
        Ok(Saved::TooLarge(size)) => Profile::Detached {
            name: profile.name,
            why: Some(format!("the profile is too large for the backup ({size} bytes)")),
        },
        Err(e) => Profile::Detached {
            name: profile.name,
            why: Some(e),
        },
    }
}

async fn live_git(call: &crate::linux::Call, state: &Path, folder: &Path) -> Git {
    let user = match crate::store::State::load(state)
        .ok()
        .and_then(|s| s.project(folder).and_then(|p| p.linux_user.clone()))
    {
        Some(user) => user,
        None => return last_known_git(state, folder),
    };
    let fs = match crate::project_fs::ProjectFs::open(folder) {
        Ok(fs) => Arc::new(fs),
        Err(e) => return Git::Unknown(e.to_string()),
    };
    let project = crate::linux::Project {
        folder: folder.to_owned(),
        user,
        fs,
    };
    let git = crate::tools::LinuxGit {
        call,
        project: &project,
    };
    let (today, hhmm) = git.now().await;
    git_of(
        crate::git_changes::Changes::new(&git, today, hhmm)
            .status()
            .await,
    )
}

/// The status the window knows from the last reading, marked with its time
/// (spec closing.md: uzavření neběžícího projektu).
fn last_known_git(state: &Path, folder: &Path) -> Git {
    let view = crate::store::State::load(state)
        .ok()
        .and_then(|s| s.project(folder).and_then(|p| p.git_view.clone()));
    last_known(view)
}

pub fn last_known(view: Option<crate::git_changes::View>) -> Git {
    match view.and_then(|v| Some((v.overview?.status, v.at))) {
        Some((status, at)) => Git::LastKnown {
            unsaved_files: status.unsaved_files,
            unpushed_states: status.unpushed_states,
            at,
        },
        None => Git::NotKnown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closing_project_is_marked_until_the_end() {
        let folder = Path::new("/tmp/closing-test-a");
        assert!(!is_closing(folder));
        let mark = Mark::new(folder).expect("first mark");
        assert!(is_closing(folder));
        assert!(Mark::new(folder).is_none(), "closing twice at once");
        drop(mark);
        assert!(!is_closing(folder));
    }

    fn closed(git: Git) -> Closed {
        Closed {
            folder: PathBuf::from("/p"),
            commands: vec!["npm run dev".to_owned()],
            published: vec![5173],
            browser: false,
            profile: Profile::None,
            agent_access: true,
            git,
        }
    }

    #[test]
    fn no_backup_and_no_agent_are_not_told_as_if_they_were_there() {
        // U-148: without a backup nothing counts as not pushed; without a
        // permission no agent uses the project again.
        let mut c = closed(Git::Read {
            unsaved_files: 2,
            unpushed_states: None,
        });
        c.agent_access = false;
        let text = c.text();
        assert_eq!(
            text.lines().next(),
            Some(crate::i18n::tr("close-project-done-no-agent").as_str())
        );
        assert!(
            !text.contains(&crate::i18n::tr("close-project-done")),
            "{text}"
        );
        assert!(
            text.contains(&crate::i18n::tr_args(
                "close-project-git-no-backup",
                &[("unsaved", 2i64.into())]
            )),
            "{text}"
        );
    }

    #[test]
    fn the_answer_names_unsaved_and_unpushed_changes() {
        // projects/R19, kritérium 1.
        let c = closed(Git::Read {
            unsaved_files: 2,
            unpushed_states: Some(1),
        });
        let a = c.answer();
        assert_eq!(a["ended_commands"][0], "npm run dev");
        assert_eq!(a["ended_published_servers"][0], 5173);
        assert_eq!(a["git"]["unsaved_files"], 2);
        assert_eq!(a["git"]["unpushed_states"], 1);
        assert!(
            a["git"]["note"]
                .as_str()
                .unwrap()
                .contains("does not save or push")
        );
        assert_eq!(a["profile"]["attached"], false);
        let text = c.text();
        assert!(text.contains("npm run dev"), "{text}");
        assert_eq!(text.lines().count(), 5, "{text}");
    }

    #[test]
    fn a_project_that_did_not_run_gives_the_last_known_git_or_none() {
        // closing.md kritérium 2.
        assert!(matches!(last_known(None), Git::NotKnown));
        let c = closed(Git::NotKnown);
        assert_eq!(c.answer()["git"]["git_status"], "unknown");
        assert!(
            c.answer()["git"]["note"]
                .as_str()
                .unwrap()
                .contains("next work")
        );
        let c = closed(Git::LastKnown {
            unsaved_files: 1,
            unpushed_states: Some(0),
            at: 1_700_000_000,
        });
        let a = c.answer();
        assert_eq!(a["git"]["last_known_at"], 1_700_000_000u64);
        assert!(
            a["git"]["last_known"]
                .as_str()
                .unwrap()
                .starts_with("last known state from")
        );
        assert!(c.has_unsaved_work());
        assert!(c.text().contains("1"));
    }

    #[test]
    fn clean_git_has_no_warning() {
        let c = closed(Git::Read {
            unsaved_files: 0,
            unpushed_states: Some(0),
        });
        assert!(c.answer()["git"].get("note").is_none());
        assert!(!c.has_unsaved_work());
        assert!(matches!(
            git_of(Err(crate::git_changes::NO_GIT.to_owned())),
            Git::NoGit
        ));
    }
}
