//! Profiles of the browser (spec features/browser/control.md §Profil
//! prohlížeče, `browser/R10`–`R13`): records in `state.yaml`, rules of
//! naming, attaching and deleting. Linux and the backup are elsewhere.

use serde::{Deserialize, Serialize};

use crate::i18n::tr_args;

/// What the agent may do with a profile (`browser/R11`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentMode {
    #[default]
    ViewOnly,
    FullControl,
}

/// A choice of the user in Nastavení or in the detail of a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProfileAction {
    Create {
        name: String,
        mode: AgentMode,
    },
    Rename {
        profile_id: String,
        name: String,
    },
    SetMode {
        profile_id: String,
        mode: AgentMode,
    },
    Delete {
        profile_id: String,
    },
    Attach {
        profile_id: String,
        folder: std::path::PathBuf,
    },
    Detach {
        profile_id: String,
    },
    /// Otevřít prohlížeč: the answer is the address for the user's browser.
    OpenWindow {
        folder: std::path::PathBuf,
    },
    /// Zvýšit paměť Linuxu na 1024 MB: saves the setting and turns Linux
    /// off; it starts with the new memory when needed (control.md §Paměť).
    RaiseMemory,
    /// The user has read the notice about signing in again after a restore.
    NoticeSeen {
        profile_id: String,
    },
}

/// The state of a profile in the backup (`browser/R12`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupState {
    BackedUp,
    PendingUpload,
    #[default]
    LocalOnly,
    TooLarge,
}

/// `BrowserProfile` of `entities.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowserProfile {
    pub profile_id: String,
    pub name: String,
    #[serde(default)]
    pub agent_mode: AgentMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attached_project_id: Option<String>,
    /// `bmbp-<n>`; never changes.
    pub linux_user: String,
    pub linux_uid: u32,
    pub created_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backed_up_at: Option<u64>,
    #[serde(default)]
    pub backup_state: BackupState,
    /// Size of the encrypted archive that was too large.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub too_large_bytes: Option<u64>,
    /// Data from a restored backup wait to be unpacked in Linux.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub restored_pending: bool,
    /// Shown once after a restore: services may have signed it out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub restored_notice: bool,
}

/// Users of profiles have numbers above those of projects (`project-users`
/// counts 1000–59999).
pub const FIRST_UID: u32 = 61_000;

/// Name of a restored profile whose name is taken here: `<name> (<first 6
/// characters of the id>)`, the name shortened to keep at most 60 characters.
pub fn restored_name(name: &str, profile_id: &str) -> String {
    let mark: String = profile_id.chars().take(6).collect();
    let suffix = format!(" ({mark})");
    let room = 60usize.saturating_sub(suffix.chars().count());
    let short: String = name.chars().take(room).collect();
    format!("{}{suffix}", short.trim_end())
}
pub const NAME_MAX: usize = 60;
/// Largest encrypted profile kept in the backup (GitHub takes 100 MB).
pub const BACKUP_LIMIT: u64 = 90 * 1000 * 1000;

/// Checks a name against the others (`browser/R10`).
pub fn check_name(
    profiles: &[BrowserProfile],
    name: &str,
    except: Option<&str>,
) -> Result<String, String> {
    let name = name.trim();
    let length = name.chars().count();
    if length == 0 || length > NAME_MAX {
        return Err(tr_args(
            "profile-name-length",
            &[("max", (NAME_MAX as u64).into())],
        ));
    }
    if profiles.iter().any(|p| {
        Some(p.profile_id.as_str()) != except && p.name.to_lowercase() == name.to_lowercase()
    }) {
        return Err(tr_args(
            "profile-name-taken",
            &[("name", name.to_owned().into())],
        ));
    }
    Ok(name.to_owned())
}

/// A new empty profile; `n` is the next free number of its Linux user.
pub fn create(
    profiles: &mut Vec<BrowserProfile>,
    name: &str,
    mode: AgentMode,
    profile_id: String,
    now: u64,
) -> Result<BrowserProfile, String> {
    let name = check_name(profiles, name, None)?;
    let n = (1..)
        .find(|n| !profiles.iter().any(|p| p.linux_user == format!("bmbp-{n}")))
        .unwrap_or(1);
    let profile = BrowserProfile {
        profile_id,
        name,
        agent_mode: mode,
        attached_project_id: None,
        linux_user: format!("bmbp-{n}"),
        linux_uid: FIRST_UID + n - 1,
        created_at: now,
        backup_sha256: None,
        backed_up_at: None,
        backup_state: BackupState::LocalOnly,
        too_large_bytes: None,
        restored_pending: false,
        restored_notice: false,
    };
    profiles.push(profile.clone());
    Ok(profile)
}

