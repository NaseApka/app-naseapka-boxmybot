//! Projects are the direct subfolders of the root directory (`projects/R1`).

use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Longest Linux user name the app assigns.
const LINUX_USER_MAX: usize = 28;

/// Names taken by the Linux image (spec entities.md §Project).
const RESERVED_USERS: &[&str] = &[
    "root",
    "gitsvc",
    "bin",
    "daemon",
    "adm",
    "lp",
    "sync",
    "shutdown",
    "halt",
    "mail",
    "news",
    "uucp",
    "cron",
    "ftp",
    "sshd",
    "games",
    "ntp",
    "guest",
    "nobody",
    "operator",
    "man",
    "postmaster",
    "squid",
    "xfs",
    "cyrus",
    "vpopmail",
    "smmsp",
    "at",
    "svn",
    "klogd",
    "utmp",
];

#[derive(Debug)]
pub enum ProjectError {
    InvalidName(&'static str),
    AlreadyExists(String),
    Unknown(String),
    /// The app has data of the project, but its folder is gone.
    FolderMissing(String),
    RootUnavailable(std::io::Error),
    Io(std::io::Error),
}

impl fmt::Display for ProjectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName(why) => write!(f, "invalid project name: {why}"),
            Self::AlreadyExists(name) => write!(f, "project \"{name}\" already exists"),
            Self::Unknown(name) => write!(
                f,
                "unknown project \"{name}\"; call list_projects to see the available ones"
            ),
            Self::FolderMissing(name) => write!(
                f,
                "project folder not found: \"{name}\"; the user can fix it in the BoxMyBot window"
            ),
            Self::RootUnavailable(e) => write!(f, "the projects folder is not available: {e}"),
            Self::Io(e) => write!(f, "cannot create the project folder: {e}"),
        }
    }
}

impl std::error::Error for ProjectError {}

/// Names with the same result name the same file on this computer, or would
/// on another one: letter case never matters (`projects/R13`).
pub fn fold(name: &str) -> String {
    if cfg!(target_os = "macos") {
        fold_on_mac(name)
    } else {
        upper(name)
    }
}

fn upper(name: &str) -> String {
    name.chars().flat_map(char::to_uppercase).collect()
}

/// A Mac does not tell apart a letter with an accent from the letter and the
/// accent written separately (spec macos.md §Soubory projektu).
pub fn fold_on_mac(name: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    upper(&name.nfd().collect::<String>()).nfd().collect()
}

/// Why a file or folder name must not be used on this computer.
pub fn name_problem(name: &str) -> Option<&'static str> {
    if cfg!(target_os = "macos") {
        mac_name_problem(name)
    } else {
        windows_name_problem(name)
    }
}

/// `file/..namedfork/data` is another way to the same file.
pub fn mac_name_problem(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        return Some("the name is empty");
    }
    if name.len() > 255 {
        return Some("the name is longer than 255 bytes");
    }
    if name.contains(['/', ':', '\0']) {
        return Some("the name contains a character a Mac does not allow");
    }
    if name == "." || name == ".." {
        return Some("the name is reserved by the system");
    }
    fold_on_mac(name)
        .starts_with("..NAMEDFORK")
        .then_some("the name is reserved by the system")
}

/// Why a file or folder name cannot exist on Windows; `None` when it can.
pub fn windows_name_problem(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        return Some("the name is empty");
    }
    if name.encode_utf16().count() > 255 {
        return Some("the name is longer than 255 characters");
    }
    if name.chars().any(|c| c < ' ' || "<>:\"|?*\\/".contains(c)) {
        return Some("the name contains a character Windows does not allow");
    }
    if name.ends_with(['.', ' ']) {
        return Some("the name ends with a dot or a space");
    }
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let stem = stem.to_ascii_uppercase();
    let device = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        stem.strip_prefix(prefix).is_some_and(|d| {
            d.chars().count() == 1 && d.contains(|c: char| "123456789¹²³".contains(c))
        })
    });
    device.then_some("the name is reserved by Windows")
}

/// Names of all projects, sorted. Files and links are not projects.
pub fn list(root: &Path) -> Result<Vec<String>, ProjectError> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(root).map_err(ProjectError::RootUnavailable)? {
        let entry = entry.map_err(ProjectError::RootUnavailable)?;
        // file_type() does not follow links and reports junctions as links.
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir()
            && !kind.is_symlink()
            && let Ok(name) = entry.file_name().into_string()
        {
            names.push(name);
        }
    }
    names.sort_by_cached_key(|n| fold(n));
    Ok(names)
}

/// Exact folder name and path of the project the caller named.
pub fn find(root: &Path, name: &str) -> Result<(String, PathBuf), ProjectError> {
    let wanted = fold(name);
    list(root)?
        .into_iter()
        .find(|n| fold(n) == wanted)
        .map(|n| {
            let path = root.join(&n);
            (n, path)
        })
        .ok_or_else(|| ProjectError::Unknown(name.to_owned()))
}

/// Creates a new project folder (`mcp/R6`).
pub fn create(root: &Path, name: &str) -> Result<PathBuf, ProjectError> {
    if let Some(problem) = name_problem(name) {
        return Err(ProjectError::InvalidName(problem));
    }
    // Any entry blocks the name, not only another project.
    let wanted = fold(name);
    for entry in std::fs::read_dir(root).map_err(ProjectError::RootUnavailable)? {
        let existing = entry.map_err(ProjectError::RootUnavailable)?.file_name();
        let existing = existing.to_string_lossy();
        if fold(&existing) == wanted {
            return Err(ProjectError::AlreadyExists(existing.into_owned()));
        }
    }
    let path = root.join(name);
    std::fs::create_dir(&path).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => ProjectError::AlreadyExists(name.to_owned()),
        _ => ProjectError::Io(e),
    })?;
    Ok(path)
}

