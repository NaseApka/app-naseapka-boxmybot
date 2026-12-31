//! Profiles of the browser in the window (spec ui.md §Nastavení, §Detail
//! projektu; features/browser/control.md §Profil prohlížeče): the section
//! of Nastavení and the part of the detail of a project. The core does
//! the changes (`crate::browser_profile_ops`).

use std::path::Path;

use eframe::egui;

use crate::backend::Backend;
use crate::browser_profiles::{AgentMode, BackupState, BrowserProfile, ProfileAction};
use crate::i18n::{tr, tr_args};

fn error_id() -> egui::Id {
    egui::Id::new("profile-error")
}

/// After the core answered: a refusal stays shown, an address opens.
pub fn take_result(ctx: &egui::Context, backend: &dyn Backend) {
    match backend.take_profile_done() {
        Some(Ok(Some(url))) => {
            ctx.data_mut(|d| d.remove::<String>(error_id()));
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
        Some(Ok(None)) => ctx.data_mut(|d| d.remove::<String>(error_id())),
        Some(Err(e)) => ctx.data_mut(|d| d.insert_temp(error_id(), e)),
        None => {}
    }
}

/// Where an action was given; its refusal is shown there (U-101).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Settings,
    Detail,
}

/// A refusal is shown only where its action was given.
fn shown_at(origin: Option<Place>, place: Place) -> bool {
    origin.unwrap_or(Place::Detail) == place
}

fn origin_id() -> egui::Id {
    egui::Id::new("profile-origin")
}

fn send(ui: &egui::Ui, backend: &dyn Backend, place: Place, action: ProfileAction) {
    ui.ctx().data_mut(|d| d.insert_temp(origin_id(), place));
    backend.profile(action);
}

/// The last refusal, with Zavřít, at the place of its action.
fn error(ui: &mut egui::Ui, backend: &dyn Backend, place: Place) {
    let Some(e) = ui.ctx().data(|d| d.get_temp::<String>(error_id())) else {
        return;
    };
    let origin = ui.ctx().data(|d| d.get_temp::<Place>(origin_id()));
    if !shown_at(origin, place) {
        return;
    }
    if is_memory_refusal(&e) {
        memory_offer(ui, backend, place);
        return;
    }
    ui.colored_label(ui.visuals().warn_fg_color, e);
    if ui.button(tr("close")).clicked() {
        ui.ctx().data_mut(|d| d.remove::<String>(error_id()));
    }
}

/// The core refused the browser for too little memory of Linux.
fn is_memory_refusal(error: &str) -> bool {
    error.starts_with("browser/out_of_memory")
}

fn confirm_id() -> egui::Id {
    egui::Id::new("profile-memory-confirm")
}

/// Instead of a tab: Zvýšit paměť Linuxu na 1024 MB, asked first because
/// Linux restarts (spec control.md §Paměť).
fn memory_offer(ui: &mut egui::Ui, backend: &dyn Backend, place: Place) {
    ui.colored_label(ui.visuals().warn_fg_color, tr("browser-memory-low"));
    let asking = ui.ctx().data(|d| d.get_temp::<bool>(confirm_id())) == Some(true);
    if asking {
        ui.label(tr("browser-memory-raise-confirm"));
        #[cfg(feature = "mcp")]
        {
            let ending = projects_with_commands(&backend.activity());
            if !ending.is_empty() {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    tr("browser-memory-raise-commands"),
                );
                for name in ending {
                    ui.label(name);
                }
            }
        }
        ui.horizontal(|ui| {
            if ui.button(tr("browser-memory-raise-continue")).clicked() {
                ui.ctx().data_mut(|d| {
                    d.remove::<bool>(confirm_id());
                    d.remove::<String>(error_id());
                });
                send(ui, backend, place, ProfileAction::RaiseMemory);
            }
            if ui.button(tr("cancel")).clicked() {
                ui.ctx().data_mut(|d| d.remove::<bool>(confirm_id()));
            }
        });
    } else {
        ui.horizontal(|ui| {
            if ui.button(tr("browser-memory-raise")).clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(confirm_id(), true));
            }
            if ui.button(tr("close")).clicked() {
                ui.ctx().data_mut(|d| d.remove::<String>(error_id()));
            }
        });
    }
}