fn find<'a>(
    profiles: &'a mut [BrowserProfile],
    id: &str,
) -> Result<&'a mut BrowserProfile, String> {
    profiles
        .iter_mut()
        .find(|p| p.profile_id == id)
        .ok_or_else(|| "the profile no longer exists".to_owned())
}

pub fn rename(profiles: &mut [BrowserProfile], id: &str, name: &str) -> Result<(), String> {
    let name = check_name(profiles, name, Some(id))?;
    find(profiles, id)?.name = name;
    Ok(())
}

pub fn set_mode(profiles: &mut [BrowserProfile], id: &str, mode: AgentMode) -> Result<(), String> {
    find(profiles, id)?.agent_mode = mode;
    Ok(())
}

/// Only a profile attached to no project goes; `project_name` names the
/// project of an attached one.
pub fn delete(
    profiles: &mut Vec<BrowserProfile>,
    id: &str,
    project_name: &dyn Fn(&str) -> String,
) -> Result<BrowserProfile, String> {
    let profile = find(profiles, id)?.clone();
    if let Some(project) = &profile.attached_project_id {
        return Err(tr_args(
            "profile-delete-attached",
            &[
                ("name", profile.name.clone().into()),
                ("project", project_name(project).into()),
            ],
        ));
    }
    profiles.retain(|p| p.profile_id != id);
    Ok(profile)
}

/// Attaches `id` to `project_id`; a profile of another project and a second
/// profile of one project are refused (`browser/R10`).
pub fn attach(
    profiles: &mut [BrowserProfile],
    id: &str,
    project_id: &str,
    project_name: &dyn Fn(&str) -> String,
) -> Result<(), String> {
    let profile = find(profiles, id)?.clone();
    match &profile.attached_project_id {
        Some(p) if p == project_id => return Ok(()),
        Some(other) => {
            let other = project_name(other);
            return Err(tr_args(
                "profile-attached-elsewhere",
                &[("name", profile.name.into()), ("project", other.into())],
            ));
        }
        None => {}
    }
    if let Some(present) = profiles
        .iter()
        .find(|p| p.attached_project_id.as_deref() == Some(project_id))
    {
        return Err(tr_args(
            "profile-project-has-one",
            &[("name", present.name.clone().into())],
        ));
    }
    find(profiles, id)?.attached_project_id = Some(project_id.to_owned());
    Ok(())
}

/// Detaches `id`; the project may be missing or elsewhere (`projects/R17`).
pub fn detach(profiles: &mut [BrowserProfile], id: &str) -> Result<Option<String>, String> {
    Ok(find(profiles, id)?.attached_project_id.take())
}

/// The profile attached to a project.
pub fn of_project<'a>(
    profiles: &'a [BrowserProfile],
    project_id: &str,
) -> Option<&'a BrowserProfile> {
    profiles
        .iter()
        .find(|p| p.attached_project_id.as_deref() == Some(project_id))
}

/// Directories left out of the archive of a profile (spec control.md
/// §Záloha profilu, bod 1): the only list, also given to `profile-export`.
pub const EXCLUDED: &[&str] = &[
    "Cache",
    "Code Cache",
    "GPUCache",
    "GrShaderCache",
    "ShaderCache",
    "GraphiteDawnCache",
    "Service Worker/CacheStorage",
    "Service Worker/ScriptCache",
    "Crashpad",
    "component_crx_cache",
    "Safe Browsing",
    "Singleton*",
    "*.tmp",
];

/// What the backup does with a new archive of a profile: `None` when it is
/// the same as the last one saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Save {
    Unchanged,
    TooLarge(u64),
    Upload { sha256: String },
}

/// Decides about an archive (`browser/R12`): its hash and the size of the
/// encrypted form.
pub fn decide(profile: &BrowserProfile, sha256: &str, sealed_len: u64) -> Save {
    if profile.backup_sha256.as_deref() == Some(sha256)
        && matches!(
            profile.backup_state,
            BackupState::BackedUp | BackupState::PendingUpload
        )
    {
        return Save::Unchanged;
    }
    if sealed_len > BACKUP_LIMIT {
        return Save::TooLarge(sealed_len);
    }
    Save::Upload {
        sha256: sha256.to_owned(),
    }
}

