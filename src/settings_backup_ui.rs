//! Záloha nastavení in the window (spec features/backup/settings.md,
//! `backup/R1`, `backup/R6`, `backup/R7`; vis/backup/obnova 01 and 04). The
//! window sets the backup up through the API of GitHub; the core writes
//! the content after every change.

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use eframe::egui;

use crate::backend::Backend;
use crate::i18n::{tr, tr_args};
use crate::settings_backup::{self as sb, Hub, Listed, Local};

/// What a step in the thread found.
enum Found {
    /// Two or more backups: the user chooses (`backup/R7`).
    Choose(String, Vec<Listed>),
    /// Another computer wrote into it: confirm overwriting.
    Other(String, Listed),
    /// Backups of the repository, for Zálohovat do.
    Listed(String, Vec<Listed>),
    /// Turned on or switched.
    Done,
    /// Whether the repository has a recovery code (`backup/R3`).
    HasCode(bool),
    /// A new code is set; names of passwords of the history when it leaked,
    /// and other backups whose passwords stay with the old code.
    CodeSet(Vec<(String, String)>, Vec<String>),
}

/// Passwords to change after a leak and backups left with the old code.
type CodeResult = (Vec<(String, String)>, Vec<String>);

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
    choose: Option<(String, Vec<Listed>, usize)>,
    other: Option<(String, Listed)>,
    listed: Option<(String, Vec<Listed>)>,
    naming: Option<String>,
    turning_off: bool,
    error: Option<String>,
    has_code: Option<bool>,
    new_code: Option<NewCode>,
    existing: String,
    /// After a new code: what the user should know.
    code_result: Option<CodeResult>,
}

fn hub_parts() -> Result<(String, String), String> {
    let token = token()?;
    let state = crate::store::State::load(&state_path()?)?;
    let repository = state
        .settings_backup
        .repository
        .ok_or("the backup has no repository")?;
    Ok((token, repository))
}

fn has_code() -> Result<Found, String> {
    let (token, repository) = hub_parts()?;
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    Ok(Found::HasCode(
        hub.manifest(&repository)?.code_check.is_some(),
    ))
}

fn turn_on_passwords(identity: &age::x25519::Identity) -> Result<(), String> {
    sb::keep_identity(identity)?;
    crate::store::change_state(&state_path()?, |s| {
        s.settings_backup.passwords = true;
        // Written again, now with the passwords.
        s.settings_backup.written = None;
        Ok(())
    })
}

/// The code typed back is right: the repository gets its salt and check
/// value and this computer the identity (`backup/R3`, `backup/R4`).
fn set_code(code: String, leaked: bool) -> Result<Found, String> {
    let (token, repository) = hub_parts()?;
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    let mut manifest = hub.manifest(&repository)?;
    let leaked_names = match (leaked, sb::kept_identity()) {
        (true, Some(old)) => sb::names_in(&old, &hub.secrets_history(&repository, &manifest)?),
        _ => Vec::new(),
    };
    let local = crate::store::State::load(&state_path()?)?.settings_backup;
    let others: Vec<String> = manifest
        .backups
        .iter()
        .filter(|b| Some(&b.backup_id) != local.backup_id.as_ref())
        .filter(|b| {
            hub.read(&repository, &format!("backups/{}/secrets.age", b.backup_id))
                .is_ok_and(|f| f.is_some())
        })
        .map(|b| b.name.clone())
        .collect();
    let identity = sb::set_code(&mut manifest, &code)?;
    hub.save_manifest(&repository, &manifest)?;
    turn_on_passwords(&identity)?;
    Ok(Found::CodeSet(
        leaked_names,
        if manifest.backups.len() > 1 {
            others
        } else {
            Vec::new()
        },
    ))
}

