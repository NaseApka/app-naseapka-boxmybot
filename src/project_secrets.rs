//! Secrets of projects in the credential store (spec entities.md
//! §ProjectSecret, projects/R9, projects/R10). Every value is its own item;
//! the names of a project are one more item, so that the names are also only
//! in the credential store.

use std::fmt;
use std::sync::Arc;

use crate::secrets::{self, SecretError};
use crate::vault::Vault;

/// A value that never appears in a log or a debug print.
#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Hidden(pub String);

impl fmt::Debug for Hidden {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

/// A secret the core could not save or delete, for the window (U-82).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SecretFailed {
    pub folder: std::path::PathBuf,
    pub name: String,
    pub error: String,
}

impl SecretChange {
    pub fn name(&self) -> &str {
        match self {
            Self::Set { name, .. } | Self::Delete { name } => name,
        }
    }
}

/// What the user changed in the detail of a project.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SecretChange {
    /// Adds or replaces.
    Set {
        name: String,
        value: Hidden,
    },
    Delete {
        name: String,
    },
}

/// Carries out a change of the window in the core. The first secret makes
/// the record of the project (spec entities.md §Data projektu).
pub fn apply(
    secrets: &ProjectSecrets,
    state: &std::path::Path,
    folder: &std::path::Path,
    change: &SecretChange,
) -> Result<(), Error> {
    match change {
        SecretChange::Set { name, value } => {
            secrets::check_name(name).map_err(Error::Invalid)?;
            secrets::check_value(&value.0).map_err(Error::Invalid)?;
            let id = crate::store::change_state(state, |s| {
                Ok(s.project_mut(folder)?.project_id.clone())
            })
            .map_err(|e| Error::State(e.to_string()))?;
            secrets.set(&id, name, &value.0)
        }
        SecretChange::Delete { name } => {
            let found =
                crate::store::State::load(state).map_err(|e| Error::State(e.to_string()))?;
            match found.project(folder) {
                Some(p) => Ok(secrets.delete(&p.project_id, name)?),
                None => Ok(()),
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Invalid(SecretError),
    Store(String),
    /// The project is not in the state of the app.
    State(String),
}

impl Error {
    /// Code of the cause in the records, where `detail` is never kept (U-82).
    pub fn cause(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "invalid_value",
            Self::Store(_) => "keyring_write",
            Self::State(_) => "project_state",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(e) => e.fmt(f),
            Self::Store(e) | Self::State(e) => f.write_str(e),
        }
    }
}

impl From<String> for Error {
    fn from(e: String) -> Self {
        Self::Store(e)
    }
}

#[derive(Clone)]
pub struct ProjectSecrets(Arc<dyn Vault>);

fn names_item(project_id: &str) -> String {
    format!("project/{project_id}/secret-names")
}

fn value_item(project_id: &str, name: &str) -> String {
    format!("project/{project_id}/secret/{name}")
}

/// Why secrets do not work without the store of the system and what to do.
pub fn unavailable() -> String {
    if cfg!(target_os = "linux") {
        crate::i18n::tr("secrets-unavailable-linux")
    } else {
        crate::i18n::tr("secrets-unavailable")
    }
}

impl ProjectSecrets {
    pub fn new(vault: Arc<dyn Vault>) -> Self {
        Self(vault)
    }

    /// The store of the system; `None` where there is none.
    pub fn open() -> Option<Self> {
        crate::vault::open()
            .inspect_err(|e| {
                #[cfg(feature = "vm")]
                crate::logbook::warning(
                    crate::logbook::Component::App,
                    "passwords_not_available",
                    "app/password_store",
                )
                .detail(e)
                .log();
                #[cfg(not(feature = "vm"))]
                let _ = e;
            })
            .ok()
            .map(Self)
    }

    /// The store itself, for other items of a project (remote servers).
    pub fn vault(&self) -> &Arc<dyn Vault> {
        &self.0
    }

    /// Names in alphabetical order.
    pub fn names(&self, project_id: &str) -> Result<Vec<String>, String> {
        let Some(bytes) = self.0.get(&names_item(project_id))? else {
            return Ok(Vec::new());
        };
        let text = String::from_utf8(bytes).map_err(|e| e.to_string())?;
        let mut names: Vec<String> = text.lines().map(str::to_owned).collect();
        names.sort();
        names.dedup();
        Ok(names)
    }

    fn save_names(&self, project_id: &str, names: &[String]) -> Result<(), String> {
        if names.is_empty() {
            self.0.delete(&names_item(project_id))
        } else {
            self.0
                .set(&names_item(project_id), names.join("\n").as_bytes())
        }
    }

    /// Adds or replaces; an invalid value leaves the former one.
    pub fn set(&self, project_id: &str, name: &str, value: &str) -> Result<(), Error> {
        secrets::check_name(name).map_err(Error::Invalid)?;
        secrets::check_value(value).map_err(Error::Invalid)?;
        // Stored as bytes of UTF-8 (2 560 bytes fit one item).
        self.0
            .set(&value_item(project_id, name), value.as_bytes())?;
        let mut names = self.names(project_id)?;
        if !names.iter().any(|n| n == name) {
            names.push(name.to_owned());
            names.sort();
            self.save_names(project_id, &names)?;
        }
        Ok(())
    }

    pub fn delete(&self, project_id: &str, name: &str) -> Result<(), String> {
        let mut names = self.names(project_id)?;
        names.retain(|n| n != name);
        self.save_names(project_id, &names)?;
        self.0.delete(&value_item(project_id, name))
    }

    /// When the data of the project are deleted (`projects/R8`).
    pub fn delete_all(&self, project_id: &str) -> Result<(), String> {
        for name in self.names(project_id)? {
            self.0.delete(&value_item(project_id, &name))?;
        }
        self.0.delete(&names_item(project_id))
    }

    /// Names and values for the environment of a command. A name whose value
    /// is gone is skipped.
    pub fn values(&self, project_id: &str) -> Result<Vec<(String, String)>, String> {
        let mut out = Vec::new();
        for name in self.names(project_id)? {
            if let Some(bytes) = self.0.get(&value_item(project_id, &name))? {
                let value = String::from_utf8(bytes).map_err(|e| e.to_string())?;
                out.push((name, value));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (Arc<crate::vault::Memory>, ProjectSecrets) {
        let vault = Arc::new(crate::vault::Memory::default());
        (vault.clone(), ProjectSecrets::new(vault))
    }

    #[test]
    fn set_replace_delete() {
        let (_, s) = store();
        s.set("a", "TOKEN", "first").unwrap();
        s.set("a", "API_KEY", "abcd").unwrap();
        s.set("a", "TOKEN", "second").unwrap();
        assert_eq!(s.names("a").unwrap(), ["API_KEY", "TOKEN"]);
        assert_eq!(
            s.values("a").unwrap(),
            [
                ("API_KEY".to_owned(), "abcd".to_owned()),
                ("TOKEN".to_owned(), "second".to_owned())
            ]
        );
        s.delete("a", "TOKEN").unwrap();
        assert_eq!(s.names("a").unwrap(), ["API_KEY"]);
    }

    #[test]
    fn longest_value_is_kept_whole_and_one_byte_more_is_refused() {
        // Acceptance criterion 2 of projects.md.
        let (_, s) = store();
        let longest = "ž".repeat(1280);
        s.set("a", "LONG", &longest).unwrap();
        let too_long = longest.clone() + "x";
        assert_eq!(
            s.set("a", "LONG", &too_long),
            Err(Error::Invalid(SecretError::TooLong))
        );
        assert_eq!(s.values("a").unwrap()[0].1, longest);
    }

    #[test]
    fn projects_do_not_see_each_other() {
        // projects/R10: a command of project B does not get secrets of A.
        let (_, s) = store();
        s.set("a", "KEY", "secret-a").unwrap();
        assert!(s.values("b").unwrap().is_empty());
        assert!(s.names("b").unwrap().is_empty());
    }

    #[test]
    fn invalid_names_are_refused_and_nothing_is_stored() {
        let (vault, s) = store();
        assert!(s.set("a", "PATH", "abcd").is_err());
        assert!(s.set("a", "x", "abcd").is_err());
        assert!(vault.get(&names_item("a")).unwrap().is_none());
    }

    #[test]
    fn delete_all_leaves_nothing_of_the_project() {
        let (vault, s) = store();
        s.set("a", "ONE", "1111").unwrap();
        s.set("a", "TWO", "2222").unwrap();
        s.set("b", "ONE", "3333").unwrap();
        s.delete_all("a").unwrap();
        assert!(s.names("a").unwrap().is_empty());
        assert!(vault.get(&value_item("a", "ONE")).unwrap().is_none());
        assert_eq!(s.names("b").unwrap(), ["ONE"]);
    }

    #[test]
    fn apply_makes_the_record_and_the_value_is_not_in_state() {
        // projects/R9: the value is in no file of the app.
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state.yaml");
        let folder = dir.path().join("web");
        let (_, s) = store();
        let set = SecretChange::Set {
            name: "API_KEY".into(),
            value: Hidden("very-secret-value".into()),
        };
        apply(&s, &state, &folder, &set).unwrap();
        let saved = std::fs::read_to_string(&state).unwrap();
        assert!(!saved.contains("very-secret-value") && !saved.contains("API_KEY"));
        let id = crate::store::State::load(&state)
            .unwrap()
            .project(&folder)
            .unwrap()
            .project_id
            .clone();
        assert_eq!(s.names(&id).unwrap(), ["API_KEY"]);
        let delete = SecretChange::Delete {
            name: "API_KEY".into(),
        };
        apply(&s, &state, &folder, &delete).unwrap();
        assert!(s.names(&id).unwrap().is_empty());
        let short = SecretChange::Set {
            name: "A".into(),
            value: Hidden("abc".into()),
        };
        assert_eq!(
            apply(&s, &state, &dir.path().join("api"), &short),
            Err(Error::Invalid(SecretError::TooShort))
        );
        // A refused value does not make a record.
        assert!(
            crate::store::State::load(&state)
                .unwrap()
                .project(&dir.path().join("api"))
                .is_none()
        );
    }

    /// A store that refuses every write.
    struct Refusing;

    impl crate::vault::Vault for Refusing {
        fn get(&self, _: &str) -> Result<Option<Vec<u8>>, String> {
            Ok(None)
        }
        fn set(&self, _: &str, _: &[u8]) -> Result<(), String> {
            Err("the keyring refused".into())
        }
        fn delete(&self, _: &str) -> Result<(), String> {
            Ok(())
        }
        fn clear(&self) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn failures_tell_their_cause_for_the_records() {
        // U-82: the records keep only a code of the cause, never the text.
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state.yaml");
        let folder = dir.path().join("web");
        let set = SecretChange::Set {
            name: "MY_TOKEN".into(),
            value: Hidden("abcd".into()),
        };
        let refusing = ProjectSecrets::new(Arc::new(Refusing));
        let e = apply(&refusing, &state, &folder, &set).unwrap_err();
        assert_eq!(
            (e.cause(), e.to_string().as_str()),
            ("keyring_write", "the keyring refused")
        );
        std::fs::write(&state, "not: [valid").unwrap();
        let (_, s) = store();
        assert_eq!(
            apply(&s, &state, &folder, &set).unwrap_err().cause(),
            "project_state"
        );
        let short = SecretChange::Set {
            name: "MY_TOKEN".into(),
            value: Hidden("abc".into()),
        };
        assert_eq!(
            apply(&s, &state, &folder, &short).unwrap_err().cause(),
            "invalid_value"
        );
    }

    #[test]
    fn hidden_value_is_not_printed() {
        assert_eq!(format!("{:?}", Hidden("hunter22".into())), "***");
    }
}
