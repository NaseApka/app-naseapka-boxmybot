//! What the core does with profiles of the browser (spec
//! features/browser/control.md §Profil prohlížeče, §Záloha profilu): the
//! choices of the user from the window, saving to the backup, restoring
//! and the work left for the next start of Linux.

use std::path::{Path, PathBuf};

use serde_json::Value;

pub use crate::browser_profiles::ProfileAction;
use crate::browser_profiles::{self as bp, AgentMode, BackupState, BrowserProfile};

/// The name of a project by its id, for the texts of refusals.
pub fn project_name(state: &crate::store::State, project_id: &str) -> String {
    state
        .projects
        .iter()
        .find(|p| p.project_id == project_id)
        .and_then(|p| p.path.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| project_id.to_owned())
}

/// Does `action`; `Ok(Some(address))` for the window of the browser.
pub async fn apply(
    linux: &crate::linux::Linux,
    state: &Path,
    action: ProfileAction,
) -> Result<Option<String>, String> {
    match action {
        ProfileAction::Create { name, mode } => {
            let id = crate::settings_backup::new_id()?;
            let now = crate::project_access::now();
            crate::store::change_state(state, |s| {
                bp::create(&mut s.browser_profiles, &name, mode, id, now).map(|_| ())
            })?;
        }
        ProfileAction::Rename { profile_id, name } => {
            crate::store::change_state(state, |s| {
                bp::rename(&mut s.browser_profiles, &profile_id, &name)
            })?;
            crate::settings_backup::poke_changed();
        }
        ProfileAction::SetMode { profile_id, mode } => {
            crate::store::change_state(state, |s| {
                bp::set_mode(&mut s.browser_profiles, &profile_id, mode)
            })?;
            crate::settings_backup::poke_changed();
        }
        ProfileAction::Delete { profile_id } => delete(linux, state, &profile_id).await?,
        ProfileAction::Attach { profile_id, folder } => {
            // Check before ending anything; the record of a project the
            // agent has not used yet is made only by the attaching itself
            // (entities.md §Projekt).
            let mut check = crate::store::State::load(state)?;
            let project_id = check.project_mut(&folder)?.project_id.clone();
            let names = check.clone();
            bp::attach(
                &mut check.browser_profiles,
                &profile_id,
                &project_id,
                &|id| project_name(&names, id),
            )?;
            end_browser_of(&folder).await;
            crate::store::change_state(state, |s| {
                let project_id = s.project_mut(&folder)?.project_id.clone();
                let names = s.clone();
                bp::attach(&mut s.browser_profiles, &profile_id, &project_id, &|id| {
                    project_name(&names, id)
                })
            })?;
            crate::settings_backup::poke_changed();
        }
        ProfileAction::Detach { profile_id } => {
            detach(state, &profile_id).await?;
        }
        ProfileAction::OpenWindow { folder } => {
            if crate::closing::is_closing(&folder) {
                return Err(crate::closing::PROJECT_CLOSING.to_owned());
            }
            if let Some(refusal) = crate::browser::memory_refusal(memory_of(linux)) {
                return Err(refusal);
            }
            let address =
                crate::browser_window::open(linux.clone(), state.to_owned(), folder).await?;
            return Ok(Some(address));
        }
        ProfileAction::RaiseMemory => {
            let mut settings = crate::settings::load()?;
            let raised = raised_memory(crate::computer::memory_mb())
                .ok_or("this computer does not have memory for 1024 MB of Linux")?;
            settings.vm_memory_mb = raised;
            crate::settings::save(&settings)?;
            crate::browser_window::close_all().await;
            crate::browser_session::end_all().await;
            // Confirmed by the user for the browser: a running installation
            // of an add-on goes on after the start (`features/app/addons.md`).
            crate::addon_service::linux_ending(crate::addons::Interruption::Restarted, true);
            linux.stop(std::time::Duration::from_secs(30)).await;
        }
        ProfileAction::NoticeSeen { profile_id } => {
            crate::store::change_state(state, |s| {
                if let Some(p) = s
                    .browser_profiles
                    .iter_mut()
                    .find(|p| p.profile_id == profile_id)
                {
                    p.restored_notice = false;
                }
                Ok(())
            })?;
        }
    }
    Ok(None)
}

