//! Self-repair after an interrupted operation or a damaged system part
//! (spec features/app/repair.md, `repair/R1`, `repair/R2`).
//!
//! Before each operation the core writes a [`PendingOperation`] to
//! `state.yaml` and deletes it once the operation has ended; a record left
//! over means the operation was interrupted. The core looks at what is left
//! when it starts ([`at_core_start`]) and when Linux starts ([`in_linux`]).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::logbook::{self, Component};
use crate::store;

/// Kinds of operations that leave a record while they run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationKind {
    AppInstall,
    AppUpdate,
    SystemSwap,
    AddonInstall,
    AddonUninstall,
    InstallPackage,
}

impl OperationKind {
    pub fn code(self) -> &'static str {
        match self {
            Self::AppInstall => "app_install",
            Self::AppUpdate => "app_update",
            Self::SystemSwap => "system_swap",
            Self::AddonInstall => "addon_install",
            Self::AddonUninstall => "addon_uninstall",
            Self::InstallPackage => "install_package",
        }
    }

    /// The package database of Linux needs cleaning after it.
    pub fn touches_packages(self) -> bool {
        matches!(
            self,
            Self::AddonInstall | Self::AddonUninstall | Self::InstallPackage
        )
    }
}

/// `pending_operations` in `state.yaml` (spec entities.md §PendingOperation).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingOperation {
    pub kind: OperationKind,
    /// What it works on: the add-on, the package; empty for the system part.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub target: String,
    /// Unix seconds.
    pub started_at: u64,
}

/// What the window tells after a repair; one item each, with Zavřít
/// (spec features/app/repair.md §Rozpracované operace).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Repaired {
    /// An interrupted operation was cleaned up.
    Interrupted(OperationKind),
    /// The system part was damaged and made again (`repair/R2`).
    SystemDisk,
}