/// The item of a profile in `shared/app.json` (spec backup/settings.md
/// §Vrstvy a slučování).
pub fn backup_item(profile: &BrowserProfile) -> serde_json::Value {
    serde_json::json!({
        "name": profile.name,
        "agent_mode": profile.agent_mode,
        "sha256": profile.backup_sha256,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(list: &[BrowserProfile], name: &str) -> String {
        list.iter()
            .find(|p| p.name == name)
            .unwrap()
            .profile_id
            .clone()
    }

    fn two() -> Vec<BrowserProfile> {
        let mut list = Vec::new();
        create(&mut list, "Osobní účet", AgentMode::ViewOnly, "a".into(), 1).unwrap();
        create(&mut list, "Firma", AgentMode::FullControl, "b".into(), 2).unwrap();
        list
    }

    #[test]
    fn names_are_unique_without_case_and_up_to_60() {
        let mut list = two();
        assert!(create(&mut list, "osobní ÚČET", AgentMode::ViewOnly, "c".into(), 3).is_err());
        assert!(create(&mut list, "", AgentMode::ViewOnly, "c".into(), 3).is_err());
        assert!(
            create(
                &mut list,
                &"x".repeat(61),
                AgentMode::ViewOnly,
                "c".into(),
                3
            )
            .is_err()
        );
        assert!(
            create(
                &mut list,
                &"č".repeat(60),
                AgentMode::ViewOnly,
                "c".into(),
                3
            )
            .is_ok()
        );
        assert!(rename(&mut list, "a", "FIRMA").is_err());
        rename(&mut list, "a", "OSOBNÍ účet").unwrap();
        assert_eq!(list[0].name, "OSOBNÍ účet");
    }

    #[test]
    fn a_new_profile_views_only_and_has_its_own_user() {
        let mut list = two();
        let p = create(&mut list, "Třetí", AgentMode::default(), "c".into(), 3).unwrap();
        assert_eq!(p.agent_mode, AgentMode::ViewOnly);
        assert_eq!(
            (p.linux_user.as_str(), p.linux_uid),
            ("bmbp-3", FIRST_UID + 2)
        );
        // The number of a deleted profile is reused only when free.
        delete(&mut list, "b", &|_| String::new()).unwrap();
        let p = create(&mut list, "Čtvrtý", AgentMode::default(), "d".into(), 4).unwrap();
        assert_eq!(p.linux_user, "bmbp-2");
        assert_eq!(list.iter().filter(|p| p.linux_user == "bmbp-3").count(), 1);
    }

    #[test]
    fn attaching_another_projects_profile_and_deleting_an_attached_one_are_refused() {
        // control.md kritérium 6.
        let mut list = two();
        let name = |id: &str| {
            if id == "p1" {
                "Web kavárny".to_owned()
            } else {
                "Faktury".to_owned()
            }
        };
        attach(&mut list, "a", "p1", &name).unwrap();
        let refused = attach(&mut list, "a", "p2", &name).unwrap_err();
        assert!(
            refused.contains("Osobní účet") && refused.contains("Web kavárny"),
            "{refused}"
        );
        let refused = attach(&mut list, "b", "p1", &name).unwrap_err();
        assert!(refused.contains("Osobní účet"), "{refused}");
        let refused = delete(&mut list, "a", &name).unwrap_err();
        assert!(refused.contains("Web kavárny"), "{refused}");
        // Detaching needs no project at all: a missing one is fine.
        let id = named(&list, "Osobní účet");
        assert_eq!(detach(&mut list, &id).unwrap(), Some("p1".into()));
        assert!(delete(&mut list, "a", &name).is_ok());
    }

    #[test]
    fn the_same_archive_is_not_uploaded_again_and_a_large_one_not_at_all() {
        // control.md kritérium 8 (bez změny nový commit nevznikne).
        let mut p = two().remove(0);
        assert_eq!(decide(&p, "x", 10), Save::Upload { sha256: "x".into() });
        p.backup_sha256 = Some("x".into());
        p.backup_state = BackupState::BackedUp;
        assert_eq!(decide(&p, "x", 10), Save::Unchanged);
        assert_eq!(
            decide(&p, "y", BACKUP_LIMIT + 1),
            Save::TooLarge(BACKUP_LIMIT + 1)
        );
    }

    #[test]
    fn the_archive_leaves_out_every_cache() {
        for dir in [
            "Cache",
            "Code Cache",
            "GPUCache",
            "Service Worker/CacheStorage",
        ] {
            assert!(EXCLUDED.contains(&dir));
        }
    }

    #[test]
    fn restored_name_marks_and_fits_60() {
        assert_eq!(restored_name("Práce", "a1b2c3d4"), "Práce (a1b2c3)");
        let long = "ž".repeat(60);
        let name = restored_name(&long, "a1b2c3d4");
        assert_eq!(name.chars().count(), 60);
        assert!(name.ends_with(" (a1b2c3)"));
    }
}