/// Memory of the running Linux, or of its next start.
fn memory_of(linux: &crate::linux::Linux) -> u32 {
    match linux.current() {
        Some(call) => call.memory_mb(),
        None => crate::settings::load()
            .map(|s| s.vm_memory_mb)
            .unwrap_or_default()
            .within(crate::computer::memory_mb())
            .mb(),
    }
}

/// 1024 MB when the computer has memory for it (`platform/R8`).
pub fn raised_memory(total_mb: Option<u64>) -> Option<crate::settings::VmMemory> {
    crate::settings::VmMemory::offered(total_mb)
        .find(|m| m.mb() == crate::browser::INTERACTIVE_MEMORY_MB)
}

/// Ends the browser of the project of `folder`, if the profile is attached
/// to one, and detaches it; the profile is saved (`browser/R10`, `R12`).
pub async fn detach(state: &Path, profile_id: &str) -> Result<Option<String>, String> {
    let loaded = crate::store::State::load(state)?;
    let attached = loaded
        .browser_profiles
        .iter()
        .find(|p| p.profile_id == profile_id)
        .ok_or("the profile no longer exists")?
        .attached_project_id
        .clone();
    if let Some(folder) = attached
        .as_ref()
        .and_then(|id| loaded.projects.iter().find(|p| &p.project_id == id))
        .map(|p| p.path.clone())
    {
        end_browser_of(&folder).await;
    }
    let detached =
        crate::store::change_state(state, |s| bp::detach(&mut s.browser_profiles, profile_id))?;
    if detached.is_some() {
        crate::browser_session::profile_ended(profile_id);
        crate::settings_backup::poke_changed();
    }
    Ok(detached)
}

/// Ends any browser of the project: the window and the session of the agent.
pub async fn end_browser_of(folder: &Path) -> bool {
    crate::browser_session::end_project(folder).await
}

/// Deletes a profile that is attached to no project: its data in Linux now,
/// or at the next start of Linux; from the backup at its next update.
pub async fn delete(
    linux: &crate::linux::Linux,
    state: &Path,
    profile_id: &str,
) -> Result<(), String> {
    let removed = crate::store::change_state(state, |s| {
        let names = s.clone();
        let removed = bp::delete(&mut s.browser_profiles, profile_id, &|id| {
            project_name(&names, id)
        })?;
        s.pending_profile_removals
            .insert(removed.profile_id.clone(), removed.linux_user.clone());
        Ok(removed)
    })?;
    let _ = std::fs::remove_file(crate::settings_backup::pending_profile(
        &crate::settings_backup::pending_profiles_dir()?,
        &removed.profile_id,
    ));
    let _ = std::fs::remove_file(import_path(&removed.profile_id)?);
    crate::settings_backup::poke_changed();
    if let Some(call) = linux.current() {
        remove_pending(&call, state).await;
    }
    Ok(())
}

async fn remove_pending(call: &crate::linux::Call, state: &Path) {
    let pending = crate::store::State::load(state)
        .map(|s| s.pending_profile_removals)
        .unwrap_or_default();
    for (id, user) in pending {
        match call.remove_profile(&user, &id).await {
            Ok(()) => {
                let _ = crate::store::change_state(state, |s| {
                    s.pending_profile_removals.remove(&id);
                    Ok(())
                });
            }
            Err(e) => crate::logbook::warning(
                crate::logbook::Component::Browser,
                "profile_not_removed",
                "browser/profile_remove_failed",
            )
            .detail(&e)
            .log(),
        }
    }
}

