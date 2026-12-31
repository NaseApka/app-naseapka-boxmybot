//! Projects whose folder disappeared (spec features/projects/projects.md
//! §Chybějící složka, `projects/R17`). Plain code: which projects are
//! missing and which folder to offer them; the core compares every minute.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::store::{self, ProjectsFile, State};

/// A missing project for the window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Missing {
    /// The original folder.
    pub folder: PathBuf,
    /// A folder without data that appeared since the previous comparison,
    /// typically the renamed one.
    pub suggested: Option<PathBuf>,
    /// Folders of the root without their own data.
    pub free: Vec<PathBuf>,
    /// The folder is being downloaded from the backup: not asked about,
    /// the row says so (U-134).
    #[serde(default)]
    pub downloading: bool,
}

/// What the user chose in the warning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Resolve {
    /// Data go to `to`; Linux user, home and grants stay.
    Attach { folder: PathBuf, to: PathBuf },
    /// The folder is gone for good: delete the data in the app and in Linux.
    Deleted { folder: PathBuf },
    /// The user put the folder back: only compare the folders again.
    Recheck { folder: PathBuf },
}

/// Remembers the folders of the root between comparisons.
#[derive(Debug, Default)]
pub struct Watch {
    previous: Option<(PathBuf, BTreeSet<PathBuf>)>,
    suggested: BTreeMap<PathBuf, PathBuf>,
}

impl Watch {
    /// Missing projects of `root` with their offers.
    pub fn compare(
        &mut self,
        state: &State,
        projects: &ProjectsFile,
        root: &Path,
    ) -> Result<Vec<Missing>, String> {
        let current: BTreeSet<PathBuf> = crate::projects::list(root)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|name| root.join(name))
            .collect();
        let missing = state.missing(root).map_err(|e| e.to_string())?;
        let free = store::attachable(projects, state, root).map_err(|e| e.to_string())?;
        let new: Vec<&PathBuf> = match &self.previous {
            Some((before_root, before)) if before_root == root => {
                free.iter().filter(|f| !before.contains(*f)).collect()
            }
            _ => Vec::new(),
        };
        let newest = new
            .iter()
            .max_by_key(|f| std::fs::metadata(f).and_then(|m| m.modified()).ok())
            .map(|f| (*f).clone());
        self.suggested
            .retain(|from, to| missing.contains(from) && free.contains(to));
        let mut list = Vec::new();
        for folder in missing {
            if let (false, Some(newest)) = (self.suggested.contains_key(&folder), &newest) {
                self.suggested.insert(folder.clone(), newest.clone());
            }
            list.push(Missing {
                downloading: crate::downloads::is_downloading(&folder),
                suggested: self.suggested.get(&folder).cloned(),
                folder,
                free: free.clone(),
            });
        }
        self.previous = Some((root.to_owned(), current));
        Ok(list)
    }
}

/// Carries out the user's choice; the caller ends Linux work of the project.
pub fn resolve(projects_path: &Path, state_path: &Path, choice: &Resolve) -> Result<(), String> {
    let mut projects = ProjectsFile::open(projects_path.to_owned());
    let mut state = State::load(state_path)?;
    match choice {
        Resolve::Recheck { .. } => Ok(()),
        Resolve::Attach { folder, to } => {
            store::attach(&mut projects, &mut state, state_path, folder, to)?;
            #[cfg(feature = "mcp")]
            crate::template_updates::TemplateUpdates::global().moved(folder, to);
            Ok(())
        }
        Resolve::Deleted { folder } => {
            if !state
                .missing(folder.parent().unwrap_or(folder))
                .map_err(|e| e.to_string())?
                .contains(folder)
            {
                return Err(crate::i18n::tr("project-attach-changed"));
            }
            let servers = projects.get(folder).remote_servers;
            let deleted = store::delete_data(&mut projects, &mut state, state_path, folder)?;
            // Secrets and passwords of servers go with the data (`projects/R8`, `projects/R17`).
            match (deleted, crate::project_secrets::ProjectSecrets::open()) {
                (Some(id), Some(secrets)) => {
                    crate::remote_service::delete_all(&secrets, &servers, &id);
                    secrets.delete_all(&id)
                }
                _ => Ok(()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct World {
        dir: tempfile::TempDir,
    }

    impl World {
        fn new() -> Self {
            let w = Self {
                dir: tempfile::tempdir().unwrap(),
            };
            std::fs::create_dir_all(w.root().join("web")).unwrap();
            std::fs::create_dir_all(w.root().join("other")).unwrap();
            store::change_state(&w.state(), |s| {
                s.linux_user(&w.root().join("web"))?;
                s.grant(&w.root().join("web"), "Claude", 1).map(drop)
            })
            .unwrap();
            w
        }
        fn root(&self) -> PathBuf {
            self.dir.path().join("root")
        }
        fn state(&self) -> PathBuf {
            self.dir.path().join("state.yaml")
        }
        fn projects(&self) -> PathBuf {
            self.dir.path().join("projects.yaml")
        }
        fn compare(&self, watch: &mut Watch) -> Vec<Missing> {
            let state = State::load(&self.state()).unwrap();
            let projects = ProjectsFile::open(self.projects());
            watch.compare(&state, &projects, &self.root()).unwrap()
        }
    }

    #[test]
    fn renamed_folder_is_offered_and_keeps_user_and_grants() {
        let w = World::new();
        let mut watch = Watch::default();
        assert!(w.compare(&mut watch).is_empty());
        std::fs::rename(w.root().join("web"), w.root().join("web2")).unwrap();
        let list = w.compare(&mut watch);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].folder, w.root().join("web"));
        assert_eq!(list[0].suggested, Some(w.root().join("web2")));
        assert!(list[0].free.contains(&w.root().join("other")));
        let before = State::load(&w.state()).unwrap();
        resolve(
            &w.projects(),
            &w.state(),
            &Resolve::Attach {
                folder: w.root().join("web"),
                to: w.root().join("web2"),
            },
        )
        .unwrap();
        let after = State::load(&w.state()).unwrap();
        let project = after.project(&w.root().join("web2")).unwrap();
        assert_eq!(project.linux_user, before.projects[0].linux_user);
        assert!(after.is_granted(&w.root().join("web2")));
        assert!(w.compare(&mut watch).is_empty());
    }

    #[test]
    fn folder_present_at_the_first_comparison_is_not_suggested() {
        let w = World::new();
        std::fs::remove_dir(w.root().join("web")).unwrap();
        let list = w.compare(&mut Watch::default());
        assert_eq!(list[0].suggested, None);
    }

    #[test]
    fn deleted_folder_removes_data_and_waits_with_the_home() {
        let w = World::new();
        std::fs::remove_dir(w.root().join("web")).unwrap();
        let folder = w.root().join("web");
        resolve(
            &w.projects(),
            &w.state(),
            &Resolve::Deleted {
                folder: folder.clone(),
            },
        )
        .unwrap();
        let state = State::load(&w.state()).unwrap();
        assert!(state.project(&folder).is_none() && state.project_grants.is_empty());
        assert!(state.linux_users().is_empty());
        // A folder that came back is not deleted.
        std::fs::create_dir(&folder).unwrap();
        assert!(resolve(&w.projects(), &w.state(), &Resolve::Deleted { folder }).is_err());
    }
}
