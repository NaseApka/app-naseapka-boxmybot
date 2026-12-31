//! Obnovit ze zálohy and the offer of Záloha nastavení after connecting
//! GitHub (spec features/backup/settings.md §Servisní repozitář, §Obnova;
//! vis/backup/obnova 01 and 03).

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use eframe::egui;

use crate::i18n::{tr, tr_args};
use std::collections::BTreeSet;

use crate::restore::{Offer, Outcome};
use crate::settings_backup::{Hub, SharedProject};

enum Found {
    /// No service repository: offer a new backup.
    Nothing,
    /// The repository, its projects and whether it has a recovery code.
    Offer(Offer),
    Restored(Outcome),
}

#[derive(Default)]
pub struct RestorePanel {
    picker: crate::picker::Picker,
    worker: Option<Receiver<Result<Found, String>>>,
    /// Looked for the repository once per opening.
    looked: bool,
    /// The offer and the projects ticked for download (`backup/R5`).
    offer: Option<(Offer, BTreeSet<String>)>,
    code: String,
    done: Option<Outcome>,
    error: Option<String>,
    consent: bool,
    /// Settings to apply, taken by the window.
    pub settings: Option<serde_json::Value>,
    pub downloads: Option<Vec<String>>,
    /// The core should synchronize the settings backup now.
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
    Ok(match crate::restore::look(&hub, &login)? {
        None => Found::Nothing,
        Some(offer) => Found::Offer(offer),
    })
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

fn run(
    repository: String,
    picked: BTreeSet<String>,
    code: Option<String>,
) -> Result<Found, String> {
    let token = token()?;
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    let identity = match &code {
        None => None,
        Some(code) => {
            let manifest = hub.manifest(&repository)?;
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
        &picked,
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
    }
    Ok(Found::Restored(outcome))
}

/// The list of projects of the backup with a tick each (`backup/R5`).
pub fn project_ticks(ui: &mut egui::Ui, projects: &[SharedProject], ticked: &mut BTreeSet<String>) {
    for p in projects {
        let text = match &p.repository {
            Some(r) => tr_args(
                "restore-project-backup",
                &[
                    ("name", p.name.as_str().into()),
                    ("repository", r.as_str().into()),
                ],
            ),
            None => tr_args(
                "restore-project-no-backup",
                &[("name", p.name.as_str().into())],
            ),
        };
        let mut on = ticked.contains(&p.project_id);
        if ui.checkbox(&mut on, text).changed() {
            if on {
                ticked.insert(p.project_id.clone());
            } else {
                ticked.remove(&p.project_id);
            }
        }
    }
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
                Ok(Found::Offer(offer)) => {
                    // All projects are ticked first (`backup/R5`).
                    let all = offer
                        .projects
                        .iter()
                        .map(|p| p.project_id.clone())
                        .collect();
                    self.offer = Some((offer, all));
                }
                Ok(Found::Restored(outcome)) => {
                    self.settings = Some(outcome.settings.clone());
                    self.downloads = Some(outcome.downloads.clone());
                    self.offer = None;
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
        if let Some((offer, ticked)) = &mut self.offer {
            ui.strong(tr("restore-title"));
            ui.label(tr("restore-found"));
            if !offer.projects.is_empty() {
                ui.label(tr("restore-projects"));
                project_ticks(ui, &offer.projects, ticked);
                ui.weak(tr("restore-projects-later"));
            }
            let (repository, picked) = (offer.repository.clone(), ticked.clone());
            if !offer.has_code {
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

/// Zapnout zálohu from the offer: a new repository (`backup/R1`).
fn enable_now() -> Result<(), String> {
    crate::settings_backup_ui::enable()
}

/// Stáhnout projekt ze zálohy: projects of the shared layer not on this
/// computer, downloaded on demand (`backup/R5` point 2).
#[derive(Default)]
pub struct LaterPanel {
    worker: Option<Receiver<Result<Vec<SharedProject>, String>>>,
    list: Option<(Vec<SharedProject>, BTreeSet<String>)>,
    missing: Vec<String>,
    error: Option<String>,
}

fn not_here() -> Result<Vec<SharedProject>, String> {
    let token = token()?;
    let state = crate::store::state_path()?;
    let repository = crate::store::State::load(&state)?
        .settings_backup
        .repository
        .ok_or("the backup has no repository")?;
    let http = crate::github::Ureq::default();
    let hub = Hub {
        http: &http,
        token: &token,
    };
    crate::restore::not_here(&hub, &repository, &state)
}

impl LaterPanel {
    /// Under the list of projects while the settings backup is on; returns
    /// repositories to download.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<Vec<String>> {
        let enabled = crate::store::state_path()
            .and_then(|p| crate::store::State::load(&p))
            .is_ok_and(|s| s.settings_backup.enabled && s.github_account.is_some());
        if !enabled {
            return None;
        }
        if let Some(result) = self.worker.as_ref().and_then(|w| w.try_recv().ok()) {
            self.worker = None;
            match result {
                Ok(list) => {
                    let all = list.iter().map(|p| p.project_id.clone()).collect();
                    self.list = Some((list, all));
                }
                Err(e) => self.error = Some(e),
            }
        }
        if let Some(e) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        if !self.missing.is_empty() {
            ui.label(tr("restore-missing"));
            for name in &self.missing {
                ui.label(format!("• {name}"));
            }
        }
        if self.worker.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(300));
            ui.horizontal(|ui| {
                crate::app::busy(ui);
                ui.label(tr("settings-backup-working"));
            });
            return None;
        }
        let Some((list, ticked)) = &mut self.list else {
            if ui.button(tr("later-download")).clicked() {
                let (send, receive) = channel();
                std::thread::spawn(move || {
                    let _ = send.send(not_here());
                });
                self.worker = Some(receive);
                self.error = None;
                self.missing.clear();
            }
            return None;
        };
        ui.strong(tr("later-download"));
        if list.is_empty() {
            ui.label(tr("later-none"));
            if ui.button(tr("restore-close")).clicked() {
                self.list = None;
            }
            return None;
        }
        project_ticks(ui, list, ticked);
        let mut out = None;
        let mut close = false;
        let (mut missing, mut error) = (None, None);
        ui.horizontal(|ui| {
            let any = !ticked.is_empty();
            if ui
                .add_enabled(any, egui::Button::new(tr("later-start")))
                .clicked()
            {
                let chosen: Vec<SharedProject> = list
                    .iter()
                    .filter(|p| ticked.contains(&p.project_id))
                    .cloned()
                    .collect();
                let done = crate::settings::load().and_then(|s| {
                    let state = crate::store::state_path()?;
                    crate::restore::take_projects(&chosen, s.root_dir.as_deref(), &state)
                });
                match done {
                    Ok((downloads, gone)) => {
                        missing = Some(gone);
                        out = Some(downloads);
                    }
                    Err(e) => error = Some(e),
                }
            }
            close = ui.button(tr("cancel")).clicked();
        });
        if let Some(m) = missing {
            self.missing = m;
        }
        if error.is_some() {
            self.error = error;
        }
        if out.is_some() || close {
            self.list = None;
        }
        out
    }
}
