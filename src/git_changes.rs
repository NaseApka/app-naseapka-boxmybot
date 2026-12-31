//! Changes, saved states and versions (spec features/github/changes.md,
//! mcp/R21, github/R14–R16). Everything is read from git; the only thing
//! kept is git itself. Commands run through a [`Git`], in Linux under the
//! user of the project, in tests in a temporary folder.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Default)]
pub struct Out {
    pub code: Option<u32>,
    pub stdout: String,
    pub stderr: String,
}

impl Out {
    fn ok(&self) -> bool {
        self.code == Some(0)
    }
}

pub type Running<'a> = Pin<Box<dyn Future<Output = Result<Out, String>> + Send + 'a>>;
pub type RunningMany<'a> = Pin<Box<dyn Future<Output = Result<Vec<Out>, String>> + Send + 'a>>;

/// Runs `git` with the arguments in the project folder.
pub trait Git: Send + Sync {
    fn git(&self, args: Vec<String>) -> Running<'_>;

    /// Several commands that only read, in one go: starting each on its own
    /// takes about a second in Linux. One result for each command.
    fn git_many(&self, commands: Vec<Vec<String>>) -> RunningMany<'_> {
        Box::pin(async move {
            let mut outs = Vec::new();
            for command in commands {
                outs.push(self.git(command).await?);
            }
            Ok(outs)
        })
    }

    /// Saves the name of a change to the configuration of the project, which
    /// is read-only for git in Linux.
    fn describe(&self, _branch: &str, _name: &str) -> Result<(), String> {
        Ok(())
    }
}

const CHANGE: &str = "change/";
const DISCARDED: &str = "discarded/";
pub const NO_GIT: &str = "the project has no git yet; call init_git (or the user clicks Zapnout git in the project detail), then try again";

/// Commands that never change the repository.
const READS: [&str; 7] = [
    "config",
    "for-each-ref",
    "log",
    "merge-base",
    "rev-list",
    "rev-parse",
    "status",
];
/// Names of changes (`branch.<name>.description`).
const NAMES: [&str; 3] = [
    "config",
    "--get-regexp",
    "^branch\\.change/.*\\.description$",
];
const BRANCHES: [&str; 4] = [
    "for-each-ref",
    "--format=%(refname:short)",
    "refs/heads/change",
    "refs/heads/discarded",
];
const VERSIONS: [&str; 4] = [
    "for-each-ref",
    "--sort=-creatordate",
    "--format=%(refname:short)%09%(creatordate:short)",
    "refs/tags/v*",
];

fn log_args(range: &str) -> [&str; 5] {
    [
        "log",
        "--first-parent",
        "-20",
        "--format=%H%x09%cs%x09%s",
        range,
    ]
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

/// Lowercase letters without diacritics, digits and `-`, at most 40.
pub fn slug(name: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let mut out = String::new();
    for c in name.nfd().filter(|c| c.is_ascii()) {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let mut out: String = out.trim_end_matches('-').chars().take(40).collect();
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "change".to_owned()
    } else {
        out
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChangeInfo {
    pub name: String,
    pub branch: String,
    pub date: String,
    pub saved_states: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Status {
    pub main_branch: String,
    pub current_change: Option<ChangeInfo>,
    pub postponed_changes: Vec<ChangeInfo>,
    pub unsaved_files: u32,
    pub unpushed_states: Option<u32>,
    pub last_version: Option<String>,
    pub accepted_since_version: bool,
    /// Something the table of operations does not describe.
    pub unusual: Option<String>,
    pub next_steps: Vec<String>,
}

/// What the user does in Změny a verze of the detail (`github/R15`, `github/R16`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    Accept,
    Postpone,
    Resume(String),
    Discard(String),
    Restore(String),
    CreateVersion,
}

/// The last known status of a project for the window, with when it was
/// read and what the last operation said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub overview: Option<Overview>,
    pub at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Files of a conflict of the last Přijmout.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conflict: Vec<String>,
}

impl Changes<'_> {
    /// Carries out an operation of the window.
    pub async fn apply(&self, op: &Op) -> R<Value> {
        match op {
            Op::Accept => self.accept_change().await,
            Op::Postpone => self.postpone_change().await,
            Op::Resume(c) => self.resume_change(c).await,
            Op::Discard(c) => self.discard_change(c).await,
            Op::Restore(t) => self.restore_state(t).await,
            Op::CreateVersion => self.create_version().await,
        }
    }
}

/// A state the files can go back to (Vrátit k…, `github/R14`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Target {
    /// What `restore_state` takes.
    pub reference: String,
    pub date: String,
    pub title: String,
    pub kind: TargetKind,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    SavedState,
    Accepted,
    Version,
}

/// Everything the detail of a project shows (`github/R15`, `github/R16`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Overview {
    pub status: Status,
    /// Newest first: tag and date.
    pub versions: Vec<(String, String)>,
    pub targets: Vec<Target>,
}

pub struct Changes<'a> {
    git: &'a dyn Git,
    /// Answers read ahead by [`Changes::read_ahead`]; a command that may
    /// change the repository forgets them.
    ahead: Mutex<HashMap<Vec<String>, Out>>,
    /// Today as `YYYY-MM-DD` and the time `HHMM`; given, so tests are fixed.
    pub today: String,
    pub now_hhmm: String,
}