/// The code the repository has already (another computer made it).
fn use_existing(code: String) -> Result<Found, String> {
    let (token, repository) = hub_parts()?;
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

/// Remembers where this computer backs up and lets the core write.
fn turn_on(repository: &str, backup_id: &str) -> Result<Found, String> {
    crate::store::change_state(&state_path()?, |s| {
        s.settings_backup = Local {
            enabled: true,
            repository: Some(repository.to_owned()),
            backup_id: Some(backup_id.to_owned()),
            offered: true,
            ..Local::default()
        };
        Ok(())
    })?;
    Ok(Found::Done)
}

/// Uses `chosen` unless another computer wrote into it.
fn use_backup(repository: &str, chosen: &Listed, confirmed: bool) -> Result<Found, String> {
    let other = chosen
        .info
        .as_ref()
        .is_some_and(|i| i.computer != sb::computer_name());
    if other && !confirmed {
        return Ok(Found::Other(repository.to_owned(), chosen.clone()));
    }
    turn_on(repository, &chosen.entry.backup_id)
}

/// Zapnout zálohu: finds or makes the repository (`backup/R1`).
fn enable() -> Result<Found, String> {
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
    let (repository, manifest) = match hub.find(&login)? {
        Some(found) => found,
        None => hub.create(crate::project_access::now())?,
    };
    let listed = hub.list(&repository, &manifest)?;
    match listed.as_slice() {
        [] => Err("the repository has no backup".into()),
        [only] => use_backup(&repository, only, false),
        _ => Ok(Found::Choose(repository, listed)),
    }
}

fn list() -> Result<Found, String> {
    let token = token()?;
    let state = crate::store::State::load(&state_path()?)?;
    let repository = state
        .settings_backup
        .repository
        .ok_or("the backup has no repository")?;
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    let manifest: sb::Manifest = hub
        .read(&repository, sb::MARKER)?
        .ok_or("the repository has no list of backups")
        .and_then(|b| serde_json::from_slice(&b).map_err(|_| "the list of backups is broken"))?;
    Ok(Found::Listed(
        repository.clone(),
        hub.list(&repository, &manifest)?,
    ))
}

/// Založit další zálohu (`backup/R7`).
fn add(name: String) -> Result<Found, String> {
    let token = token()?;
    let state = crate::store::State::load(&state_path()?)?;
    let repository = state
        .settings_backup
        .repository
        .ok_or("the backup has no repository")?;
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    let mut manifest: sb::Manifest = hub
        .read(&repository, sb::MARKER)?
        .ok_or("the repository has no list of backups")
        .and_then(|b| serde_json::from_slice(&b).map_err(|_| "the list of backups is broken"))?;
    let id = sb::add_backup(&mut manifest, &name, crate::project_access::now())
        .map_err(|_| tr("settings-backup-name-invalid"))?;
    let mut files = std::collections::BTreeMap::new();
    let mut text = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    text.push(b'\n');
    files.insert(sb::MARKER.to_owned(), Some(text));
    hub.commit(&repository, &files, "BoxMyBot: new backup")
        .map_err(|e| format!("{e:?}"))?;
    turn_on(&repository, &id)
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

    fn poll(&mut self, backend: &dyn Backend) {
        let Some(result) = self.worker.as_ref().and_then(|w| w.try_recv().ok()) else {
            return;
        };
        self.worker = None;
        match result {
            Ok(Found::Choose(repository, listed)) => self.choose = Some((repository, listed, 0)),
            Ok(Found::Other(repository, listed)) => self.other = Some((repository, listed)),
            Ok(Found::Listed(repository, listed)) => self.listed = Some((repository, listed)),
            Ok(Found::Done) => {
                self.listed = None;
                self.has_code = None;
                backend.settings_backup_now();
            }
            Ok(Found::HasCode(has)) => self.has_code = Some(has),
            Ok(Found::CodeSet(leaked, others)) => {
                self.new_code = None;
                self.has_code = Some(true);
                self.code_result = Some((leaked, others));
                backend.settings_backup_now();
            }
            Err(e) => self.error = Some(e),
        }
    }

    fn when(listed: &Listed) -> String {
        match &listed.info {
            Some(info) => tr_args(
                "settings-backup-last-from",
                &[
                    (
                        "when",
                        crate::project_access::ago(info.updated_at, crate::project_access::now())
                            .into(),
                    ),
                    ("computer", info.computer.as_str().into()),
                ],
            ),
            None => tr("settings-backup-empty"),
        }
    }

    /// Záloha hesel and the recovery code (`backup/R3`, `backup/R4`,
    /// vis/backup/obnova 02 and 04).
    fn passwords(&mut self, ui: &mut egui::Ui, local: &Local) {
        ui.separator();
        ui.strong(tr("passwords-title"));
        if let Some((leaked, others)) = &self.code_result {
            ui.colored_label(ui.visuals().warn_fg_color, tr("passwords-code-new"));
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
            if !others.is_empty() {
                ui.label(tr_args(
                    "passwords-others",
                    &[("backups", others.join(", ").into())],
                ));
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
            let mut cancel = false;
            if ui.button(tr("cancel")).clicked() {
                cancel = true;
            }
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
        if local.passwords {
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

    /// The part of Nastavení.
    pub fn show(&mut self, ui: &mut egui::Ui, backend: &dyn Backend) {
        self.poll(backend);
        if self.worker.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(300));
        }
        ui.separator();
        ui.strong(tr("settings-backup-title"));
        let state = state_path().and_then(|p| crate::store::State::load(&p));
        let (local, connected) = match &state {
            Ok(s) => (s.settings_backup.clone(), s.github_account.is_some()),
            Err(_) => (Local::default(), false),
        };
        if !connected {
            ui.label(tr("settings-backup-connect"));
            return;
        }
        if let Some(e) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        if self.worker.is_some() {
            ui.horizontal(|ui| {
                crate::app::busy(ui);
                ui.label(tr("settings-backup-working"));
            });
            return;
        }
        if let Some((repository, listed, chosen)) = &mut self.choose {
            ui.label(tr("settings-backup-choose"));
            for (i, l) in listed.iter().enumerate() {
                ui.radio_value(chosen, i, format!("{} ({})", l.entry.name, Self::when(l)));
            }
            let (repository, picked) = (repository.clone(), listed[*chosen].clone());
            if ui.button(tr("settings-backup-continue")).clicked() {
                self.choose = None;
                self.start(move || use_backup(&repository, &picked, false));
            }
            return;
        }
        if let Some((repository, listed)) = self.other.clone() {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                tr_args(
                    "settings-backup-other",
                    &[("name", listed.entry.name.as_str().into())],
                ),
            );
            ui.horizontal(|ui| {
                if ui.button(tr("settings-backup-turn-on")).clicked() {
                    self.other = None;
                    self.start(move || use_backup(&repository, &listed, true));
                }
                if ui.button(tr("settings-backup-not-now")).clicked() {
                    self.other = None;
                }
            });
            return;
        }
        if !local.enabled {
            ui.label(tr("settings-backup-off"));
            ui.label(tr("settings-backup-what"));
            if ui.button(tr("settings-backup-turn-on")).clicked() {
                self.start(enable);
            }
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("settings-backup-on"));
            if let Some(at) = local.last_success_at {
                ui.label(tr_args(
                    "settings-backup-updated",
                    &[(
                        "when",
                        crate::project_access::ago(at, crate::project_access::now()).into(),
                    )],
                ));
            }
        });
        if let Some(error) = &local.last_error {
            let text = if error == "gone" {
                tr("settings-backup-gone")
            } else {
                tr("settings-backup-failed")
            };
            ui.colored_label(ui.visuals().warn_fg_color, text);
            if ui.button(tr("settings-backup-retry")).clicked() {
                backend.settings_backup_now();
            }
        }
        match &self.listed {
            None => {
                self.start(list);
            }
            Some((repository, listed)) => {
                let current = local.backup_id.clone().unwrap_or_default();
                let mut picked = None;
                ui.horizontal(|ui| {
                    ui.label(tr("settings-backup-into"));
                    let shown = listed
                        .iter()
                        .find(|l| l.entry.backup_id == current)
                        .map(|l| l.entry.name.clone())
                        .unwrap_or_default();
                    egui::ComboBox::from_id_salt("settings-backup-into")
                        .selected_text(shown)
                        .show_ui(ui, |ui| {
                            for l in listed {
                                let on = l.entry.backup_id == current;
                                if ui.selectable_label(on, &l.entry.name).clicked() && !on {
                                    picked = Some(l.clone());
                                }
                            }
                        });
                });
                if let Some(l) = picked {
                    let repository = repository.clone();
                    self.start(move || use_backup(&repository, &l, false));
                }
            }
        }
        self.passwords(ui, &local);
        match &mut self.naming {
            None => {
                if ui.button(tr("settings-backup-add")).clicked() {
                    self.naming = Some(String::new());
                }
            }
            Some(name) => {
                ui.label(tr("settings-backup-name"));
                ui.text_edit_singleline(name);
                ui.weak(tr("settings-backup-name-hint"));
                let name = name.clone();
                ui.horizontal(|ui| {
                    if ui.button(tr("settings-backup-create")).clicked() {
                        self.naming = None;
                        self.start(move || add(name));
                    }
                    if ui.button(tr("cancel")).clicked() {
                        self.naming = None;
                    }
                });
            }
        }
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
                            s.settings_backup.passwords = false;
                            Ok(())
                        })
                    });
                    // The identity of the code goes too (`backup/R6`).
                    let _ = sb::forget_identity();
                    if let Err(e) = off {
                        self.error = Some(e);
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
