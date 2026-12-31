//! Záloha nastavení in the window (spec features/backup/settings.md,
//! `backup/R1`, `backup/R3`, `backup/R4`, `backup/R6`, `backup/R7`;
//! vis/backup/obnova 01, 02 and 04). The window sets the backup up through
//! the API of GitHub; the core synchronizes it after every change.

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use eframe::egui;

use crate::backend::Backend;
use crate::i18n::{tr, tr_args};
use crate::settings_backup::{self as sb, BlobCache, Hub, Local, MachineRecord, Status};

/// What a step in the thread found.
enum Found {
    /// Turned on.
    Done,
    /// Whether the repository has a recovery code (`backup/R3`).
    HasCode(bool),
    /// A new code is set; names of passwords and profiles of the history
    /// when it leaked, and whether it replaced an older code.
    CodeSet(Leaked, bool),
    /// Computers that back up into the repository (`backup/R7`).
    Computers(Vec<(String, MachineRecord)>),
}

/// Passwords `(name, project)` and profiles to deal with after a leak.
type Leaked = (Vec<(String, String)>, Vec<String>);

/// A new recovery code shown to the user until typed back (vis 02).
struct NewCode {
    code: String,
    typed: String,
    /// It replaces a code that may have leaked (Kód unikl).
    leaked: bool,
    wrong: Option<String>,
    saved_to: Option<std::path::PathBuf>,
}

#[derive(Default)]
pub struct SettingsBackupPanel {
    worker: Option<Receiver<Result<Found, String>>>,
    turning_off: bool,
    /// Shown text and when it came; a later success hides it (U-165).
    error: Option<(String, u64)>,
    has_code: Option<bool>,
    new_code: Option<NewCode>,
    existing: String,
    /// After a new code: what the user should know.
    code_result: Option<(Leaked, bool)>,
    computers: Option<Vec<(String, MachineRecord)>>,
    computers_read_at: Option<std::time::Instant>,
}

fn token() -> Result<String, String> {
    crate::vault::open()
        .and_then(|v| v.get(crate::github::TOKEN_ITEM))
        .ok()
        .flatten()
        .and_then(|t| String::from_utf8(t).ok())
        .ok_or_else(|| tr("github-token-missing"))
}

fn state_path() -> Result<std::path::PathBuf, String> {
    crate::store::state_path()
}

fn repository() -> Result<String, String> {
    crate::store::State::load(&state_path()?)?
        .settings_backup
        .repository
        .ok_or_else(|| "the backup has no repository".to_owned())
}

fn has_code() -> Result<Found, String> {
    let (token, repository) = (token()?, repository()?);
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    Ok(Found::HasCode(
        hub.manifest(&repository)?.code_check.is_some(),
    ))
}

fn computers() -> Result<Found, String> {
    let (token, repository) = (token()?, repository()?);
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    let remote = sb::read_remote(&hub, &repository, None, &mut BlobCache::new())
        .map_err(|e| format!("{e:?}"))?;
    let mut list: Vec<(String, MachineRecord)> = remote.machines.into_iter().collect();
    list.sort_by_key(|(_, m)| std::cmp::Reverse(m.updated_at));
    Ok(Found::Computers(list))
}

fn turn_on_passwords(identity: &age::x25519::Identity) -> Result<(), String> {
    sb::keep_identity(identity)?;
    crate::store::change_state(&state_path()?, |s| {
        s.settings_backup.secrets_enabled = true;
        Ok(())
    })
}

/// The text after the code typed back matches (`backup/R3`, `backup/R4`).
fn code_confirmed_text(replaced: bool) -> String {
    if replaced {
        tr("passwords-code-new")
    } else {
        tr("passwords-code-first")
    }
}

/// The code typed back is right: the repository gets its salt and check
/// value, passwords and profiles are encrypted for it and this computer
/// keeps the identity (`backup/R3`, `backup/R4`).
fn set_code(code: String, leaked: bool) -> Result<Found, String> {
    let (token, repository) = (token()?, repository()?);
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    let old = sb::kept_identity();
    let names = match (leaked, &old) {
        (true, Some(old)) => sb::leaked(&hub, &repository, old)?,
        _ => (Vec::new(), Vec::new()),
    };
    let identity =
        sb::replace_code(&hub, &repository, &code, old.as_ref()).map_err(|e| format!("{e:?}"))?;
    turn_on_passwords(&identity)?;
    Ok(Found::CodeSet(names, old.is_some()))
}

