//! Obnovit ze zálohy and the offer of Záloha nastavení after connecting
//! GitHub (spec features/backup/settings.md §Servisní repozitář, §Obnova;
//! vis/backup/obnova 01 and 03).

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use eframe::egui;

use crate::i18n::{tr, tr_args};
use crate::restore::Outcome;
use crate::settings_backup::{Hub, Listed};

enum Found {
    /// No service repository: offer a new backup.
    Nothing,
    /// The repository, its backups and whether it has a recovery code.
    Backups(String, Vec<Listed>, bool),
    Restored(Outcome),
}

#[derive(Default)]
pub struct RestorePanel {
    picker: crate::picker::Picker,
    worker: Option<Receiver<Result<Found, String>>>,
    /// Looked for the repository once per opening.
    looked: bool,
    backups: Option<(String, Vec<Listed>, usize)>,
    /// The repository has a code: it is asked for before restoring.
    has_code: bool,
    code: String,
    done: Option<Outcome>,
    error: Option<String>,
    consent: bool,
    /// Settings to apply and a root folder to offer, taken by the window.
    pub settings: Option<serde_json::Value>,
    pub root_offer: Option<PathBuf>,
    pub downloads: Option<Vec<String>>,
    /// The core should write the settings backup now.
    pub poke: bool,
    /// Tests of the window: no files, no GitHub.
    pub off: bool,
}

fn token() -> Result<String, String> {
    crate::vault::open()
        .and_then(|v| v.get(crate::github::TOKEN_ITEM))
        .ok()
        .flatten()
        .and_then(|t| String::from_utf8(t).ok())
        .ok_or_else(|| tr("github-token-missing"))
}

fn look() -> Result<Found, String> {
    let token = token()?;
    let state = crate::store::State::load(&crate::store::state_path()?)?;
    let login = state
        .github_account
        .ok_or_else(|| tr("github-token-missing"))?
        .login;
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    match hub.find(&login)? {
        None => Ok(Found::Nothing),
        Some((repository, manifest)) => {
            let listed = hub.list(&repository, &manifest)?;
            let has_code = manifest.code_check.is_some();
            Ok(Found::Backups(repository, listed, has_code))
        }
    }
}

/// Text for the user about a code that does not fit (`backup/R5`).
pub fn code_problem(e: &crate::settings_backup::CodeError) -> String {
    use crate::recovery_code::Wrong;
    use crate::settings_backup::CodeError;
    match e {
        CodeError::Typo(Wrong::Mistake(Some(group))) => {
            tr_args("code-typo-group", &[("group", (*group).into())])
        }
        CodeError::Typo(Wrong::Character(c)) => {
            tr_args("code-bad-character", &[("character", c.to_string().into())])
        }
        CodeError::Typo(_) => tr("code-typo"),
        CodeError::NotThis => tr("code-not-this"),
        CodeError::NoCode => tr("code-none"),
        CodeError::Other(e) => e.clone(),
    }
}

fn run(repository: String, chosen: Listed, code: Option<String>) -> Result<Found, String> {
    let token = token()?;
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    let identity = match &code {
        None => None,
        Some(code) => {
            let manifest: crate::settings_backup::Manifest = hub
                .read(&repository, crate::settings_backup::MARKER)?
                .ok_or("the repository has no list of backups")
                .and_then(|b| {
                    serde_json::from_slice(&b).map_err(|_| "the list of backups is broken")
                })?;
            Some(
                crate::settings_backup::identity_for(&manifest, code)
                    .map_err(|e| code_problem(&e))?,
            )
        }
    };
    let secrets = crate::project_secrets::ProjectSecrets::open();
    let root = crate::settings::load()?.root_dir;
    let templates = crate::templates::Templates {
        dir: crate::access::templates_dir()?,
    };
    let outcome = crate::restore::restore(
        &hub,
        &repository,
        &chosen,
        root.as_deref(),
        &crate::store::state_path()?,
        &templates,
        match (&identity, &secrets) {
            (Some(identity), Some(secrets)) => Some(crate::restore::Code { identity, secrets }),
            _ => None,
        },
    )?;
    if let Some(identity) = &identity {
        // This computer goes on backing up passwords with the same code.
        crate::settings_backup::keep_identity(identity)?;
        crate::store::change_state(&crate::store::state_path()?, |s| {
            s.settings_backup.passwords = true;
            Ok(())
        })?;
    }
    Ok(Found::Restored(outcome))
}

impl RestorePanel {
    fn start(&mut self, work: impl FnOnce() -> Result<Found, String> + Send + 'static) {
        let (send, receive) = channel();
        std::thread::spawn(move || {
            let _ = send.send(work());
        });
        self.worker = Some(receive);
        self.error = None;
    }

    /// Asks again on the next opening.
    pub fn reset(&mut self) {
        self.looked = false;
    }

