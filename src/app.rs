//! The window (eframe/egui): draws the state, logic is in plain modules.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::window_watch::Reading;

use eframe::egui;

use crate::agents::{self, AgentClient};
use crate::backend::{Backend, Running};
use crate::changelog::{self, Entry};
use crate::i18n::{self, tr, tr_args};
#[cfg(feature = "mcp")]
use crate::ipc::Confirm;
use crate::list_count::counted_title;
#[cfg(feature = "mcp")]
use crate::project_access::GrantRow;
use crate::root_choice::{self, RootChoice};
use crate::root_dir::RootProblem;
use crate::settings::{self, Settings, Theme};

/// How old the list of projects may be in a frame drawn for any reason; a
/// change asks for a frame itself (`window_watch`).
const REFRESH: Duration = Duration::from_secs(2);
/// Pokračovat takes clicks only this long after Zastavit práci.
const RESUME_AFTER: Duration = Duration::from_secs(1);

struct Projects {
    read: Reading,
    names: Result<Vec<String>, RootProblem>,
    #[cfg(feature = "mcp")]
    agents: Result<Vec<AgentClient>, String>,
    /// Allowed projects with their folders, one row for each agent (`mcp/R22`).
    grants: Result<Vec<(GrantRow, Option<PathBuf>)>, String>,
    /// Bytes the disks of Linux take on the computer (`sandbox/R13`).
    disk: Option<u64>,
    /// Servers proposed by agents and waiting for the user: the folder of
    /// the project and the name of the server (`remote/R2`, ui.md).
    remote_pending: Vec<(PathBuf, String)>,
}

/// Remote servers an agent proposed that the user has not confirmed yet.
fn load_remote_pending(root: &std::path::Path, names: &[String]) -> Vec<(PathBuf, String)> {
    #[cfg(feature = "mcp")]
    if let (Ok(projects), Ok(state)) = (crate::store::projects_path(), crate::store::state_path()) {
        let remote = crate::remote_service::Remote {
            projects,
            state,
            secrets: None,
            progress: Default::default(),
        };
        return names
            .iter()
            .flat_map(|name| {
                let folder = root.join(name);
                remote
                    .list(&folder)
                    .into_iter()
                    .filter(|l| !l.confirmed)
                    .map(move |l| (folder.clone(), l.server.name))
            })
            .collect();
    }
    let _ = (root, names);
    Vec::new()
}

/// One line about what Zastavit práci interrupted (`ui/R14`).
/// A short run in seconds (U-51).
fn ran_text(seconds: u64) -> String {
    if seconds < 60 {
        tr_args("ran-seconds", &[("count", seconds.into())])
    } else {
        tr_args("ran-minutes", &[("count", (seconds / 60).into())])
    }
}

fn interrupted_text(item: &crate::project_access::Interrupted) -> String {
    use crate::project_access::InterruptedKind;
    let project = || item.project.as_str().into();
    let command = || item.command.as_str().into();
    let size = || crate::linux_sizes::text(item.bytes).into();
    match item.kind {
        InterruptedKind::Command => tr_args(
            "work-stopped-command",
            &[
                ("project", project()),
                ("command", command()),
                ("time", ran_text(item.ran_seconds).into()),
            ],
        ),
        InterruptedKind::Transfer => tr_args(
            "work-stopped-transfer",
            &[
                ("project", project()),
                ("command", command()),
                ("files", item.files.into()),
                ("size", size()),
            ],
        ),
        InterruptedKind::Push => tr_args(
            "work-stopped-push",
            &[
                ("project", project()),
                ("command", command()),
                ("size", size()),
            ],
        ),
    }
}

/// What the core saved about Zastavit práci; it may not have saved it yet.
fn load_stopped() -> Option<crate::project_access::WorkStopped> {
    let state = crate::store::State::load(&crate::store::state_path().ok()?).ok()?;
    state.work_stopped
}

/// Grants of agents with the folders of their projects, from the state the
/// core writes.
fn load_grants() -> Result<Vec<(GrantRow, Option<PathBuf>)>, String> {
    let state = crate::store::State::load(&crate::store::state_path()?)?;
    let now = crate::project_access::now();
    Ok(
        crate::project_access::grant_rows(&state.project_grants, now)
            .into_iter()
            .map(|g| {
                let folder = state.folder_of(&g.project_id).map(Path::to_owned);
                (g, folder)
            })
            .collect(),
    )
}

/// Size the window opens with (spec ui.md §Dialogy a vzhled, `ui/R15`).
pub const WINDOW_SIZE: [f32; 2] = [900.0, 640.0];
/// The window never gets smaller (`ui/R15`), unless the screen is.
pub const MIN_WINDOW_SIZE: [f32; 2] = [800.0, 600.0];
/// The smallest window of the template, also on a small screen.
pub const TEMPLATE_MIN_WINDOW_SIZE: [f32; 2] = [480.0, 360.0];
/// Width of the content of a dialog.
const DIALOG_WIDTH: f32 = 360.0;
/// The lines of `LICENSE` have up to 78 characters.
#[cfg(feature = "mcp")]
const LICENSE_WIDTH: f32 = 640.0;

/// Informational modal dialog inside the window (template SPEC.md
/// §Dialogy): dims and blocks the rest of the window, scrolls when its
/// content is taller than the window. Returns `false` when the user closed
/// it (Close, Esc, click outside).
pub fn dialog(ctx: &egui::Context, id: &str, title: &str, add: impl FnOnce(&mut egui::Ui)) -> bool {
    let mut close = false;
    let dismissed = dialog_with(ctx, id, title, add, |ui| {
        close = ui.button(tr("close")).clicked();
    });
    !(close || dismissed)
}

/// One button of a confirmation dialog.
pub struct Action {
    pub text: String,
    /// Irreversible: drawn with `style::danger_button`, placed on the left.
    pub danger: bool,
}

/// What the user chose in a confirmation dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// Index into the actions.
    Action(usize),
    /// Cancel, Esc or click outside.
    Cancel,
}

/// Confirmation dialog (template SPEC.md §Dialogy): the app's actions and
/// Cancel instead of Close; no button is the default for Enter. Returns
/// `None` while the user has not chosen.
pub fn confirm_dialog(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    actions: &[Action],
    add: impl FnOnce(&mut egui::Ui),
) -> Option<Choice> {
    let mut choice = None;
    let dismissed = dialog_with(ctx, id, title, add, |ui| {
        // Right to left: Cancel at the right, irreversible actions last (left).
        if ui.button(tr("cancel")).clicked() {
            choice = Some(Choice::Cancel);
        }
        let ordered = actions
            .iter()
            .enumerate()
            .filter(|(_, a)| !a.danger)
            .chain(actions.iter().enumerate().filter(|(_, a)| a.danger));
        let mut gap = true;
        for (i, action) in ordered {
            let clicked = if action.danger {
                if gap {
                    ui.add_space(crate::style::DANGER_GAP);
                    gap = false;
                }
                ui.add(crate::style::danger_button(ui, &action.text))
                    .clicked()
            } else {
                ui.button(&action.text).clicked()
            };
            if clicked {
                choice = Some(Choice::Action(i));
            }
        }
    });
    if dismissed && choice.is_none() {
        choice = Some(Choice::Cancel);
    }
    choice
}

/// The mouse must not drag the content: egui takes the speed of the pointer at
/// a click for a throw and the content jumps away.
/// Something is being done. Unlike the spinner of egui it draws only a few
/// frames a second: without a graphics card that one takes two processors.
pub(crate) fn busy(ui: &mut egui::Ui) {
    const STEP: f64 = 0.25;
    const DOTS: u32 = 8;
    let size = ui.text_style_height(&egui::TextStyle::Body);
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::new(egui::WidgetType::ProgressIndicator));
    if !ui.is_rect_visible(rect) {
        return;
    }
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_secs_f64(STEP));
    let first = (ui.input(|i| i.time) / STEP) as u32 % DOTS;
    for dot in 0..DOTS {
        let angle = std::f32::consts::TAU * dot as f32 / DOTS as f32;
        let centre = rect.center() + size * 0.38 * egui::Vec2::angled(angle);
        // The brightest dot goes round, the others fade behind it.
        let age = (first + DOTS - dot) % DOTS;
        let color = ui.visuals().text_color();
        let color = color.gamma_multiply(1.0 - age as f32 / DOTS as f32 * 0.85);
        ui.painter().circle_filled(centre, size * 0.09, color);
    }
}

/// Arrows, Page Up, Page Down, Home and End move the scroll area around a
/// long text in a dialog (U-53).
pub(crate) fn scroll_by_keys(ui: &egui::Ui) {
    use egui::Key;
    const ALL: f32 = 1e9;
    let page = ui.clip_rect().height() * 0.9;
    let line = ui.text_style_height(&egui::TextStyle::Body) * 2.0;
    let moved: f32 = ui.input(|input| {
        [
            (Key::ArrowDown, -line),
            (Key::ArrowUp, line),
            (Key::PageDown, -page),
            (Key::PageUp, page),
            (Key::End, -ALL),
            (Key::Home, ALL),
        ]
        .into_iter()
        .map(|(key, by)| input.num_presses(key) as f32 * by)
        .sum()
    });
    if moved != 0.0 {
        ui.scroll_with_delta_animation(
            egui::vec2(0.0, moved),
            egui::style::ScrollAnimation::none(),
        );
    }
}

pub fn scroll_source(ctx: &egui::Context) -> egui::containers::scroll_area::ScrollSource {
    use egui::containers::scroll_area::ScrollSource;
    ScrollSource {
        drag: ctx.input(|input| input.has_touch_screen()),
        ..ScrollSource::ALL
    }
}

/// Vertical scroll area; use it for every one (SPEC.md §Vzhled ovládacích
/// prvků). Other directions set `scroll_source` themselves.
pub fn scroll_area(ctx: &egui::Context) -> egui::ScrollArea {
    egui::ScrollArea::vertical().scroll_source(scroll_source(ctx))
}

/// Scrolls the content of a scroll area to a widget that just got the
/// keyboard focus, e.g. by Tab (U-103); egui leaves it hidden. Call last in
/// the content, so the rects of its widgets are known.
pub(crate) fn follow_focus(ui: &mut egui::Ui) {
    let key = ui.id().with("follow_focus");
    let focused = ui.memory(|m| m.focused());
    let last = ui.data(|d| d.get_temp::<Option<egui::Id>>(key)).flatten();
    if focused == last {
        return;
    }
    ui.data_mut(|d| d.insert_temp(key, focused));
    let Some(rect) = focused
        .and_then(|id| ui.ctx().read_response(id))
        .map(|r| r.rect)
    else {
        return;
    };
    // Only a widget of this area; a focus elsewhere does not move it.
    if ui.min_rect().contains_rect(rect) {
        ui.scroll_to_rect(rect, None);
    }
}

/// Common frame of both kinds of dialog; `footer` draws the buttons right to
/// left. Returns `true` when dismissed by Esc or a click outside.
/// Where a dialog starts below the top of the window: the space left by the
/// highest dialog (80 % of the window) split above and below.
pub fn dialog_offset(window_height: f32) -> egui::Vec2 {
    egui::vec2(0.0, window_height * 0.1)
}

/// Left edge of a dialog `outer` wide in a window `window_width` wide:
/// centred, never left of the window (U-167).
pub fn dialog_left(window_width: f32, outer: f32) -> f32 {
    ((window_width - outer) / 2.0).max(0.0).round()
}

pub(crate) fn dialog_with(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    add: impl FnOnce(&mut egui::Ui),
    footer: impl FnOnce(&mut egui::Ui),
) -> bool {
    dialog_of_width(ctx, id, title, DIALOG_WIDTH, add, footer)
}

pub(crate) fn dialog_of_width(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    width: f32,
    add: impl FnOnce(&mut egui::Ui),
    footer: impl FnOnce(&mut egui::Ui),
) -> bool {
    let max_height = ctx.screen_rect().height() * 0.8;
    // Anchored at the top, not centred: a change of the content makes the
    // dialog grow only downwards, so nothing above it moves under the mouse
    // (template SPEC.md §Dialogy, U-123).
    let screen = ctx.screen_rect();
    let offset = dialog_offset(screen.height());
    // A dialog that does not fit below the offset (a size left from a larger
    // window) is centred, where the screen keeps it in view.
    let fits = ctx
        .memory(|m| m.area_rect(egui::Id::new(id)))
        .is_none_or(|rect| rect.height() <= screen.height() - 2.0 * offset.y);
    let area = if fits {
        // The left edge from the given width, not from the size of the last
        // frame: wider content never moves the dialog sideways (U-167).
        let margin = egui::Frame::popup(&ctx.style()).total_margin().sum().x;
        let left = dialog_left(screen.width(), width + margin);
        egui::Modal::default_area(egui::Id::new(id))
            .anchor(egui::Align2::LEFT_TOP, egui::vec2(left, offset.y))
    } else {
        egui::Modal::default_area(egui::Id::new(id))
    };
    let response = egui::Modal::new(egui::Id::new(id))
        .area(area)
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.heading(title);
            ui.separator();
            scroll_area(ctx)
                .max_height(max_height - 80.0)
                // Full size at once: otherwise the area takes the height of the
                // dialog in the last frame and grows frame by frame.
                .min_scrolled_height(max_height - 80.0)
                .show(ui, |ui| {
                    add(ui);
                    follow_focus(ui);
                });
            ui.separator();
            // Wraps, so that many or long actions never overflow the dialog;
            // the height grows only by the rows the buttons need.
            ui.allocate_ui_with_layout(
                egui::vec2(width, 0.0),
                egui::Layout::right_to_left(egui::Align::Min).with_main_wrap(true),
                footer,
            );
        });
    response.should_close()
}