/// The code the repository has already (another computer made it).
fn use_existing(code: String) -> Result<Found, String> {
    let (token, repository) = (token()?, repository()?);
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    let manifest = hub.manifest(&repository)?;
    let identity =
        sb::identity_for(&manifest, &code).map_err(|e| crate::restore_ui::code_problem(&e))?;
    turn_on_passwords(&identity)?;
    Ok(Found::Done)
}

/// Saves the page with the code to Downloads and returns where.
fn save_page(code: &str) -> Result<std::path::PathBuf, String> {
    let folder = directories::UserDirs::new()
        .and_then(|d| d.download_dir().map(std::path::Path::to_path_buf))
        .ok_or("no Downloads folder")?;
    let path = folder.join(format!("{}.html", tr("code-page-title")));
    std::fs::write(&path, crate::recovery_code::page(code)?).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Remembers the repository and lets the core synchronize; the computer
/// gets its `machine_id` (`backup/R7`).
pub fn turn_on(repository: &str) -> Result<(), String> {
    let machine_id = sb::new_id()?;
    crate::store::change_state(&state_path()?, |s| {
        let keep = s
            .settings_backup
            .machine_id
            .clone()
            .unwrap_or(machine_id.clone());
        s.settings_backup = Local {
            enabled: true,
            repository: Some(repository.to_owned()),
            machine_id: Some(keep),
            offered: true,
            status: Status::PendingUpload,
            ..Local::default()
        };
        Ok(())
    })
}

/// Zapnout zálohu: finds or makes the repository (`backup/R1`). Another
/// computer's repository is joined: its shared settings merge with these.
pub fn enable() -> Result<(), String> {
    let token = token()?;
    let state = crate::store::State::load(&state_path()?)?;
    let login = state
        .github_account
        .ok_or_else(|| tr("github-token-missing"))?
        .login;
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    let (repository, _) = match hub.find(&login)? {
        Some(found) => found,
        None => hub.create()?,
    };
    turn_on(&repository)
}

/// One notice about an overwritten item (`backup/R7`).
pub fn notice_text(n: &sb::Notice) -> String {
    match &n.value {
        Some(value) => tr_args(
            "backup-notice",
            &[
                ("item", n.item.as_str().into()),
                ("computer", n.computer.as_str().into()),
                ("value", value.as_str().into()),
            ],
        ),
        None => tr_args(
            "backup-notice-secret",
            &[
                ("item", n.item.as_str().into()),
                ("computer", n.computer.as_str().into()),
            ],
        ),
    }
}

/// Notices about overwritten items with a button to close them; shown in
/// the main window and in Nastavení.
pub fn notices(ui: &mut egui::Ui) {
    let Ok(path) = state_path() else {
        return;
    };
    let Ok(state) = crate::store::State::load(&path) else {
        return;
    };
    let list = &state.settings_backup.notices;
    if list.is_empty() {
        return;
    }
    for n in list {
        ui.colored_label(ui.visuals().warn_fg_color, notice_text(n));
    }
    if ui.button(tr("backup-notice-ok")).clicked() {
        let _ = crate::store::change_state(&path, |s| {
            s.settings_backup.notices.clear();
            Ok(())
        });
    }
}

/// What the window says for a failed action of the panel (U-165).
pub fn error_text(e: &str) -> String {
    if e.contains("cannot be reached") {
        tr("settings-backup-unreachable")
    } else {
        tr("settings-backup-action-failed")
    }
}

/// A backup that succeeded after the failure hides it (U-165).
pub fn hidden_by_success(failed_at: u64, local: &Local) -> bool {
    local.last_success_at.is_some_and(|ok| ok >= failed_at)
}

/// Stav zálohy for the window (`backup/R7`).
pub fn status_text(local: &Local, now: u64) -> String {
    match (local.status, local.last_error.as_deref()) {
        (_, Some("gone")) => tr("settings-backup-gone"),
        (_, Some("code_changed")) => tr("settings-backup-code-changed"),
        (Status::Error, _) => tr("settings-backup-failed"),
        (Status::PendingUpload, _) => tr("settings-backup-pending"),
        (Status::BackedUp, _) => match local.last_success_at {
            Some(at) => tr_args(
                "settings-backup-backed-up",
                &[("when", crate::project_access::ago(at, now).into())],
            ),
            None => tr("settings-backup-pending"),
        },
    }
}

impl SettingsBackupPanel {
    fn start(&mut self, work: impl FnOnce() -> Result<Found, String> + Send + 'static) {
        let (send, receive) = channel();
        std::thread::spawn(move || {
            let _ = send.send(work());
        });
        self.worker = Some(receive);
        self.error = None;
    }

    /// The diagnostic text goes to the log, the window gets a sentence
    /// (U-165).
    fn fail(&mut self, e: &str) {
        crate::logbook::warning(
            crate::logbook::Component::SettingsBackup,
            "action_failed",
            "settings_backup/action_failed",
        )
        .detail(e.to_owned())
        .log();
        self.error = Some((error_text(e), crate::project_access::now()));
    }

    fn poll(&mut self, backend: &dyn Backend) {
        let Some(result) = self.worker.as_ref().and_then(|w| w.try_recv().ok()) else {
            return;
        };
        self.worker = None;
        match result {
            Ok(Found::Done) => {
                self.has_code = None;
                backend.settings_backup_now();
            }
            Ok(Found::HasCode(has)) => self.has_code = Some(has),
            Ok(Found::CodeSet(leaked, replaced)) => {
                self.new_code = None;
                self.has_code = Some(true);
                self.code_result = Some((leaked, replaced));
                backend.settings_backup_now();
            }
            Ok(Found::Computers(list)) => {
                self.computers = Some(list);
                self.computers_read_at = Some(std::time::Instant::now());
            }
            Err(e) => self.fail(&e),
        }
    }

    /// Záloha hesel and the recovery code (`backup/R3`, `backup/R4`,
    /// vis/backup/obnova 02 and 04).
    fn passwords(&mut self, ui: &mut egui::Ui, local: &Local) {
        ui.separator();
        ui.strong(tr("passwords-title"));
        if let Some(((leaked, profiles), replaced)) = &self.code_result {
            // A success, not a warning (U-124); the old code only when
            // there was one.
            ui.label(code_confirmed_text(*replaced));
            if !leaked.is_empty() {
                ui.colored_label(ui.visuals().warn_fg_color, tr("passwords-leaked"));
                for (name, project) in leaked {
                    ui.label(tr_args(
                        "restore-secret",
                        &[
                            ("name", name.as_str().into()),
                            ("project", project.as_str().into()),
                        ],
                    ));
                }
            }
            if !profiles.is_empty() {
                ui.colored_label(ui.visuals().warn_fg_color, tr("passwords-leaked-profiles"));
                for name in profiles {
                    ui.label(format!("• {name}"));
                }
            }
            if ui.button(tr("restore-close")).clicked() {
                self.code_result = None;
            }
            return;
        }
        if let Some(new) = &mut self.new_code {
            ui.label(tr("passwords-code-intro"));
            ui.monospace(egui::RichText::new(&new.code).size(18.0));
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("passwords-print")).clicked() {
                    match save_page(&new.code) {
                        Ok(path) => {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(format!(
                                "file:///{}",
                                path.display()
                            )));
                            new.saved_to = Some(path);
                        }
                        Err(e) => new.wrong = Some(e),
                    }
                }
                if ui.button(tr("passwords-mail")).clicked() {
                    ui.ctx()
                        .open_url(egui::OpenUrl::new_tab(crate::recovery_code::mail_link(
                            &new.code,
                        )));
                }
                if ui.button(tr("passwords-copy")).clicked() {
                    ui.ctx().copy_text(tr_args(
                        "code-mail-body",
                        &[("code", new.code.as_str().into())],
                    ));
                }
                if ui.button(tr("passwords-save")).clicked() {
                    match save_page(&new.code) {
                        Ok(path) => new.saved_to = Some(path),
                        Err(e) => new.wrong = Some(e),
                    }
                }
            });
            ui.weak(tr("passwords-no-sending"));
            if let Some(path) = &new.saved_to {
                ui.weak(tr_args(
                    "passwords-saved",
                    &[("path", path.display().to_string().into())],
                ));
            }
            ui.label(tr("passwords-type-back"));
            let mut confirm = false;
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut new.typed);
                confirm = ui.button(tr("passwords-confirm")).clicked();
            });
            if let Some(w) = &new.wrong {
                ui.colored_label(ui.visuals().warn_fg_color, w);
            }
            let cancel = ui.button(tr("cancel")).clicked();
            if confirm {
                let same = crate::recovery_code::parse(&new.typed).ok() == Some(new.code.clone());
                if same {
                    let (code, leaked) = (new.code.clone(), new.leaked);
                    self.start(move || set_code(code, leaked));
                } else {
                    new.wrong = Some(tr("passwords-wrong"));
                }
            }
            if cancel {
                self.new_code = None;
            }
            return;
        }
        let new = |leaked| -> Option<NewCode> {
            crate::recovery_code::generate().ok().map(|code| NewCode {
                code,
                typed: String::new(),
                leaked,
                wrong: None,
                saved_to: None,
            })
        };
        if local.secrets_enabled {
            ui.label(tr("passwords-on"));
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("passwords-replace")).clicked() {
                    self.new_code = new(false);
                }
                if ui.button(tr("passwords-leak")).clicked() {
                    self.new_code = new(true);
                }
            });
            return;
        }
        ui.label(tr("passwords-off"));
        ui.colored_label(ui.visuals().warn_fg_color, tr("passwords-warning"));
        match self.has_code {
            None => {
                if self.worker.is_none() {
                    self.start(has_code);
                }
            }
            Some(false) => {
                if ui.button(tr("passwords-create")).clicked() {
                    self.new_code = new(false);
                }
            }
            Some(true) => {
                ui.label(tr("passwords-existing"));
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.existing);
                    if ui.button(tr("passwords-confirm")).clicked() {
                        let code = self.existing.clone();
                        self.start(move || use_existing(code));
                    }
                });
            }
        }
    }

    /// Počítače, které do repozitáře zálohují (`backup/R7`).
    fn computers(&mut self, ui: &mut egui::Ui, local: &Local) {
        let stale = self
            .computers_read_at
            .is_none_or(|at| at.elapsed() > Duration::from_secs(120));
        if stale && self.worker.is_none() {
            self.computers_read_at = Some(std::time::Instant::now());
            self.start(computers);
        }
        let Some(list) = &self.computers else {
            return;
        };
        if list.is_empty() {
            return;
        }
        ui.label(tr("settings-backup-computers"));
        let now = crate::project_access::now();
        for (id, m) in list {
            let mut text = tr_args(
                "settings-backup-computer",
                &[
                    ("name", m.name.as_str().into()),
                    ("when", crate::project_access::ago(m.updated_at, now).into()),
                ],
            );
            if local.machine_id.as_deref() == Some(id.as_str()) {
                text.push_str(&format!(" {}", tr("settings-backup-this-computer")));
            }
            ui.label(format!("• {text}"));
        }
    }

    /// The part of Nastavení.
    pub fn show(&mut self, ui: &mut egui::Ui, backend: &dyn Backend) {
        self.poll(backend);
        if self.worker.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(300));
        }
        ui.separator();
        let title = ui.strong(tr("settings-backup-title"));
        // The link from Profily prohlížeče (spec ui.md §Nastavení).
        let wanted = egui::Id::new("scroll-to-backup");
        if ui
            .ctx()
            .data_mut(|d| d.remove_temp::<bool>(wanted))
            .unwrap_or(false)
        {
            title.scroll_to_me(Some(egui::Align::TOP));
        }
        let state = state_path().and_then(|p| crate::store::State::load(&p));
        let (local, connected) = match &state {
            Ok(s) => (s.settings_backup.clone(), s.github_account.is_some()),
            Err(_) => (Local::default(), false),
        };
        if !connected {
            ui.label(tr("settings-backup-connect"));
            return;
        }
        if self
            .error
            .as_ref()
            .is_some_and(|(_, at)| hidden_by_success(*at, &local))
        {
            self.error = None;
        }
        if let Some((e, _)) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        if !local.enabled {
            ui.label(tr("settings-backup-off"));
            ui.label(tr("settings-backup-what"));
            if self.worker.is_some() {
                ui.horizontal(|ui| {
                    crate::app::busy(ui);
                    ui.label(tr("settings-backup-working"));
                });
            } else if ui.button(tr("settings-backup-turn-on")).clicked() {
                self.start(|| enable().map(|()| Found::Done));
            }
            return;
        }
        ui.label(tr("settings-backup-on"));
        let failed = local.status == Status::Error || local.last_error.is_some();
        let text = status_text(&local, crate::project_access::now());
        if failed {
            ui.colored_label(ui.visuals().warn_fg_color, text);
            if ui.button(tr("settings-backup-retry")).clicked() {
                backend.settings_backup_now();
            }
        } else {
            ui.label(text);
        }
        notices(ui);
        self.computers(ui, &local);
        self.passwords(ui, &local);
        // Turns off the whole backup of settings, not only the passwords
        // above it (U-124).
        ui.separator();
        if self.turning_off {
            ui.label(tr("settings-backup-off-text"));
            ui.horizontal(|ui| {
                if ui.button(tr("cancel")).clicked() {
                    self.turning_off = false;
                }
                if ui
                    .add(crate::style::danger_button(
                        ui,
                        &tr("settings-backup-turn-off"),
                    ))
                    .clicked()
                {
                    self.turning_off = false;
                    let off = state_path().and_then(|p| {
                        crate::store::change_state(&p, |s| {
                            s.settings_backup.enabled = false;
                            s.settings_backup.secrets_enabled = false;
                            Ok(())
                        })
                    });
                    // The identity of the code goes too (`backup/R6`).
                    let _ = sb::forget_identity();
                    if let Err(e) = off {
                        self.fail(&e);
                    }
                }
            });
        } else if ui
            .add(crate::style::danger_button(
                ui,
                &tr("settings-backup-turn-off"),
            ))
            .clicked()
        {
            self.turning_off = true;
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn the_first_code_says_nothing_about_an_old_code() {
        // U-124, backup/R3 and backup/R4.
        crate::i18n::apply(Some("cs"));
        assert!(!code_confirmed_text(false).contains("starý kód"));
        assert!(code_confirmed_text(true).contains("starý kód"));
    }

    use super::*;

    #[test]
    fn a_failed_action_says_a_sentence_and_a_later_backup_hides_it() {
        // U-165.
        let raw = "Other(\"GitHub cannot be reached: io: failed to lookup address\")";
        assert_eq!(error_text(raw), tr("settings-backup-unreachable"));
        assert!(!error_text(raw).contains("Other("));
        assert_eq!(error_text("boom"), tr("settings-backup-action-failed"));
        let mut local = Local {
            last_success_at: Some(99),
            ..Local::default()
        };
        assert!(!hidden_by_success(100, &local));
        local.last_success_at = Some(100);
        assert!(hidden_by_success(100, &local));
    }

    #[test]
    fn the_status_says_backed_up_pending_or_failed() {
        let mut local = Local {
            enabled: true,
            last_success_at: Some(100),
            ..Local::default()
        };
        assert_eq!(
            status_text(&local, 160),
            tr_args(
                "settings-backup-backed-up",
                &[("when", crate::project_access::ago(100, 160).into())]
            )
        );
        local.status = Status::PendingUpload;
        assert_eq!(status_text(&local, 160), tr("settings-backup-pending"));
        local.status = Status::Error;
        assert_eq!(status_text(&local, 160), tr("settings-backup-failed"));
        local.last_error = Some("gone".into());
        assert_eq!(status_text(&local, 160), tr("settings-backup-gone"));
    }

    #[test]
    fn a_notice_hides_values_of_passwords() {
        let shown = sb::Notice {
            item: "Vzhled".into(),
            computer: "Notebook".into(),
            value: Some("tmavý".into()),
        };
        assert!(notice_text(&shown).contains("tmavý"));
        assert!(notice_text(&shown).contains("Notebook"));
        let hidden = sb::Notice {
            value: None,
            ..shown
        };
        assert!(!notice_text(&hidden).contains("tmavý"));
    }
}
