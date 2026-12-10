//! Choosing the root directory (spec ui.md §První spuštění).

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf, Prefix};

use crate::i18n::{tr, tr_args};
use crate::projects;

/// Folder offered at the first start, inside the user's home.
pub const DEFAULT_NAME: &str = "MCP Buddy";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootProblem {
    /// Contains the app's data or installation, or lies in them: the agent
    /// would reach the app's own settings (`projects/R15`).
    OverlapsApp,
    /// No recycle bin and no change notifications there.
    Network,
    NotFolder,
    Unavailable(String),
}

impl std::fmt::Display for RootProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OverlapsApp => f.write_str(&tr("root-overlaps-app")),
            Self::Network => f.write_str(&tr("root-network")),
            Self::NotFolder => f.write_str(&tr("root-not-folder")),
            Self::Unavailable(e) => f.write_str(&tr_args(
                "root-unavailable",
                &[("reason", e.clone().into())],
            )),
        }
    }
}

/// Real location of a path whose end may not exist yet.
fn real_path(path: &Path) -> std::io::Result<PathBuf> {
    let mut missing: Vec<OsString> = Vec::new();
    let mut at = std::path::absolute(path)?;
    loop {
        match at.canonicalize() {
            Ok(mut real) => {
                real.extend(missing.iter().rev());
                return Ok(real);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let Some(name) = at.file_name() else {
                    return Err(e);
                };
                missing.push(name.to_owned());
                at.pop();
            }
            Err(e) => return Err(e),
        }
    }
}

fn parts(path: &Path) -> Vec<String> {
    path.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .map(|c| if cfg!(windows) { projects::fold(&c) } else { c })
        .collect()
}

/// A mapped network drive also becomes a UNC path by canonicalization.
fn is_network(path: &Path) -> bool {
    matches!(
        path.components().next(),
        Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::UNC(..) | Prefix::VerbatimUNC(..))
    )
}

/// Checks a chosen folder without creating it. `app_dirs` are the folders
/// with the app's settings, data, cache and installation.
pub fn check(candidate: &Path, app_dirs: &[PathBuf]) -> Result<(), RootProblem> {
    let unavailable = |e: std::io::Error| RootProblem::Unavailable(e.to_string());
    let real = real_path(candidate).map_err(unavailable)?;
    if is_network(&real) {
        return Err(RootProblem::Network);
    }
    if real.exists() && !real.is_dir() {
        return Err(RootProblem::NotFolder);
    }
    let candidate = parts(&real);
    for dir in app_dirs {
        let dir = parts(&real_path(dir).map_err(unavailable)?);
        if candidate.starts_with(&dir) || dir.starts_with(&candidate) {
            return Err(RootProblem::OverlapsApp);
        }
    }
    Ok(())
}

/// Subfolders that will become projects open to the agent; shown before the
/// user confirms the folder.
pub fn future_projects(candidate: &Path) -> Result<Vec<String>, RootProblem> {
    if !candidate.exists() {
        return Ok(Vec::new());
    }
    projects::list(candidate).map_err(|e| RootProblem::Unavailable(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_with_or_inside_app_data_is_refused() {
        let home = tempfile::tempdir().unwrap();
        // The data folder does not exist before the first write.
        let app = vec![home.path().join("AppData/naseapka/data")];
        let check = |p: &str| check(&home.path().join(p), &app);
        for bad in [
            "",
            "AppData",
            "AppData/naseapka/data",
            "AppData/naseapka/data/x",
        ] {
            assert_eq!(check(bad), Err(RootProblem::OverlapsApp), "{bad}");
        }
        assert_eq!(check("MCP Buddy"), Ok(()));
        assert_eq!(check("AppData2"), Ok(()));
        assert!(!home.path().join("MCP Buddy").exists());
    }

    #[cfg(unix)]
    #[test]
    fn link_does_not_hide_the_overlap() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir(home.path().join("data")).unwrap();
        std::os::unix::fs::symlink(home.path().join("data"), home.path().join("link")).unwrap();
        assert_eq!(
            check(&home.path().join("link"), &[home.path().join("data")]),
            Err(RootProblem::OverlapsApp)
        );
    }

    #[test]
    fn file_is_not_a_root() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("f"), "").unwrap();
        assert_eq!(
            check(&home.path().join("f"), &[]),
            Err(RootProblem::NotFolder)
        );
    }

    #[test]
    fn existing_subfolders_are_listed() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(home.path().join("root/web")).unwrap();
        assert_eq!(future_projects(&home.path().join("root")).unwrap(), ["web"]);
        assert!(
            future_projects(&home.path().join("new"))
                .unwrap()
                .is_empty()
        );
    }

    #[cfg(windows)]
    #[test]
    fn unc_is_network() {
        assert!(is_network(Path::new(r"\\server\share\x")));
        assert!(is_network(Path::new(r"\\?\UNC\server\share\x")));
        assert!(!is_network(Path::new(r"\\?\C:\x")));
    }
}