pub struct App {
    /// Folders the root directory must not touch.
    app_dirs: Vec<PathBuf>,
    /// The folder being chosen; `None` when one is set and available.
    choice: Option<RootChoice>,
    picker: crate::picker::Picker,
    /// Linux runs without KVM and the user has not been told yet.
    slow_linux: bool,
    projects: Option<Projects>,
    about_open: bool,
    github: crate::github_ui::GithubPanel,
    #[cfg(feature = "mcp")]
    settings_backup: crate::settings_backup_ui::SettingsBackupPanel,
    #[cfg(feature = "mcp")]
    profiles: crate::profiles_ui::ProfilesPanel,
    #[cfg(feature = "mcp")]
    logs: crate::logs_ui::LogsPanel,
    /// Stáhnout projekt ze zálohy (`backup/R5`).
    #[cfg(feature = "mcp")]
    later: crate::restore_ui::LaterPanel,
    /// When `settings.yaml` was last read: the synchronization of the
    /// backup may change it (`backup/R7`).
    settings_read: Option<std::time::SystemTime>,
    /// Zkontrolovat, že vše funguje (`ui/R5`).
    diagnostics_open: bool,
    diagnostics_copied: bool,
    /// Steps repaired with Opravit since the diagnostics opened; one that
    /// fails again offers Opravit appku and Nahlásit problém (`repair/R3`).
    diagnostics_repaired: std::collections::HashSet<crate::diagnostics::Step>,
    /// Nahlásit problém is open (`repair/R4`).
    report_problem: Option<crate::report_problem::Dialog>,
    /// What Zastavit práci interrupted, read once from the state.
    stopped_details: Option<Option<crate::project_access::WorkStopped>>,
    /// The text for an AI about a blocked part is in the clipboard.
    blocked_copied: bool,
    missing_dialog: crate::missing_dialog::MissingDialog,
    /// Guide for connecting agents (`mcp/R3`).
    #[cfg(feature = "mcp")]
    agent_setup: crate::agent_setup_ui::AgentSetup,
    /// The window is fitted to a small screen (`fit_screen`).
    screen_fitted: bool,
    banner: Option<egui::TextureHandle>,
    settings_open: bool,
    /// Limits the offered memory of Linux (`platform/R8`).
    computer_memory: Option<u64>,
    /// The offer to make Linux faster in Windows (`sandbox/R14`).
    acceleration: crate::acceleration::Shared,
    /// The step of the first start with that offer is shown (`ui/R7` bod 2).
    acceleration_step: bool,
    changelog: Vec<Entry>,
    settings: Settings,
    error: Option<String>,
    /// When the window first showed Pokračovat.
    stopped_since: Option<Instant>,
    backend: Box<dyn Backend>,
    detail: Option<crate::project_detail::ProjectDetail>,
    /// Šablony projektů (`templates/R1`, `templates/R2`).
    #[cfg(feature = "mcp")]
    templates: crate::templates_ui::TemplatesPanel,
    /// The welcome screen was passed (`ui/R11`).
    welcome_done: bool,
    /// The licence in its dialog, or why it cannot be read.
    #[cfg(feature = "mcp")]
    license: Option<Result<String, String>>,
    /// `LICENSE` of the package.
    #[cfg(feature = "mcp")]
    license_file: PathBuf,
    /// Ending background commands waits for a confirmation.
    confirm: Option<Confirm>,
    /// Start after sign-in; read from the system when the window opens.
    #[cfg(core_process)]
    autostart: bool,
    /// Uninstall from Settings (Linux and macOS): offered only when the app is
    /// installed in the usual place; `Some` while the confirmation is open,
    /// with the "delete data" choice and the size of the data.
    #[cfg(unix)]
    installed: bool,
    #[cfg(unix)]
    uninstall_confirm: Option<(bool, u64)>,
    /// The confirmation of "Repair the app" is open.
    repair_confirm: bool,
    /// Mac: whether the secrets can be read, checked once when the settings
    /// open, on a thread: the Keychain may ask (spec macos.md §Tajemství).
    #[cfg(target_os = "macos")]
    vault_check: Option<VaultCheck>,
}

/// The result of the check of the secrets on a Mac, once the thread ends.
#[cfg(target_os = "macos")]
type VaultCheck = std::sync::Arc<std::sync::Mutex<Option<Result<(), String>>>>;

impl App {
    pub fn new(ctx: &egui::Context, settings: Settings, backend: Box<dyn Backend>) -> Self {
        apply_look(ctx, settings.theme);
        #[cfg(core_process)]
        let (autostart, error) = match crate::autostart::system::enabled() {
            Ok(enabled) => (enabled, None),
            Err(e) => (false, Some(e)),
        };
        #[cfg(not(core_process))]
        let error = None;
        let (app_dirs, error) = match root_choice::app_dirs() {
            Ok(dirs) => (dirs, error),
            Err(e) => (Vec::new(), Some(e)),
        };
        let choice = match settings.root_dir {
            None => root_choice::default_folder().map(|f| RootChoice::new(f, &app_dirs)),
            Some(_) => None,
        };
        Self {
            app_dirs,
            choice,
            projects: None,
            about_open: false,
            github: Default::default(),
            #[cfg(feature = "mcp")]
            settings_backup: Default::default(),
            #[cfg(feature = "mcp")]
            profiles: Default::default(),
            #[cfg(feature = "mcp")]
            logs: Default::default(),
            #[cfg(feature = "mcp")]
            later: Default::default(),
            settings_read: None,
            diagnostics_open: false,
            diagnostics_copied: false,
            diagnostics_repaired: Default::default(),
            report_problem: None,
            stopped_details: None,
            blocked_copied: false,
            missing_dialog: Default::default(),
            #[cfg(feature = "mcp")]
            agent_setup: Default::default(),
            picker: Default::default(),
            slow_linux: slow_linux_to_tell(),
            screen_fitted: false,
            banner: None,
            settings_open: false,
            computer_memory: crate::computer::memory_mb(),
            acceleration: Default::default(),
            acceleration_step: false,
            changelog: changelog::entries(),
            settings,
            error,
            stopped_since: None,
            backend,
            detail: None,
            #[cfg(feature = "mcp")]
            templates: Default::default(),
            welcome_done: false,
            #[cfg(feature = "mcp")]
            license: None,
            #[cfg(feature = "mcp")]
            license_file: std::env::current_exe()
                .unwrap_or_default()
                .with_file_name("LICENSE"),
            confirm: None,
            #[cfg(core_process)]
            autostart,
            #[cfg(unix)]
            installed: crate::installation::program_dir().is_some(),
            #[cfg(unix)]
            uninstall_confirm: None,
            repair_confirm: false,
            #[cfg(target_os = "macos")]
            vault_check: None,
        }
    }

    /// Mac: unreadable secrets are offered for deletion, after which the user
    /// enters them again (spec macos.md §Tajemství).
    #[cfg(target_os = "macos")]
    fn vault_section(&mut self, ui: &mut egui::Ui) {
        let check = self.vault_check.get_or_insert_with(|| {
            let result = std::sync::Arc::new(std::sync::Mutex::new(None));
            let out = result.clone();
            std::thread::spawn(move || {
                let read = crate::vault::open().and_then(|v| v.get("vault-check").map(drop));
                *out.lock().unwrap_or_else(|e| e.into_inner()) = Some(read);
            });
            result
        });
        let state = check.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let Some(Err(e)) = state else { return };
        if e != tr("vault-unreadable") {
            return;
        }
        ui.colored_label(ui.visuals().warn_fg_color, tr("vault-unreadable"));
        if ui.button(tr("vault-delete")).clicked() {
            match crate::vault::open().and_then(|v| v.clear()) {
                Ok(()) => self.vault_check = None,
                Err(e) => self.error = Some(e),
            }
        }
    }

    /// Confirmation of the uninstall; the work runs in a new process of the
    /// app (`--uninstall`), which first stops this one.
    #[cfg(unix)]
    fn uninstall_window(&mut self, ctx: &egui::Context) {
        let Some((mut delete_data, size)) = self.uninstall_confirm else {
            return;
        };
        let title = tr_args("uninstall-title", &[("app", crate::DISPLAY_NAME.into())]);
        let actions = [Action {
            text: tr("uninstall-confirm"),
            danger: true,
        }];
        #[cfg(feature = "mcp")]
        let commands_run = self.backend.activity().commands_run();
        // Over the Settings dialog: the topmost modal gets the input.
        let choice = confirm_dialog(ctx, "uninstall", &title, &actions, |ui| {
            ui.label(tr("uninstall-text"));
            #[cfg(feature = "mcp")]
            if commands_run {
                ui.colored_label(ui.visuals().warn_fg_color, tr("uninstall-commands-run"));
            }
            let size = crate::linux_sizes::text(size);
            ui.checkbox(
                &mut delete_data,
                tr_args("uninstall-delete-data", &[("size", size.into())]),
            );
            ui.label(tr("uninstall-kept"));
            ui.label(tr("uninstall-agents"));
            #[cfg(target_os = "macos")]
            ui.label(tr("uninstall-trash"));
        });
        self.uninstall_confirm = Some((delete_data, size));
        match choice {
            None => return,
            Some(Choice::Cancel) => {
                self.uninstall_confirm = None;
                return;
            }
            Some(Choice::Action(_)) => {}
        }
        self.uninstall_confirm = None;
        let mut command = std::process::Command::new(match std::env::current_exe() {
            Ok(exe) => exe,
            Err(e) => {
                self.error = Some(tr_args(
                    "uninstall-failed",
                    &[("reason", e.to_string().into())],
                ));
                return;
            }
        });
        command.arg("--uninstall");
        if delete_data {
            command.arg("--delete-data");
        }
        match command.spawn() {
            // With the core the uninstall stops it and the core closes this
            // window; without it the window closes now.
            Ok(_) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(e) => {
                self.error = Some(tr_args(
                    "uninstall-failed",
                    &[("reason", e.to_string().into())],
                ))
            }
        }
    }

    /// Confirmation of "Repair the app" (SPEC.md §Automatická aktualizace,
    /// Přeinstalace stejné verze); the result shows in the update bar.
    fn repair_window(&mut self, ctx: &egui::Context) {
        if !self.repair_confirm {
            return;
        }
        let title = tr_args("repair-title", &[("app", crate::APP_NAME.into())]);
        let actions = [Action {
            text: tr("repair-confirm"),
            danger: false,
        }];
        let choice = confirm_dialog(ctx, "repair", &title, &actions, |ui| {
            ui.label(tr("repair-text"));
        });
        match choice {
            None => {}
            Some(Choice::Cancel) => self.repair_confirm = false,
            Some(Choice::Action(_)) => {
                self.repair_confirm = false;
                self.settings_open = false;
                self.backend.repair_app();
            }
        }
    }

    /// The installer or uninstaller needs the app to quit while its work
    /// runs: the user decides (SPEC.md §Instalátor pro Windows).
    fn quit_window(&mut self, ctx: &egui::Context) {
        let Some(text) = self.backend.quit_question() else {
            return;
        };
        let title = tr_args("quit-confirm-title", &[("app", crate::APP_NAME.into())]);
        let actions = [Action {
            text: tr("quit-confirm"),
            danger: true,
        }];
        match confirm_dialog(ctx, "quit-confirm", &title, &actions, |ui| {
            ui.label(&text);
        }) {
            None => {}
            Some(Choice::Cancel) => self.backend.answer_quit(false),
            Some(Choice::Action(_)) => self.backend.answer_quit(true),
        }
    }

    fn save_settings(&mut self) {
        match settings::save(&self.settings) {
            Ok(()) => self.backend.settings_changed(&self.settings),
            Err(e) => self.error = Some(e),
        }
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        if !self.about_open {
            return;
        }
        let banner = self
            .banner
            .get_or_insert_with(|| {
                ctx.load_texture("banner", banner_image(), egui::TextureOptions::LINEAR)
            })
            .clone();
        let changelog = &self.changelog;
        self.about_open = dialog(ctx, "about", &tr("about"), |ui| {
            let width = ui.available_width().min(240.0);
            let size = banner.size_vec2() * (width / banner.size_vec2().x);
            ui.add(egui::Image::new((banner.id(), size)).corner_radius(6.0));
            ui.strong(crate::DISPLAY_NAME);
            ui.label(tr_args(
                "about-version",
                &[("version", crate::VERSION.into())],
            ));
            ui.hyperlink_to(tr("about-author"), "https://naseapka.cz");
            ui.separator();
            ui.strong(tr("about-news"));
            if changelog.is_empty() {
                ui.label(tr("about-no-news"));
            }
            // Read every frame, so a language switch shows at once.
            let language = i18n::current();
            for entry in changelog {
                let title = entry.title.get(language);
                ui.label(format!("{}: {}", entry.kind.label(), title));
                ui.label(entry.text.get(language));
                ui.add_space(6.0);
            }
        });
    }

    /// State of Linux with Vypnout Linux; running background commands need
    /// a confirmation (`sandbox/R11`).
    #[cfg(feature = "mcp")]
    fn linux_part(&mut self, ui: &mut egui::Ui) {
        use crate::activity::LinuxState;
        let snapshot = self.backend.activity();
        ui.horizontal_wrapped(|ui| {
            ui.strong(tr("linux-title"));
            let stopped = self.backend.work_stopped();
            ui.label(crate::activity::linux_text(snapshot.linux, stopped));
            if snapshot.linux != LinuxState::Stopped && ui.button(tr("linux-stop")).clicked() {
                let installing = crate::addons::installing(&self.backend.addons().views).is_some();
                if snapshot.commands_run() || installing {
                    self.confirm = Some(Confirm::StopLinux);
                } else {
                    self.backend.stop_linux();
                }
            }
        });
    }