type R<T> = Result<T, String>;

impl<'a> Changes<'a> {
    pub fn new(git: &'a dyn Git, today: String, now_hhmm: String) -> Self {
        Self {
            git,
            ahead: Mutex::default(),
            today,
            now_hhmm,
        }
    }

    fn ahead(&self) -> std::sync::MutexGuard<'_, HashMap<Vec<String>, Out>> {
        self.ahead.lock().unwrap_or_else(|e| e.into_inner())
    }

    async fn run(&self, list: &[&str]) -> R<Out> {
        let command = args(list);
        if let Some(out) = self.ahead().get(&command) {
            return Ok(out.clone());
        }
        if !READS.contains(&list[0]) {
            self.ahead().clear();
        }
        self.git.git(command).await
    }

    /// Runs commands that only read together, for the next [`Changes::run`]
    /// of them. A failure is left to the commands run one by one.
    async fn read_ahead(&self, commands: &[&[&str]]) {
        let commands: Vec<Vec<String>> = commands.iter().map(|c| args(c)).collect();
        if let Ok(outs) = self.git.git_many(commands.clone()).await
            && outs.len() == commands.len()
        {
            self.ahead().extend(commands.into_iter().zip(outs));
        }
    }

    /// Runs and fails with the message of git.
    async fn must(&self, list: &[&str]) -> R<String> {
        let out = self.run(list).await?;
        if out.ok() {
            Ok(out.stdout)
        } else {
            Err(format!(
                "git {} failed: {}",
                list.join(" "),
                out.stderr.trim()
            ))
        }
    }

    async fn exists(&self, reference: &str) -> R<bool> {
        Ok(self
            .run(&["rev-parse", "-q", "--verify", reference])
            .await?
            .ok())
    }

    async fn has_git(&self) -> R<bool> {
        Ok(self.run(&["rev-parse", "--git-dir"]).await?.ok())
    }

    /// `main`, or what `origin/HEAD` names, or the only one of main/master.
    pub async fn main_branch(&self) -> R<String> {
        let origin = self
            .run(&["symbolic-ref", "-q", "--short", "refs/remotes/origin/HEAD"])
            .await?;
        if origin.ok() {
            let name = origin
                .stdout
                .trim()
                .trim_start_matches("origin/")
                .to_owned();
            if !name.is_empty() {
                return Ok(name);
            }
        }
        let main = self.exists("refs/heads/main").await?;
        let master = self.exists("refs/heads/master").await?;
        match (main, master) {
            (true, false) => Ok("main".into()),
            (false, true) => Ok("master".into()),
            (false, false) => {
                // A new repository: main is not born yet.
                let head = self.run(&["symbolic-ref", "-q", "--short", "HEAD"]).await?;
                if head.stdout.trim() == "main" || head.stdout.trim().is_empty() {
                    Ok("main".into())
                } else {
                    Err("cannot tell the main branch; rename it to main".into())
                }
            }
            (true, true) => Err(
                "both main and master exist and origin/HEAD does not say which is the main branch; rename the main one to main".into(),
            ),
        }
    }

    async fn current_branch(&self) -> R<Option<String>> {
        let out = self.run(&["symbolic-ref", "-q", "--short", "HEAD"]).await?;
        Ok(out.ok().then(|| out.stdout.trim().to_owned()))
    }

    async fn unsaved(&self) -> R<u32> {
        let out = self.must(&["status", "--porcelain=v1", "-z"]).await?;
        Ok(out.split('\0').filter(|e| e.len() > 3).count() as u32)
    }

    /// Makes sure main has a commit, so changes can branch from it.
    async fn born(&self, main: &str) -> R<()> {
        if !self.exists(&format!("refs/heads/{main}")).await? {
            let current = self.current_branch().await?;
            if current.as_deref() != Some(main) {
                self.must(&["symbolic-ref", "HEAD", &format!("refs/heads/{main}")])
                    .await?;
            }
            self.must(&["commit", "--allow-empty", "-q", "-m", "Start of history"])
                .await?;
        }
        Ok(())
    }

    async fn change_info(&self, branch: &str, main: &str) -> R<ChangeInfo> {
        let rest = branch.trim_start_matches(CHANGE);
        let date = rest.get(..10).unwrap_or("").to_owned();
        let count = self
            .must(&["rev-list", "--count", &format!("{main}..{branch}")])
            .await
            .unwrap_or_default();
        let first = self
            .run(&[
                "log",
                "--reverse",
                "--format=%s",
                &format!("{main}..{branch}"),
            ])
            .await?;
        let described = self.run(&NAMES).await?;
        let key = format!("branch.{branch}.description ");
        let described = described
            .stdout
            .lines()
            .rev()
            .find_map(|l| l.strip_prefix(&key))
            .filter(|n| !n.trim().is_empty());
        let name = described
            .or_else(|| {
                let first = first.stdout.lines().next();
                first.filter(|l| !l.starts_with("Auto-save before"))
            })
            .map(str::to_owned)
            .unwrap_or_else(|| rest.get(11..).unwrap_or(rest).replace('-', " "));
        Ok(ChangeInfo {
            name,
            branch: branch.to_owned(),
            date,
            saved_states: count.trim().parse().unwrap_or(0),
        })
    }

    pub async fn status(&self) -> R<Status> {
        self.ahead().clear();
        self.read_ahead(&[
            &["rev-parse", "--git-dir"],
            &["symbolic-ref", "-q", "--short", "refs/remotes/origin/HEAD"],
            &["rev-parse", "-q", "--verify", "refs/heads/main"],
            &["rev-parse", "-q", "--verify", "refs/heads/master"],
            &["symbolic-ref", "-q", "--short", "HEAD"],
            &["rev-parse", "-q", "--verify", "MERGE_HEAD"],
            &BRANCHES,
            &NAMES,
            &["status", "--porcelain=v1", "-z"],
            &["rev-list", "--count", "@{u}..HEAD"],
            &["tag", "-l", "v*"],
            &VERSIONS,
        ])
        .await;
        if !self.has_git().await? {
            return Err(NO_GIT.into());
        }
        let main = self.main_branch().await?;
        let current = self.current_branch().await?;
        let mut unusual = None;
        if self.exists("MERGE_HEAD").await? {
            unusual = Some("a merge is in progress: finish it (resolve files, git add, git commit) or run git merge --abort".to_owned());
        } else if current.is_none() {
            unusual = Some(
                "HEAD is detached: switch to a branch (git switch main or a change)".to_owned(),
            );
        }
        let main_born = self.exists(&format!("refs/heads/{main}")).await?;
        let listed = self.must(&BRANCHES).await?;
        let branches: Vec<&str> = listed.lines().collect();
        let last_version = self.last_version().await?;
        self.read_branches_ahead(&main, main_born, &branches, last_version.as_deref())
            .await;
        let mut current_change = None;
        let mut postponed = Vec::new();
        for branch in branches.iter().filter(|b| b.starts_with(CHANGE)) {
            let rest = &branch[CHANGE.len()..];
            if branches.contains(&format!("{DISCARDED}{rest}").as_str()) {
                continue;
            }
            if current.as_deref() == Some(*branch) {
                current_change = Some(self.change_info(branch, &main).await?);
                continue;
            }
            let accepted = main_born
                && self
                    .run(&["merge-base", "--is-ancestor", branch, &main])
                    .await?
                    .ok();
            if !accepted {
                postponed.push(self.change_info(branch, &main).await?);
            }
        }
        let unsaved = self.unsaved().await?;
        let upstream = self.run(&["rev-list", "--count", "@{u}..HEAD"]).await?;
        let unpushed = upstream
            .ok()
            .then(|| upstream.stdout.trim().parse().unwrap_or(0));
        let accepted_since_version = match (&last_version, main_born) {
            (Some(v), true) => {
                self.must(&["rev-list", "--count", &format!("{v}..{main}")])
                    .await?
                    .trim()
                    != "0"
            }
            (None, true) => {
                self.must(&["rev-list", "--count", "--merges", &main])
                    .await?
                    .trim()
                    != "0"
            }
            _ => false,
        };
        let mut next_steps = Vec::new();
        if let Some(u) = &unusual {
            next_steps.push(u.clone());
        } else {
            if current_change.is_none() && unsaved > 0 {
                next_steps.push("start a change (start_change) and save the state".into());
            } else if unsaved > 0 {
                next_steps.push("save the state (save_state)".into());
            }
            if current_change.as_ref().is_some_and(|c| c.saved_states > 0) && unsaved == 0 {
                next_steps.push(
                    "when the user is happy with it, accept the change (accept_change)".into(),
                );
            }
            if unpushed.unwrap_or(0) > 0 {
                next_steps.push("push the saved states (git push)".into());
            }
        }
        Ok(Status {
            main_branch: main,
            current_change,
            postponed_changes: postponed,
            unsaved_files: unsaved,
            unpushed_states: unpushed,
            last_version,
            accepted_since_version,
            unusual,
            next_steps,
        })
    }

    /// What [`Changes::status`] and [`Changes::overview`] ask about the
    /// branches found.
    async fn read_branches_ahead(
        &self,
        main: &str,
        main_born: bool,
        branches: &[&str],
        last_version: Option<&str>,
    ) {
        if !main_born {
            return;
        }
        let mut commands = vec![
            args(&log_args(main)),
            args(&log_args(&format!("{main}..HEAD"))),
            match last_version {
                Some(v) => args(&["rev-list", "--count", &format!("{v}..{main}")]),
                None => args(&["rev-list", "--count", "--merges", main]),
            },
        ];
        for branch in branches.iter().filter(|b| b.starts_with(CHANGE)) {
            let range = format!("{main}..{branch}");
            commands.push(args(&["merge-base", "--is-ancestor", branch, main]));
            commands.push(args(&["rev-list", "--count", &range]));
            commands.push(args(&["log", "--reverse", "--format=%s", &range]));
        }
        let commands: Vec<Vec<&str>> = commands
            .iter()
            .map(|c| c.iter().map(String::as_str).collect())
            .collect();
        let commands: Vec<&[&str]> = commands.iter().map(Vec::as_slice).collect();
        self.read_ahead(&commands).await;
    }

    async fn last_version(&self) -> R<Option<String>> {
        let tags = self.must(&["tag", "-l", "v*"]).await?;
        Ok(tags
            .lines()
            .filter_map(|t| Some((t.strip_prefix('v')?.parse::<u64>().ok()?, t)))
            .max()
            .map(|(_, t)| t.to_owned()))
    }

    async fn refuse_unusual(&self) -> R<Status> {
        let status = self.status().await?;
        if let Some(u) = &status.unusual {
            return Err(u.clone());
        }
        Ok(status)
    }

    /// Saves unsaved work before an operation (`mcp/R21`); returns the
    /// status after it.
    async fn auto_save(&self, operation: &str) -> R<Status> {
        let status = self.refuse_unusual().await?;
        if status.unsaved_files == 0 {
            return Ok(status);
        }
        if status.current_change.is_none() {
            self.born(&status.main_branch).await?;
            let branch = self
                .free_branch(&format!("{}-unsaved-{}", self.today, self.now_hhmm))
                .await?;
            self.must(&["switch", "-q", "-c", &branch]).await?;
        }
        self.must(&["add", "-A"]).await?;
        let message = format!("Auto-save before {operation}");
        self.must(&["commit", "-q", "-m", &message]).await?;
        self.status().await
    }

    async fn free_branch(&self, base: &str) -> R<String> {
        let mut n = 1;
        loop {
            let name = if n == 1 {
                format!("{CHANGE}{base}")
            } else {
                format!("{CHANGE}{base}-{n}")
            };
            if !self.exists(&format!("refs/heads/{name}")).await? {
                return Ok(name);
            }
            n += 1;
        }
    }

    pub async fn start_change(&self, name: &str) -> R<Value> {
        let status = self.refuse_unusual().await?;
        let main = status.main_branch.clone();
        self.born(&main).await?;
        if status.current_change.is_some() {
            self.auto_save("start a change").await?;
            self.must(&["switch", "-q", &main]).await?;
        }
        let branch = self
            .free_branch(&format!("{}-{}", self.today, slug(name)))
            .await?;
        // Unsaved edits of main move along with the switch.
        self.must(&["switch", "-q", "-c", &branch]).await?;
        self.must(&["commit", "-q", "--allow-empty", "-m", name])
            .await?;
        // Without it the name comes from the first saved state.
        if let Err(e) = self.git.describe(&branch, name) {
            crate::logbook::warning(
                crate::logbook::Component::Files,
                "change_name_not_saved",
                "files/git_describe",
            )
            .detail(&e)
            .log();
        }
        self.answer(json!({"started": branch})).await
    }

    pub async fn save_state(&self, message: &str, change_name: Option<&str>) -> R<Value> {
        let status = self.refuse_unusual().await?;
        if status.current_change.is_none() {
            match change_name {
                Some(name) => {
                    self.start_change(name).await?;
                }
                None => {
                    return Err("no change is in progress; start one with start_change, or pass change_name".into());
                }
            }
        }
        self.must(&["add", "-A"]).await?;
        if self.run(&["diff", "--cached", "--quiet"]).await?.ok() {
            return self
                .answer(json!({"saved": false, "reason": "nothing to save"}))
                .await;
        }
        self.must(&["commit", "-q", "-m", message]).await?;
        self.answer(json!({"saved": true})).await
    }

    /// Saves the present state as a state to return to, like before a
    /// return (`github/R14`), here before a migration of a template
    /// (`templates/R12`); in the change in progress or a new one. Returns
    /// the commit.
    pub async fn save_before(&self, message: &str) -> R<String> {
        let status = self.refuse_unusual().await?;
        if status.current_change.is_none() {
            self.born(&status.main_branch).await?;
            let branch = self
                .free_branch(&format!("{}-{}", self.today, slug(message)))
                .await?;
            self.must(&["switch", "-q", "-c", &branch]).await?;
            let _ = self.git.describe(&branch, message);
        }
        self.must(&["add", "-A"]).await?;
        self.must(&["commit", "-q", "--allow-empty", "-m", message])
            .await?;
        Ok(self.must(&["rev-parse", "HEAD"]).await?.trim().to_owned())
    }

    pub async fn show_diff(&self, against: Option<&str>, include_content: bool) -> R<Value> {
        let status = self.status().await?;
        let base = against.unwrap_or(&status.main_branch).to_owned();
        let committed = self.must(&["diff", "--numstat", &base, "HEAD"]).await?;
        let unsaved = self.must(&["diff", "--numstat", "HEAD"]).await?;
        let untracked = self
            .must(&["ls-files", "--others", "--exclude-standard"])
            .await?;
        let files = |text: &str| -> Vec<Value> {
            text.lines()
                .filter_map(|l| {
                    let mut p = l.splitn(3, '\t');
                    let (added, removed, path) = (p.next()?, p.next()?, p.next()?);
                    Some(json!({"path": path, "added": added, "removed": removed}))
                })
                .collect()
        };
        let mut answer = json!({
            "against": base,
            "saved_differences": files(&committed),
            "unsaved_differences": files(&unsaved),
            "new_unsaved_files": untracked.lines().collect::<Vec<_>>(),
        });
        if include_content {
            let content = self.must(&["diff", &base]).await?;
            answer["content"] = content.into();
        }
        self.answer(answer).await
    }

    pub async fn postpone_change(&self) -> R<Value> {
        let status = self.auto_save("postponing").await?;
        if status.current_change.is_none() {
            return Err("no change is in progress".into());
        }
        self.must(&["switch", "-q", &status.main_branch]).await?;
        self.answer(json!({"postponed": true})).await
    }

    async fn find_change(&self, change: &str) -> R<String> {
        let status = self.status().await?;
        let all = status
            .postponed_changes
            .iter()
            .chain(status.current_change.iter());
        for c in all {
            if c.branch == change
                || c.branch.trim_start_matches(CHANGE) == change
                || c.name == change
            {
                return Ok(c.branch.clone());
            }
        }
        Err(format!("no change \"{change}\"; get_git_status lists them"))
    }

    pub async fn resume_change(&self, change: &str) -> R<Value> {
        let branch = self.find_change(change).await?;
        self.auto_save("resuming another change").await?;
        self.must(&["switch", "-q", &branch]).await?;
        self.answer(json!({"resumed": branch})).await
    }

    pub async fn accept_change(&self) -> R<Value> {
        let status = self.auto_save("accepting").await?;
        let Some(change) = status.current_change else {
            return Err("no change is in progress; resume_change first".into());
        };
        let main = status.main_branch;
        self.must(&["switch", "-q", &main]).await?;
        let message = format!("Accept change: {}", change.name);
        let merged = self
            .run(&["merge", "--no-ff", "-q", "-m", &message, &change.branch])
            .await?;
        if merged.ok() {
            return self.answer(json!({"accepted": change.branch})).await;
        }
        let conflicts = self
            .must(&["diff", "--name-only", "--diff-filter=U"])
            .await
            .unwrap_or_default();
        let _ = self.run(&["merge", "--abort"]).await?;
        self.must(&["switch", "-q", &change.branch]).await?;
        let mut answer = self
            .answer(json!({
                "accepted": false,
                "conflict_files": conflicts.lines().collect::<Vec<_>>(),
                "how_to_resolve": format!("in the change run git merge {main}, resolve the files, save the state and accept the change again"),
            }))
            .await?;
        answer["project_git_status"]["next_steps"] =
            json!(["resolve the conflict", "accept the change again"]);
        Ok(answer)
    }

    pub async fn discard_change(&self, change: &str) -> R<Value> {
        let branch = self.find_change(change).await?;
        let status = self.auto_save("discarding").await?;
        let rest = branch.trim_start_matches(CHANGE);
        self.must(&["branch", &format!("{DISCARDED}{rest}"), &branch])
            .await?;
        if status
            .current_change
            .as_ref()
            .is_some_and(|c| c.branch == branch)
        {
            self.must(&["switch", "-q", &status.main_branch]).await?;
        }
        self.must(&["branch", "-q", "-D", &branch]).await?;
        self.answer(json!({"discarded": branch, "kept_in": format!("{DISCARDED}{rest}")}))
            .await
    }

    /// Back to a saved state, main or a version, as a new state (`github/R14`).
    pub async fn restore_state(&self, target: &str) -> R<Value> {
        let status = self.auto_save("restoring").await?;
        let commit = self
            .must(&["rev-parse", "--verify", &format!("{target}^{{commit}}")])
            .await
            .map_err(|_| format!("unknown target \"{target}\"; use a saved state, main or v<N>"))?;
        let commit = commit.trim().to_owned();
        let main = status.main_branch.clone();
        let in_change = match &status.current_change {
            Some(_) => {
                self.run(&["merge-base", "--is-ancestor", &commit, "HEAD"])
                    .await?
                    .ok()
                    && !self
                        .run(&["merge-base", "--is-ancestor", &commit, &main])
                        .await?
                        .ok()
            }
            None => false,
        };
        let title = format!("Restore to {target}");
        if !in_change {
            if status.current_change.is_some() {
                self.must(&["switch", "-q", &main]).await?;
            }
            self.born(&main).await?;
            let branch = self
                .free_branch(&format!("{}-{}", self.today, slug(&title)))
                .await?;
            self.must(&["switch", "-q", "-c", &branch]).await?;
            self.must(&["commit", "-q", "--allow-empty", "-m", &title])
                .await?;
        }
        let changed = self
            .must(&["diff", "--name-status", "--no-renames", "HEAD", &commit])
            .await?;
        let mut kept = Vec::new();
        for line in changed.lines() {
            let Some((kind, path)) = line.split_once('\t') else {
                continue;
            };
            let parts: Vec<String> = path.split('/').map(str::to_owned).collect();
            if crate::protected::by_name(&parts) {
                kept.push(path.to_owned());
                continue;
            }
            if kind == "A" || kind == "M" || kind == "T" {
                self.must(&["checkout", &commit, "--", path]).await?;
            } else if kind == "D" {
                self.must(&["rm", "-q", "--", path]).await?;
            }
        }
        self.must(&["add", "-A"]).await?;
        if !self.run(&["diff", "--cached", "--quiet"]).await?.ok() {
            self.must(&["commit", "-q", "-m", &title]).await?;
        }
        let mut answer = json!({"restored_to": target});
        if !kept.is_empty() {
            answer["protected_files_unchanged"] = kept.into();
            answer["note"] =
                "protected files stay as they are; only the user can change them".into();
        }
        self.answer(answer).await
    }

    pub async fn create_version(&self) -> R<Value> {
        let status = self.refuse_unusual().await?;
        let main = status.main_branch.clone();
        if !self.exists(&format!("refs/heads/{main}")).await? {
            return Err("the main branch has no saved state yet".into());
        }
        let on_tip = self
            .must(&["tag", "--points-at", &main, "-l", "v*"])
            .await?;
        if let Some(tag) = on_tip.lines().find(|t| t[1..].parse::<u64>().is_ok()) {
            return self
                .answer(json!({"created": false, "reason": format!("the last state of {main} is already version {tag}")}))
                .await;
        }
        let next = match &status.last_version {
            Some(v) => v[1..].parse::<u64>().unwrap_or(0) + 1,
            None => 1,
        };
        let tag = format!("v{next}");
        let message = format!("Version {next} – {}", self.today);
        self.must(&["tag", "-a", &tag, "-m", &message, &main])
            .await?;
        self.answer(json!({"created": tag})).await
    }

    /// The status with versions and states to go back to, for the window.
    pub async fn overview(&self) -> R<Overview> {
        let status = self.status().await?;
        let tags = self.must(&VERSIONS).await?;
        let versions: Vec<(String, String)> = tags
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter(|(t, _)| t[1..].parse::<u64>().is_ok())
            .map(|(t, d)| (t.to_owned(), d.to_owned()))
            .collect();
        let mut targets = Vec::new();
        let main = status.main_branch.clone();
        let log = |range: String, kind: TargetKind| async move {
            let out = self.run(&log_args(&range)).await?;
            let list: Vec<Target> = if out.ok() {
                out.stdout
                    .lines()
                    .filter_map(|l| {
                        let mut parts = l.splitn(3, '\t');
                        Some(Target {
                            reference: parts.next()?.to_owned(),
                            date: parts.next()?.to_owned(),
                            title: parts.next().unwrap_or_default().to_owned(),
                            kind,
                        })
                    })
                    .collect()
            } else {
                Vec::new()
            };
            Ok::<_, String>(list)
        };
        if status.current_change.is_some() && self.exists(&format!("refs/heads/{main}")).await? {
            targets.extend(log(format!("{main}..HEAD"), TargetKind::SavedState).await?);
        }
        if self.exists(&format!("refs/heads/{main}")).await? {
            targets.extend(log(main.clone(), TargetKind::Accepted).await?);
        }
        for (tag, date) in &versions {
            targets.push(Target {
                reference: tag.clone(),
                date: date.clone(),
                title: tag.clone(),
                kind: TargetKind::Version,
            });
        }
        Ok(Overview {
            status,
            versions,
            targets,
        })
    }

    /// The result with `project_git_status` (`mcp/R21`).
    pub async fn answer(&self, mut result: Value) -> R<Value> {
        let status = self.status().await?;
        result["project_git_status"] = serde_json::to_value(&status).map_err(|e| e.to_string())?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct Local(PathBuf);

    /// Counts how many times Linux would start something.
    struct Counted(Local, std::sync::atomic::AtomicUsize);

    impl Git for Counted {
        fn git(&self, args: Vec<String>) -> Running<'_> {
            self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            self.0.git(args)
        }
        fn git_many(&self, commands: Vec<Vec<String>>) -> RunningMany<'_> {
            self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            self.0.git_many(commands)
        }
        fn describe(&self, branch: &str, name: &str) -> Result<(), String> {
            self.0.describe(branch, name)
        }
    }

    impl Git for Local {
        fn git(&self, args: Vec<String>) -> Running<'_> {
            let dir = self.0.clone();
            Box::pin(async move {
                let out = std::process::Command::new("git")
                    .args(&args)
                    .current_dir(&dir)
                    .env("GIT_AUTHOR_NAME", "BoxMyBot user")
                    .env("GIT_AUTHOR_EMAIL", "user@boxmybot.invalid")
                    .env("GIT_COMMITTER_NAME", "BoxMyBot user")
                    .env("GIT_COMMITTER_EMAIL", "user@boxmybot.invalid")
                    .env("GIT_CONFIG_NOSYSTEM", "1")
                    .env("HOME", &dir)
                    .output()
                    .map_err(|e| e.to_string())?;
                Ok(Out {
                    code: out.status.code().map(|c| c as u32),
                    stdout: String::from_utf8_lossy(&out.stdout).into(),
                    stderr: String::from_utf8_lossy(&out.stderr).into(),
                })
            })
        }
        fn describe(&self, branch: &str, name: &str) -> Result<(), String> {
            let fs = crate::project_fs::ProjectFs::open(&self.0).map_err(|e| e.to_string())?;
            fs.describe_branch(branch, name).map_err(|e| e.to_string())
        }
    }

    fn repo() -> (tempfile::TempDir, Local) {
        let dir = tempfile::tempdir().unwrap();
        let ok = std::process::Command::new("git")
            .args(["init", "-q", "-b", "main"])
            .current_dir(dir.path())
            .status()
            .unwrap();
        assert!(ok.success());
        let local = Local(dir.path().to_owned());
        (dir, local)
    }

    fn block<T>(f: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(f)
    }

    fn write(dir: &tempfile::TempDir, name: &str, text: &str) {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn changes(git: &Local) -> Changes<'_> {
        Changes::new(git, "2026-12-13".into(), "1015".into())
    }

    #[test]
    fn slugs() {
        assert_eq!(slug("Nová úvodní stránka!"), "nova-uvodni-stranka");
        assert_eq!(slug("***"), "change");
        assert_eq!(slug(&"a".repeat(60)).len(), 40);
    }

    /// Every start of a command in Linux takes about a second.
    #[test]
    fn few_commands_are_started() {
        let (dir, git) = repo();
        let c = changes(&git);
        block(async {
            for n in 0..4 {
                c.start_change(&format!("change {n}")).await.unwrap();
                std::fs::write(dir.path().join(format!("{n}.txt")), "x").unwrap();
                c.save_state("saved", None).await.unwrap();
            }
        });
        let counted = Counted(Local(dir.path().to_owned()), Default::default());
        let c = Changes::new(&counted, "2026-12-13".into(), "1015".into());
        let count = || counted.1.swap(0, std::sync::atomic::Ordering::Relaxed);
        let status = block(c.status()).unwrap();
        assert_eq!(status.postponed_changes.len(), 3);
        assert!(count() <= 2);
        block(c.overview()).unwrap();
        assert!(count() <= 2);
        block(c.start_change("another")).unwrap();
        let started = count();
        assert!(started <= 10, "{started}");
        // What was read ahead does not hide a later change.
        std::fs::write(dir.path().join("new.txt"), "x").unwrap();
        assert_eq!(block(c.status()).unwrap().unsaved_files, 1);
    }

    #[test]
    fn whole_cycle_keeps_main_until_accepted() {
        // Criterion 1, 5, 7.
        let (dir, git) = repo();
        let c = changes(&git);
        block(async {
            write(&dir, "index.html", "one");
            let started = c.start_change("Nová stránka").await.unwrap();
            assert_eq!(started["started"], "change/2026-12-13-nova-stranka");
            let saved = c.save_state("First page", None).await.unwrap();
            assert_eq!(saved["saved"], true);
            assert!(saved["project_git_status"]["next_steps"].is_array());
            let none = c.save_state("Again", None).await.unwrap();
            assert_eq!(none["saved"], false);
            // Main does not have the file until accepted.
            let main = c.must(&["ls-tree", "--name-only", "main"]).await.unwrap();
            assert!(!main.contains("index.html"));
            write(&dir, "index.html", "two");
            c.postpone_change().await.unwrap();
            let s = c.status().await.unwrap();
            assert_eq!(s.postponed_changes.len(), 1);
            assert_eq!(s.postponed_changes[0].name, "Nová stránka");
            assert!(s.current_change.is_none());
            c.resume_change("Nová stránka").await.unwrap();
            assert_eq!(
                std::fs::read_to_string(dir.path().join("index.html")).unwrap(),
                "two"
            );
            c.accept_change().await.unwrap();
            let main = c.must(&["ls-tree", "--name-only", "main"]).await.unwrap();
            assert!(main.contains("index.html"));
            let s = c.status().await.unwrap();
            assert!(s.postponed_changes.is_empty() && s.current_change.is_none());
            assert!(s.accepted_since_version);
            let v = c.create_version().await.unwrap();
            assert_eq!(v["created"], "v1");
            let again = c.create_version().await.unwrap();
            assert_eq!(again["created"], false);
            assert!(!c.status().await.unwrap().accepted_since_version);
        });
    }

    #[test]
    fn overview_lists_versions_and_states_to_go_back_to() {
        let (dir, git) = repo();
        let c = changes(&git);
        block(async {
            write(&dir, "a.txt", "1");
            c.start_change("A").await.unwrap();
            c.save_state("first", None).await.unwrap();
            c.accept_change().await.unwrap();
            c.create_version().await.unwrap();
            write(&dir, "a.txt", "2");
            c.start_change("B").await.unwrap();
            c.save_state("second", None).await.unwrap();
            let o = c.overview().await.unwrap();
            assert_eq!(o.versions.len(), 1);
            assert_eq!(o.versions[0].0, "v1");
            assert_eq!(o.status.current_change.as_ref().unwrap().name, "B");
            let saved: Vec<_> = o
                .targets
                .iter()
                .filter(|t| t.kind == TargetKind::SavedState)
                .map(|t| t.title.as_str())
                .collect();
            assert!(saved.contains(&"second"), "{saved:?}");
            assert!(o.targets.iter().any(|t| t.kind == TargetKind::Accepted));
            assert!(
                o.targets
                    .iter()
                    .any(|t| t.kind == TargetKind::Version && t.reference == "v1")
            );
            // Round trip through state.yaml.
            let text = serde_json::to_string(&o).unwrap();
            assert_eq!(serde_json::from_str::<Overview>(&text).unwrap(), o);
        });
    }

    #[test]
    fn name_of_a_change_is_the_description_of_its_branch() {
        let (_dir, git) = repo();
        let c = changes(&git);
        let name = r#"Nový "ceník" \ 2027"#;
        block(async {
            c.start_change(name).await.unwrap();
            // The first saved state no longer says the name.
            c.must(&["commit", "-q", "--amend", "--allow-empty", "-m", "jiný"])
                .await
                .unwrap();
            let change = c.status().await.unwrap().current_change.unwrap();
            assert_eq!(change.name, name);
            let description = format!("branch.{}.description", change.branch);
            let read = c.must(&["config", &description]).await.unwrap();
            assert_eq!(read.trim_end(), name);
        });
    }

    #[test]
    fn unsaved_edits_on_main_are_saved_into_a_new_change() {
        // Criterion 5: no operation loses unsaved edits.
        let (dir, git) = repo();
        let c = changes(&git);
        block(async {
            c.start_change("A").await.unwrap();
            c.save_state("a", None).await.unwrap();
            c.accept_change().await.unwrap();
            write(&dir, "draft.txt", "unsaved");
            c.restore_state("main").await.unwrap();
            let listed = c
                .must(&[
                    "for-each-ref",
                    "--format=%(refname:short)",
                    "refs/heads/change",
                ])
                .await
                .unwrap();
            assert!(listed.contains("unsaved-1015"), "{listed}");
            let kept = c
                .must(&["show", "change/2026-12-13-unsaved-1015:draft.txt"])
                .await
                .unwrap();
            assert_eq!(kept, "unsaved");
        });
    }

    #[test]
    fn conflict_leaves_main_and_change_as_they_were() {
        // Criterion 2.
        let (dir, git) = repo();
        let c = changes(&git);
        block(async {
            write(&dir, "a.txt", "base\n");
            c.start_change("base").await.unwrap();
            c.save_state("base", None).await.unwrap();
            c.accept_change().await.unwrap();
            c.start_change("left").await.unwrap();
            write(&dir, "a.txt", "left\n");
            c.save_state("left", None).await.unwrap();
            c.postpone_change().await.unwrap();
            c.start_change("right").await.unwrap();
            write(&dir, "a.txt", "right\n");
            c.save_state("right", None).await.unwrap();
            c.accept_change().await.unwrap();
            let main_before = c.must(&["rev-parse", "main"]).await.unwrap();
            c.resume_change("left").await.unwrap();
            let answer = c.accept_change().await.unwrap();
            assert_eq!(answer["conflict_files"], json!(["a.txt"]));
            assert_eq!(c.must(&["rev-parse", "main"]).await.unwrap(), main_before);
            let s = c.status().await.unwrap();
            assert_eq!(s.current_change.unwrap().name, "left");
            assert!(s.unusual.is_none());
        });
    }

    #[test]
    fn discarded_change_disappears_but_stays_reachable() {
        // Criterion 3.
        let (dir, git) = repo();
        let c = changes(&git);
        block(async {
            c.start_change("Pokus").await.unwrap();
            write(&dir, "x.txt", "x");
            c.save_state("x", None).await.unwrap();
            c.discard_change("Pokus").await.unwrap();
            let s = c.status().await.unwrap();
            assert!(s.current_change.is_none() && s.postponed_changes.is_empty());
            let kept = c
                .must(&["show", "discarded/2026-12-13-pokus:x.txt"])
                .await
                .unwrap();
            assert_eq!(kept, "x");
        });
    }

    #[test]
    fn restore_keeps_history_and_protected_files() {
        // Criterion 4.
        let (dir, git) = repo();
        let c = changes(&git);
        block(async {
            c.start_change("one").await.unwrap();
            write(&dir, "page.txt", "1");
            write(&dir, ".vscode/tasks.json", "old");
            c.save_state("one", None).await.unwrap();
            c.accept_change().await.unwrap();
            c.create_version().await.unwrap();
            c.start_change("two").await.unwrap();
            write(&dir, "page.txt", "2");
            write(&dir, ".vscode/tasks.json", "new");
            c.save_state("two", None).await.unwrap();
            c.accept_change().await.unwrap();
            let commits_before = c.must(&["rev-list", "--count", "--all"]).await.unwrap();
            let answer = c.restore_state("v1").await.unwrap();
            assert_eq!(
                std::fs::read_to_string(dir.path().join("page.txt")).unwrap(),
                "1"
            );
            assert_eq!(
                std::fs::read_to_string(dir.path().join(".vscode/tasks.json")).unwrap(),
                "new"
            );
            assert_eq!(
                answer["protected_files_unchanged"],
                json!([".vscode/tasks.json"])
            );
            let commits_after = c.must(&["rev-list", "--count", "--all"]).await.unwrap();
            assert!(
                commits_after.trim().parse::<u32>().unwrap()
                    > commits_before.trim().parse::<u32>().unwrap()
            );
        });
    }

    #[test]
    fn without_git_tools_say_how_to_turn_it_on() {
        // Criterion 8.
        let dir = tempfile::tempdir().unwrap();
        let git = Local(dir.path().to_owned());
        let c = changes(&git);
        let error = block(c.status()).unwrap_err();
        assert!(error.contains("init_git"));
    }
}