/// Where an encrypted profile from the backup waits for Linux.
pub fn import_path(profile_id: &str) -> Result<PathBuf, String> {
    crate::paths::dir(crate::paths::Kind::Data)
        .map(|d| {
            d.join("profile-imports")
                .join(format!("{profile_id}.tar.zst.age"))
        })
        .map_err(|e| e.to_string())
}

/// After every start of Linux: deleted profiles go, restored ones are
/// unpacked (spec control.md §Záloha profilu, Obnova).
pub async fn after_start(linux: crate::linux::Linux, state: PathBuf) {
    let Some(call) = linux.current() else {
        return;
    };
    remove_pending(&call, &state).await;
    let Ok(loaded) = crate::store::State::load(&state) else {
        return;
    };
    for profile in loaded
        .browser_profiles
        .iter()
        .filter(|p| p.restored_pending)
    {
        let result = async {
            let path = import_path(&profile.profile_id)?;
            let sealed = std::fs::read(&path).map_err(|e| e.to_string())?;
            let identity = crate::settings_backup::kept_identity()
                .ok_or("the recovery code is not on this computer")?;
            let tar = open_archive(&identity, &sealed)?;
            call.import_profile(profile, &tar).await?;
            let _ = std::fs::remove_file(&path);
            Ok::<_, String>(())
        }
        .await;
        match result {
            Ok(()) => {
                let id = profile.profile_id.clone();
                let _ = crate::store::change_state(&state, |s| {
                    if let Some(p) = s.browser_profiles.iter_mut().find(|p| p.profile_id == id) {
                        p.restored_pending = false;
                    }
                    Ok(())
                });
            }
            Err(e) => crate::logbook::warning(
                crate::logbook::Component::Browser,
                "profile_not_restored",
                "browser/profile_restore_failed",
            )
            .detail(&e)
            .log(),
        }
    }
}

/// SHA-256 in hex.
pub fn sha256(data: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA256, data)
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// tar → zstd → age (control.md §Záloha profilu, bod 3).
pub fn seal_archive(identity: &age::x25519::Identity, tar: &[u8]) -> Result<Vec<u8>, String> {
    let packed =
        ruzstd::encoding::compress_to_vec(tar, ruzstd::encoding::CompressionLevel::Fastest);
    crate::backup_crypto::encrypt(identity, &packed)
}

/// age → zstd → tar.
pub fn open_archive(identity: &age::x25519::Identity, sealed: &[u8]) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let packed = crate::backup_crypto::decrypt(identity, sealed)?;
    let mut decoder =
        ruzstd::decoding::StreamingDecoder::new(packed.as_slice()).map_err(|e| e.to_string())?;
    let mut tar = Vec::new();
    decoder.read_to_end(&mut tar).map_err(|e| e.to_string())?;
    Ok(tar)
}

/// What a save did, for the closing of a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Saved {
    Uploading,
    Unchanged,
    /// The backup or the backup of passwords is off.
    LocalOnly,
    TooLarge(u64),
}

/// Saves a profile to the backup now (`browser/R12`).
pub async fn save(
    call: &crate::linux::Call,
    state: &Path,
    profile_id: &str,
) -> Result<Saved, String> {
    let loaded = crate::store::State::load(state)?;
    let profile = loaded
        .browser_profiles
        .iter()
        .find(|p| p.profile_id == profile_id)
        .cloned()
        .ok_or("the profile no longer exists")?;
    let backup = &loaded.settings_backup;
    let identity = (backup.enabled && backup.secrets_enabled && loaded.github_account.is_some())
        .then(crate::settings_backup::kept_identity)
        .flatten();
    let Some(identity) = identity else {
        set_state(state, profile_id, BackupState::LocalOnly, None, None)?;
        return Ok(Saved::LocalOnly);
    };
    let tar = call.export_profile(&profile).await?;
    let hash = sha256(&tar);
    let sealed = tokio::task::spawn_blocking(move || seal_archive(&identity, &tar))
        .await
        .map_err(|e| e.to_string())??;
    match bp::decide(&profile, &hash, sealed.len() as u64) {
        bp::Save::Unchanged => Ok(Saved::Unchanged),
        bp::Save::TooLarge(size) => {
            set_state(state, profile_id, BackupState::TooLarge, None, Some(size))?;
            Ok(Saved::TooLarge(size))
        }
        bp::Save::Upload { sha256 } => {
            crate::settings_backup::queue_profile(
                &crate::settings_backup::pending_profiles_dir()?,
                profile_id,
                &sealed,
            )?;
            set_state(
                state,
                profile_id,
                BackupState::PendingUpload,
                Some(sha256),
                None,
            )?;
            crate::settings_backup::poke_changed();
            Ok(Saved::Uploading)
        }
    }
}