    /// Ukončit in the window; background commands need a confirmation.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn quit_clicked(&mut self) {
        #[cfg(feature = "mcp")]
        if self.backend.activity().commands_run() {
            self.confirm = Some(Confirm::Quit);
            return;
        }
        self.backend.quit_app();
    }

    /// The question before background commands of agents end (`ui/R6`,
    /// `sandbox/R11`), over any content of the window.
    #[cfg(feature = "mcp")]
    fn confirm_window(&mut self, ctx: &egui::Context) {
        if let Some(asked) = self.backend.take_confirm() {
            self.confirm = Some(asked);
        }
        let Some(confirm) = self.confirm else {
            return;
        };
        let (title, text, action) = match confirm {
            Confirm::StopLinux => (
                tr("linux-stop-title"),
                tr("linux-stop-text"),
                tr("linux-stop-confirm"),
            ),
            Confirm::Quit => (tr("quit-title"), tr("quit-text"), tr("quit-confirm")),
        };
        let actions = [Action {
            text: action,
            danger: false,
        }];
        let views = self.backend.addons().views;
        let installing = (confirm == Confirm::StopLinux)
            .then(|| crate::addons::stop_line(&views))
            .flatten();
        let commands = self.backend.activity().commands_run();
        let choice = confirm_dialog(ctx, "confirm-end", &title, &actions, |ui| {
            // Only the installation: the text about commands does not fit.
            if commands || installing.is_none() {
                ui.label(&text);
            }
            if let Some(line) = &installing {
                ui.label(line);
            }
        });
        if choice == Some(Choice::Action(0)) {
            match confirm {
                Confirm::StopLinux => self.backend.stop_linux(),
                Confirm::Quit => self.backend.quit_app(),
            }
        }
        if choice.is_some() {
            self.confirm = None;
        }
    }

    /// Whether the welcome screen is passed; read until it is.
    #[cfg(feature = "mcp")]
    fn setup_finished(&mut self) -> bool {
        if !self.welcome_done {
            self.welcome_done = self.backend.setup_finished();
        }
        self.welcome_done
    }

    /// Úvodní obrazovka: the licence and Pokračovat (`ui/R11`).
    #[cfg(feature = "mcp")]
    fn welcome(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr("welcome-title"));
        ui.label(tr("welcome-text"));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("welcome-license"));
            if ui.link(tr("welcome-license-show")).clicked() {
                self.license = Some(
                    std::fs::read_to_string(&self.license_file)
                        .map_err(|e| format!("{}: {e}", self.license_file.display())),
                );
            }
        });
        if ui.button(tr("welcome-continue")).clicked() {
            self.backend.accept_license();
            self.welcome_done = true;
        }
    }

    /// The licence as it is in the package (`ui/R11`, `constraints/R2`).
    #[cfg(feature = "mcp")]
    fn license_window(&mut self, ctx: &egui::Context) {
        let Some(license) = &self.license else {
            return;
        };
        let mut close = false;
        let dismissed = dialog_of_width(
            ctx,
            "license",
            &tr("welcome-license-title"),
            LICENSE_WIDTH,
            |ui| match license {
                Ok(text) => {
                    scroll_by_keys(ui);
                    // The scroll bar belongs to the edge of the dialog.
                    ui.set_min_width(ui.available_width());
                    ui.monospace(text);
                }
                Err(detail) => {
                    ui.colored_label(ui.visuals().error_fg_color, tr("welcome-license-failed"));
                    ui.collapsing(tr("technical-detail"), |ui| {
                        ui.monospace(detail);
                    });
                }
            },
            |ui| close = ui.button(tr("close")).clicked(),
        );
        if close || dismissed {
            self.license = None;
        }
    }

    /// Templates under the projects; a zip dropped on the window is offered
    /// for adding.
    #[cfg(feature = "mcp")]
    fn templates_part(&mut self, ui: &mut egui::Ui) {
        let Ok(dir) = crate::access::templates_dir() else {
            return;
        };
        let templates = crate::templates::Templates { dir };
        let dropped: Vec<PathBuf> = ui.ctx().input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")))
                .collect()
        });
        if let Some(zip) = dropped.into_iter().next() {
            self.templates.open_zip(&templates, zip);
        }
        if let Some(got) = self.backend.take_template_preview() {
            self.templates.link_previewed(&templates, got);
        }
        ui.separator();
        let mut actions = Vec::new();
        self.templates.show(ui, &templates, &mut actions);
        for action in actions {
            self.backend.template(action);
            self.projects = None;
        }
    }

    /// Steps of the diagnostics as they go (spec features/app/diagnostics.md).
    fn diagnostics_window(&mut self, ctx: &egui::Context) {
        if !self.diagnostics_open {
            return;
        }
        let report = self.backend.diagnostics();
        let backend = &self.backend;
        let copied = &mut self.diagnostics_copied;
        let repaired = &self.diagnostics_repaired;
        let stopped = backend.work_stopped();
        let mut close = false;
        let mut repair: Option<(crate::diagnostics::Step, crate::diagnostics::Repair)> = None;
        let mut repair_app = false;
        let mut report_step: Option<crate::diagnostics::Step> = None;
        let skipped = crate::diagnostics::unverified_count(&report.results);
        let not_installed = crate::diagnostics::not_installed_count(&report.results);
        let dismissed = dialog_with(
            ctx,
            "diagnostics",
            &tr("diag-title"),
            |ui| {
                use crate::diagnostics::{Outcome, STEPS};
                // All steps from the start, so the dialog keeps its size (U-15).
                let done = report
                    .results
                    .iter()
                    .filter(|(_, o)| !matches!(o, Outcome::Running))
                    .count();
                if report.running() {
                    ui.label(tr_args(
                        "diag-progress",
                        &[
                            ("step", (done + 1).min(STEPS.len()).to_string().into()),
                            ("count", STEPS.len().to_string().into()),
                        ],
                    ));
                }
                for step in STEPS {
                    let outcome = report
                        .results
                        .iter()
                        .find(|(s, _)| *s == step)
                        .map(|r| &r.1);
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(step.name());
                        match outcome {
                            None => {
                                ui.weak(tr("diag-waiting"));
                            }
                            Some(Outcome::Running) => {
                                // The browser waits for the user, maybe for
                                // minutes: nothing turns meanwhile.
                                if step != crate::diagnostics::Step::UserBrowser {
                                    busy(ui);
                                }
                                ui.label(tr("diag-running"));
                            }
                            Some(Outcome::Ok) => {
                                ui.label(format!("✔ {}", tr("diag-ok")));
                            }
                            Some(Outcome::Skipped(why) | Outcome::NotInstalled(why)) => {
                                ui.weak(why);
                            }
                            Some(Outcome::Failed(f)) => {
                                ui.colored_label(ui.visuals().error_fg_color, &f.advice);
                            }
                        }
                    });
                    if let Some(Outcome::Failed(f)) = outcome
                        && !report.running()
                    {
                        // Opravit, after it Opravit appku and Nahlásit
                        // problém (spec features/app/repair.md).
                        if let Some(fix) = step.repair(f) {
                            ui.horizontal_wrapped(|ui| {
                                if repaired.contains(&step) {
                                    if ui
                                        .add_enabled(!stopped, egui::Button::new(tr("repair-app")))
                                        .clicked()
                                    {
                                        repair_app = true;
                                    }
                                    if ui.button(tr("report-problem")).clicked() {
                                        report_step = Some(step);
                                    }
                                } else if ui
                                    .add_enabled(!stopped, egui::Button::new(tr("diag-repair")))
                                    .on_disabled_hover_text(tr("diag-work-stopped"))
                                    .clicked()
                                {
                                    repair = Some((step, fix));
                                }
                            });
                        }
                    }
                    if let Some(Outcome::Failed(f)) = outcome {
                        // The technical detail is one step further (spec ui/R12).
                        egui::CollapsingHeader::new(tr("details"))
                            .id_salt(("diag-detail", step.name()))
                            .show(ui, |ui| ui.monospace(&f.detail));
                    }
                    if step == crate::diagnostics::Step::UserBrowser
                        && outcome == Some(&Outcome::Running)
                        && let Some(url) = &report.url
                    {
                        ui.label(tr("diag-browser-waiting"));
                        if ui.button(tr("diag-open-page")).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                            self.backend.diagnostics_page_opened();
                        }
                    }
                }
                ui.separator();
                match report.finished {
                    // A skipped step is not a success (U-16).
                    Some(true) if skipped > 0 => {
                        ui.strong(tr_args(
                            "diag-done-partial",
                            &[("count", (skipped as i64).into())],
                        ));
                    }
                    // Not installed is not unverified: checking again changes
                    // nothing (U-174).
                    Some(true) if not_installed > 0 => {
                        ui.strong(tr("diag-done-ok-not-installed"));
                    }
                    Some(true) => {
                        ui.strong(tr("diag-done-ok"));
                    }
                    Some(false) => {
                        ui.colored_label(ui.visuals().warn_fg_color, tr("diag-done-failed"));
                    }
                    None => {}
                }
            },
            // Pinned under the steps (U-15), right to left: Zavřít, Spustit
            // znovu, Zkopírovat text pro AI.
            |ui| {
                close = ui.button(tr("close")).clicked();
                if !report.running() && ui.button(tr("diag-again")).clicked() {
                    *copied = false;
                    backend.run_diagnostics();
                }
                if report.finished == Some(false)
                    && let Some(text) = &report.ai_text
                    && ui.button(tr("diag-copy-ai")).clicked()
                {
                    ui.ctx().copy_text(text.clone());
                    *copied = true;
                }
                if *copied {
                    ui.label(tr("antivirus-copied"));
                }
            },
        );
        if let Some((step, fix)) = repair {
            self.diagnostics_repaired.insert(step);
            match fix {
                crate::diagnostics::Repair::SystemPart => self.backend.repair_system(),
                crate::diagnostics::Repair::Addon(id) => self.backend.repair_addon(id),
            }
        }
        if repair_app {
            self.repair_confirm = true;
        }
        if let Some(step) = report_step {
            self.report_problem = Some(crate::report_problem::Dialog::new(
                &step.name(),
                report.ai_text.as_deref().unwrap_or_default(),
            ));
        }
        if dismissed || close {
            self.diagnostics_open = false;
            self.diagnostics_repaired.clear();
            self.backend.stop_diagnostics();
        }
    }

    /// Choices of the user; every change applies and is saved at once. The
    /// app adds its own below.
    fn settings_window(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let before = self.settings.clone();
        let open = dialog(ctx, "settings", &tr("settings"), |ui| {
            ui.horizontal(|ui| {
                ui.label(tr("settings-theme"));
                for theme in Theme::ALL {
                    ui.radio_value(&mut self.settings.theme, theme, theme.label());
                }
            });
            if i18n::languages().count() > 1 {
                ui.horizontal(|ui| {
                    ui.label(tr("settings-language"));
                    // Eight languages do not fit in a row (spec ui.md §Jazyky).
                    let chosen = &mut self.settings.language;
                    let shown = match chosen {
                        Some(code) => i18n::language_name(code),
                        None => tr("language-system"),
                    };
                    egui::ComboBox::from_id_salt("settings-language")
                        .selected_text(shown)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(chosen, None, tr("language-system"));
                            for code in i18n::languages() {
                                let name = i18n::language_name(code);
                                ui.selectable_value(chosen, Some(code.to_owned()), name);
                            }
                        });
                });
            }
            if cfg!(feature = "auto-update") {
                ui.checkbox(&mut self.settings.update_check, tr("settings-update-check"));
            }
            #[cfg(core_process)]
            if ui
                .checkbox(&mut self.autostart, tr("settings-autostart"))
                .changed()
                && let Err(e) = crate::autostart::system::set(self.autostart)
            {
                self.autostart = !self.autostart;
                self.error = Some(e);
            }
            // Memory of Linux (`platform/R8`), from its next start.
            ui.label(tr("settings-memory"));
            ui.horizontal_wrapped(|ui| {
                // At most half of the computer; a larger size from another
                // computer shows as what Linux gets.
                let total = self.computer_memory;
                let used = self.settings.vm_memory_mb.within(total);
                for memory in crate::settings::VmMemory::offered(total) {
                    let label = tr_args("settings-memory-mb", &[("mb", memory.mb().into())]);
                    if ui.radio(memory == used, label).clicked() {
                        self.settings.vm_memory_mb = memory;
                    }
                }
            });
            ui.weak(tr("settings-memory-hint"));
            if cfg!(windows) {
                ui.label(tr("settings-acceleration"));
                let activity = self.backend.activity();
                let running = activity.linux != crate::activity::LinuxState::Stopped;
                if let Some(mode) = &activity.acceleration {
                    ui.label(crate::acceleration::mode_text(mode, running));
                }
                if crate::acceleration::offer_text(&self.acceleration.get()).is_none() {
                    ui.weak(tr("acceleration-on"));
                } else {
                    self.acceleration_offer(ui, true);
                }
            }
            self.addons_section(ui);
            #[cfg(target_os = "macos")]
            self.vault_section(ui);
            if cfg!(feature = "auto-update")
                && crate::update::installs_itself()
                && ui.button(tr("settings-repair")).clicked()
            {
                self.repair_confirm = true;
            }
            #[cfg(unix)]
            if self.installed && ui.button(tr("settings-uninstall")).clicked() {
                self.uninstall_confirm = Some((false, crate::installation::user_data_size()));
            }
            #[cfg(feature = "mcp")]
            self.profiles.show(ui, self.backend.as_ref());
            #[cfg(feature = "mcp")]
            self.settings_backup.show(ui, self.backend.as_ref());
            #[cfg(feature = "mcp")]
            self.logs.show(ui);
        });
        // Esc or a click outside belongs to the preview.
        #[cfg(feature = "mcp")]
        let open = open || self.logs.is_open();
        // While uninstall asks, Esc or a click outside belongs to it.
        #[cfg(unix)]
        let open = open || self.uninstall_confirm.is_some();
        let open = open || self.repair_confirm;
        self.settings_open = open;
        if self.settings != before {
            i18n::apply(self.settings.language.as_deref());
            ctx.set_theme(theme_preference(self.settings.theme));
            ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(system_theme(
                self.settings.theme,
            )));
            self.save_settings();
        }
    }

    fn update_bar(&mut self, ui: &mut egui::Ui) {
        let status = self.backend.update_status();
        if let Some(available) = &status.available {
            ui.horizontal(|ui| {
                ui.label(tr_args(
                    "update-available",
                    &[("version", available.version.to_string().into())],
                ));
                match &available.package {
                    Some(_) if crate::update::installs_itself() => {
                        if status.installing {
                            busy(ui);
                        } else if ui.button(tr("update-install")).clicked() {
                            self.backend.install_update();
                        }
                    }
                    Some(package) => {
                        ui.hyperlink_to(tr("update-download"), &package.url);
                    }
                    None => {}
                }
            });
        }
        if let Some(e) = &status.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
    }

    /// Follows the rest of the app; `false` when it is gone and the window
    /// shows only the error.
    fn check_running(&mut self, ctx: &egui::Context) -> bool {
        if ctx.input(|i| i.viewport().close_requested()) && self.backend.closing(&mut self.settings)
        {
            self.save_settings();
        }
        match self.backend.running() {
            Running::Yes => true,
            Running::Quit => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                true
            }
            Running::Lost(message) => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.colored_label(ui.visuals().error_fg_color, message);
                    ui.label(tr("core-lost-advice"));
                    ui.horizontal(|ui| {
                        // A new start brings up the core and a new window;
                        // this one, without its core, closes (U-1).
                        if ui.button(tr("core-restart")).clicked() {
                            match std::env::current_exe()
                                .and_then(|exe| std::process::Command::new(exe).spawn())
                            {
                                Ok(_) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                                Err(e) => self.error = Some(e.to_string()),
                            }
                        }
                        if ui.button(tr("close")).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    if let Some(e) = &self.error {
                        ui.colored_label(ui.visuals().error_fg_color, e);
                    }
                });
                false
            }
        }
    }
}

