//! The only access to files of a project, shared by the MCP tools and the
//! SFTP server (spec features/projects/files.md).
//!
//! A path is first resolved by the app's own rules (links stay inside the
//! project, protected paths, names) and then opened through `cap-std`
//! relatively to the already open project folder, which refuses to leave it
//! even when something changes in between. Operations that change the folder
//! structure run one at a time, so the agent cannot swap a checked folder.

use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use cap_std::ambient_authority;
use cap_std::fs::{Dir, File, Metadata, OpenOptions};

use crate::projects::{fold, name_problem};
use crate::protected;

/// Most links followed while resolving one path.
const MAX_LINKS: usize = 40;

#[derive(Debug)]
pub enum FsError {
    /// The path or a link leads outside the project.
    Outside,
    InvalidName(String, &'static str),
    /// An existing name differs only in letter case.
    CaseConflict(String),
    Protected(String),
    LinkLoop,
    NotSupported(&'static str),
    Io(io::Error),
}

impl fmt::Display for FsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Outside => write!(f, "the path leads outside the project folder"),
            Self::InvalidName(name, why) => write!(f, "invalid name \"{name}\": {why}"),
            Self::CaseConflict(existing) => write!(
                f,
                "\"{existing}\" already exists and differs only in letter case; use that name"
            ),
            Self::Protected(path) => write!(
                f,
                "\"{path}\" is protected: programs on the computer run commands by this file, so only \
                 the user can change it, outside of BoxMyBot. Reading is allowed"
            ),
            Self::LinkLoop => write!(f, "too many links in the path"),
            Self::NotSupported(what) => write!(f, "{what} not supported in the project folder"),
            Self::Io(e) if is_sharing_violation(e) => {
                write!(f, "the file is used by another program")
            }
            Self::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for FsError {}

impl From<io::Error> for FsError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

fn is_sharing_violation(e: &io::Error) -> bool {
    // ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION
    cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33))
}

pub type Result<T> = std::result::Result<T, FsError>;

/// A path without links, from the project folder down.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Real(Vec<String>);

impl Real {
    fn path(&self) -> PathBuf {
        if self.0.is_empty() {
            PathBuf::from(".")
        } else {
            self.0.iter().collect()
        }
    }

    fn prefix(&self, n: usize) -> Self {
        Self(self.0[..n].to_vec())
    }

    fn shown(&self) -> String {
        self.0.join("/")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub kind: Kind,
    pub size: u64,
    pub modified: Option<std::time::SystemTime>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Dir,
    Link,
}

fn kind_of(meta: &Metadata) -> Kind {
    if meta.is_symlink() {
        Kind::Link
    } else if meta.is_dir() {
        Kind::Dir
    } else {
        Kind::File
    }
}

fn entry(name: String, meta: &Metadata) -> Entry {
    Entry {
        name,
        kind: kind_of(meta),
        size: if meta.is_file() { meta.len() } else { 0 },
        modified: meta.modified().ok().map(|t| t.into_std()),
    }
}

/// How a file is opened for writing.
#[derive(Debug, Clone, Copy, Default)]
pub struct WriteMode {
    pub read: bool,
    pub append: bool,
    pub truncate: bool,
    pub create: bool,
    pub create_new: bool,
}

/// What `git init` writes in Windows; Linux works with the same files.
const GIT_CONFIG: &str = "\
[core]
\trepositoryformatversion = 0
\tfilemode = false
\tbare = false
\tlogallrefupdates = true
\tsymlinks = false
\tignorecase = true
";

/// What [`ProjectFs::git_facts`] found.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GitFacts {
    /// `.git` is a file: a worktree or a submodule.
    pub is_file: bool,
    pub shallow: bool,
    pub partial: bool,
    pub alternates: bool,
    pub lfs: bool,
    /// Names and addresses of remotes.
    pub remotes: Vec<(String, String)>,
    /// The current branch.
    pub head: Option<String>,
    pub config: String,
}