fn set_state(
    state: &Path,
    profile_id: &str,
    backup_state: BackupState,
    sha: Option<String>,
    too_large: Option<u64>,
) -> Result<(), String> {
    crate::store::change_state(state, |s| {
        if let Some(p) = s
            .browser_profiles
            .iter_mut()
            .find(|p| p.profile_id == profile_id)
        {
            p.backup_state = backup_state;
            p.too_large_bytes = too_large;
            if let Some(sha) = sha {
                p.backup_sha256 = Some(sha);
            }
        }
        Ok(())
    })
}

/// Saves profiles whose browser ended 30 s ago, for the life of the core.
pub async fn serve_saves(linux: crate::linux::Linux, state: PathBuf) {
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        let due = crate::browser_session::due_saves();
        if due.is_empty() {
            continue;
        }
        let Some(call) = linux.current() else {
            continue;
        };
        for id in due {
            if let Err(e) = save(&call, &state, &id).await {
                crate::logbook::warning(
                    crate::logbook::Component::Browser,
                    "profile_not_saved",
                    "browser/profile_save_failed",
                )
                .detail(&e)
                .log();
            }
        }
    }
}

/// An item `profile/<id>` of the backup applied here (restore or another
/// computer): the record without attachment, the data for Linux later.
pub fn apply_backup(
    state: &Path,
    profile_id: &str,
    value: Option<&Value>,
    file: Option<Vec<u8>>,
) -> Result<(), String> {
    crate::linux::check_profile_id(profile_id)?;
    let Some(value) = value else {
        // Deleted elsewhere; one attached here stays until detached.
        return crate::store::change_state(state, |s| {
            if s.browser_profiles
                .iter()
                .any(|p| p.profile_id == profile_id && p.attached_project_id.is_some())
            {
                return Err("the profile is attached to a project here".to_owned());
            }
            if let Some(i) = s
                .browser_profiles
                .iter()
                .position(|p| p.profile_id == profile_id)
            {
                let p = s.browser_profiles.remove(i);
                s.pending_profile_removals
                    .insert(p.profile_id, p.linux_user);
            }
            Ok(())
        });
    };
    let name = value["name"].as_str().unwrap_or(profile_id).to_owned();
    let mode: AgentMode = serde_json::from_value(value["agent_mode"].clone()).unwrap_or_default();
    let sha = value["sha256"].as_str().map(str::to_owned);
    let changed_data = crate::store::State::load(state)?
        .browser_profiles
        .iter()
        .find(|p| p.profile_id == profile_id)
        .is_none_or(|p| p.backup_sha256 != sha);
    if changed_data && let Some(sealed) = &file {
        let path = import_path(profile_id)?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, sealed).map_err(|e| e.to_string())?;
    }
    let now = crate::project_access::now();
    crate::store::change_state(state, |s| {
        let pending = changed_data && file.is_some();
        match s
            .browser_profiles
            .iter_mut()
            .find(|p| p.profile_id == profile_id)
        {
            Some(p) => {
                p.name = name.clone();
                p.agent_mode = mode;
                p.backup_sha256 = sha.clone();
                p.backup_state = BackupState::BackedUp;
                p.restored_pending |= pending;
            }
            None => {
                // A name taken here keeps the profile apart with a mark.
                let free = bp::check_name(&s.browser_profiles, &name, None).is_ok();
                let name = if free {
                    name.clone()
                } else {
                    bp::restored_name(&name, profile_id)
                };
                let mut p: BrowserProfile = bp::create(
                    &mut s.browser_profiles,
                    &name,
                    mode,
                    profile_id.to_owned(),
                    now,
                )?;
                p.backup_sha256 = sha.clone();
                p.backup_state = BackupState::BackedUp;
                p.backed_up_at = Some(now);
                p.restored_pending = pending;
                p.restored_notice = true;
                if let Some(last) = s.browser_profiles.last_mut() {
                    *last = p;
                }
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn memory_is_raised_to_1024_only_where_the_computer_has_it() {
        assert_eq!(super::raised_memory(Some(4096)).map(|m| m.mb()), Some(1024));
        assert_eq!(super::raised_memory(Some(1500)), None);
        assert_eq!(super::raised_memory(None).map(|m| m.mb()), Some(1024));
    }

    use super::*;
    use crate::browser_profiles::create;

    #[test]
    #[allow(deprecated)]
    fn an_archive_opens_with_the_identity_of_the_code() {
        // control.md kritérium 8: jde rozšifrovat identitou z kódu.
        let identity = age::x25519::Identity::generate();
        let tar = b"profile data".repeat(1000);
        let sealed = seal_archive(&identity, &tar).unwrap();
        assert!(sealed.len() < tar.len());
        assert_eq!(open_archive(&identity, &sealed).unwrap(), tar);
        assert!(open_archive(&age::x25519::Identity::generate(), &sealed).is_err());
        assert_eq!(sha256(b"x").len(), 64);
    }

    #[test]
    fn a_restored_profile_comes_detached_with_a_notice() {
        // control.md kritérium 9.
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state.yaml");
        crate::store::State::default().save(&state).unwrap();
        let value = serde_json::json!({"name": "Osobní účet", "agent_mode": "full_control", "sha256": "ab"});
        apply_backup(&state, "00aa11", Some(&value), None).unwrap();
        let s = crate::store::State::load(&state).unwrap();
        let p = &s.browser_profiles[0];
        assert_eq!(p.name, "Osobní účet");
        assert_eq!(p.agent_mode, AgentMode::FullControl);
        assert!(p.attached_project_id.is_none());
        assert!(p.restored_notice);
        // Deleted elsewhere: gone here too, its data at the next start.
        apply_backup(&state, "00aa11", None, None).unwrap();
        let s = crate::store::State::load(&state).unwrap();
        assert!(s.browser_profiles.is_empty());
        assert_eq!(
            s.pending_profile_removals.get("00aa11").map(String::as_str),
            Some("bmbp-1")
        );
    }

    #[tokio::test]
    async fn a_profile_attaches_to_a_project_the_agent_has_not_used() {
        // U-108, entities.md §Projekt: attaching makes the record.
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state.yaml");
        let mut s = crate::store::State::default();
        create(
            &mut s.browser_profiles,
            "Účet",
            AgentMode::ViewOnly,
            "p1".into(),
            1,
        )
        .unwrap();
        s.save(&state).unwrap();
        let folder = dir.path().join("web");
        std::fs::create_dir(&folder).unwrap();
        let linux = crate::linux::Linux::without_image(dir.path());
        let action = ProfileAction::Attach {
            profile_id: "p1".into(),
            folder: folder.clone(),
        };
        apply(&linux, &state, action).await.unwrap();
        let s = crate::store::State::load(&state).unwrap();
        let id = &s.project(&folder).unwrap().project_id;
        assert_eq!(s.browser_profiles[0].attached_project_id.as_ref(), Some(id));
    }
}