/// Who has connected and when (`ui/R1`); `true`: open the guide.
#[cfg(feature = "mcp")]
fn show_agents(
    ui: &mut egui::Ui,
    agents: &Result<Vec<AgentClient>, String>,
    now: u64,
    connected: usize,
) -> bool {
    ui.heading(tr("agents"));
    match agents {
        Err(e) => {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        Ok(agents) => {
            if agents.is_empty() {
                ui.label(tr("agents-empty"));
            }
            for agent in agents {
                ui.label(tr_args(
                    "agent-seen",
                    &[
                        ("name", agent.display_name().into()),
                        ("when", agents::ago(agent.last_seen_at, now).into()),
                    ],
                ));
            }
        }
    }
    // Inside the Agents section, not above the next one (U-79).
    if connected > 0 {
        ui.label(tr_args(
            "activity-connected",
            &[("count", connected.into())],
        ));
    }
    let open = ui.button(tr("agent-setup-open")).clicked();
    ui.separator();
    open
}

/// The agent's words, set apart from the app's texts; a long text scrolls
/// in a low box so that the buttons of the request stay in view.
fn agent_words(ui: &mut egui::Ui, id: impl std::hash::Hash, text: &str) {
    egui::Frame::NONE
        .fill(ui.visuals().extreme_bg_color)
        .inner_margin(6.0)
        .show(ui, |ui| {
            scroll_area(ui.ctx())
                .id_salt(("agent-words", id))
                .max_height(90.0)
                .show(ui, |ui| ui.label(egui::RichText::new(text).italics()));
        });
}

/// Allowed projects with Odebrat; returns the project id and the agent whose
/// grants the user removed.
fn show_grants(
    ui: &mut egui::Ui,
    grants: &Result<Vec<(GrantRow, Option<PathBuf>)>, String>,
) -> Option<(String, String)> {
    let mut revoked = None;
    let grants = match grants {
        Err(e) => {
            ui.colored_label(ui.visuals().error_fg_color, e);
            return None;
        }
        Ok(grants) => grants,
    };
    ui.heading(counted_title(&tr("grants"), Some(grants.len())));
    if grants.is_empty() {
        ui.label(tr("grants-empty"));
    }
    let now = crate::project_access::now();
    for (grant, folder) in grants {
        let project = folder
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if crate::project_detail::grant_row(ui, grant, &project, now) {
            revoked = Some((grant.project_id.clone(), grant.agent.clone()));
        }
    }
    ui.separator();
    revoked
}

/// Opens the folder in the file manager.
pub(crate) fn open_path(path: &Path) -> std::io::Result<()> {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program)
        .arg(path)
        .spawn()
        .map(|mut child| {
            // Explorer returns a nonzero code even on success; only reap it.
            std::thread::spawn(move || child.wait());
        })
}

/// Shows the file selected in the file manager, without opening it.
pub(crate) fn show_in_folder(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Explorer wants the quotes inside the argument.
        std::process::Command::new("explorer")
            .raw_arg(format!("/select,\"{}\"", path.display()))
            .spawn()
            .map(|mut child| {
                std::thread::spawn(move || child.wait());
            })
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn()
            .map(|mut child| {
                std::thread::spawn(move || child.wait());
            })
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let asked = std::process::Command::new("dbus-send")
            .args([
                "--session",
                "--print-reply",
                "--reply-timeout=3000",
                "--dest=org.freedesktop.FileManager1",
                "/org/freedesktop/FileManager1",
                "org.freedesktop.FileManager1.ShowItems",
            ])
            .arg(format!("array:string:{}", file_uri(path)))
            .arg("string:")
            .output();
        if asked.is_ok_and(|output| output.status.success()) {
            return Ok(());
        }
        // A file manager that cannot select: at least the folder.
        open_path(path.parent().unwrap_or(path))
    }
}

/// `file://` address; everything special is encoded, also a comma, which
/// separates values for `dbus-send`.
#[cfg(all(unix, not(target_os = "macos")))]
fn file_uri(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut uri = "file://".to_owned();
    for byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-_.~".contains(byte) {
            uri.push(char::from(*byte));
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

/// The look of the window, the same for the screen of the start (U-151):
/// light when the system does not say, the title bar follows (U-7).
pub(crate) fn apply_look(ctx: &egui::Context, theme: Theme) {
    ctx.options_mut(|options| options.fallback_theme = egui::Theme::Light);
    crate::style::apply(ctx);
    ctx.set_theme(theme_preference(theme));
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(system_theme(theme)));
}

/// The title bar of the system follows the chosen look (U-7).
fn system_theme(theme: Theme) -> egui::SystemTheme {
    match theme {
        Theme::System => egui::SystemTheme::SystemDefault,
        Theme::Light => egui::SystemTheme::Light,
        Theme::Dark => egui::SystemTheme::Dark,
    }
}

/// In Windows Linux always runs in software, so there is nothing to tell.
fn slow_linux_to_tell() -> bool {
    #[cfg(all(target_os = "linux", feature = "vm"))]
    return !crate::vm_isolation::kvm_available()
        && crate::store::state_path()
            .and_then(|path| crate::store::State::load(&path))
            .is_ok_and(|state| !state.slow_linux_noted);
    #[cfg(not(all(target_os = "linux", feature = "vm")))]
    false
}

/// The button that lets the user choose another root folder; returns the
/// chosen one.
fn folder_button(
    picker: &mut crate::picker::Picker,
    ui: &mut egui::Ui,
    text: &str,
) -> Option<PathBuf> {
    let dialog = || {
        let dialog = rfd::FileDialog::new().set_title(tr("root-choose"));
        match directories::UserDirs::new() {
            Some(user) => dialog.set_directory(user.home_dir()),
            None => dialog,
        }
    };
    picker.button(ui, text, dialog, rfd::FileDialog::pick_folder)
}

pub(crate) fn theme_preference(theme: Theme) -> egui::ThemePreference {
    match theme {
        Theme::System => egui::ThemePreference::System,
        Theme::Light => egui::ThemePreference::Light,
        Theme::Dark => egui::ThemePreference::Dark,
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(feature = "mcp")]
        crate::profiles_ui::take_result(ctx, self.backend.as_ref());
        self.show(ctx);
    }
}