/// A quoted value of git configuration.
fn config_value(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// `[remote "name"]` sections with their `url`.
pub fn git_remotes(config: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut current: Option<String> = None;
    for line in config.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            current = line
                .strip_prefix("[remote \"")
                .and_then(|r| r.strip_suffix("\"]"))
                .map(str::to_owned);
        } else if let (Some(name), Some((key, value))) = (&current, line.split_once('='))
            && key.trim().eq_ignore_ascii_case("url")
            && !out.iter().any(|(n, _)| n == name)
        {
            out.push((name.clone(), value.trim().to_owned()));
        }
    }
    out
}

const GITIGNORE: &str = "\
.env*
!.env.example
*.pem
*.key
*.pfx
id_rsa*
credentials*.json
node_modules/
.venv/
venv/
__pycache__/
dist/
build/
tmp/
*.log
.DS_Store
Thumbs.db
";

pub struct ProjectFs {
    dir: Dir,
    /// Canonical location, to recognize absolute links back into the project.
    root: PathBuf,
    changes: Mutex<()>,
}

impl ProjectFs {
    pub fn open(project_dir: &Path) -> io::Result<Self> {
        let root = project_dir.canonicalize()?;
        Ok(Self {
            dir: Dir::open_ambient_dir(&root, ambient_authority())?,
            root,
            changes: Mutex::new(()),
        })
    }

