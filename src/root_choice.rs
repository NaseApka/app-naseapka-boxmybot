//! Choosing and watching the root directory for the window (spec ui.md
//! §První spuštění, §Chyby). No drawing here.

use std::path::{Path, PathBuf};

use crate::paths::{self, Kind};
use crate::projects;
use crate::root_dir::{self, RootProblem};

/// Folders the root directory must not touch: settings, data, cache and the
/// installation.
pub fn app_dirs() -> Result<Vec<PathBuf>, String> {
    let mut dirs = Vec::new();
    for kind in [Kind::Config, Kind::Data, Kind::LocalData, Kind::Cache] {
        dirs.push(paths::dir(kind).map_err(|e| e.to_string())?);
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    dirs.extend(exe.parent().map(Path::to_path_buf));
    Ok(dirs)
}

/// The folder offered at the first start.
pub fn default_folder() -> Option<PathBuf> {
    directories::UserDirs::new().map(|user| user.home_dir().join(root_dir::DEFAULT_NAME))
}

/// A folder the user is about to confirm.
#[derive(Debug, PartialEq, Eq)]
pub struct RootChoice {
    pub folder: PathBuf,
    /// Subfolders that become projects, or why the folder cannot be used.
    pub projects: Result<Vec<String>, RootProblem>,
}

impl RootChoice {
    pub fn new(folder: PathBuf, app_dirs: &[PathBuf]) -> Self {
        let projects =
            root_dir::check(&folder, app_dirs).and_then(|()| root_dir::future_projects(&folder));
        Self { folder, projects }
    }

    /// Checks the folder again, then creates it when it does not exist. The
    /// user has seen the subfolders; if they differ now, nothing is
    /// confirmed and `self` holds the new list.
    pub fn confirm(&mut self, app_dirs: &[PathBuf]) -> Option<PathBuf> {
        let now = Self::new(self.folder.clone(), app_dirs);
        let same = now == *self;
        *self = now;
        if !same || self.projects.is_err() {
            return None;
        }
        if let Err(e) = std::fs::create_dir_all(&self.folder) {
            self.projects = Err(RootProblem::Unavailable(e.to_string()));
            return None;
        }
        Some(self.folder.clone())
    }
}

/// Projects in the chosen root; an error when it is not available.
pub fn projects(root: &Path) -> Result<Vec<String>, RootProblem> {
    projects::list(root).map_err(|e| match e {
        projects::ProjectError::RootUnavailable(e) | projects::ProjectError::Io(e) => {
            RootProblem::Unavailable(e.to_string())
        }
        other => RootProblem::Unavailable(other.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_is_created_only_by_confirming() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("MCP Buddy");
        let mut choice = RootChoice::new(folder.clone(), &[]);
        assert_eq!(choice.projects, Ok(vec![]));
        assert!(!folder.exists());
        assert_eq!(choice.confirm(&[]), Some(folder.clone()));
        assert!(folder.is_dir());
    }

    #[test]
    fn subfolder_added_after_the_preview_must_be_seen_first() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir(home.path().join("a")).unwrap();
        let mut choice = RootChoice::new(home.path().to_path_buf(), &[]);
        std::fs::create_dir(home.path().join("b")).unwrap();
        assert_eq!(choice.confirm(&[]), None);
        assert_eq!(choice.projects, Ok(vec!["a".into(), "b".into()]));
        assert!(choice.confirm(&[]).is_some());
    }

    #[test]
    fn folder_with_app_data_cannot_be_confirmed() {
        let home = tempfile::tempdir().unwrap();
        let app = [home.path().join("data")];
        let mut choice = RootChoice::new(home.path().to_path_buf(), &app);
        assert_eq!(choice.confirm(&app), None);
        assert_eq!(choice.projects, Err(RootProblem::OverlapsApp));
    }

    #[test]
    fn missing_root_is_an_error_not_an_empty_list() {
        let home = tempfile::tempdir().unwrap();
        assert!(matches!(
            projects(&home.path().join("gone")),
            Err(RootProblem::Unavailable(_))
        ));
    }

    #[test]
    fn home_folder_is_refused_because_of_app_data() {
        let home = directories::UserDirs::new().unwrap();
        let dirs = app_dirs().unwrap();
        assert!(
            RootChoice::new(home.home_dir().into(), &dirs)
                .projects
                .is_err()
        );
    }
}