impl App {
    /// The first start, or another folder instead of an unavailable one.
    fn root_content(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr("root-title"));
        ui.label(tr("root-intro"));
        ui.add_space(8.0);
        let mut usable = false;
        if let Some(choice) = &self.choice {
            ui.label(tr("root-chosen"));
            ui.strong(choice.folder.display().to_string());
            match &choice.projects {
                Ok(names) => {
                    usable = true;
                    if !names.is_empty() {
                        ui.add_space(8.0);
                        ui.label(tr("root-becomes-projects"));
                        for name in names {
                            ui.label(format!("• {name}"));
                        }
                    }
                }
                Err(problem) => {
                    ui.colored_label(ui.visuals().error_fg_color, problem.to_string());
                }
            }
        }
        ui.add_space(8.0);
        if self.settings.root_dir.is_some() {
            ui.label(tr("root-change-note"));
        }
        ui.horizontal(|ui| {
            let use_it = egui::Button::new(tr("root-use"));
            if ui.add_enabled(usable, use_it).clicked() {
                self.confirm_root();
            }
            let chosen = folder_button(&mut self.picker, ui, &tr("root-choose"));
            if let Some(folder) = chosen {
                self.choice = Some(RootChoice::new(folder, &self.app_dirs));
            }
            // Back to the folder offered at the first start (U-8).
            if let Some(default) = root_choice::default_folder()
                && self.settings.root_dir.is_none()
                && self.choice.as_ref().is_none_or(|c| c.folder != default)
                && ui.button(tr("root-default")).clicked()
            {
                self.choice = Some(RootChoice::new(default, &self.app_dirs));
            }
            if self.settings.root_dir.is_some() && ui.button(tr("root-cancel")).clicked() {
                self.choice = None;
            }
        });
    }

    fn confirm_root(&mut self) {
        let Some(root) = self
            .choice
            .as_mut()
            .and_then(|choice| choice.confirm(&self.app_dirs))
        else {
            return;
        };
        let before = self.settings.root_dir.replace(root);
        match settings::save(&self.settings) {
            Ok(()) => {
                // The next steps of the first start (`ui/R7`): in Windows
                // the faster Linux, then the agent.
                #[cfg(feature = "mcp")]
                if before.is_none() {
                    if self.acceleration.get() == crate::acceleration::Offer::Nothing {
                        self.agent_setup.open();
                    } else {
                        self.acceleration_step = true;
                    }
                }
                self.choice = None;
                self.projects = None;
                self.error = None;
                self.backend.settings_changed(&self.settings);
            }
            Err(e) => {
                self.settings.root_dir = before;
                self.error = Some(e);
            }
        }
    }

    /// Zastavit práci, always on top in both modes (`ui/R14`); after it
    /// what was interrupted and Pokračovat.
    /// The system refused a part of the app (spec platform/R10).
    fn blocked_bar(&mut self, ui: &mut egui::Ui) {
        let Some(blocked) = self.backend.linux_blocked() else {
            return;
        };
        if blocked.incomplete {
            let component = blocked.component.as_str().into();
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr_args("installation-incomplete", &[("component", component)]),
            );
            ui.separator();
            return;
        }
        ui.colored_label(
            ui.visuals().error_fg_color,
            tr_args(
                "antivirus-blocked",
                &[("component", blocked.component.as_str().into())],
            ),
        );
        ui.horizontal(|ui| {
            if ui.button(tr("antivirus-copy")).clicked() {
                let page =
                    crate::antivirus::release_page(crate::update::UPDATE_URL, crate::VERSION);
                ui.ctx()
                    .copy_text(crate::antivirus::ai_text(&blocked, crate::VERSION, &page));
                self.blocked_copied = true;
            }
            if self.blocked_copied {
                ui.label(tr("antivirus-copied"));
            }
        });
        ui.separator();
    }

    /// Parts of the app that failed, with the way to find out more
    /// (`logging/R5`).
    #[cfg(feature = "mcp")]
    fn problems_bar(&mut self, ui: &mut egui::Ui) {
        for problem in self.backend.problems() {
            if problem.is_info() {
                ui.label(problem.text());
                if ui.button(tr("close")).clicked() {
                    self.backend.dismiss_problem(problem);
                }
                ui.separator();
                continue;
            }
            ui.colored_label(ui.visuals().error_fg_color, problem.text());
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        !self.backend.work_stopped(),
                        egui::Button::new(tr("problem-diagnostics")),
                    )
                    .on_disabled_hover_text(tr("diag-work-stopped"))
                    .clicked()
                {
                    self.diagnostics_open = true;
                    self.diagnostics_copied = false;
                    if !self.backend.diagnostics().running() {
                        self.backend.run_diagnostics();
                    }
                }
                if problem == crate::health::Problem::BrowserOutOfMemory
                    && ui.button(tr("problem-open-settings")).clicked()
                {
                    self.settings_open = true;
                }
                if problem == crate::health::Problem::LinuxNotResponding
                    && ui.button(tr("linux-stop-confirm")).clicked()
                {
                    self.backend.stop_linux();
                }
                if ui.button(tr("close")).clicked() {
                    self.backend.dismiss_problem(problem);
                }
            });
            ui.separator();
        }
    }

    /// Once, when Linux runs in the software mode (spec ubuntu.md
    /// §Emulátor, `sandbox/R2`).
    #[cfg(feature = "mcp")]
    fn slow_linux_bar(&mut self, ui: &mut egui::Ui) {
        use crate::activity::LinuxState;
        if !self.slow_linux || self.backend.activity().linux == LinuxState::Stopped {
            return;
        }
        ui.label(tr("linux-slow"));
        if ui.button(tr("linux-slow-understood")).clicked() {
            self.slow_linux = false;
            self.backend.slow_linux_noted();
        }
        ui.separator();
    }

    /// Zastavit práci, while work goes on, and Pokračovat in its place: the
    /// other buttons do not move under the mouse (`ui/R14`, U-56).
    fn stop_button(&mut self, ui: &mut egui::Ui) {
        let text = |text: String| egui::RichText::new(text).strong();
        let galley = egui::WidgetText::from(text(tr("stop-work"))).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Button,
        );
        let size = galley.size() + 2.0 * ui.spacing().button_padding;
        if self.backend.work_stopped() {
            let since = *self.stopped_since.get_or_insert_with(Instant::now);
            // The second click of a hurried double click must not start the
            // work again.
            let wait = RESUME_AFTER.saturating_sub(since.elapsed());
            if !wait.is_zero() {
                ui.ctx().request_repaint_after(wait);
            }
            let button = egui::Button::new(text(tr("resume-work"))).min_size(size);
            if ui.add_enabled(wait.is_zero(), button).clicked() {
                self.backend.resume_work();
                self.stopped_details = None;
            }
        } else {
            self.stopped_since = None;
            let red = crate::style::stop_fill(ui.visuals());
            let button = egui::Button::new(text(tr("stop-work")).color(egui::Color32::WHITE))
                .fill(red)
                .min_size(size);
            if ui.add(button).clicked() {
                self.backend.stop_work();
                self.stopped_details = None;
            }
        }
        ui.add_space(16.0);
    }

    /// What was stopped (`ui/R14`).
    fn stop_bar(&mut self, ui: &mut egui::Ui) {
        if !self.backend.work_stopped() {
            return;
        }
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.colored_label(ui.visuals().error_fg_color, tr("work-stopped"));
            // The core may not have saved it yet: read again until it has.
            if self.stopped_details.as_ref().is_none_or(Option::is_none) {
                self.stopped_details = Some(load_stopped());
            }
            if let Some(Some(stopped)) = &self.stopped_details {
                if stopped.interrupted.is_empty() {
                    ui.label(tr("work-stopped-nothing"));
                }
                for item in &stopped.interrupted {
                    ui.label(interrupted_text(item));
                }
            }
        });
    }

    /// Requests of agents for a project, at the top
    /// (features/mcp/project-access.md §Žádost o projekt).
    /// An agent asks to back up a project with its own git (`github/R10`):
    /// the decision is made in the detail, where the history is described.
    fn backup_requests(&mut self, ui: &mut egui::Ui) {
        for folder in self.backend.backup_requests() {
            let name = folder
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading(tr("backup-request-title"));
                ui.label(tr_args(
                    "backup-request-text",
                    &[("project", name.as_str().into())],
                ));
                ui.horizontal(|ui| {
                    if ui.button(tr("backup-request-open")).clicked() {
                        self.open_detail(folder.clone());
                        if let Some(detail) = &mut self.detail {
                            detail.ask_backup();
                        }
                    }
                    if ui.button(tr("request-deny")).clicked() {
                        self.backend.deny_backup(folder.clone());
                    }
                });
            });
        }
    }

    /// New versions of templates waiting for the user (`templates/R11`).
    #[cfg(feature = "mcp")]
    fn template_requests(&mut self, ui: &mut egui::Ui) {
        let requests = self.backend.template_requests();
        if requests.is_empty() {
            return;
        }
        let mut choices = Vec::new();
        self.templates.requests(ui, &requests, &mut choices);
        for choice in choices {
            match choice {
                crate::templates_ui::RequestChoice::Template(action) => {
                    self.backend.template(action)
                }
                crate::templates_ui::RequestChoice::InitGit(folder) => {
                    self.backend.init_git(folder)
                }
            }
        }
    }

    /// Requests of agents for an add-on (spec features/app/addons.md §Žádost
    /// agenta): Nainstalovat or Odmítnout, then the progress and the result.
    fn addon_requests(&mut self, ui: &mut egui::Ui) {
        use crate::addons::RequestState;
        for request in self.backend.addons().requests {
            let mut decision = None;
            egui::Frame::group(ui.style()).show(ui, |ui| {
                let title =
                    crate::addons::request_title(&request.client, &request.project, &request.addon);
                ui.add(egui::Label::new(egui::RichText::new(title).heading()).wrap());
                ui.label(crate::addons::description(&request.addon));
                match request.state {
                    RequestState::Pending => {
                        ui.horizontal(|ui| {
                            if ui.button(tr("addon-install")).clicked() {
                                decision = Some(true);
                            }
                            if ui.button(tr("addon-deny")).clicked() {
                                decision = Some(false);
                            }
                        });
                    }
                    RequestState::Interrupted(cause) => {
                        ui.label(cause.text());
                        ui.horizontal(|ui| {
                            if ui.button(tr("addon-install-again")).clicked() {
                                decision = Some(true);
                            }
                            if ui.button(tr("addon-deny")).clicked() {
                                decision = Some(false);
                            }
                        });
                    }
                    RequestState::Installing => {
                        ui.horizontal(|ui| {
                            busy(ui);
                            ui.label(tr("addon-installing-wait"));
                        });
                    }
                    RequestState::Done => {
                        ui.label(tr("addon-done"));
                    }
                    RequestState::Failed(reason) => {
                        ui.colored_label(ui.visuals().error_fg_color, reason.text());
                        if ui.button(tr("addon-retry")).clicked() {
                            self.backend.install_addon(request.addon.clone());
                        }
                    }
                }
            });
            if let Some(install) = decision {
                self.backend.decide_addon(crate::addons::Decision {
                    id: request.id,
                    install,
                });
            }
            ui.add_space(8.0);
        }
    }

    /// The step of the first start in Windows (`ui/R7` bod 2): Zapnout and
    /// Teď ne, or the reason and Pokračovat.
    fn acceleration_step(&mut self, ui: &mut egui::Ui) {
        use crate::acceleration::Offer;
        ui.heading(tr("settings-acceleration"));
        let offer = self.acceleration.get();
        let mut next = false;
        match &offer {
            Offer::Enable | Offer::Refused => {
                if offer == Offer::Refused {
                    ui.colored_label(ui.visuals().warn_fg_color, tr("acceleration-refused"));
                }
                ui.label(tr("acceleration-offer"));
                ui.weak(tr("acceleration-later"));
                ui.horizontal(|ui| {
                    if ui.button(tr("acceleration-turn-on")).clicked() {
                        let ctx = ui.ctx().clone();
                        self.acceleration.enable(move || ctx.request_repaint());
                    }
                    if ui.button(tr("acceleration-not-now")).clicked() {
                        next = true;
                    }
                });
            }
            Offer::Enabling => {
                ui.horizontal(|ui| {
                    busy(ui);
                    ui.label(tr("acceleration-enabling"));
                });
            }
            other => {
                if let Some(text) = crate::acceleration::offer_text(other) {
                    ui.label(text);
                }
                if ui.button(tr("welcome-continue")).clicked() {
                    next = true;
                }
            }
        }
        if next {
            self.acceleration_step = false;
            #[cfg(feature = "mcp")]
            self.agent_setup.open();
        }
    }

    /// The mode of Linux and, in Windows, Zrychlit (`sandbox/R15`).
    fn acceleration_line(&self, ui: &mut egui::Ui) {
        let activity = self.backend.activity();
        let running = activity.linux != crate::activity::LinuxState::Stopped;
        let Some(mode) = activity.acceleration else {
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(crate::acceleration::mode_text(&mode, running));
            if let Some(text) =
                crate::acceleration::unusable_text(&mode, &self.acceleration.get(), cfg!(windows))
            {
                ui.label(text);
            } else if mode == "tcg" {
                self.acceleration_offer(ui, false);
            }
        });
    }

    /// The offer of the faster mode: Zrychlit or what stops it.
    fn acceleration_offer(&self, ui: &mut egui::Ui, explain: bool) {
        use crate::acceleration::Offer;
        let offer = self.acceleration.get();
        if offer.offers_enable() {
            if offer == Offer::Refused {
                ui.colored_label(ui.visuals().warn_fg_color, tr("acceleration-refused"));
            }
            if explain {
                ui.label(tr("acceleration-offer"));
            }
            if ui.button(tr("acceleration-enable")).clicked() {
                let ctx = ui.ctx().clone();
                self.acceleration.enable(move || ctx.request_repaint());
            }
        } else if offer == Offer::Enabling {
            busy(ui);
            ui.label(tr("acceleration-enabling"));
        } else if let Some(text) = crate::acceleration::offer_text(&offer) {
            ui.label(text);
        }
    }

    /// Doplňky in the settings (`addons/R3`).
    fn addons_section(&mut self, ui: &mut egui::Ui) {
        use crate::addons::Shown;
        ui.separator();
        ui.label(egui::RichText::new(tr("settings-addons")).strong());
        let stopped = self.backend.work_stopped();
        for addon in self.backend.addons().views {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(crate::addons::name(&addon.id)).strong());
                let state = match addon.shown {
                    Shown::NotInstalled | Shown::Interrupted(_) => tr("addon-state-not-installed"),
                    Shown::Installing => tr("addon-state-installing"),
                    Shown::Uninstalling => tr("addon-state-uninstalling"),
                    Shown::Installed => match addon.size_bytes {
                        Some(size) => tr_args(
                            "addon-state-installed-size",
                            &[("size", crate::linux_sizes::text(size).into())],
                        ),
                        None => tr("addon-state-installed"),
                    },
                    Shown::Failed(_) => tr("addon-state-failed"),
                    Shown::UninstallFailed(_) => tr("addon-state-installed"),
                    Shown::Waiting(other) => tr_args(
                        "addon-state-waiting",
                        &[(
                            "addon",
                            crate::addons::at(other)
                                .map(|a| crate::addons::name(a.id))
                                .unwrap_or_default()
                                .into(),
                        )],
                    ),
                };
                ui.label(state);
            });
            ui.weak(crate::addons::description(&addon.id));
            if let Shown::Failed(reason) = addon.shown {
                ui.colored_label(ui.visuals().error_fg_color, reason.text());
            }
            if let Shown::Interrupted(cause) = addon.shown {
                ui.label(cause.text());
            }
            if let Shown::UninstallFailed(failure) = addon.shown {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    tr_args(
                        "addon-uninstall-failed",
                        &[("reason", failure.text().into())],
                    ),
                );
            }
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!stopped, |ui| match addon.shown {
                    Shown::NotInstalled | Shown::Failed(_) | Shown::Interrupted(_) => {
                        let label = match addon.shown {
                            Shown::Failed(_) => tr("addon-retry"),
                            Shown::Interrupted(_) => tr("addon-install-again"),
                            _ => tr("addon-install"),
                        };
                        if ui.button(label).clicked() {
                            self.backend.install_addon(addon.id.clone());
                        }
                    }
                    Shown::Installed => {
                        if ui.button(tr("addon-uninstall")).clicked() {
                            self.backend.uninstall_addon(addon.id.clone());
                        }
                    }
                    Shown::UninstallFailed(_) => {
                        if ui.button(tr("addon-retry")).clicked() {
                            self.backend.uninstall_addon(addon.id.clone());
                        }
                    }
                    Shown::Installing | Shown::Uninstalling | Shown::Waiting(_) => busy(ui),
                });
                if stopped {
                    ui.weak(tr("addon-stopped"));
                }
            });
        }
        // What follows is not of the add-ons (U-92).
        ui.separator();
    }

    /// Servers proposed by agents among the requests; Zobrazit opens the
    /// detail at them (ui.md §Hlavní okno).
    fn remote_requests(&mut self, ui: &mut egui::Ui) {
        let Some(projects) = &self.projects else {
            return;
        };
        let mut shown = None;
        for (folder, server) in &projects.remote_pending {
            let name = folder.file_name().unwrap_or_default();
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr_args(
                        "remote-request",
                        &[
                            ("project", name.to_string_lossy().into_owned().into()),
                            ("server", server.as_str().into()),
                        ],
                    ));
                    if ui.button(tr("remote-request-show")).clicked() {
                        shown = Some(folder.clone());
                    }
                });
            });
        }
        if let Some(folder) = shown {
            self.open_detail(folder);
            if let Some(detail) = &mut self.detail {
                detail.open_remote();
            }
        }
    }

    fn project_requests(&mut self, ui: &mut egui::Ui) {
        for request in self.backend.project_requests() {
            let project = request.folder.file_name().unwrap_or_default();
            let mut allow = None;
            egui::Frame::group(ui.style()).show(ui, |ui| {
                let title = crate::project_requests::title(
                    &request.client,
                    &project.to_string_lossy(),
                    request.create,
                    request.template_label.as_deref(),
                );
                ui.add(egui::Label::new(egui::RichText::new(title).heading()).wrap());
                // The buttons first: a long reason must not push them away (`ui/R15`).
                ui.horizontal(|ui| {
                    if ui.button(tr("request-allow")).clicked() {
                        allow = Some(true);
                    }
                    if ui.button(tr("request-deny")).clicked() {
                        allow = Some(false);
                    }
                });
                if !request.reason.is_empty() {
                    ui.label(tr("request-reason"));
                    agent_words(ui, request.id, &request.reason);
                }
            });
            if let Some(allow) = allow {
                self.backend
                    .decide_project(crate::project_requests::Decision {
                        id: request.id,
                        allow,
                    });
            }
            ui.add_space(8.0);
        }
    }

    /// Requests of agents for a domain, at the top (spec features/network/
    /// domains.md §Žádost agenta, ui.md §Upozornění na riziko). The same in
    /// both modes of the window.
    fn domain_requests(&mut self, ui: &mut egui::Ui) {
        use crate::domain_requests::{Choice, Decision};
        use crate::domains::{self, Protocol};

        for request in self.backend.domain_requests() {
            let permission = &request.permission;
            let project = request.folder.file_name().unwrap_or_default();
            let mut choice = None;
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.heading(tr("request-title"));
                ui.label(tr_args(
                    "request-project",
                    &[("project", project.to_string_lossy().into_owned().into())],
                ));
                ui.strong(tr_args(
                    "request-address",
                    &[
                        ("domain", permission.pattern().display().into()),
                        ("protocol", permission.protocol().as_str().into()),
                        ("port", permission.port().to_string().into()),
                    ],
                ));
                // The buttons first: a long reason must not push them away.
                ui.horizontal(|ui| {
                    if ui.button(tr("request-allow")).clicked() {
                        choice = Some(Choice::Allow);
                    }
                    if ui.button(tr("request-deny")).clicked() {
                        choice = Some(Choice::Deny);
                    }
                });
                ui.label(tr("request-reason"));
                agent_words(ui, &request.reason, &request.reason);
                if permission.pattern().is_wildcard() {
                    let base = permission.pattern().display();
                    let base = base.trim_start_matches("*.");
                    ui.label(tr_args("request-wildcard", &[("base", base.into())]));
                }
                ui.label(tr("request-risk-data"));
                match permission.protocol() {
                    Protocol::Ssh => {
                        ui.label(tr("request-risk-ssh"));
                    }
                    Protocol::Tcp => {
                        ui.label(tr("request-risk-tcp"));
                    }
                    _ => {}
                }
                let in_set = permission.protocol() == Protocol::Https && permission.port() == 443;
                let sets = if in_set {
                    domains::sets_with(permission.pattern().as_str())
                } else {
                    Vec::new()
                };
                for set in sets {
                    ui.separator();
                    ui.label(tr_args(
                        "request-set",
                        &[
                            ("set", set.name.into()),
                            ("hosts", set.current().hosts.join(", ").into()),
                        ],
                    ));
                    if set.anyone_uploads {
                        ui.label(tr("request-risk-uploads"));
                    }
                    let button = tr_args("request-allow-set", &[("set", set.name.into())]);
                    if ui.button(button).clicked() {
                        choice = Some(Choice::AllowSet(set.id.to_owned()));
                    }
                }
            });
            if let Some(choice) = choice {
                self.backend.decide_domain(Decision {
                    folder: request.folder.clone(),
                    permission: permission.clone(),
                    choice,
                });
            }
            ui.add_space(8.0);
        }
    }

    /// Applies what Obnovit ze zálohy brought (`backup/R5`): settings, the
    /// downloads of projects and the write of the backup.
    #[cfg(feature = "mcp")]
    fn take_restored(&mut self) {
        let restore = &mut self.github.restore;
        if std::mem::take(&mut restore.poke) {
            self.backend.settings_backup_now();
        }
        if let Some(repositories) = restore.downloads.take()
            && !repositories.is_empty()
        {
            self.backend.download(repositories);
        }
        if let Some(value) = self.github.restore.settings.take() {
            let mut current = serde_json::to_value(&self.settings).unwrap_or_default();
            for key in ["update_check", "theme", "language", "vm_memory_mb"] {
                if let Some(v) = value.get(key) {
                    current[key] = v.clone();
                }
            }
            if let Ok(settings) = serde_json::from_value::<Settings>(current) {
                self.settings = settings;
                self.save_settings();
            }
        }
    }

    /// Settings shared through the backup changed on another computer: the
    /// window takes them from the file (`backup/R7`).
    fn reload_shared_settings(&mut self) {
        #[cfg(feature = "mcp")]
        {
            let Ok(path) = settings::file_path() else {
                return;
            };
            let Ok(modified) = std::fs::metadata(&path).and_then(|m| m.modified()) else {
                return;
            };
            let first = self.settings_read.is_none();
            if self.settings_read.replace(modified) == Some(modified) || first {
                return;
            }
            let Ok(loaded) = settings::load_from(&path) else {
                return;
            };
            let mut current = serde_json::to_value(&self.settings).unwrap_or_default();
            let new = serde_json::to_value(&loaded).unwrap_or_default();
            for key in crate::backup_side::SHARED_SETTINGS {
                current[key] = new[key].clone();
            }
            if let Ok(merged) = serde_json::from_value::<Settings>(current)
                && merged != self.settings
            {
                self.settings = merged;
                self.backend.settings_changed(&self.settings);
            }
        }
    }

    /// Opens the detail of a project; reading only, so it works also when
    /// the files are elsewhere in tests.
    fn open_detail(&mut self, folder: PathBuf) {
        let (projects, state) = match (crate::store::projects_path(), crate::store::state_path()) {
            (Ok(p), Ok(s)) => (p, s),
            (Err(e), _) | (_, Err(e)) => {
                self.error = Some(e);
                return;
            }
        };
        // Measured in the background; meanwhile the last value (`sandbox/R13`).
        #[cfg(feature = "mcp")]
        self.backend.measure_home(folder.clone());
        self.detail = Some(crate::project_detail::ProjectDetail::new(
            folder, projects, state,
        ));
    }

    fn detail_content(&mut self, ui: &mut egui::Ui) {
        use crate::project_detail::Action;
        let Some(detail) = &mut self.detail else {
            return;
        };
        let folder = detail.folder.clone();
        for action in detail.show(ui, self.backend.as_ref()) {
            match action {
                Action::Back => self.detail = None,
                Action::Change(change) => self.backend.change_network(folder.clone(), change),
                Action::Unpublish(port) => self.backend.unpublish(folder.clone(), port),
                Action::OpenUrl(url) => ui.ctx().open_url(egui::OpenUrl::new_tab(url)),
                Action::RevokeGrants(project_id, agent) => {
                    self.backend.revoke_grants(project_id, agent);
                }
                Action::Secret(change) => self.backend.change_secret(folder.clone(), change),
                Action::InitGit => self.backend.init_git(folder.clone()),
                Action::Git(op) => self.backend.git_view(folder.clone(), Some(op)),
                Action::Template(crate::templates_ui::RequestChoice::Template(action)) => {
                    self.backend.template(action)
                }
                Action::Template(crate::templates_ui::RequestChoice::InitGit(folder)) => {
                    self.backend.init_git(folder)
                }
                Action::ConfirmRestored(picked) => {
                    let done = crate::store::projects_path().and_then(|projects| {
                        let state = crate::store::state_path()?;
                        let remote = crate::remote_service::Remote {
                            projects: projects.clone(),
                            state: state.clone(),
                            secrets: crate::project_secrets::ProjectSecrets::open(),
                            progress: Default::default(),
                        };
                        crate::restore::confirm(&projects, &state, &remote, &folder, &picked)
                    });
                    if let Err(e) = done {
                        self.error = Some(e);
                    }
                }
                Action::AddWithheld { path, sha } => {
                    self.backend.add_withheld(folder.clone(), path, sha)
                }
                Action::Backup { on, existing } => {
                    self.backend.backup(folder.clone(), on, existing)
                }
                Action::Remote(change) => self.backend.change_remote(folder.clone(), change),
                Action::CloseProject => self.backend.close_project(folder.clone()),
                Action::ProjectOp {
                    delete,
                    delete_profile,
                } => {
                    self.backend
                        .project_op(folder.clone(), delete, delete_profile);
                    if delete {
                        self.detail = None;
                        self.projects = None;
                    }
                }
                Action::OpenFile(path) => {
                    if let Err(e) = open_path(&path) {
                        self.error = Some(e.to_string());
                    }
                }
            }
        }
    }

    fn main_content(&mut self, ui: &mut egui::Ui, root: &Path) {
        if self.detail.is_some() {
            self.detail_content(ui);
            return;
        }
        if self
            .projects
            .as_ref()
            .is_none_or(|p| p.read.is_old(REFRESH))
        {
            let names = root_choice::projects(root);
            let remote_pending = match &names {
                Ok(names) => load_remote_pending(root, names),
                Err(_) => Vec::new(),
            };
            self.projects = Some(Projects {
                read: Reading::now(),
                remote_pending,
                names,
                #[cfg(feature = "mcp")]
                agents: agents::load(),
                grants: load_grants(),
                disk: crate::linux_sizes::disk(),
            });
        }
        let Some(projects) = &self.projects else {
            return;
        };
        let (mut retry, mut open) = (false, false);
        let mut chosen = None;
        let mut opened = None;
        #[cfg(feature = "mcp")]
        let connect_agent = show_agents(
            ui,
            &projects.agents,
            agents::now(),
            self.backend.activity().connected_agents,
        );
        let revoked = show_grants(ui, &projects.grants);
        ui.label(tr("root-label"));
        ui.strong(root.display().to_string());
        match &projects.names {
            Err(problem) => {
                let color = ui.visuals().error_fg_color;
                ui.colored_label(color, tr("root-lost"));
                ui.colored_label(color, problem.to_string());
                ui.horizontal(|ui| {
                    retry = ui.button(tr("root-retry")).clicked();
                    chosen = folder_button(&mut self.picker, ui, &tr("root-choose"));
                });
            }
            Ok(names) => {
                ui.horizontal(|ui| {
                    open = ui.button(tr("root-open")).clicked();
                    chosen = folder_button(&mut self.picker, ui, &tr("root-change"));
                });
                ui.separator();
                ui.heading(counted_title(&tr("projects"), Some(names.len())));
                #[cfg(feature = "mcp")]
                {
                    crate::settings_backup_ui::notices(ui);
                    if let Some(repositories) = self.later.show(ui) {
                        self.backend.download(repositories);
                    }
                }
                if names.is_empty() {
                    ui.label(tr("projects-empty"));
                }
                for name in names {
                    let mut focused = false;
                    let row = egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        // The detail of the project opens by its name.
                        let link = ui.link(name);
                        if link.clicked() {
                            opened = Some(root.join(name));
                        }
                        focused = link.has_focus();
                        #[cfg(feature = "mcp")]
                        {
                            let snapshot = self.backend.activity();
                            let lines = crate::activity::lines(
                                &snapshot,
                                &root.join(name),
                                crate::project_access::now(),
                                self.backend.work_stopped(),
                            );
                            ui.weak(lines.join(" · "));
                        }
                    });
                    // The whole row, and only it, shows the keyboard focus (U-13).
                    if focused {
                        ui.painter().rect_stroke(
                            row.response.rect,
                            4.0,
                            ui.visuals().selection.stroke,
                            egui::StrokeKind::Outside,
                        );
                    }
                }
                self.acceleration_line(ui);
                if let Some(disk) = projects.disk {
                    ui.label(tr_args(
                        "linux-disk-size",
                        &[("size", crate::linux_sizes::text(disk).into())],
                    ));
                }
                let missing = self.backend.missing();
                if let Some(m) = crate::missing_dialog::rows(ui, &missing, root) {
                    self.missing_dialog.reopen(m);
                }
                #[cfg(feature = "mcp")]
                self.linux_part(ui);
                #[cfg(feature = "mcp")]
                self.templates_part(ui);
            }
        }
        if let Some((project_id, agent)) = revoked {
            self.backend.revoke_grants(project_id, agent);
            // Shown without it at once.
            self.projects = None;
        }
        #[cfg(feature = "mcp")]
        if connect_agent {
            self.agent_setup.open();
        }
        if let Some(folder) = opened {
            self.open_detail(folder);
        }
        if retry {
            self.projects = None;
        }
        if let Some(folder) = chosen {
            self.choice = Some(RootChoice::new(folder, &self.app_dirs));
        }
        if open && let Err(e) = open_path(root) {
            self.error = Some(tr_args(
                "root-open-failed",
                &[("reason", e.to_string().into())],
            ));
        }
    }

    /// On a screen smaller than the window the window opens maximized and
    /// may get smaller down to the screen (`ui/R15`). Once, when the size
    /// of the screen is known.
    fn fit_screen(&mut self, ctx: &egui::Context) {
        if self.screen_fitted {
            return;
        }
        let Some(monitor) = ctx.input(|i| i.viewport().monitor_size) else {
            return;
        };
        self.screen_fitted = true;
        // The taskbar and the title bar are not part of the work area.
        let work = monitor - egui::vec2(0.0, 80.0);
        let [width, height] = MIN_WINDOW_SIZE;
        if work.x >= width && work.y >= height {
            return;
        }
        let [low_w, low_h] = TEMPLATE_MIN_WINDOW_SIZE;
        let min = egui::vec2(work.x.min(width).max(low_w), work.y.min(height).max(low_h));
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(min));
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
    }

    /// The whole content of the window; tests draw it without a display.
    fn show(&mut self, ctx: &egui::Context) {
        if !self.check_running(ctx) {
            return;
        }
        self.quit_window(ctx);
        let root = self.settings.root_dir.iter().cloned();
        let detail = self.detail.iter().map(|d| d.folder.clone());
        crate::window_watch::show(root.chain(detail).collect());
        crate::window_watch::draw_again(ctx, None);
        self.fit_screen(ctx);
        // The welcome screen goes before anything else, also before the
        // menu with Settings and the check (`ui/R11`, U-160).
        #[cfg(feature = "mcp")]
        let menu = self.setup_finished();
        #[cfg(not(feature = "mcp"))]
        let menu = true;
        egui::TopBottomPanel::top("menu").show_animated(ctx, menu, |ui| {
            // Zastavit práci first in the row of buttons; the others wrap
            // beside it, it stays in place (U-21, ui/R14).
            ui.horizontal_top(|ui| {
                self.stop_button(ui);
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr("settings")).clicked() {
                        self.settings_open = true;
                    }
                    if ui.button(tr("about")).clicked() {
                        self.about_open = true;
                    }
                    if ui.button(tr("github-open")).clicked() {
                        self.github.open();
                    }
                    // Nothing runs while work is stopped (diagnostics.md
                    // §Zastavená práce).
                    let stopped = self.backend.work_stopped();
                    if ui
                        .add_enabled(!stopped, egui::Button::new(tr("diag-open")))
                        .on_disabled_hover_text(tr("diag-work-stopped"))
                        .clicked()
                    {
                        self.diagnostics_open = true;
                        self.diagnostics_copied = false;
                        // The click starts the check at once (U-15).
                        if !self.backend.diagnostics().running() {
                            self.backend.run_diagnostics();
                        }
                    }
                    // The desktop may not show the icon with its "Ukončit".
                    #[cfg(all(core_process, target_os = "linux"))]
                    if ui.button(tr("window-quit")).clicked() {
                        self.quit_clicked();
                    }
                });
            });
            self.stop_bar(ui);
            // Requests stay above the scrolled content (`ui/R15`); many of
            // them scroll on their own.
            // Requests, problems and errors take at most half of the window
            // and scroll on their own, so the content below stays (`ui/R15`,
            // U-140).
            let most = (ctx.screen_rect().height() * 0.5).max(120.0);
            egui::ScrollArea::vertical()
                .id_salt("top-bars")
                .max_height(most)
                .min_scrolled_height(most)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    #[cfg(feature = "mcp")]
                    self.template_requests(ui);
                    let requests = !self.backend.project_requests().is_empty()
                        || !self.backend.domain_requests().is_empty()
                        || !self.backend.backup_requests().is_empty()
                        || !self.backend.addons().requests.is_empty();
                    if requests && self.settings.root_dir.is_some() {
                        self.project_requests(ui);
                        self.addon_requests(ui);
                        self.domain_requests(ui);
                        self.backup_requests(ui);
                    }
                    self.remote_requests(ui);
                    self.blocked_bar(ui);
                    #[cfg(feature = "mcp")]
                    self.problems_bar(ui);
                    #[cfg(feature = "mcp")]
                    self.slow_linux_bar(ui);
                    self.update_bar(ui);
                    if let Some(e) = &self.error {
                        ui.colored_label(ui.visuals().error_fg_color, e);
                    }
                });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let area = scroll_area(ctx);
            area.show(ui, |ui| {
                // The welcome screen goes before anything else (`ui/R11`).
                #[cfg(feature = "mcp")]
                if !self.setup_finished() {
                    self.welcome(ui);
                    return;
                }
                match self.settings.root_dir.clone() {
                    Some(_) if self.choice.is_none() && self.acceleration_step => {
                        self.acceleration_step(ui);
                    }
                    Some(root) if self.choice.is_none() => self.main_content(ui, &root),
                    _ => self.root_content(ui),
                }
            });
        });
        self.settings_window(ctx);
        self.about_window(ctx);
        #[cfg(feature = "mcp")]
        self.license_window(ctx);
        #[cfg(feature = "mcp")]
        self.logs.window(ctx);
        #[cfg(feature = "mcp")]
        {
            self.github.progress = self.backend.downloads();
        }
        self.github.show(ctx);
        if let Some(repositories) = self.github.requested.take() {
            self.backend.download(repositories);
        }
        #[cfg(feature = "mcp")]
        self.take_restored();
        self.reload_shared_settings();
        self.diagnostics_window(ctx);
        #[cfg(feature = "mcp")]
        self.confirm_window(ctx);
        // Nothing goes before the welcome screen (`ui/R11`).
        #[cfg(feature = "mcp")]
        let missing = if self.setup_finished() {
            self.backend.missing()
        } else {
            Vec::new()
        };
        #[cfg(not(feature = "mcp"))]
        let missing = self.backend.missing();
        #[cfg(feature = "mcp")]
        if let Some(e) = self.agent_setup.show(ctx) {
            self.error = Some(e);
        }
        if let Some(choice) = self.missing_dialog.show(ctx, &missing) {
            self.backend.resolve_missing(choice);
            self.projects = None;
        }
        #[cfg(unix)]
        self.uninstall_window(ctx);
        self.repair_window(ctx);
        if let Some(dialog) = &mut self.report_problem
            && !dialog.show(ctx)
        {
            self.report_problem = None;
        }
    }
}

