//! User directories for settings, data and cache (SPEC.md §Uživatelská data
//! a nastavení). Never next to the binary or in the install directory, so
//! install, update and uninstall leave them alone.

use std::fmt;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;

use crate::i18n::{tr, tr_args};

/// Which kind of user directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Config,
    /// Small data that should follow the user to another computer.
    Data,
    /// Data of this computer or large data (a disk image, a local database).
    /// On Linux the same directory as `Data`, on macOS `Config` as well:
    /// never reuse file names.
    LocalData,
    /// Anyone may delete it at any time; the app creates it again.
    Cache,
}

/// The directory cannot be determined or created. The app reports it and
/// does not fall back to another location (fail fast).
#[derive(Debug)]
pub enum PathsError {
    NoHome,
    Create {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl fmt::Display for PathsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PathsError::NoHome => f.write_str(&tr("home-not-found")),
            PathsError::Create { path, source } => f.write_str(&tr_args(
                "directory-failed",
                &[
                    ("path", path.display().to_string().into()),
                    ("reason", source.to_string().into()),
                ],
            )),
        }
    }
}

impl std::error::Error for PathsError {}

fn project_dirs() -> Result<ProjectDirs, PathsError> {
    ProjectDirs::from("cz", "naseapka", crate::APP_NAME).ok_or(PathsError::NoHome)
}

/// Path of the directory without creating it.
pub fn dir(kind: Kind) -> Result<PathBuf, PathsError> {
    let dirs = project_dirs()?;
    Ok(select(&dirs, kind).to_path_buf())
}

fn select(dirs: &ProjectDirs, kind: Kind) -> &Path {
    match kind {
        Kind::Config => dirs.config_dir(),
        Kind::Data => dirs.data_dir(),
        Kind::LocalData => dirs.data_local_dir(),
        Kind::Cache => dirs.cache_dir(),
    }
}

/// Directory for writing; created on first use.
pub fn ensure(kind: Kind) -> Result<PathBuf, PathsError> {
    let path = dir(kind)?;
    ensure_at(&path)?;
    Ok(path)
}

pub(crate) fn ensure_at(path: &Path) -> Result<(), PathsError> {
    std::fs::create_dir_all(path).map_err(|source| PathsError::Create {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirs_are_per_app_and_distinct() {
        let config = dir(Kind::Config).unwrap();
        let data = dir(Kind::Data).unwrap();
        let cache = dir(Kind::Cache).unwrap();
        for path in [&config, &data, &cache] {
            let lower = path.to_string_lossy().to_lowercase();
            assert!(lower.contains(&crate::APP_NAME.to_lowercase()), "{path:?}");
        }
        assert_ne!(config, cache);
        assert_ne!(data, cache);
    }

    #[test]
    fn local_data_is_not_cache_and_on_windows_not_roaming() {
        let local = dir(Kind::LocalData).unwrap();
        assert_ne!(local, dir(Kind::Cache).unwrap());
        assert_eq!(local == dir(Kind::Data).unwrap(), !cfg!(windows));
    }

    #[test]
    fn ensure_reports_uncreatable_dir() {
        let file = std::env::temp_dir().join(format!("paths-test-{}", std::process::id()));
        std::fs::write(&file, b"x").unwrap();
        let err = ensure_at(&file.join("sub")).unwrap_err();
        std::fs::remove_file(&file).unwrap();
        assert!(matches!(err, PathsError::Create { .. }));
    }
}