    /// Shown in Záloha na GitHub while the settings backup is off.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        if self.off {
            return;
        }
        let local = crate::store::state_path()
            .and_then(|p| crate::store::State::load(&p))
            .map(|s| s.settings_backup)
            .unwrap_or_default();
        if let Some(result) = self.worker.as_ref().and_then(|w| w.try_recv().ok()) {
            self.worker = None;
            match result {
                // Nothing found, or the offer turned the backup on.
                Ok(Found::Nothing) => self.poke = true,
                Ok(Found::Backups(repository, listed, has_code)) => {
                    self.backups = Some((repository, listed, 0));
                    self.has_code = has_code;
                }
                Ok(Found::Restored(outcome)) => {
                    self.settings = Some(outcome.settings.clone());
                    self.root_offer = outcome.root_dir.clone();
                    self.downloads = Some(outcome.downloads.clone());
                    self.backups = None;
                    self.done = Some(outcome);
                    self.poke = true;
                }
                Err(e) => self.error = Some(e),
            }
        }
        if let Some(outcome) = &self.done {
            ui.separator();
            ui.strong(tr("restore-done"));
            if outcome.templates > 0 {
                ui.label(tr_args(
                    "restore-templates",
                    &[("count", outcome.templates.into())],
                ));
            }
            if !outcome.downloads.is_empty() {
                ui.label(tr_args(
                    "restore-downloads",
                    &[("count", outcome.downloads.len().into())],
                ));
            }
            if !outcome.missing.is_empty() {
                ui.label(tr("restore-missing"));
                for name in &outcome.missing {
                    ui.label(format!("• {name}"));
                }
            }
            if outcome.restored_secrets > 0 {
                ui.label(tr_args(
                    "restore-secrets-done",
                    &[("count", outcome.restored_secrets.into())],
                ));
            }
            if !outcome.to_enter.is_empty() {
                ui.colored_label(ui.visuals().warn_fg_color, tr("restore-without-code"));
                for (name, project) in &outcome.to_enter {
                    ui.label(tr_args(
                        "restore-secret",
                        &[
                            ("name", name.as_str().into()),
                            ("project", project.as_str().into()),
                        ],
                    ));
                }
            }
            ui.label(tr("restore-offers-hint"));
            if ui.button(tr("restore-close")).clicked() {
                self.done = None;
            }
            return;
        }
        if local.enabled {
            return;
        }
        if !self.looked {
            self.looked = true;
            self.start(look);
        }
        ui.separator();
        if let Some(e) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        if self.worker.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(300));
            ui.horizontal(|ui| {
                crate::app::busy(ui);
                ui.label(tr("settings-backup-working"));
            });
            return;
        }
        if let Some((repository, listed, chosen)) = &mut self.backups {
            ui.strong(tr("restore-title"));
            match listed.as_slice() {
                [] => {}
                [only] => {
                    ui.label(tr_args(
                        "restore-one",
                        &[
                            ("name", only.entry.name.as_str().into()),
                            ("when", when(only).into()),
                        ],
                    ));
                }
                _ => {
                    ui.label(tr("restore-choose"));
                    for (i, l) in listed.iter().enumerate() {
                        ui.radio_value(chosen, i, format!("{} ({})", l.entry.name, when(l)));
                    }
                }
            }
            let Some(picked) = listed.get(*chosen).cloned() else {
                return;
            };
            let repository = repository.clone();
            if !self.has_code {
                if ui.button(tr("restore-start")).clicked() {
                    self.start(move || run(repository, picked, None));
                }
                return;
            }
            // vis/backup/obnova/03 state 3.
            ui.label(tr("restore-code"));
            ui.add(
                egui::TextEdit::singleline(&mut self.code)
                    .hint_text("XXXXX-XXXXX-XXXXX-XXXXX-XXXXX"),
            );
            let mut go = None;
            ui.horizontal_wrapped(|ui| {
                // A picture with the QR of the code.
                let dialog = || rfd::FileDialog::new().add_filter("QR", &["png", "jpg", "jpeg"]);
                let pick = rfd::FileDialog::pick_file;
                let text = tr("restore-code-picture");
                if let Some(path) = self.picker.button(ui, &text, dialog, pick) {
                    match crate::recovery_code::from_picture(&path) {
                        Ok(code) => self.code = code,
                        Err(_) => self.error = Some(tr("restore-code-picture-failed")),
                    }
                }
                let typed = !self.code.trim().is_empty();
                if ui
                    .add_enabled(typed, egui::Button::new(tr("restore-start")))
                    .clicked()
                {
                    go = Some(Some(self.code.clone()));
                }
                if ui.button(tr("restore-without-code-button")).clicked() {
                    go = Some(None);
                }
            });
            if let Some(code) = go {
                self.start(move || run(repository, picked, code));
            }
            return;
        }
        if !local.offered {
            // vis/backup/obnova/01 state 1: offered once after connecting.
            ui.strong(tr("settings-backup-offer"));
            ui.label(tr("settings-backup-what"));
            ui.checkbox(&mut self.consent, tr("settings-backup-consent"));
            let mut offered = false;
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        self.consent,
                        egui::Button::new(tr("settings-backup-turn-on")),
                    )
                    .clicked()
                {
                    offered = true;
                    self.start(|| enable_now().map(|()| Found::Nothing));
                }
                if ui.button(tr("settings-backup-not-now")).clicked() {
                    offered = true;
                }
            });
            if offered {
                let _ = crate::store::state_path().and_then(|p| {
                    crate::store::change_state(&p, |s| {
                        s.settings_backup.offered = true;
                        Ok(())
                    })
                });
            }
        }
    }
}

/// Zapnout zálohu from the offer: a new repository with Hlavní záloha.
fn enable_now() -> Result<(), String> {
    let token = token()?;
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    let (repository, manifest) = hub.create(crate::project_access::now())?;
    let id = manifest
        .backups
        .first()
        .map(|b| b.backup_id.clone())
        .ok_or("no backup")?;
    crate::store::change_state(&crate::store::state_path()?, |s| {
        s.settings_backup = crate::settings_backup::Local {
            enabled: true,
            repository: Some(repository.clone()),
            backup_id: Some(id.clone()),
            offered: true,
            ..Default::default()
        };
        Ok(())
    })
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