/// Linux user name for a project folder; `taken` are the names of the others.
pub fn linux_user(name: &str, taken: &BTreeSet<String>) -> String {
    let mut base: String = name
        .chars()
        .flat_map(char::to_lowercase)
        .nfd()
        .filter(|&c| !is_combining_mark(c))
        .map(plain_letter)
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() {
                c
            } else {
                '-'
            }
        })
        .collect();
    if !base.starts_with(|c: char| c.is_ascii_lowercase()) {
        base.insert_str(0, "p-");
    }
    base.truncate(LINUX_USER_MAX);
    let free = |n: &str| !taken.contains(n) && !RESERVED_USERS.contains(&n);
    if free(&base) {
        return base;
    }
    (2u64..)
        .map(|i| {
            let suffix = format!("-{i}");
            let keep = base.len().min(LINUX_USER_MAX - suffix.len());
            format!("{}{suffix}", &base[..keep])
        })
        .find(|n| free(n))
        .expect("the suffix sequence is unbounded")
}

/// Base letters of Latin letters that Unicode does not decompose.
fn plain_letter(c: char) -> char {
    match c {
        '\u{111}' => 'd', // d with stroke
        '\u{127}' => 'h', // h with stroke
        '\u{131}' => 'i', // dotless i
        '\u{142}' => 'l', // l with stroke
        '\u{f8}' => 'o',  // o with stroke
        '\u{167}' => 't', // t with stroke
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(name: &str) -> String {
        linux_user(name, &BTreeSet::new())
    }

    #[test]
    fn mac_names() {
        assert_eq!(fold_on_mac("caf\u{e9}"), fold_on_mac("CAFE\u{301}"));
        assert_ne!(fold_on_mac("cafe"), fold_on_mac("caf\u{e9}"));
        for name in [
            "a:b",
            "..namedfork",
            "..NamedFork",
            "",
            ".",
            "..",
            &"\u{e9}".repeat(128),
        ] {
            assert!(mac_name_problem(name).is_some(), "{name:?}");
        }
        for name in ["NUL", "a.", "web~1", "..data"] {
            assert!(mac_name_problem(name).is_none(), "{name:?}");
        }
    }

    #[test]
    fn linux_user_rules() {
        assert_eq!(user("Můj Web"), "muj-web");
        assert_eq!(user("Žluťoučký_kůň"), "zlutoucky-kun");
        assert_eq!(user("Łódź Øre"), "lodz-ore");
        assert_eq!(user("2027"), "p-2027");
        assert_eq!(user("日本"), "p---");
        assert_eq!(user("root"), "root-2");
        assert_eq!(user("GitSvc"), "gitsvc-2");
        assert_eq!(user(&"a".repeat(50)).len(), LINUX_USER_MAX);
    }

    #[test]
    fn linux_user_collisions_get_suffix_within_limit() {
        let long = "a".repeat(40);
        let mut taken = BTreeSet::new();
        for _ in 0..12 {
            let name = linux_user(&long, &taken);
            assert!(name.len() <= LINUX_USER_MAX);
            assert!(taken.insert(name));
        }
        assert!(taken.contains(&format!("{}-12", "a".repeat(25))));
    }

    #[test]
    fn list_follows_disk_and_skips_files_and_links() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("b")).unwrap();
        std::fs::create_dir(root.path().join("A")).unwrap();
        std::fs::write(root.path().join("file"), "").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("/etc", root.path().join("link")).unwrap();
        assert_eq!(list(root.path()).unwrap(), ["A", "b"]);
        std::fs::remove_dir(root.path().join("b")).unwrap();
        assert_eq!(list(root.path()).unwrap(), ["A"]);
        assert_eq!(find(root.path(), "a").unwrap().0, "A");
        for bad in ["../x", "link", "file", "", "."] {
            assert!(matches!(
                find(root.path(), bad),
                Err(ProjectError::Unknown(_))
            ));
        }
    }

    #[test]
    fn create_refuses_existing_and_invalid() {
        let root = tempfile::tempdir().unwrap();
        create(root.path(), "Web").unwrap();
        assert!(root.path().join("Web").is_dir());
        let err = create(root.path(), "web").unwrap_err().to_string();
        assert!(err.contains("already exists"), "{err}");
        let bad: &[&str] = if cfg!(target_os = "macos") {
            &["", ".", "..", "a/b", "a:b", "..namedfork"]
        } else {
            &[
                "", "..", "a/b", "a\\b", "a:b", "nul", "Com1.txt", "x.", "x ", "a\nb",
            ]
        };
        for bad in bad {
            assert!(
                matches!(create(root.path(), bad), Err(ProjectError::InvalidName(_))),
                "{bad:?}"
            );
        }
        assert_eq!(list(root.path()).unwrap(), ["Web"]);
    }

    #[test]
    fn ordinary_names_are_fine() {
        for ok in ["com", "console.txt", "com10", ".gitignore", "a b", "č"] {
            assert_eq!(windows_name_problem(ok), None, "{ok}");
        }
    }
}