/// Projects whose background commands end when Linux restarts, asked as
/// Zastavit práci asks (spec control.md §Paměť).
#[cfg(feature = "mcp")]
fn projects_with_commands(activity: &crate::activity::Snapshot) -> Vec<String> {
    let mut names: Vec<String> = activity
        .projects
        .iter()
        .filter(|p| p.background_command_count > 0)
        .map(|p| {
            p.folder
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.folder.display().to_string())
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

pub fn mode_name(mode: AgentMode) -> String {
    match mode {
        AgentMode::ViewOnly => tr("profile-mode-view-only"),
        AgentMode::FullControl => tr("profile-mode-full-control"),
    }
}

/// The state of the backup of a profile as Nastavení shows it.
pub fn backup_text(profile: &BrowserProfile, backed_up: bool, now: u64) -> String {
    if !backed_up {
        return tr("profile-backup-local-only");
    }
    match profile.backup_state {
        BackupState::BackedUp => match profile.backed_up_at {
            Some(at) => tr_args(
                "profile-backup-done-at",
                &[("when", crate::project_access::ago(at, now).into())],
            ),
            None => tr("profile-backup-done"),
        },
        BackupState::PendingUpload => tr("profile-backup-pending"),
        BackupState::TooLarge => tr_args(
            "profile-backup-too-large",
            &[(
                "size",
                crate::templates_ui::size_text(profile.too_large_bytes.unwrap_or(0)).into(),
            )],
        ),
        // Saved only after the first end of a browser with it.
        BackupState::LocalOnly => tr("profile-backup-pending"),
    }
}

/// Nastavení › Profily prohlížeče.
#[derive(Default)]
pub struct ProfilesPanel {
    selected: Option<String>,
    new: Option<(String, AgentMode)>,
    rename: Option<String>,
}

impl ProfilesPanel {
    pub fn show(&mut self, ui: &mut egui::Ui, backend: &dyn Backend) {
        ui.separator();
        ui.strong(tr("profiles-title"));
        let state = crate::store::state_path()
            .and_then(|p| crate::store::State::load(&p))
            .unwrap_or_default();
        let backed_up = state.github_account.is_some()
            && state.settings_backup.enabled
            && state.settings_backup.secrets_enabled;
        let now = crate::project_access::now();
        let pending = backend.profile_pending();
        for p in state.browser_profiles.iter().filter(|p| p.restored_notice) {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    tr_args(
                        "profile-restored-notice",
                        &[("name", p.name.as_str().into())],
                    ),
                );
                if ui.button(tr("close")).clicked() {
                    send(
                        ui,
                        backend,
                        Place::Settings,
                        ProfileAction::NoticeSeen {
                            profile_id: p.profile_id.clone(),
                        },
                    );
                }
            });
        }
        if state.browser_profiles.is_empty() {
            ui.weak(tr("profiles-empty"));
        } else {
            egui::Grid::new("profiles").striped(true).show(ui, |ui| {
                ui.strong(tr("profiles-col-name"));
                ui.strong(tr("profiles-col-mode"));
                ui.strong(tr("profiles-col-project"));
                ui.strong(tr("profiles-col-backup"));
                ui.end_row();
                for p in &state.browser_profiles {
                    let chosen = self.selected.as_deref() == Some(p.profile_id.as_str());
                    if ui.selectable_label(chosen, &p.name).clicked() {
                        self.selected = Some(p.profile_id.clone());
                        self.rename = None;
                    }
                    ui.label(mode_name(p.agent_mode));
                    match &p.attached_project_id {
                        Some(id) => ui.label(crate::browser_profile_ops::project_name(&state, id)),
                        None => ui.weak(tr("profiles-not-attached")),
                    };
                    ui.label(backup_text(p, backed_up, now));
                    ui.end_row();
                }
            });
        }
        if !backed_up && !state.browser_profiles.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, tr("profiles-local-only"));
            if ui.link(tr("profiles-backup-link")).clicked() {
                ui.ctx()
                    .data_mut(|d| d.insert_temp(egui::Id::new("scroll-to-backup"), true));
            }
        }
        let selected = self
            .selected
            .as_ref()
            .and_then(|id| state.browser_profiles.iter().find(|p| &p.profile_id == id))
            .cloned();
        if let Some(p) = &selected {
            ui.horizontal(|ui| {
                ui.label(tr_args(
                    "profiles-selected",
                    &[("name", p.name.as_str().into())],
                ));
            });
            ui.horizontal(|ui| {
                ui.label(tr("profile-mode"));
                let mut mode = p.agent_mode;
                ui.radio_value(
                    &mut mode,
                    AgentMode::ViewOnly,
                    mode_name(AgentMode::ViewOnly),
                );
                ui.radio_value(
                    &mut mode,
                    AgentMode::FullControl,
                    mode_name(AgentMode::FullControl),
                );
                if mode != p.agent_mode {
                    send(
                        ui,
                        backend,
                        Place::Settings,
                        ProfileAction::SetMode {
                            profile_id: p.profile_id.clone(),
                            mode,
                        },
                    );
                }
            });
        }
        ui.weak(tr("profile-mode-view-only-text"));
        ui.weak(tr("profile-mode-full-control-text"));
        ui.add_enabled_ui(!pending, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("profiles-new")).clicked() {
                    self.new = Some((String::new(), AgentMode::ViewOnly));
                }
                if let Some(p) = &selected {
                    if ui.button(tr("profiles-rename")).clicked() {
                        self.rename = Some(p.name.clone());
                    }
                    if p.attached_project_id.is_some() && ui.button(tr("profile-detach")).clicked()
                    {
                        send(
                            ui,
                            backend,
                            Place::Settings,
                            ProfileAction::Detach {
                                profile_id: p.profile_id.clone(),
                            },
                        );
                    }
                    if ui
                        .add(crate::style::danger_button(ui, &tr("profiles-delete")))
                        .clicked()
                    {
                        // A refused one stays selected; a deleted one leaves
                        // the list and with it the selection.
                        send(
                            ui,
                            backend,
                            Place::Settings,
                            ProfileAction::Delete {
                                profile_id: p.profile_id.clone(),
                            },
                        );
                    }
                }
            });
        });
        // Below the buttons of the selected profile (U-101).
        error(ui, backend, Place::Settings);
        if let (Some(p), Some(name)) = (&selected, self.rename.as_mut()) {
            let mut done = false;
            ui.horizontal(|ui| {
                ui.label(tr("profiles-name"));
                let edit = ui.text_edit_singleline(name);
                let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button(tr("profiles-rename-save")).clicked() || enter {
                    send(
                        ui,
                        backend,
                        Place::Settings,
                        ProfileAction::Rename {
                            profile_id: p.profile_id.clone(),
                            name: name.clone(),
                        },
                    );
                    done = true;
                }
                if ui.button(tr("cancel")).clicked() {
                    done = true;
                }
            });
            if done {
                self.rename = None;
            }
        }
        if let Some((name, mode)) = self.new.as_mut() {
            let mut done = false;
            ui.group(|ui| {
                ui.strong(tr("profiles-new"));
                ui.horizontal(|ui| {
                    ui.label(tr("profiles-name"));
                    ui.text_edit_singleline(name).request_focus_once();
                });
                ui.label(tr("profile-mode"));
                ui.radio_value(mode, AgentMode::ViewOnly, mode_name(AgentMode::ViewOnly));
                ui.radio_value(
                    mode,
                    AgentMode::FullControl,
                    mode_name(AgentMode::FullControl),
                );
                ui.horizontal(|ui| {
                    let valid =
                        crate::browser_profiles::check_name(&state.browser_profiles, name, None);
                    if let Err(e) = &valid
                        && !name.trim().is_empty()
                    {
                        ui.colored_label(ui.visuals().error_fg_color, e);
                    }
                    if ui
                        .add_enabled(valid.is_ok(), egui::Button::new(tr("profiles-create")))
                        .clicked()
                    {
                        send(
                            ui,
                            backend,
                            Place::Settings,
                            ProfileAction::Create {
                                name: name.clone(),
                                mode: *mode,
                            },
                        );
                        done = true;
                    }
                    if ui.button(tr("cancel")).clicked() {
                        done = true;
                    }
                });
            });
            if done {
                self.new = None;
            }
        }
    }
}