    /// The real path of the project folder.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn lock(&self) -> MutexGuard<'_, ()> {
        // The guarded value is empty, a panic elsewhere cannot break it.
        self.changes.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Follows links by the app's rules. The last link is kept when
    /// `follow_last` is off. Missing components are kept as they are.
    fn resolve(&self, path: &str, follow_last: bool) -> Result<Real> {
        let mut todo = split(path)?;
        let mut real = Real(Vec::new());
        let mut links = 0;
        let mut missing = false;
        while let Some(part) = todo.pop() {
            if part == ".." {
                // Beyond a missing folder `..` has no meaning on disk.
                if missing {
                    return Err(io::Error::from(io::ErrorKind::NotFound).into());
                }
                real.0.pop().ok_or(FsError::Outside)?;
                continue;
            }
            // Checked everywhere, not only for new names: `config.` or
            // `config::$DATA` would open `config`.
            if let Some(problem) = name_problem(&part) {
                return Err(FsError::InvalidName(part, problem));
            }
            real.0.push(part);
            if missing {
                continue;
            }
            let here = real.path();
            let meta = match self.dir.symlink_metadata(&here) {
                Ok(meta) => meta,
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    missing = true;
                    continue;
                }
                Err(e) => return Err(e.into()),
            };
            self.refuse_short_name(&real)?;
            if !meta.is_symlink() || (todo.is_empty() && !follow_last) {
                continue;
            }
            links += 1;
            if links > MAX_LINKS {
                return Err(FsError::LinkLoop);
            }
            let target = self.dir.read_link_contents(&here)?;
            real.0.pop();
            if target.has_root() || target.is_absolute() {
                let inside = strip_root(&self.root, &target).ok_or(FsError::Outside)?;
                real.0.clear();
                todo.extend(split_native(&inside)?);
            } else {
                todo.extend(split_native(&target)?);
            }
        }
        Ok(real)
    }

    /// `GIT~1` opens `.git`. Such an alias is refused, the real name works.
    fn refuse_short_name(&self, real: &Real) -> Result<()> {
        let short = |n: &&String| n.contains('~') && !cfg!(target_os = "macos");
        let Some(name) = real.0.last().filter(short) else {
            return Ok(());
        };
        let wanted = fold(name);
        let names = self.names(&real.prefix(real.0.len() - 1))?;
        if names.iter().any(|n| fold(n) == wanted) {
            Ok(())
        } else {
            Err(FsError::InvalidName(
                name.clone(),
                "short 8.3 names are not supported, use the full name",
            ))
        }
    }

    fn names(&self, real: &Real) -> io::Result<Vec<String>> {
        self.dir
            .read_dir(real.path())?
            .map(|e| Ok(e?.file_name().to_string_lossy().into_owned()))
            .collect()
    }

    fn names_or_empty(&self, real: &Real) -> Vec<String> {
        self.names(real).unwrap_or_default()
    }

    /// Refuses to change a protected path; `creating` also refuses completing
    /// a git folder around an existing configuration.
    fn check_change(&self, real: &Real, creating: bool) -> Result<()> {
        if real.0.is_empty() {
            return Err(FsError::Protected(".".into()));
        }
        let mut listing = |n: usize| self.names_or_empty(&real.prefix(n));
        if protected::by_name(&real.0)
            || protected::in_bare_repo(&real.0, &mut listing)
            || (creating && protected::completes_repo(&real.0, &mut listing))
            || self.is_git_link(real, creating)?
        {
            return Err(FsError::Protected(real.shown()));
        }
        Ok(())
    }

    /// A `.git` that is not a folder points git to another configuration.
    fn is_git_link(&self, real: &Real, creating: bool) -> Result<bool> {
        if !real.0.last().is_some_and(|n| fold(n) == ".GIT") {
            return Ok(false);
        }
        match self.dir.symlink_metadata(real.path()) {
            Ok(meta) => Ok(kind_of(&meta) != Kind::Dir),
            // `create_dir` of a new `.git` passes `creating = false`.
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(creating),
            Err(e) => Err(e.into()),
        }
    }

    /// The name as stored on disk, when one equal up to letter case exists.
    fn stored_name(&self, real: &Real) -> Result<Option<String>> {
        let Some(name) = real.0.last() else {
            return Ok(None);
        };
        let wanted = fold(name);
        let names = match self.names(&real.prefix(real.0.len() - 1)) {
            Ok(names) => names,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        if names.contains(name) {
            return Ok(Some(name.clone()));
        }
        Ok(names.into_iter().find(|n| fold(n) == wanted))
    }

    /// Letter case must match an existing entry (`projects/R13`).
    fn check_case(&self, real: &Real) -> Result<()> {
        match self.stored_name(real)? {
            Some(stored) if Some(&stored) != real.0.last() => Err(FsError::CaseConflict(stored)),
            _ => Ok(()),
        }
    }

    /// Also the parents: `Src/a` must not create a folder next to `src`.
    fn check_case_all(&self, real: &Real) -> Result<()> {
        (1..=real.0.len()).try_for_each(|n| self.check_case(&real.prefix(n)))
    }

    pub fn open_read(&self, path: &str) -> Result<File> {
        Ok(self.dir.open(self.resolve(path, true)?.path())?)
    }

    pub fn read(&self, path: &str) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        self.open_read(path)?.read_to_end(&mut out)?;
        Ok(out)
    }

    /// Opens a file for writing (SFTP).
    pub fn open_write(&self, path: &str, mode: WriteMode) -> Result<File> {
        let _guard = self.lock();
        let creating = mode.create || mode.create_new;
        // A new file must not appear at the far end of a link.
        let real = self.resolve(path, !mode.create_new)?;
        self.check_change(&real, creating)?;
        self.check_case_all(&real)?;
        let mut options = OpenOptions::new();
        options
            .read(mode.read)
            .write(!mode.append)
            .append(mode.append)
            .truncate(mode.truncate && !mode.append)
            .create(mode.create)
            .create_new(mode.create_new);
        Ok(self.dir.open_with(real.path(), &options)?)
    }

    /// Replaces the whole file at once, creating missing folders.
    pub fn write(&self, path: &str, content: &[u8]) -> Result<()> {
        let _guard = self.lock();
        let real = self.resolve(path, true)?;
        self.replace(&real, content)
    }

    /// Reads, changes and writes a file; no other change gets in between. An
    /// error from `change` leaves the file alone.
    pub fn update<E: From<FsError>>(
        &self,
        path: &str,
        change: impl FnOnce(Vec<u8>) -> std::result::Result<Vec<u8>, E>,
    ) -> std::result::Result<(), E> {
        let _guard = self.lock();
        let real = self.resolve(path, true)?;
        // Protection is reported before the content is looked at.
        self.check_change(&real, false)?;
        let content = self.dir.read(real.path()).map_err(FsError::from)?;
        Ok(self.replace(&real, &change(content)?)?)
    }

    fn replace(&self, real: &Real, content: &[u8]) -> Result<()> {
        self.check_change(real, true)?;
        self.check_case_all(real)?;
        if let Ok(meta) = self.dir.symlink_metadata(real.path())
            && !meta.is_file()
        {
            return Err(io::Error::from(io::ErrorKind::IsADirectory).into());
        }
        let parent = real.prefix(real.0.len() - 1);
        for n in 1..=parent.0.len() {
            let folder = real.prefix(n);
            if self.dir.symlink_metadata(folder.path()).is_err() {
                self.check_change(&folder, true)?;
                self.dir.create_dir(folder.path())?;
            }
        }
        let name = format!(".boxmybot-{:016x}.tmp", crate::store::random_u64()?);
        let temp = parent.path().join(name);
        let result = (|| {
            let options = OpenOptions::new().write(true).create_new(true).clone();
            let mut file = self.dir.open_with(&temp, &options)?;
            file.write_all(content)?;
            // A replaced script stays executable, a new file never is.
            #[cfg(unix)]
            if let Ok(old) = self.dir.symlink_metadata(real.path()) {
                file.set_permissions(old.permissions())?;
            }
            file.sync_all()?;
            drop(file);
            self.dir.rename(&temp, &self.dir, real.path())
        })();
        if result.is_err() {
            let _ = self.dir.remove_file(&temp);
        }
        Ok(result?)
    }

    pub fn create_dir(&self, path: &str) -> Result<()> {
        let _guard = self.lock();
        let real = self.resolve(path, false)?;
        let git = real.0.last().is_some_and(|n| fold(n) == ".GIT");
        // `git init` may make a new `.git`; its configuration stays protected.
        self.check_change(&real, !git)?;
        self.check_case_all(&real)?;
        Ok(self.dir.create_dir(real.path())?)
    }

    pub fn remove_file(&self, path: &str) -> Result<()> {
        let _guard = self.lock();
        let real = self.resolve(path, false)?;
        self.check_change(&real, false)?;
        Ok(self.dir.remove_file(real.path())?)
    }

    /// Removes an empty folder.
    pub fn remove_dir(&self, path: &str) -> Result<()> {
        let _guard = self.lock();
        let real = self.resolve(path, false)?;
        self.check_change(&real, false)?;
        Ok(self.dir.remove_dir(real.path())?)
    }

    pub fn rename(&self, from: &str, to: &str) -> Result<()> {
        let _guard = self.lock();
        let from = self.resolve(from, false)?;
        let to = self.resolve(to, false)?;
        self.check_change(&from, false)?;
        let meta = self.dir.symlink_metadata(from.path())?;
        // Nothing may become `.git` by renaming.
        self.check_change(&to, true)?;
        self.check_case_all(&to.prefix(to.0.len() - 1))?;
        if let Some(stored) = self.stored_name(&to)?
            && Some(&stored) != to.0.last()
        {
            let mut existing = to.prefix(to.0.len() - 1);
            existing.0.push(stored.clone());
            // Changing the case of the same file is fine.
            if existing != from {
                return Err(FsError::CaseConflict(stored));
            }
        }
        if kind_of(&meta) == Kind::Dir {
            self.check_moved_tree(&from, &to)?;
        }
        Ok(self.dir.rename(from.path(), &self.dir, to.path())?)
    }

    /// A moved folder must not contain a protected path, nor get one by its
    /// new place (e.g. `x/config` moved under `.git/modules`).
    fn check_moved_tree(&self, from: &Real, to: &Real) -> Result<()> {
        let mut folders = vec![from.clone()];
        while let Some(folder) = folders.pop() {
            let names = self.names(&folder)?;
            for name in &names {
                let mut old = folder.clone();
                old.0.push(name.clone());
                let mut new = to.clone();
                new.0.extend_from_slice(&old.0[from.0.len()..]);
                let parent = folder.0.len();
                let mut listing = |n: usize| {
                    if n == parent {
                        names.clone()
                    } else {
                        Vec::new() // the folders above were already checked
                    }
                };
                let kind = kind_of(&self.dir.symlink_metadata(old.path())?);
                if protected::by_name(&old.0)
                    || protected::by_name(&new.0)
                    || protected::in_bare_repo(&old.0, &mut listing)
                    || (fold(name) == ".GIT" && kind != Kind::Dir)
                {
                    return Err(FsError::Protected(old.shown()));
                }
                if kind == Kind::Dir {
                    folders.push(old);
                }
            }
        }
        Ok(())
    }

    /// Starts an empty git repository (spec features/github/backup.md §Git bez
    /// zálohy); `false` when there is one already. Written directly: agents
    /// may not touch the configuration.
    pub fn init_git(&self) -> Result<bool> {
        self.init_git_with(None)
    }

    /// Like [`ProjectFs::init_git`], with the remote `origin` at `url` that
    /// `main` tracks (spec features/github/backup.md §Zapnutí zálohy, krok 2).
    pub fn init_git_with(&self, origin: Option<&str>) -> Result<bool> {
        let _guard = self.lock();
        let git = Real(vec![".git".to_owned()]);
        if let Some(stored) = self.stored_name(&git)? {
            let stored = Real(vec![stored]);
            if !self.is_unfinished_git(&stored)? {
                return Ok(false);
            }
            self.check_case(&git)?;
        }
        for folder in ["objects/info", "objects/pack", "refs/heads", "refs/tags"] {
            self.dir.create_dir_all(git.path().join(folder))?;
        }
        let config = match origin {
            Some(url) => format!(
                "{GIT_CONFIG}[remote \"origin\"]\n\turl = {url}\n\tfetch = +refs/heads/*:refs/remotes/origin/*\n[branch \"main\"]\n\tremote = origin\n\tmerge = refs/heads/main\n"
            ),
            None => GIT_CONFIG.to_owned(),
        };
        self.write_missing(&git.path().join("config"), &config)?;
        if self
            .stored_name(&Real(vec![".gitignore".to_owned()]))?
            .is_none()
        {
            self.write_missing(Path::new(".gitignore"), GITIGNORE)?;
        }
        // Last: without it the folder still counts as unfinished.
        self.write_missing(&git.path().join("HEAD"), "ref: refs/heads/main\n")?;
        Ok(true)
    }

    /// Whether the project has its own git: `.git` that is not just the
    /// rest of a failed `git init` (`github/R10`).
    pub fn has_git(&self) -> Result<bool> {
        let _guard = self.lock();
        match self.stored_name(&Real(vec![".git".to_owned()]))? {
            None => Ok(false),
            Some(stored) => Ok(!self.is_unfinished_git(&Real(vec![stored]))?),
        }
    }

    /// What the core reads of the project's own git before a backup
    /// (`github/R10`).
    pub fn git_facts(&self) -> Result<GitFacts> {
        let _guard = self.lock();
        let Some(stored) = self.stored_name(&Real(vec![".git".to_owned()]))? else {
            return Ok(GitFacts::default());
        };
        let git = Path::new(&stored);
        let is_file = kind_of(&self.dir.symlink_metadata(git)?) != Kind::Dir;
        let text = |path: &Path| {
            self.dir
                .read(path)
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .unwrap_or_default()
        };
        if is_file {
            return Ok(GitFacts {
                is_file: true,
                ..GitFacts::default()
            });
        }
        let config = text(&git.join("config"));
        Ok(GitFacts {
            is_file: false,
            shallow: self.dir.exists(git.join("shallow")),
            alternates: !text(&git.join("objects/info/alternates")).trim().is_empty(),
            remotes: git_remotes(&config),
            head: text(&git.join("HEAD"))
                .trim()
                .strip_prefix("ref: refs/heads/")
                .map(str::to_owned),
            lfs: config.contains("[lfs")
                || text(Path::new(".gitattributes")).contains("filter=lfs"),
            partial: config.contains("promisor") || config.contains("partialclone"),
            config,
        })
    }

    /// Adds the remote of the backup and lets `branch` track it; the name is
    /// `origin` when free, else `backup`, `backup-2`, … (`github/R10`).
    /// Written directly: `.git/config` is read-only for Linux.
    pub fn add_backup_remote(&self, url: &str, branch: Option<&str>) -> Result<String> {
        let _guard = self.lock();
        let path = Path::new(".git/config");
        let config = String::from_utf8_lossy(&self.dir.read(path)?).into_owned();
        if let Some((name, _)) = git_remotes(&config).into_iter().find(|(_, u)| u == url) {
            return Ok(name);
        }
        let taken: Vec<String> = git_remotes(&config).into_iter().map(|(n, _)| n).collect();
        let name = std::iter::once("origin".to_owned())
            .chain(std::iter::once("backup".to_owned()))
            .chain((2..100).map(|n| format!("backup-{n}")))
            .find(|n| !taken.contains(n))
            .ok_or_else(|| FsError::Io(io::Error::other("no free name of a remote")))?;
        let mut added = config;
        if !added.is_empty() && !added.ends_with('\n') {
            added.push('\n');
        }
        added.push_str(&format!(
            "[remote \"{name}\"]\n\turl = {url}\n\tfetch = +refs/heads/*:refs/remotes/{name}/*\n"
        ));
        if let Some(branch) = branch {
            // A later section wins in git: the branch now tracks the backup.
            added.push_str(&format!(
                "[branch \"{branch}\"]\n\tremote = {name}\n\tmerge = refs/heads/{branch}\n"
            ));
        }
        self.dir.write(path, added.as_bytes())?;
        Ok(name)
    }

    /// Saves the name of a change as the description of its branch
    /// (spec features/github/changes.md).
    pub fn describe_branch(&self, branch: &str, name: &str) -> Result<()> {
        let _guard = self.lock();
        let path = Path::new(".git/config");
        let mut config = self.dir.read(path)?;
        if !config.is_empty() && !config.ends_with(b"\n") {
            config.push(b'\n');
        }
        let section = config_value(branch);
        let name: String = name
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        let name = config_value(&name);
        config
            .extend_from_slice(format!("[branch {section}]\n\tdescription = {name}\n").as_bytes());
        self.dir.write(path, &config)?;
        Ok(())
    }

    /// What a failed `git init` leaves: no HEAD, objects or branches.
    fn is_unfinished_git(&self, git: &Real) -> Result<bool> {
        if kind_of(&self.dir.symlink_metadata(git.path())?) != Kind::Dir {
            return Ok(false);
        }
        let mut folders = Vec::new();
        for name in self.names(git)? {
            match fold(&name).as_str() {
                "HEAD" | "PACKED-REFS" => return Ok(false),
                "OBJECTS" | "REFS" => folders.push(git.path().join(name)),
                _ => {}
            }
        }
        while let Some(folder) = folders.pop() {
            for item in self.dir.read_dir(&folder)? {
                let item = item?;
                if !item.file_type()?.is_dir() {
                    return Ok(false);
                }
                folders.push(folder.join(item.file_name()));
            }
        }
        Ok(true)
    }

    fn write_missing(&self, path: &Path, content: &str) -> Result<()> {
        let options = OpenOptions::new().write(true).create_new(true).clone();
        match self.dir.open_with(path, &options) {
            Ok(mut file) => Ok(file.write_all(content.as_bytes())?),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    /// New links are never created in the project folder (`projects/R14`);
    /// existing ones leading inside are followed.
    pub fn symlink(&self, _target: &str, _link: &str) -> Result<()> {
        Err(FsError::NotSupported("creating links is"))
    }

    /// Target of a link that stays inside the project.
    pub fn read_link(&self, path: &str) -> Result<String> {
        let real = self.resolve(path, false)?;
        self.resolve(path, true)?;
        let target = self.dir.read_link_contents(real.path())?;
        if target.has_root() || target.is_absolute() {
            let inside = strip_root(&self.root, &target).ok_or(FsError::Outside)?;
            let up = "../".repeat(real.0.len() - 1);
            let mut parts = split_native(&inside)?;
            parts.reverse();
            return Ok(format!("{up}{}", parts.join("/")));
        }
        Ok(target.to_string_lossy().replace('\\', "/"))
    }

    pub fn metadata(&self, path: &str, follow: bool) -> Result<Entry> {
        let real = self.resolve(path, follow)?;
        let meta = self.dir.symlink_metadata(real.path())?;
        Ok(entry(real.0.last().cloned().unwrap_or_default(), &meta))
    }

    /// Content of a folder, sorted by name. A link is reported as a link.
    pub fn list(&self, path: &str) -> Result<Vec<Entry>> {
        let real = self.resolve(path, true)?;
        let mut out = Vec::new();
        for item in self.dir.read_dir(real.path())? {
            let item = item?;
            // A file deleted during listing is simply left out.
            let Ok(meta) = item.metadata() else { continue };
            // Names outside UTF-8 cannot be addressed by the tools.
            if let Ok(name) = item.file_name().into_string() {
                out.push(entry(name, &meta));
            }
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }
}

/// Components of a path from the agent or Linux, last first.
fn split(path: &str) -> Result<Vec<String>> {
    if path.starts_with('/') {
        return Err(FsError::Outside);
    }
    Ok(path
        .split('/')
        .filter(|c| !c.is_empty() && *c != ".")
        .map(str::to_owned)
        .rev()
        .collect())
}

/// Components of a link target, last first.
fn split_native(path: &Path) -> Result<Vec<String>> {
    let text = |c: &OsStr| c.to_str().map(str::to_owned).ok_or(FsError::Outside);
    let mut out = Vec::new();
    for c in path.components() {
        match c {
            Component::Normal(c) => out.push(text(c)?),
            Component::ParentDir => out.push("..".to_owned()),
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return Err(FsError::Outside),
        }
    }
    out.reverse();
    Ok(out)
}

/// `target` relative to `root`, ignoring the `\\?\` form and, on Windows,
/// letter case. Only a comparison: the result is resolved again by the rules.
fn strip_root(root: &Path, target: &Path) -> Option<PathBuf> {
    let plain = |p: &Path| -> Vec<String> {
        let text = p.to_string_lossy();
        let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
        Path::new(text)
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect()
    };
    let (root, target) = (plain(root), plain(target));
    let same = |a: &String, b: &String| {
        if cfg!(windows) {
            fold(a) == fold(b)
        } else {
            a == b
        }
    };
    let inside = target.len() >= root.len() && root.iter().zip(&target).all(|(a, b)| same(a, b));
    inside.then(|| target[root.len()..].iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t.invalid"])
            .args(args)
            .current_dir(dir)
            .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap())
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    #[test]
    fn started_git_works_and_is_left_alone_next_time() {
        let dir = tempfile::tempdir().unwrap();
        let fs = ProjectFs::open(dir.path()).unwrap();
        // The rest of a failed `git init`.
        std::fs::create_dir_all(dir.path().join(".git/objects/info")).unwrap();
        assert!(fs.init_git().unwrap());
        assert_eq!(git(dir.path(), &["branch", "--show-current"]), "main\n");
        for (name, ignored) in [(".env", true), (".env.example", false), ("a.txt", false)] {
            std::fs::write(dir.path().join(name), "x").unwrap();
            let status = git(dir.path(), &["status", "--porcelain", "--", name]);
            assert_eq!(status.is_empty(), ignored, "{name}");
        }
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-qm", "first"]);
        std::fs::remove_file(dir.path().join(".gitignore")).unwrap();
        assert!(!fs.init_git().unwrap());
        assert!(!dir.path().join(".gitignore").exists());
        assert_eq!(git(dir.path(), &["log", "--format=%s"]), "first\n");
    }

    #[test]
    fn git_for_a_backup_has_origin_tracked_by_main() {
        let dir = tempfile::tempdir().unwrap();
        let fs = ProjectFs::open(dir.path()).unwrap();
        assert!(!fs.has_git().unwrap());
        std::fs::create_dir_all(dir.path().join(".git/refs")).unwrap();
        assert!(!fs.has_git().unwrap(), "rest of a failed git init");
        let url = "https://github.com/jan/web.git";
        assert!(fs.init_git_with(Some(url)).unwrap());
        assert!(fs.has_git().unwrap());
        assert_eq!(
            git(dir.path(), &["remote", "get-url", "origin"]),
            format!("{url}\n")
        );
        assert_eq!(
            git(dir.path(), &["config", "branch.main.remote"]),
            "origin\n"
        );
        assert!(
            !fs.init_git_with(Some("https://github.com/x/y.git"))
                .unwrap()
        );
        assert_eq!(
            git(dir.path(), &["remote", "get-url", "origin"]),
            format!("{url}\n")
        );
    }

    #[test]
    fn backup_remote_keeps_existing_remotes() {
        let dir = tempfile::tempdir().unwrap();
        let fs = ProjectFs::open(dir.path()).unwrap();
        git(dir.path(), &["init", "-q", "-b", "dev"]);
        git(
            dir.path(),
            &["remote", "add", "origin", "https://github.com/public/x.git"],
        );
        let facts = fs.git_facts().unwrap();
        assert_eq!(facts.head.as_deref(), Some("dev"));
        assert_eq!(
            facts.remotes,
            vec![("origin".into(), "https://github.com/public/x.git".into())]
        );
        assert!(!facts.shallow && !facts.is_file && !facts.lfs && !facts.alternates);
        let url = "https://github.com/jan/x.git";
        assert_eq!(fs.add_backup_remote(url, Some("dev")).unwrap(), "backup");
        assert_eq!(
            fs.add_backup_remote(url, Some("dev")).unwrap(),
            "backup",
            "repeated"
        );
        assert_eq!(
            git(dir.path(), &["remote", "get-url", "origin"]),
            "https://github.com/public/x.git\n"
        );
        assert_eq!(
            git(dir.path(), &["config", "branch.dev.remote"]),
            "backup\n"
        );
        std::fs::write(dir.path().join(".git/shallow"), "").unwrap();
        assert!(fs.git_facts().unwrap().shallow);
        let other = tempfile::tempdir().unwrap();
        std::fs::write(other.path().join(".git"), "gitdir: /x\n").unwrap();
        assert!(
            ProjectFs::open(other.path())
                .unwrap()
                .git_facts()
                .unwrap()
                .is_file
        );
    }

    #[cfg(unix)]
    #[test]
    fn writing_does_not_make_a_program() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let fs = ProjectFs::open(dir.path()).unwrap();
        let mode = |name: &str| {
            let meta = std::fs::metadata(dir.path().join(name)).unwrap();
            meta.permissions().mode() & 0o111
        };
        fs.write("new.sh", b"1").unwrap();
        assert_eq!(mode("new.sh"), 0);
        let old = dir.path().join("old.sh");
        std::fs::write(&old, "1").unwrap();
        std::fs::set_permissions(&old, PermissionsExt::from_mode(0o700)).unwrap();
        fs.write("old.sh", b"2").unwrap();
        assert_eq!(mode("old.sh"), 0o100);
    }

    #[test]
    fn existing_git_and_gitignore_stay() {
        let dir = tempfile::tempdir().unwrap();
        let fs = ProjectFs::open(dir.path()).unwrap();
        // A worktree or a submodule.
        std::fs::write(dir.path().join(".git"), "gitdir: ../x").unwrap();
        assert!(!fs.init_git().unwrap());
        std::fs::remove_file(dir.path().join(".git")).unwrap();
        std::fs::write(dir.path().join(".gitignore"), "mine").unwrap();
        assert!(fs.init_git().unwrap());
        let kept = std::fs::read_to_string(dir.path().join(".gitignore")).unwrap();
        assert_eq!(kept, "mine");
        // Without HEAD but with history: damaged, not unfinished.
        std::fs::write(dir.path().join(".git/refs/heads/main"), "x").unwrap();
        std::fs::remove_file(dir.path().join(".git/HEAD")).unwrap();
        assert!(!fs.init_git().unwrap());
    }
}