/// The logo banner of the About window, decoded from `assets/media/banner.png`.
fn banner_image() -> egui::ColorImage {
    let decoder = png::Decoder::new(std::io::Cursor::new(include_bytes!(
        "../assets/media/banner.png"
    )));
    let mut reader = decoder
        .read_info()
        .expect("assets/media/banner.png is checked by a test");
    let mut buf = vec![0; reader.output_buffer_size().expect("banner fits in memory")];
    let info = reader
        .next_frame(&mut buf)
        .expect("assets/media/banner.png is checked by a test");
    buf.truncate(info.buffer_size());
    let size = [info.width as usize, info.height as usize];
    match info.color_type {
        png::ColorType::Rgba => egui::ColorImage::from_rgba_unmultiplied(size, &buf),
        png::ColorType::Rgb => egui::ColorImage::from_rgb(size, &buf),
        other => panic!("banner must be RGB or RGBA, not {other:?}"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn focus_by_keyboard_scrolls_to_the_widget() {
        let ctx = egui::Context::default();
        let mut offset = 0.0;
        for pass in 0..6 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(300.0, 200.0),
                )),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let out = egui::ScrollArea::vertical().show(ui, |ui| {
                        for i in 0..40 {
                            let r = ui.push_id(i, |ui| ui.button("x")).inner;
                            if i == 39 && pass == 1 {
                                r.request_focus();
                            }
                        }
                        super::follow_focus(ui);
                    });
                    offset = out.state.offset.y;
                });
            });
        }
        assert!(offset > 50.0, "{offset}");
    }

    #[test]
    fn banner_decodes() {
        let image = super::banner_image();
        assert!(image.size[0] > image.size[1]);
    }
    use super::*;
    use crate::update::UpdateStatus;

    struct Fake(Running);

    impl Backend for Fake {
        fn update_status(&self) -> UpdateStatus {
            UpdateStatus::default()
        }
        fn install_update(&self) {}
        fn repair_app(&self) {}
        fn settings_changed(&self, _: &Settings) {}
        fn closing(&self, _: &mut Settings) -> bool {
            false
        }
        fn running(&self) -> Running {
            self.0.clone()
        }
    }

    /// Grants of one agent are one row with their number; Odebrat names the
    /// project and the agent (project-access.md kritérium 6).
    #[test]
    fn grants_of_an_agent_are_one_row_with_their_number() {
        let row = |client: &str, count| GrantRow {
            project_id: "p1".into(),
            agent: client.into(),
            count,
            granted_at: 0,
            last_used_at: 0,
        };
        let folder = Some(PathBuf::from("/projects/web"));
        let grants = Ok(vec![
            (row("first", 3), folder.clone()),
            (row("second", 1), folder),
        ]);
        let ctx = egui::Context::default();
        let mut button = None;
        let mut revoked = None;
        let mut text = String::new();
        for pass in 0..4 {
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]),
                )),
                ..Default::default()
            };
            if let Some(pos) = button
                && pass >= 2
            {
                input.events.push(egui::Event::PointerMoved(pos));
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: pass == 2,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            let out = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    revoked = show_grants(ui, &grants).or(revoked.take());
                });
            });
            text.clear();
            button = None;
            for shape in &out.shapes {
                if let egui::Shape::Text(t) = &shape.shape {
                    text.push_str(t.galley.text());
                    text.push('\n');
                    if button.is_none() && t.galley.text() == tr("grant-revoke") {
                        button = Some(t.visual_bounding_rect().center());
                    }
                }
            }
        }
        let text: String = text.replace(['\u{2068}', '\u{2069}'], "");
        assert!(text.contains("web – first, 3 povolení, povoleno"), "{text}");
        assert!(text.contains("web – second, povoleno"), "{text}");
        assert_eq!(revoked, Some(("p1".into(), "first".into())));
    }

    /// Draws the window twice (the first frame only measures) and returns
    /// every text on it.
    fn draw(ctx: &egui::Context, app: &mut App) -> String {
        // A tall window: everything is in view.
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WINDOW_SIZE[0], 3000.0),
            )),
            ..Default::default()
        };
        // Nested scrolled boxes settle in the third frame.
        for _ in 0..2 {
            let _ = ctx.run(input(), |ctx| app.show(ctx));
        }
        let output = ctx.run(input(), |ctx| app.show(ctx));
        let mut texts = String::new();
        for clipped in output.shapes {
            collect(&clipped.shape, &mut texts);
        }
        texts
    }

    fn collect(shape: &egui::Shape, texts: &mut String) {
        match shape {
            egui::Shape::Text(text) => {
                texts.push_str(text.galley.text());
                texts.push('\n');
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, texts)),
            _ => {}
        }
    }

    #[test]
    fn window_with_settings_and_about_is_drawn_in_every_theme() {
        for (theme, dark) in [
            (Theme::System, false), // the system does not say
            (Theme::Light, false),
            (Theme::Dark, true),
        ] {
            let ctx = egui::Context::default();
            let settings = Settings {
                theme,
                ..Settings::default()
            };
            let mut app = App::new(&ctx, settings, Box::new(Fake(Running::Yes)));
            app.settings_open = true;
            app.about_open = true;
            let texts = draw(&ctx, &mut app);
            for key in [tr("root-use"), tr("settings-theme"), tr("about-author")] {
                assert!(texts.contains(&key), "{key} is missing in {texts}");
            }
            assert_eq!(ctx.style().visuals.dark_mode, dark);
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn file_address_is_encoded() {
        assert_eq!(
            file_uri(Path::new("/home/a b/Stažené,1.mcpb")),
            "file:///home/a%20b/Sta%C5%BEen%C3%A9%2C1.mcpb"
        );
    }

    /// Presses, moves and releases the pointer over a long content and returns
    /// how far it scrolled, also by inertia.
    fn scrolled_by_drag(touch: bool) -> f32 {
        let ctx = egui::Context::default();
        let button = |y: f32, pressed| egui::Event::PointerButton {
            pos: egui::pos2(100.0, y),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let moved = |y: f32| egui::Event::PointerMoved(egui::pos2(100.0, y));
        let mut frames = vec![vec![], vec![moved(200.0)], vec![button(200.0, true)]];
        if touch {
            frames[0].push(egui::Event::Touch {
                device_id: egui::TouchDeviceId(1),
                id: egui::TouchId(1),
                phase: egui::TouchPhase::End,
                pos: egui::pos2(100.0, 200.0),
                force: None,
            });
        }
        frames.extend([180.0, 160.0, 140.0].map(|y| vec![moved(y)]));
        frames.push(vec![button(140.0, false)]);
        frames.extend([vec![], vec![], vec![]]);
        let mut offset = 0.0;
        for (i, events) in frames.into_iter().enumerate() {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 300.0),
                )),
                time: Some(i as f64 / 60.0),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let output = scroll_area(ctx).show(ui, |ui| {
                        // The pointer is next to the labels, not on them.
                        ui.set_width(300.0);
                        for i in 0..100 {
                            ui.label(format!("Line {i}"));
                        }
                    });
                    offset = output.state.offset.y;
                });
            });
        }
        offset
    }

    #[test]
    fn only_touch_drags_the_content() {
        assert_eq!(scrolled_by_drag(false), 0.0);
        assert!(scrolled_by_drag(true) > 0.0);
    }

    #[test]
    fn a_growing_dialog_keeps_its_top_in_place() {
        // U-123, template SPEC.md §Dialogy: buttons above do not move.
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 640.0));
        let top = |lines: usize| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            for _ in 0..2 {
                let _ = ctx.run(input.clone(), |ctx| {
                    dialog(ctx, "growing", "Dialog", |ui| {
                        for i in 0..lines {
                            ui.label(format!("Line {i}"));
                        }
                    });
                });
            }
            ctx.memory(|m| m.area_rect(egui::Id::new("growing")))
                .unwrap()
                .top()
        };
        let short = top(2);
        assert_eq!(top(12), short);
        assert!((short - screen.height() * 0.1).abs() < 1.0, "{short}");
    }

    #[test]
    fn wider_content_does_not_move_the_dialog_sideways() {
        // U-167.
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 675.0));
        let left = |wide: bool| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            for _ in 0..3 {
                let _ = ctx.run(input.clone(), |ctx| {
                    dialog(ctx, "sideways", "Dialog", |ui| {
                        if wide {
                            ui.add(egui::Label::new("x".repeat(75)).extend());
                        } else {
                            ui.label("short");
                        }
                    });
                });
            }
            ctx.memory(|m| m.area_rect(egui::Id::new("sideways")))
                .unwrap()
                .left()
        };
        let narrow = left(false);
        assert_eq!(left(true), narrow);
        assert_eq!(dialog_left(900.0, 2000.0), 0.0);
    }

    #[test]
    fn long_dialog_has_its_full_size_at_once() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 640.0));
        let height = |id: &str, lines: usize| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                dialog(ctx, id, "Dialog", |ui| {
                    for i in 0..lines {
                        ui.label(format!("Line {i}"));
                    }
                });
            });
            ctx.memory(|m| m.area_rect(egui::Id::new(id)))
                .unwrap()
                .height()
        };
        // The first frame only measures.
        let _ = height("long", 60);
        let long = height("long", 60);
        for _ in 0..5 {
            assert_eq!(height("long", 60), long);
        }
        assert!(long <= screen.height() * 0.8 + 1.0, "{long}");

        let _ = height("short", 2);
        let short = height("short", 2);
        assert!(short < long / 2.0, "{short}");
    }

    #[test]
    fn dialogs_fit_the_smallest_window_and_close_with_escape() {
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, Settings::default(), Box::new(Fake(Running::Yes)));
        app.settings_open = true;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, TEMPLATE_MIN_WINDOW_SIZE.into());
        let input = |events| egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        for _ in 0..3 {
            let _ = ctx.run(input(vec![]), |ctx| app.show(ctx));
        }
        let rect = ctx
            .memory(|m| m.area_rect(egui::Id::new("settings")))
            .unwrap();
        assert!(screen.contains_rect(rect), "{rect:?}");
        let escape = egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = ctx.run(input(vec![escape.clone()]), |ctx| app.show(ctx));
        assert!(!app.settings_open);

        // Confirmation dialog: fits too, Esc means Cancel.
        // Long actions wrap instead of overflowing the dialog.
        let action = |text: &str, danger| Action {
            text: text.into(),
            danger,
        };
        let actions = [
            action("Keep the files and continue later", false),
            action("Move the project to another folder", false),
            action("Forget the project in the list", false),
            action("Delete the project with all its files", true),
        ];
        let mut choice = None;
        for _ in 0..3 {
            let _ = ctx.run(input(vec![]), |ctx| {
                choice = confirm_dialog(ctx, "confirm", "Confirm", &actions, |_| {});
            });
        }
        assert_eq!(choice, None);
        let rect = ctx
            .memory(|m| m.area_rect(egui::Id::new("confirm")))
            .unwrap();
        assert!(screen.contains_rect(rect), "{rect:?}");
        let output = ctx.run(input(vec![]), |ctx| {
            confirm_dialog(ctx, "confirm", "Confirm", &actions, |_| {});
        });
        let mut texts = String::new();
        for clipped in &output.shapes {
            if let egui::Shape::Text(t) = &clipped.shape {
                texts.push_str(t.galley.text());
                texts.push('\n');
            }
        }
        assert!(texts.contains(&tr("cancel")), "{texts}");
        let rect = ctx
            .memory(|m| m.area_rect(egui::Id::new("confirm")))
            .unwrap();
        for clipped in &output.shapes {
            if let egui::Shape::Text(text) = &clipped.shape {
                let bounds = text.visual_bounding_rect();
                assert!(
                    rect.contains_rect(bounds),
                    "{:?} {bounds:?}",
                    text.galley.text()
                );
            }
        }
        assert!(!texts.contains(&tr("close")), "{texts}");
        let _ = ctx.run(input(vec![escape]), |ctx| {
            choice = confirm_dialog(ctx, "confirm", "Confirm", &actions, |_| {});
        });
        assert_eq!(choice, Some(Choice::Cancel));
    }

    /// A long project request in the smallest window (`ui/R15`, ui.md
    /// criterion 13).
    struct LongRequest(usize);

    impl Backend for LongRequest {
        fn update_status(&self) -> UpdateStatus {
            UpdateStatus::default()
        }
        fn install_update(&self) {}
        fn repair_app(&self) {}
        fn settings_changed(&self, _: &Settings) {}
        fn closing(&self, _: &mut Settings) -> bool {
            false
        }
        fn running(&self) -> Running {
            Running::Yes
        }
        fn project_requests(&self) -> Vec<crate::project_requests::View> {
            (1..=self.0 as u64)
                .map(|id| crate::project_requests::View {
                    id,
                    client: "Claude".into(),
                    folder: PathBuf::from(format!(
                        "/root/{}",
                        "velmi-dlouhy-nazev-projektu-".repeat(6)
                    )),
                    create: true,
                    template: None,
                    template_label: None,
                    reason: "Potřebuji ".repeat(40),
                })
                .collect()
        }
    }

    /// U-140: five requests take at most half of the smallest window; the
    /// list of projects stays in view below them (`ui/R15`).
    #[test]
    fn many_requests_leave_the_list_of_projects_in_view() {
        let home = tempfile::tempdir().unwrap();
        let ctx = egui::Context::default();
        let settings = Settings {
            root_dir: Some(home.path().to_path_buf()),
            ..Settings::default()
        };
        let mut app = App::new(&ctx, settings, Box::new(LongRequest(5)));
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, MIN_WINDOW_SIZE.into());
        let mut output = None;
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            output = Some(ctx.run(input, |ctx| app.show(ctx)));
        }
        let projects = counted_title(&tr("projects"), Some(0));
        let shown = output.unwrap().shapes.into_iter().any(|c| {
            matches!(&c.shape, egui::Shape::Text(t)
                if t.galley.text() == projects
                    && screen.contains_rect(t.visual_bounding_rect())
                    && c.clip_rect.contains_rect(t.visual_bounding_rect()))
        });
        assert!(shown, "{projects} is not in view");
    }

    #[test]
    fn stop_and_request_buttons_are_whole_in_the_smallest_window() {
        let home = tempfile::tempdir().unwrap();
        let ctx = egui::Context::default();
        let settings = Settings {
            root_dir: Some(home.path().to_path_buf()),
            ..Settings::default()
        };
        let mut app = App::new(&ctx, settings, Box::new(LongRequest(1)));
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, MIN_WINDOW_SIZE.into());
        let mut output = None;
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            output = Some(ctx.run(input, |ctx| app.show(ctx)));
        }
        let mut found = Vec::new();
        for clipped in output.unwrap().shapes {
            if let egui::Shape::Text(text) = &clipped.shape {
                let rect = text.visual_bounding_rect();
                found.push((text.galley.text().to_owned(), rect, clipped.clip_rect));
            }
        }
        for key in [tr("stop-work"), tr("request-allow"), tr("request-deny")] {
            let (_, rect, clip) = found
                .iter()
                .find(|(text, ..)| *text == key)
                .unwrap_or_else(|| panic!("{key} is not drawn"));
            assert!(
                screen.contains_rect(*rect) && clip.contains_rect(*rect),
                "{key}: {rect:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn uninstall_asks_with_the_data_choice() {
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, Settings::default(), Box::new(Fake(Running::Yes)));
        app.uninstall_confirm = Some((false, 3 << 29));
        let texts = draw(&ctx, &mut app);
        let choice = tr_args("uninstall-delete-data", &[("size", "1,5 GB".into())]);
        assert!(texts.contains(&choice), "{texts}");
        assert!(texts.contains(&tr("uninstall-confirm")));
    }

    #[test]
    fn lost_core_leaves_only_the_error() {
        let ctx = egui::Context::default();
        let lost = Running::Lost(tr("core-lost"));
        let mut app = App::new(&ctx, Settings::default(), Box::new(Fake(lost)));
        let texts = draw(&ctx, &mut app);
        assert!(texts.contains(&tr("core-lost")));
        assert!(texts.contains(&tr("core-restart")));
        assert!(!texts.contains(&tr("root-use")));
    }

    #[cfg(feature = "mcp")]
    #[test]
    fn connected_agents_are_shown_with_the_time() {
        let ctx = egui::Context::default();
        let mut agent = AgentClient::new("claude-ai", "1");
        agent.last_seen_at = 1_000;
        let mut texts = String::new();
        for agents in [Ok(vec![agent]), Ok(Vec::new()), Err("broken".to_owned())] {
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    show_agents(ui, &agents, 1_300, 0);
                });
            });
            output
                .shapes
                .iter()
                .for_each(|s| collect(&s.shape, &mut texts));
        }
        for expected in [
            "Claude",
            &tr_args("ago-minutes", &[("count", 5.into())]),
            &tr("agents-empty"),
            "broken",
        ] {
            assert!(texts.contains(expected), "{expected} is missing in {texts}");
        }
    }

    fn app_with_root(root: &Path) -> (egui::Context, App) {
        let ctx = egui::Context::default();
        let settings = Settings {
            root_dir: Some(root.to_path_buf()),
            ..Settings::default()
        };
        let app = App::new(&ctx, settings, Box::new(Fake(Running::Yes)));
        (ctx, app)
    }

    struct Asking(std::cell::RefCell<Vec<crate::domain_requests::Decision>>);

    impl Backend for Asking {
        fn update_status(&self) -> UpdateStatus {
            UpdateStatus::default()
        }
        fn install_update(&self) {}
        fn repair_app(&self) {}
        fn settings_changed(&self, _: &Settings) {}
        fn closing(&self, _: &mut Settings) -> bool {
            false
        }
        fn running(&self) -> Running {
            Running::Yes
        }
        fn domain_requests(&self) -> Vec<crate::domain_requests::View> {
            let permission = crate::domains::Permission::https("registry.npmjs.org").unwrap();
            vec![crate::domain_requests::View {
                folder: Path::new("/root/web").to_owned(),
                permission,
                reason: "npm install needs packages".to_owned(),
            }]
        }
        fn decide_domain(&self, decision: crate::domain_requests::Decision) {
            self.0.borrow_mut().push(decision);
        }
    }

    #[test]
    fn request_of_an_agent_shows_its_words_risks_and_the_set() {
        let home = tempfile::tempdir().unwrap();
        let ctx = egui::Context::default();
        let settings = Settings {
            root_dir: Some(home.path().to_path_buf()),
            ..Settings::default()
        };
        let backend = Box::new(Asking(Default::default()));
        let mut app = App::new(&ctx, settings, backend);
        let texts = draw(&ctx, &mut app);
        for key in [
            tr("request-title"),
            tr("request-allow"),
            tr("request-deny"),
            tr("request-risk-data"),
            tr("request-risk-uploads"),
            "npm install needs packages".to_owned(),
            "registry.npmjs.org".to_owned(),
            "web".to_owned(),
        ] {
            assert!(texts.contains(&key), "{key} is missing in {texts}");
        }
    }

    /// A command of an agent runs in the background.
    #[cfg(feature = "mcp")]
    struct Serving(std::rc::Rc<std::cell::Cell<bool>>);

    #[cfg(feature = "mcp")]
    impl Backend for Serving {
        fn update_status(&self) -> UpdateStatus {
            UpdateStatus::default()
        }
        fn install_update(&self) {}
        fn repair_app(&self) {}
        fn settings_changed(&self, _: &Settings) {}
        fn closing(&self, _: &mut Settings) -> bool {
            false
        }
        fn running(&self) -> Running {
            Running::Yes
        }
        fn quit_app(&self) {
            self.0.set(true);
        }
        fn activity(&self) -> crate::activity::Snapshot {
            let folder = PathBuf::from("/root/web");
            let running = std::slice::from_ref(&folder);
            let linux = crate::activity::LinuxState::Running;
            crate::activity::snapshot(Default::default(), linux, running, running, 1)
        }
    }

    /// U-34: Ukončit asks before the server of an agent ends.
    #[cfg(feature = "mcp")]
    #[test]
    fn quit_asks_while_a_background_command_runs() {
        let ctx = egui::Context::default();
        let quit = std::rc::Rc::new(std::cell::Cell::new(false));
        let backend = Box::new(Serving(quit.clone()));
        let mut app = App::new(&ctx, Settings::default(), backend);
        app.quit_clicked();
        let texts = draw(&ctx, &mut app);
        assert!(texts.contains(&tr("quit-title")), "{texts}");
        assert!(!quit.get());
    }

    /// Spec macos.md §Odinstalace: the dialog warns of running commands.
    #[cfg(all(unix, feature = "mcp"))]
    #[test]
    fn uninstall_warns_of_running_commands() {
        let ctx = egui::Context::default();
        let warning = tr("uninstall-commands-run");
        let mut app = App::new(&ctx, Settings::default(), Box::new(Fake(Running::Yes)));
        app.uninstall_confirm = Some((false, 0));
        assert!(!draw(&ctx, &mut app).contains(&warning));
        let backend = Box::new(Serving(Default::default()));
        let mut app = App::new(&ctx, Settings::default(), backend);
        app.uninstall_confirm = Some((false, 0));
        assert!(draw(&ctx, &mut app).contains(&warning));
    }

    #[test]
    fn subfolders_are_shown_before_the_folder_is_confirmed() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir(home.path().join("muj-web")).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, Settings::default(), Box::new(Fake(Running::Yes)));
        app.choice = Some(RootChoice::new(home.path().into(), &[]));
        let texts = draw(&ctx, &mut app);
        assert!(texts.contains("muj-web") && texts.contains(&tr("root-becomes-projects")));
        assert_eq!(app.settings.root_dir, None);
    }

    #[test]
    fn projects_are_listed_with_their_count() {
        let home = tempfile::tempdir().unwrap();
        let (ctx, mut app) = app_with_root(home.path());
        assert!(draw(&ctx, &mut app).contains(&tr("projects-empty")));
        std::fs::create_dir(home.path().join("web")).unwrap();
        app.projects = None;
        let texts = draw(&ctx, &mut app);
        assert!(texts.contains("web") && texts.contains("(1)"), "{texts}");
    }

    /// A server proposed by an agent is among the requests of the main
    /// window (ui.md §Hlavní okno).
    #[test]
    fn waiting_remote_server_is_among_the_requests() {
        let home = tempfile::tempdir().unwrap();
        let (ctx, mut app) = app_with_root(home.path());
        std::fs::create_dir(home.path().join("web")).unwrap();
        app.projects = None;
        draw(&ctx, &mut app);
        app.projects.as_mut().unwrap().remote_pending =
            vec![(home.path().join("web"), "ftp".into())];
        let texts = draw(&ctx, &mut app);
        let request = tr_args(
            "remote-request",
            &[("project", "web".into()), ("server", "ftp".into())],
        );
        assert!(texts.contains(&request), "{texts}");
    }

    #[test]
    fn changing_the_root_can_be_cancelled() {
        let home = tempfile::tempdir().unwrap();
        let (ctx, mut app) = app_with_root(home.path());
        assert!(draw(&ctx, &mut app).contains(&tr("root-change")));
        app.choice = Some(RootChoice::new(home.path().join("new"), &[]));
        let texts = draw(&ctx, &mut app);
        for key in [tr("root-cancel"), tr("root-change-note")] {
            assert!(texts.contains(&key), "{key} is missing in {texts}");
        }
        assert_eq!(app.settings.root_dir.as_deref(), Some(home.path()));
    }

    #[test]
    fn missing_root_offers_retry_and_another_folder() {
        let home = tempfile::tempdir().unwrap();
        let (ctx, mut app) = app_with_root(&home.path().join("gone"));
        let texts = draw(&ctx, &mut app);
        for key in [tr("root-lost"), tr("root-retry"), tr("root-choose")] {
            assert!(texts.contains(&key), "{key} is missing in {texts}");
        }
    }

    /// Draws the app and clicks the middle of the shown `text`.
    #[cfg(feature = "mcp")]
    fn click(ctx: &egui::Context, app: &mut App, text: &str) {
        fn find(shape: &egui::Shape, text: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.text() == text => {
                    Some(t.visual_bounding_rect().center())
                }
                egui::Shape::Vec(all) => all.iter().find_map(|s| find(s, text)),
                _ => None,
            }
        }
        let input = |events| egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(MIN_WINDOW_SIZE[0], MIN_WINDOW_SIZE[1]),
            )),
            events,
            ..Default::default()
        };
        // Some texts wait for work in another thread (the system name, U-47).
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let at = loop {
            let output = ctx.run(input(vec![]), |ctx| app.show(ctx));
            if let Some(at) = output.shapes.iter().find_map(|s| find(&s.shape, text)) {
                break at;
            }
            assert!(std::time::Instant::now() < deadline, "{text} is not shown");
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for event in [egui::Event::PointerMoved(at), button(true), button(false)] {
            let _ = ctx.run(input(vec![event]), |ctx| app.show(ctx));
        }
    }

    /// The core waits for the welcome screen.
    #[cfg(feature = "mcp")]
    #[derive(Clone, Default)]
    struct Welcoming(std::rc::Rc<std::cell::RefCell<usize>>);

    #[cfg(feature = "mcp")]
    impl Backend for Welcoming {
        fn update_status(&self) -> UpdateStatus {
            UpdateStatus::default()
        }
        fn install_update(&self) {}
        fn repair_app(&self) {}
        fn settings_changed(&self, _: &Settings) {}
        fn closing(&self, _: &mut Settings) -> bool {
            false
        }
        fn running(&self) -> Running {
            Running::Yes
        }
        fn setup_finished(&self) -> bool {
            false
        }
        fn accept_license(&self) {
            *self.0.borrow_mut() += 1;
        }
    }

    #[cfg(feature = "mcp")]
    #[test]
    fn welcome_shows_the_licence_and_continues() {
        // ui.md criterion 7: no choice of an account, the licence as it is.
        let ctx = egui::Context::default();
        let backend = Welcoming::default();
        let mut app = App::new(&ctx, Settings::default(), Box::new(backend.clone()));
        app.license_file = Path::new(env!("CARGO_MANIFEST_DIR")).join("LICENSE");
        let exact = std::fs::read_to_string(&app.license_file).unwrap();
        assert!(draw(&ctx, &mut app).contains(&tr("welcome-license")));
        click(&ctx, &mut app, &tr("welcome-license-show"));
        assert!(draw(&ctx, &mut app).contains(&exact));
        click(&ctx, &mut app, &tr("close"));
        assert!(app.license.is_none() && !app.welcome_done);
        assert_eq!(*backend.0.borrow(), 0);
        click(&ctx, &mut app, &tr("welcome-continue"));
        assert_eq!(*backend.0.borrow(), 1);
        assert!(app.welcome_done);
    }

    #[cfg(feature = "mcp")]
    #[test]
    fn missing_licence_is_an_error_with_advice() {
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, Settings::default(), Box::new(Welcoming::default()));
        app.license_file = PathBuf::from("no-such-folder/LICENSE");
        click(&ctx, &mut app, &tr("welcome-license-show"));
        assert!(draw(&ctx, &mut app).contains(&tr("welcome-license-failed")));
    }
}