trait FocusOnce {
    fn request_focus_once(self);
}

impl FocusOnce for egui::Response {
    fn request_focus_once(self) {
        let id = egui::Id::new("profile-new-focused");
        if !self.ctx.data(|d| d.get_temp::<bool>(id).unwrap_or(false)) {
            self.request_focus();
            self.ctx.data_mut(|d| d.insert_temp(id, true));
        }
        if self.lost_focus() {
            self.ctx.data_mut(|d| d.remove::<bool>(id));
        }
    }
}

/// The part of the detail of a project: the attached profile, Připojit,
/// Odpojit and Otevřít prohlížeč (`browser/R8`, `browser/R10`).
pub fn detail_card(
    ui: &mut egui::Ui,
    backend: &dyn Backend,
    folder: &Path,
    project_id: Option<&str>,
    profiles: &[BrowserProfile],
    choice: &mut Option<String>,
) {
    ui.heading(tr("detail-browser"));
    error(ui, backend, Place::Detail);
    let pending = backend.profile_pending();
    let attached = project_id.and_then(|id| crate::browser_profiles::of_project(profiles, id));
    ui.add_enabled_ui(!pending, |ui| match attached {
        Some(p) => {
            ui.label(tr_args(
                "detail-profile-name",
                &[("name", p.name.as_str().into())],
            ));
            ui.label(tr_args(
                "detail-profile-mode",
                &[("mode", mode_name(p.agent_mode).into())],
            ));
            ui.colored_label(crate::style::ok_color(ui), tr("detail-profile-attached"));
            ui.horizontal(|ui| {
                if ui.button(tr("profile-detach")).clicked() {
                    send(
                        ui,
                        backend,
                        Place::Detail,
                        ProfileAction::Detach {
                            profile_id: p.profile_id.clone(),
                        },
                    );
                }
                open_button(ui, backend, folder);
            });
            ui.weak(tr("detail-browser-opens"));
        }
        None => {
            ui.horizontal(|ui| {
                ui.label(tr("detail-profile-choose"));
                let shown = choice
                    .as_ref()
                    .and_then(|id| profiles.iter().find(|p| &p.profile_id == id))
                    .map_or_else(|| tr("detail-profile-none"), |p| p.name.clone());
                egui::ComboBox::from_id_salt("detail-profile")
                    .selected_text(shown)
                    .show_ui(ui, |ui| {
                        for p in profiles {
                            ui.selectable_value(choice, Some(p.profile_id.clone()), &p.name);
                        }
                    });
                if ui
                    .add_enabled(choice.is_some(), egui::Button::new(tr("profile-attach")))
                    .clicked()
                    && let Some(id) = choice.clone()
                {
                    send(
                        ui,
                        backend,
                        Place::Detail,
                        ProfileAction::Attach {
                            profile_id: id,
                            folder: folder.to_owned(),
                        },
                    );
                }
            });
            if profiles.is_empty() {
                ui.weak(tr("detail-profile-make-in-settings"));
            }
            ui.label(tr("detail-profile-without"));
            open_button(ui, backend, folder);
            ui.weak(tr("detail-browser-opens"));
        }
    });
    if pending {
        ui.horizontal(|ui| {
            crate::app::busy(ui);
        });
    }
}