impl Repaired {
    pub fn text(self) -> String {
        use crate::i18n::tr;
        match self {
            Self::SystemDisk => tr("repaired-system-disk"),
            Self::Interrupted(OperationKind::SystemSwap | OperationKind::AppUpdate) => {
                tr("repaired-system-swap")
            }
            Self::Interrupted(OperationKind::AddonInstall) => tr("repaired-addon-install"),
            Self::Interrupted(OperationKind::AddonUninstall) => tr("repaired-addon-uninstall"),
            Self::Interrupted(OperationKind::InstallPackage) => tr("repaired-install-package"),
            Self::Interrupted(OperationKind::AppInstall) => tr("repaired-app-install"),
        }
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The record of a running operation; [`Running::end`] deletes it. Dropped
/// without `end` (a panic) it is deleted too: the operation did not run on.
#[must_use]
pub struct Running {
    state: PathBuf,
    record: Option<PendingOperation>,
}

/// Writes the record before the operation starts. A record that cannot be
/// written stops the operation: without it an interruption would go unseen.
pub fn begin(state: &Path, kind: OperationKind, target: &str) -> Result<Running, String> {
    let record = PendingOperation {
        kind,
        target: target.to_owned(),
        started_at: now(),
    };
    store::change_state(state, |s| {
        s.pending_operations.push(record.clone());
        Ok(())
    })?;
    Ok(Running {
        state: state.to_owned(),
        record: Some(record),
    })
}

impl Running {
    /// The operation ended, done or put back.
    pub fn end(mut self) {
        self.remove();
    }

    fn remove(&mut self) {
        let Some(record) = self.record.take() else {
            return;
        };
        let removed = store::change_state(&self.state, |s| {
            if let Some(i) = s.pending_operations.iter().position(|p| *p == record) {
                s.pending_operations.remove(i);
            }
            Ok(())
        });
        if let Err(e) = removed {
            logbook::warning(
                Component::App,
                "pending_operation_not_removed",
                "app/state_write",
            )
            .detail(&e)
            .log();
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.remove();
    }
}

/// What the core does at its start, before Linux and before agents.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AtStart {
    /// `qemu-img check` of `system.qcow2` is due before Linux starts.
    pub check_system: bool,
    /// Interrupted operations Linux cleans up at its next start.
    pub in_linux: Vec<OperationKind>,
    /// Told to the window right away.
    pub repaired: Vec<Repaired>,
}

/// Looks at the records left by an interrupted run (`repair/R1`). Records of
/// operations whose clean-up needs Linux stay until [`in_linux`] has run;
/// the others are handled here and deleted.
pub fn at_core_start(state: &Path) -> Result<AtStart, String> {
    store::change_state(state, |s| {
        let mut start = AtStart {
            check_system: !s.pending_operations.is_empty() || s.system_disk_unsafe_since.is_some(),
            ..AtStart::default()
        };
        let mut kept = vec![];
        for record in std::mem::take(&mut s.pending_operations) {
            match record.kind {
                kind if kind.touches_packages() => {
                    if !start.in_linux.contains(&kind) {
                        start.in_linux.push(kind);
                    }
                    kept.push(record);
                }
                // The template puts the program back; an interrupted update
                // leaves only the swap of the system part, made again below.
                OperationKind::AppInstall | OperationKind::AppUpdate => {
                    done(record.kind, "program_kept");
                }
                OperationKind::SystemSwap => {
                    // The disk made for another image is made again: the
                    // known id goes, so the next start replaces the disk.
                    s.system_image_id = None;
                    done(record.kind, "system_made_again");
                    start.repaired.push(Repaired::Interrupted(record.kind));
                }
                _ => unreachable!("touches_packages covers the rest"),
            }
        }
        s.pending_operations = kept;
        Ok(start)
    })
}

/// The result of the `qemu-img check` of the system part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiskCheck {
    Healthy,
    /// `-r all` repaired what it found.
    Repaired,
    Damaged(String),
}

/// After the check: a damaged disk is made again over the image of the
/// installed package (`repair/R2`); `system_disk_unsafe_since` goes either
/// way (spec features/app/addons.md §Poškození po výpadku).
pub fn after_check(state: &Path, check: &DiskCheck) -> Result<Option<Repaired>, String> {
    store::change_state(state, |s| {
        s.system_disk_unsafe_since = None;
        Ok(match check {
            DiskCheck::Healthy | DiskCheck::Repaired => None,
            DiskCheck::Damaged(_) => {
                remaking();
                s.system_image_id = None;
                Some(Repaired::SystemDisk)
            }
        })
    })
}

/// Linux cleaned up after the interrupted operations: records go and each
/// is told once. `failed` means dpkg could not be repaired, which counts as
/// a damaged system part (§Poškozená systémová část).
pub fn cleaned_in_linux(state: &Path, failed: Option<&str>) -> Result<Vec<Repaired>, String> {
    store::change_state(state, |s| {
        let mut told = vec![];
        for record in std::mem::take(&mut s.pending_operations) {
            if !record.kind.touches_packages() {
                s.pending_operations.push(record);
                continue;
            }
            if record.kind == OperationKind::InstallPackage {
                s.installed_packages.remove(&record.target);
            }
            let item = Repaired::Interrupted(record.kind);
            if failed.is_none() && !told.contains(&item) {
                done(record.kind, "packages_cleaned");
                told.push(item);
            }
        }
        if let Some(reason) = failed {
            logbook::failure(
                Component::Linux,
                "packages_not_cleaned",
                "linux/dpkg_broken",
            )
            .detail(reason)
            .log();
            remaking();
            s.system_image_id = None;
            told.push(Repaired::SystemDisk);
        }
        Ok(told)
    })
}

/// Right after Linux has started, before the add-ons and agents use it:
/// cleans the package database after interrupted operations (`repair/R1`).
/// A clean-up that fails counts as a damaged system part; Linux is turned
/// off so that its next start makes the part again (`repair/R2`).
#[cfg(feature = "vm")]
pub async fn clean_in_linux(linux: &crate::linux::Linux, state: &Path) -> Vec<String> {
    let pending = store::State::load(state)
        .map(|s| s.pending_operations)
        .unwrap_or_default();
    if !pending.iter().any(|p| p.kind.touches_packages()) {
        return vec![];
    }
    let Some(call) = linux.current() else {
        return vec![];
    };
    let interrupted = interrupted_addon_installs(&pending);
    let failed = call.repair_packages().await.err();
    match cleaned_in_linux(state, failed.as_deref()) {
        Ok(told) => {
            let damaged = told.contains(&Repaired::SystemDisk);
            for item in told {
                tell(item);
            }
            if damaged {
                system_done(failed.as_deref().unwrap_or_default());
                linux.stop(std::time::Duration::from_secs(30)).await;
                return vec![];
            }
        }
        Err(e) => logbook::warning(Component::App, "repair_not_saved", "app/state_write")
            .detail(&e)
            .log(),
    }
    interrupted
}

/// Sets up the self-repair of the core in `linux` before its first start
/// and returns what the interrupted run left (`repair/R1`, `repair/R2`):
/// the check of `system.qcow2` when a record or `system_disk_unsafe_since`
/// is left, and the record of a running swap of the system part.
#[cfg(feature = "vm")]
pub fn connect(linux: &crate::linux::Linux, state: &Path) -> AtStart {
    use std::sync::atomic::{AtomicBool, Ordering};
    let note = |event: &'static str, code: &'static str, e: &str| {
        logbook::warning(Component::App, event, code)
            .detail(e)
            .log();
    };
    let at_start = at_core_start(state).unwrap_or_else(|e| {
        note("repair_not_read", "app/state_read", &e);
        AtStart::default()
    });
    let due = AtomicBool::new(at_start.check_system);
    let checked = state.to_owned();
    linux.set_system_check(
        move || due.swap(false, Ordering::Relaxed),
        move |check| match after_check(&checked, check) {
            Ok(Some(item)) => {
                if let DiskCheck::Damaged(reason) = check {
                    system_done(reason);
                }
                tell(item);
                true
            }
            Ok(None) => false,
            Err(e) => {
                note("repair_not_saved", "app/state_write", &e);
                false
            }
        },
        {
            let state = state.to_owned();
            move |reason| match damaged_at_start(&state, reason) {
                Ok(remade) => remade,
                Err(e) => {
                    note("repair_not_saved", "app/state_write", &e);
                    false
                }
            }
        },
    );
    let swap_state = state.to_owned();
    let swap = std::sync::Mutex::new(None);
    let (known, made) = (state.to_owned(), state.to_owned());
    linux.set_system_image(
        move || store::State::load(&known).ok()?.system_image_id,
        move |disk| {
            store::change_state(&made, |s| {
                s.system_image_id = Some(disk.image_id.clone());
                if disk.replaced {
                    REPLACED.store(true, std::sync::atomic::Ordering::Relaxed);
                    // Packages of agents do not move to a new system part;
                    // add-ons are installed again (`sandbox/R16`).
                    s.installed_packages.clear();
                }
                Ok(())
            })
        },
        move |swapping| {
            let mut swap = swap.lock().unwrap_or_else(|e| e.into_inner());
            if swapping {
                match begin(&swap_state, OperationKind::SystemSwap, "") {
                    Ok(running) => *swap = Some(running),
                    Err(e) => note("repair_not_saved", "app/state_write", &e),
                }
            } else if let Some(running) = swap.take() {
                running.end();
            }
        },
    );
    at_start
}

/// What the core does each time Linux has started: the clean-up after
/// interrupted operations, add-ons due again and the check of homes.
#[cfg(all(feature = "vm", feature = "mcp"))]
pub async fn after_linux_start(
    linux: &crate::linux::Linux,
    state: &Path,
    addons: &crate::addon_service::AddonService,
) {
    let pending = store::State::load(state)
        .map(|s| s.pending_operations)
        .unwrap_or_default();
    let mut ids = addon_targets(&pending);
    if REPLACED.swap(false, std::sync::atomic::Ordering::Relaxed) {
        // A new system part: every recorded add-on is installed again.
        ids.extend(addons.installed().into_iter().map(|a| a.id));
    }
    addons.prepare(&ids);
    let interrupted = clean_in_linux(linux, state).await;
    addons.after_start(&interrupted).await;
    check_homes(linux, state).await;
}

/// Checks the homes of projects at the start of Linux: one with a broken
/// `.venv` shows the error of the project with Opravit (spec
/// features/app/repair.md §Oprava projektu, `repair/R3`).
#[cfg(feature = "vm")]
pub async fn check_homes(linux: &crate::linux::Linux, state: &Path) {
    let Some(call) = linux.current() else {
        return;
    };
    let users = match call.broken_venvs().await {
        Ok(users) => users,
        Err(e) => {
            logbook::warning(Component::App, "homes_not_checked", "app/repair")
                .detail(&e)
                .log();
            return;
        }
    };
    let projects = store::State::load(state)
        .map(|s| s.projects)
        .unwrap_or_default();
    crate::project_health::homes_broken(&projects_of(&projects, &users));
}

/// Folders of the projects whose Linux user is in `users`.
#[cfg_attr(not(feature = "vm"), allow(dead_code))]
fn projects_of(projects: &[store::ProjectState], users: &[String]) -> Vec<PathBuf> {
    projects
        .iter()
        .filter(|p| p.linux_user.as_ref().is_some_and(|u| users.contains(u)))
        .map(|p| p.path.clone())
        .collect()
}

/// Add-ons of interrupted installations and removals, which the core may
/// install again at this start (U-156).
pub fn addon_targets(pending: &[PendingOperation]) -> Vec<String> {
    let mut ids: Vec<String> = pending
        .iter()
        .filter(|p| {
            matches!(
                p.kind,
                OperationKind::AddonInstall | OperationKind::AddonUninstall
            )
        })
        .filter(|p| !p.target.is_empty())
        .map(|p| p.target.clone())
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

/// Add-ons whose installation was interrupted: one recorded in
/// `installed_addons` (installed again after a new system part) is installed
/// again at this start, even if its packages look present (U-143, spec
/// features/app/addons.md §Výměna systémové části).
pub fn interrupted_addon_installs(pending: &[PendingOperation]) -> Vec<String> {
    let mut ids: Vec<String> = pending
        .iter()
        .filter(|p| p.kind == OperationKind::AddonInstall && !p.target.is_empty())
        .map(|p| p.target.clone())
        .collect();
    ids.dedup();
    ids
}

/// The system part is being made again after damage; a failed start of
/// Linux right after it is told as an error (`repair/R2`).
static REMAKING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The system part was made new at the last start of Linux.
static REPLACED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A new system part did not start either: starts do not make it again
/// until Opravit (`repair/R2`, `repair/R3`).
static REMAKE_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Linux reported its system part damaged while starting (U-157,
/// `repair/R2`): unless a new part already failed, the part is made again
/// right away and the window told. `Ok(true)` when the start is to be
/// repeated.
pub fn damaged_at_start(state: &Path, reason: &str) -> Result<bool, String> {
    use std::sync::atomic::Ordering;
    if REMAKE_FAILED.load(Ordering::Relaxed) {
        return Ok(false);
    }
    store::change_state(state, |s| {
        s.system_image_id = None;
        Ok(())
    })?;
    remaking();
    system_done(reason);
    Ok(true)
}

/// Linux started (or did not) after the system part was made again.
pub fn started(ok: bool) {
    use std::sync::atomic::Ordering;
    if REMAKING.swap(false, Ordering::Relaxed) {
        REMAKE_FAILED.store(!ok, Ordering::Relaxed);
        let reason = DAMAGE.lock().unwrap().take().unwrap_or_default();
        if ok {
            logbook::event(Component::App, "repair_done")
                .tag("operation", "system_disk")
                .tag("result", "system_made_again")
                .detail(&reason)
                .log();
            crate::health::clear(crate::health::Problem::SystemRepairFailed);
            // The same message after damage found by the core and after
            // Opravit (U-157), told only once the new part started (U-161).
            crate::health::report(crate::health::Problem::Repaired(Repaired::SystemDisk));
        } else {
            logbook::failure(Component::App, "repair_done", "linux/system_remake_failed")
                .tag("operation", "system_disk")
                .tag("result", "failed")
                .detail(&reason)
                .log();
            crate::health::clear(crate::health::Problem::Repaired(Repaired::SystemDisk));
            crate::health::report(crate::health::Problem::SystemRepairFailed);
        }
    }
}

/// Opravit in the diagnostics: the next start of Linux makes the system
/// part again (`repair/R3`).
pub fn remake_system(state: &Path) -> Result<(), String> {
    REMAKE_FAILED.store(false, std::sync::atomic::Ordering::Relaxed);
    remaking();
    system_done("repair button");
    store::change_state(state, |s| {
        s.system_image_id = None;
        Ok(())
    })
}

fn remaking() {
    REMAKING.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// `repair_done` in the records (spec features/app/logging.md).
pub fn done(kind: OperationKind, result: &'static str) {
    logbook::event(Component::App, "repair_done")
        .tag("operation", kind.code())
        .tag("result", result)
        .log();
}

/// Why the system part is being made again; `repair_done` with the result
/// is written when the new part started or failed (`repair/R2`, U-161).
static DAMAGE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Notes the reason of the system part made again; [`started`] logs it.
pub fn system_done(reason: &str) {
    *DAMAGE.lock().unwrap() = Some(reason.to_owned());
}

/// Tells a repair in the window; a system part made again is told only
/// after the new part started (U-161).
fn tell(item: Repaired) {
    if item != Repaired::SystemDisk {
        crate::health::report(crate::health::Problem::Repaired(item));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// U-156: interrupted installations and removals of add-ons are shown
    /// installing before the clean-up; packages of agents are not add-ons.
    #[test]
    fn add_ons_of_interrupted_operations_are_prepared() {
        let op = |kind, target: &str| PendingOperation {
            kind,
            target: target.into(),
            started_at: 0,
        };
        let pending = [
            op(OperationKind::AddonUninstall, "browser"),
            op(OperationKind::AddonInstall, "browser"),
            op(OperationKind::InstallPackage, "jq"),
            op(OperationKind::SystemSwap, ""),
        ];
        assert_eq!(addon_targets(&pending), ["browser"]);
    }

    /// U-157, `repair/R2`: a start that fails on the system part makes it
    /// again once; after a new part failed too, starts do not try again
    /// until Opravit.
    #[test]
    fn a_damaged_system_part_found_at_start_is_made_again_once() {
        use std::sync::atomic::Ordering;
        let _serial = SYSTEM_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state.yaml");
        store::change_state(&state, |s| {
            s.system_image_id = Some("image-1".into());
            Ok(())
        })
        .unwrap();
        assert!(damaged_at_start(&state, "BOXMYBOT-FAIL system disk").unwrap());
        assert_eq!(store::State::load(&state).unwrap().system_image_id, None);
        started(false);
        assert!(REMAKE_FAILED.load(Ordering::Relaxed));
        assert!(!damaged_at_start(&state, "BOXMYBOT-FAIL system disk").unwrap());
        remake_system(&state).unwrap();
        started(true);
        assert!(damaged_at_start(&state, "BOXMYBOT-FAIL system disk").unwrap());
        started(true);
    }

    /// Tests of the global state of the system part run one at a time.
    static SYSTEM_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// U-161: the window tells a system part made again only after the new
    /// part started; when it failed, only the error is shown.
    #[test]
    fn a_failed_new_system_part_is_told_only_as_an_error() {
        use crate::health::{Problem, problems};
        let _serial = SYSTEM_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        crate::health::clear(Problem::Repaired(Repaired::SystemDisk));
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state.yaml");
        remake_system(&state).unwrap();
        assert!(!problems().contains(&Problem::Repaired(Repaired::SystemDisk)));
        started(false);
        assert!(!problems().contains(&Problem::Repaired(Repaired::SystemDisk)));
        assert!(problems().contains(&Problem::SystemRepairFailed));
        remake_system(&state).unwrap();
        started(true);
        assert!(problems().contains(&Problem::Repaired(Repaired::SystemDisk)));
        assert!(!problems().contains(&Problem::SystemRepairFailed));
        crate::health::clear(Problem::Repaired(Repaired::SystemDisk));
    }

    #[test]
    fn a_broken_venv_names_its_project() {
        let project = |path: &str, user: Option<&str>| store::ProjectState {
            path: PathBuf::from(path),
            linux_user: user.map(str::to_owned),
            ..serde_yaml_ng::from_str("project_id: x\npath: /x").unwrap()
        };
        let projects = [
            project("/a", Some("a")),
            project("/b", Some("b")),
            project("/c", None),
        ];
        assert_eq!(projects_of(&projects, &["b".into()]), [PathBuf::from("/b")]);
        assert!(projects_of(&projects, &[]).is_empty());
    }

    fn state() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.yaml");
        (dir, path)
    }

    fn load(path: &Path) -> store::State {
        store::State::load(path).unwrap()
    }

    #[test]
    fn a_record_lives_while_the_operation_runs() {
        let (_dir, path) = state();
        let running = begin(&path, OperationKind::AddonInstall, "browser").unwrap();
        assert_eq!(load(&path).pending_operations.len(), 1);
        assert_eq!(load(&path).pending_operations[0].target, "browser");
        running.end();
        assert!(load(&path).pending_operations.is_empty());
    }

    #[test]
    fn nothing_left_means_no_check_and_no_repair() {
        let (_dir, path) = state();
        assert_eq!(at_core_start(&path).unwrap(), AtStart::default());
    }

    #[test]
    fn an_interrupted_swap_makes_the_system_part_again() {
        let (_dir, path) = state();
        store::change_state(&path, |s| {
            s.system_image_id = Some("a".repeat(64));
            Ok(())
        })
        .unwrap();
        std::mem::forget(begin(&path, OperationKind::SystemSwap, "").unwrap());
        let start = at_core_start(&path).unwrap();
        assert!(start.check_system);
        assert_eq!(
            start.repaired,
            [Repaired::Interrupted(OperationKind::SystemSwap)]
        );
        let s = load(&path);
        assert_eq!(s.system_image_id, None);
        assert!(s.pending_operations.is_empty());
    }

    #[test]
    fn package_operations_wait_for_linux_and_are_told_once() {
        let (_dir, path) = state();
        store::change_state(&path, |s| {
            s.installed_packages.insert("jq".into());
            Ok(())
        })
        .unwrap();
        std::mem::forget(begin(&path, OperationKind::InstallPackage, "jq").unwrap());
        std::mem::forget(begin(&path, OperationKind::AddonInstall, "browser").unwrap());
        let start = at_core_start(&path).unwrap();
        assert_eq!(
            start.in_linux,
            [OperationKind::InstallPackage, OperationKind::AddonInstall]
        );
        assert_eq!(load(&path).pending_operations.len(), 2);
        let told = cleaned_in_linux(&path, None).unwrap();
        assert_eq!(told.len(), 2);
        let s = load(&path);
        assert!(s.pending_operations.is_empty());
        assert!(!s.installed_packages.contains("jq"));
        assert!(cleaned_in_linux(&path, None).unwrap().is_empty());
    }

    #[test]
    fn a_failed_dpkg_clean_up_counts_as_a_damaged_system_part() {
        let (_dir, path) = state();
        store::change_state(&path, |s| {
            s.system_image_id = Some("a".repeat(64));
            Ok(())
        })
        .unwrap();
        std::mem::forget(begin(&path, OperationKind::AddonUninstall, "browser").unwrap());
        at_core_start(&path).unwrap();
        let told = cleaned_in_linux(&path, Some("dpkg: error")).unwrap();
        assert_eq!(told, [Repaired::SystemDisk]);
        assert_eq!(load(&path).system_image_id, None);
    }

    #[test]
    fn a_damaged_disk_is_made_again_and_the_unsafe_mark_goes() {
        let (_dir, path) = state();
        store::change_state(&path, |s| {
            s.system_image_id = Some("a".repeat(64));
            s.system_disk_unsafe_since = Some(1);
            Ok(())
        })
        .unwrap();
        assert!(at_core_start(&path).unwrap().check_system);
        assert_eq!(after_check(&path, &DiskCheck::Healthy).unwrap(), None);
        let s = load(&path);
        assert_eq!(s.system_disk_unsafe_since, None);
        assert!(s.system_image_id.is_some());
        assert_eq!(
            after_check(&path, &DiskCheck::Damaged("corrupt".into())).unwrap(),
            Some(Repaired::SystemDisk)
        );
        assert_eq!(load(&path).system_image_id, None);
    }

    #[test]
    fn the_program_is_left_to_the_template() {
        let (_dir, path) = state();
        std::mem::forget(begin(&path, OperationKind::AppUpdate, "").unwrap());
        let start = at_core_start(&path).unwrap();
        assert!(start.repaired.is_empty());
        assert!(load(&path).pending_operations.is_empty());
    }

    /// U-143: an interrupted installation of an add-on is named for the
    /// next start; other operations are not.
    #[test]
    fn interrupted_addon_installs_are_named() {
        let op = |kind, target: &str| PendingOperation {
            kind,
            target: target.to_owned(),
            started_at: 0,
        };
        let pending = [
            op(OperationKind::AddonInstall, "browser"),
            op(OperationKind::InstallPackage, "jq"),
            op(OperationKind::AddonUninstall, "other"),
        ];
        assert_eq!(interrupted_addon_installs(&pending), ["browser"]);
    }
}