fn open_button(ui: &mut egui::Ui, backend: &dyn Backend, folder: &Path) {
    // The window needs the add-on Prohlížeč; without it the button offers
    // it (spec control.md §Ruční okno).
    use crate::addons::Shown;
    let shown = backend
        .addons()
        .views
        .into_iter()
        .find(|v| v.id == "browser")
        .map(|v| v.shown);
    match shown {
        Some(Shown::Installed | Shown::UninstallFailed(_)) => {}
        Some(Shown::Installing | Shown::Waiting(_)) => {
            crate::app::busy(ui);
            ui.label(tr("detail-browser-addon-installing"));
            return;
        }
        Some(Shown::Interrupted(cause)) => {
            ui.label(cause.text());
            if ui.button(tr("addon-install-again")).clicked() {
                backend.install_addon("browser".to_owned());
            }
            return;
        }
        Some(Shown::Failed(reason)) => {
            ui.colored_label(ui.visuals().error_fg_color, reason.text());
            if ui.button(tr("addon-retry")).clicked() {
                backend.install_addon("browser".to_owned());
            }
            return;
        }
        _ => {
            if ui.button(tr("detail-browser-addon-install")).clicked() {
                backend.install_addon("browser".to_owned());
            }
            return;
        }
    }
    if ui.button(tr("detail-browser-open")).clicked() {
        send(
            ui,
            backend,
            Place::Detail,
            ProfileAction::OpenWindow {
                folder: folder.to_owned(),
            },
        );
    }
}

#[cfg(test)]
mod place_tests {
    use super::*;

    #[test]
    fn too_little_memory_offers_to_raise_it() {
        let refusal = crate::browser::memory_refusal(512).unwrap();
        assert!(is_memory_refusal(&refusal));
        assert!(!is_memory_refusal(crate::browser_session::BUSY));
    }

    /// control.md §Paměť: the raise asks like Zastavit práci, naming the
    /// projects whose background commands end.
    #[cfg(feature = "mcp")]
    #[test]
    fn the_raise_names_projects_with_background_commands() {
        use crate::activity::{LinuxState, snapshot};
        let web = std::path::PathBuf::from("/root/web");
        let none = snapshot(Default::default(), LinuxState::Running, &[], &[], 0);
        assert!(projects_with_commands(&none).is_empty());
        let running = std::slice::from_ref(&web);
        let some = snapshot(Default::default(), LinuxState::Running, running, running, 1);
        assert_eq!(projects_with_commands(&some), vec!["web".to_string()]);
    }

    #[test]
    fn a_refusal_from_settings_is_shown_in_settings_only() {
        assert!(shown_at(Some(Place::Settings), Place::Settings));
        assert!(!shown_at(Some(Place::Settings), Place::Detail));
        assert!(shown_at(Some(Place::Detail), Place::Detail));
        assert!(!shown_at(Some(Place::Detail), Place::Settings));
    }
}
