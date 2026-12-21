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
    /// Last known sizes in Linux (`sandbox/R13`).
    sizes: Option<crate::linux_sizes::Sizes>,
    /// Folders of projects whose settings of a template wait for the user
    /// (`templates/R6`, U-67).
    template_pending: Vec<PathBuf>,
}

/// Projects with settings of a template waiting for the user.
fn load_template_pending() -> Vec<PathBuf> {
    #[cfg(feature = "mcp")]
    if let Some(state) = crate::store::state_path()
        .ok()
        .and_then(|p| crate::store::State::load(&p).ok())
    {
        return state
            .projects
            .iter()
            .filter(|p| {
                p.template
                    .as_ref()
                    .is_some_and(|t| t.settings_pending.is_some())
            })
            .map(|p| p.path.clone())
            .collect();
    }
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

/// Common frame of both kinds of dialog; `footer` draws the buttons right to
/// left. Returns `true` when dismissed by Esc or a click outside.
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
    let response = egui::Modal::new(egui::Id::new(id)).show(ctx, |ui| {
        ui.set_width(width);
        ui.heading(title);
        ui.separator();
        scroll_area(ctx)
            .max_height(max_height - 80.0)
            // Full size at once: otherwise the area takes the height of the
            // dialog in the last frame and grows frame by frame.
            .min_scrolled_height(max_height - 80.0)
            .show(ui, add);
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
    logs: crate::logs_ui::LogsPanel,
    /// The folder of projects of a restored backup, offered (`backup/R5`).
    root_offer: Option<PathBuf>,
    /// Zkontrolovat, že vše funguje (`ui/R5`).
    diagnostics_open: bool,
    diagnostics_copied: bool,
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
    changelog: Vec<Entry>,
    settings: Settings,
    error: Option<String>,
    /// When the window first showed Pokračovat.
    stopped_since: Option<Instant>,
    /// The system for the text for an AI, found out once on its own thread:
    /// Windows starts a program for it (U-47).
    #[cfg(feature = "mcp")]
    system: std::sync::Arc<std::sync::OnceLock<String>>,
    backend: Box<dyn Backend>,
    detail: Option<crate::project_detail::ProjectDetail>,
    /// Šablony projektů (`templates/R1`, `templates/R2`).
    #[cfg(feature = "mcp")]
    templates: crate::templates_ui::TemplatesPanel,
    /// The welcome screen was passed (`ui/R11`).
    welcome_done: bool,
    /// Chci samostatný účet was pressed.
    welcome_separate: bool,
    /// What is marked there; Pokračovat carries it out.
    #[cfg(feature = "mcp")]
    welcome_choice: Option<crate::store::AccountChoice>,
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
        // The system does not say: light.
        ctx.options_mut(|options| options.fallback_theme = egui::Theme::Light);
        crate::style::apply(ctx);
        ctx.set_theme(theme_preference(settings.theme));
        ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(system_theme(
            settings.theme,
        )));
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
            logs: Default::default(),
            root_offer: None,
            diagnostics_open: false,
            diagnostics_copied: false,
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
            changelog: changelog::entries(),
            settings,
            error,
            stopped_since: None,
            #[cfg(feature = "mcp")]
            system: Default::default(),
            backend,
            detail: None,
            #[cfg(feature = "mcp")]
            templates: Default::default(),
            welcome_done: false,
            welcome_separate: false,
            #[cfg(feature = "mcp")]
            welcome_choice: None,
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
                if snapshot.commands_run() {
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
        let choice = confirm_dialog(ctx, "confirm-end", &title, &actions, |ui| {
            ui.label(text);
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

    /// Úvodní obrazovka: this account, or a separate one (`ui/R11`).
    #[cfg(feature = "mcp")]
    fn welcome(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr("welcome-title"));
        ui.label(tr("welcome-text"));
        ui.add_space(8.0);
        if !self.welcome_separate {
            use crate::store::AccountChoice;
            let chosen = &mut self.welcome_choice;
            for (choice, text) in [
                (AccountChoice::ThisAccount, tr("welcome-this-account")),
                (AccountChoice::Separate, tr("welcome-separate")),
            ] {
                ui.radio_value(chosen, Some(choice), text);
            }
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
            let button = egui::Button::new(tr("welcome-continue"));
            if ui
                .add_enabled(self.welcome_choice.is_some(), button)
                .clicked()
            {
                if self.welcome_choice == Some(AccountChoice::Separate) {
                    self.welcome_separate = true;
                    let (system, ctx) = (self.system.clone(), ui.ctx().clone());
                    std::thread::spawn(move || {
                        system.get_or_init(crate::computer::system_name);
                        ctx.request_repaint();
                    });
                } else {
                    self.backend.account_choice(AccountChoice::ThisAccount);
                    self.welcome_done = true;
                }
            }
            return;
        }
        ui.label(tr("welcome-separate-text"));
        let Some(system) = self.system.get() else {
            busy(ui);
            return;
        };
        let text = welcome_ai_text(system);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.monospace(&text);
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("welcome-copy")).clicked() {
                ui.ctx().copy_text(text.clone());
            }
            if ui.button(tr("welcome-uninstall")).clicked()
                && let Err(e) = start_uninstall()
            {
                self.error = Some(e);
            }
            if ui.button(tr("welcome-back")).clicked() {
                self.welcome_separate = false;
            }
        });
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
        let advanced = self.settings.ui_mode == crate::settings::UiMode::Advanced;
        let backend = &self.backend;
        let copied = &mut self.diagnostics_copied;
        let mut close = false;
        let skipped = report
            .results
            .iter()
            .filter(|(_, o)| {
                !matches!(
                    o,
                    crate::diagnostics::Outcome::Ok | crate::diagnostics::Outcome::Running
                )
            })
            .count();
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
                            Some(Outcome::Skipped(why)) => {
                                ui.weak(why);
                            }
                            Some(Outcome::Failed(f)) => {
                                ui.colored_label(ui.visuals().error_fg_color, &f.advice);
                            }
                        }
                    });
                    if let Some(Outcome::Failed(f)) = outcome
                        && advanced
                    {
                        ui.monospace(&f.detail);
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
        if dismissed || close {
            self.diagnostics_open = false;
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
            ui.horizontal(|ui| {
                ui.label(tr("settings-ui-mode"));
                for mode in crate::settings::UiMode::ALL {
                    ui.radio_value(&mut self.settings.ui_mode, mode, mode.label());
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
            #[cfg(core_process)]
            if ui
                .checkbox(&mut self.autostart, tr("settings-autostart"))
                .changed()
                && let Err(e) = crate::autostart::system::set(self.autostart)
            {
                self.autostart = !self.autostart;
                self.error = Some(e);
            }
            #[cfg(target_os = "macos")]
            self.vault_section(ui);
            #[cfg(unix)]
            if self.installed && ui.button(tr("settings-uninstall")).clicked() {
                self.uninstall_confirm = Some((false, crate::installation::user_data_size()));
            }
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

fn theme_preference(theme: Theme) -> egui::ThemePreference {
    match theme {
        Theme::System => egui::ThemePreference::System,
        Theme::Light => egui::ThemePreference::Light,
        Theme::Dark => egui::ThemePreference::Dark,
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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
                // The second step of the first start (`ui/R7`).
                #[cfg(feature = "mcp")]
                if before.is_none() {
                    self.agent_setup.open();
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
                // A project from a template: its settings at once (U-67).
                if allow && request.create && request.template.is_some() {
                    self.open_detail(request.folder.clone());
                    if let Some(detail) = &mut self.detail {
                        detail.at_template_settings = true;
                    }
                }
            }
            ui.add_space(8.0);
        }
    }

    /// Settings of a template waiting among the requests (`templates/R6`,
    /// U-67): Zobrazit opens the detail at them.
    fn template_settings_requests(&mut self, ui: &mut egui::Ui) {
        let Some(projects) = &self.projects else {
            return;
        };
        let mut shown = None;
        for folder in &projects.template_pending {
            let name = folder.file_name().unwrap_or_default();
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr_args(
                        "template-settings-request",
                        &[("project", name.to_string_lossy().into_owned().into())],
                    ));
                    if ui.button(tr("template-settings-show")).clicked() {
                        shown = Some(folder.clone());
                    }
                });
            });
        }
        if let Some(folder) = shown {
            self.open_detail(folder);
            if let Some(detail) = &mut self.detail {
                detail.at_template_settings = true;
            }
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
            for key in [
                "update_check",
                "theme",
                "language",
                "ui_mode",
                "vm_memory_mb",
            ] {
                if let Some(v) = value.get(key) {
                    current[key] = v.clone();
                }
            }
            if let Ok(settings) = serde_json::from_value::<Settings>(current) {
                self.settings = settings;
                self.save_settings();
            }
        }
        if let Some(root) = self.github.restore.root_offer.take()
            && self.settings.root_dir.as_ref() != Some(&root)
        {
            self.root_offer = Some(root);
        }
    }

    /// Složka projektů ze zálohy: použít, nebo ponechat současnou.
    fn root_offer_dialog(&mut self, ctx: &egui::Context) {
        let Some(root) = self.root_offer.clone() else {
            return;
        };
        let buttons = [Action {
            text: tr("restore-root-use"),
            danger: false,
        }];
        let choice = confirm_dialog(
            ctx,
            "restore-root",
            &tr("restore-root-title"),
            &buttons,
            |ui| {
                ui.label(tr_args(
                    "restore-root-text",
                    &[("folder", root.display().to_string().into())],
                ));
            },
        );
        match choice {
            Some(Choice::Action(0)) => {
                self.settings.root_dir = Some(root);
                self.save_settings();
                self.root_offer = None;
            }
            Some(_) => self.root_offer = None,
            None => {}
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
        for action in detail.show(ui, self.backend.as_ref(), self.settings.ui_mode) {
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
                Action::Template(action) => self.backend.template(action),
                Action::ProjectOp(delete) => {
                    self.backend.project_op(folder.clone(), delete);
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
            self.projects = Some(Projects {
                read: Reading::now(),
                names: root_choice::projects(root),
                #[cfg(feature = "mcp")]
                agents: agents::load(),
                grants: load_grants(),
                template_pending: load_template_pending(),
                sizes: crate::linux_sizes::linux_data()
                    .and_then(|data| crate::linux_sizes::Sizes::load(&data)),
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
                        if projects.template_pending.contains(&root.join(name)) {
                            ui.colored_label(
                                ui.visuals().warn_fg_color,
                                tr("template-settings-waiting"),
                            );
                        }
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
                if let Some(sizes) = &projects.sizes {
                    ui.label(tr_args(
                        "linux-disk-size",
                        &[
                            ("size", crate::linux_sizes::text(sizes.disk).into()),
                            (
                                "when",
                                crate::project_access::ago(sizes.at, crate::project_access::now())
                                    .into(),
                            ),
                        ],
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
        let root = self.settings.root_dir.iter().cloned();
        let detail = self.detail.iter().map(|d| d.folder.clone());
        crate::window_watch::show(root.chain(detail).collect());
        #[cfg(feature = "mcp")]
        let sooner =
            crate::activity::next_change(&self.backend.activity(), crate::project_access::now());
        #[cfg(not(feature = "mcp"))]
        let sooner = None;
        crate::window_watch::draw_again(ctx, sooner);
        self.fit_screen(ctx);
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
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
            let requests = !self.backend.project_requests().is_empty()
                || !self.backend.domain_requests().is_empty()
                || !self.backend.backup_requests().is_empty();
            self.template_settings_requests(ui);
            if requests && self.settings.root_dir.is_some() {
                self.project_requests(ui);
                self.domain_requests(ui);
                self.backup_requests(ui);
            }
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
        self.root_offer_dialog(ctx);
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

/// Text for an AI: a separate account without admin rights and the
/// installation with `--separate-account` (`ui/R11`).
#[cfg(feature = "mcp")]
fn welcome_ai_text(system: &str) -> String {
    let command = if cfg!(windows) {
        format!(
            "& ([scriptblock]::Create((irm {}/install.ps1))) -SeparateAccount",
            crate::update::UPDATE_URL
        )
    } else {
        format!(
            "curl -fsSL {}/install.sh | sh -s -- --separate-account",
            crate::update::UPDATE_URL
        )
    };
    let where_to_run = if cfg!(windows) {
        tr("welcome-in-powershell")
    } else {
        tr("welcome-in-terminal")
    };
    tr_args(
        "welcome-ai-text",
        &[
            ("system", system.into()),
            ("where", where_to_run.into()),
            ("command", command.into()),
        ],
    )
}

/// Odebrat BoxMyBot z tohoto účtu (`platform/R13`).
#[cfg(feature = "mcp")]
fn start_uninstall() -> Result<(), String> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let uninstaller = exe.with_file_name("uninstall.exe");
        std::process::Command::new(uninstaller)
            .spawn()
            .map(drop)
            .map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        // Its own process stops the app first and shows what was left.
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        std::process::Command::new(exe)
            .arg("--uninstall")
            .spawn()
            .map(drop)
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {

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
    struct LongRequest;

    impl Backend for LongRequest {
        fn update_status(&self) -> UpdateStatus {
            UpdateStatus::default()
        }
        fn install_update(&self) {}
        fn settings_changed(&self, _: &Settings) {}
        fn closing(&self, _: &mut Settings) -> bool {
            false
        }
        fn running(&self) -> Running {
            Running::Yes
        }
        fn project_requests(&self) -> Vec<crate::project_requests::View> {
            vec![crate::project_requests::View {
                id: 1,
                client: "Claude".into(),
                folder: PathBuf::from(format!(
                    "/root/{}",
                    "velmi-dlouhy-nazev-projektu-".repeat(6)
                )),
                create: true,
                template: None,
                template_label: None,
                reason: "Potřebuji ".repeat(40),
            }]
        }
    }

    #[test]
    fn stop_and_request_buttons_are_whole_in_the_smallest_window() {
        let home = tempfile::tempdir().unwrap();
        let ctx = egui::Context::default();
        let settings = Settings {
            root_dir: Some(home.path().to_path_buf()),
            ..Settings::default()
        };
        let mut app = App::new(&ctx, settings, Box::new(LongRequest));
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

    /// Criterion 4a of templates.md (U-67): waiting settings of a template
    /// among the requests and on the row of the project.
    #[test]
    fn waiting_settings_of_a_template_are_shown() {
        let home = tempfile::tempdir().unwrap();
        let (ctx, mut app) = app_with_root(home.path());
        std::fs::create_dir(home.path().join("web")).unwrap();
        app.projects = None;
        let texts = draw(&ctx, &mut app);
        assert!(!texts.contains(&tr("template-settings-waiting")), "{texts}");
        app.projects.as_mut().unwrap().template_pending = vec![home.path().join("web")];
        let texts = draw(&ctx, &mut app);
        let request = tr_args("template-settings-request", &[("project", "web".into())]);
        for text in [
            request,
            tr("template-settings-waiting"),
            tr("template-settings-show"),
        ] {
            assert!(texts.contains(&text), "{text} is missing in {texts}");
        }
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

    #[cfg(feature = "mcp")]
    #[test]
    fn welcome_text_for_ai_has_the_system_and_the_command() {
        let text = welcome_ai_text("Ubuntu 26.04 LTS");
        assert!(
            text.contains("separate-account") || text.contains("SeparateAccount"),
            "{text}"
        );
        assert!(text.contains(crate::update::UPDATE_URL), "{text}");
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
    struct Welcoming(std::rc::Rc<std::cell::RefCell<Vec<crate::store::AccountChoice>>>);

    #[cfg(feature = "mcp")]
    impl Backend for Welcoming {
        fn update_status(&self) -> UpdateStatus {
            UpdateStatus::default()
        }
        fn install_update(&self) {}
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
        fn account_choice(&self, choice: crate::store::AccountChoice) {
            self.0.borrow_mut().push(choice);
        }
    }

    #[cfg(feature = "mcp")]
    #[test]
    fn welcome_needs_a_choice_and_shows_the_licence() {
        // ui.md criterion 7.
        use crate::store::AccountChoice;
        let ctx = egui::Context::default();
        let backend = Welcoming::default();
        let mut app = App::new(&ctx, Settings::default(), Box::new(backend.clone()));
        app.license_file = Path::new(env!("CARGO_MANIFEST_DIR")).join("LICENSE");
        let exact = std::fs::read_to_string(&app.license_file).unwrap();
        let next = tr("welcome-continue");
        click(&ctx, &mut app, &next);
        assert!(backend.0.borrow().is_empty() && !app.welcome_done && !app.welcome_separate);
        for (choice, label) in [
            (None, None),
            (Some(AccountChoice::Separate), Some(tr("welcome-separate"))),
            (
                Some(AccountChoice::ThisAccount),
                Some(tr("welcome-this-account")),
            ),
        ] {
            if let Some(label) = label {
                click(&ctx, &mut app, &label);
            }
            assert_eq!(app.welcome_choice, choice);
            assert!(draw(&ctx, &mut app).contains(&tr("welcome-license")));
            click(&ctx, &mut app, &tr("welcome-license-show"));
            assert!(draw(&ctx, &mut app).contains(&exact));
            click(&ctx, &mut app, &tr("close"));
            assert!(app.license.is_none());
            assert_eq!(app.welcome_choice, choice);
        }
        // The separate account only shows the text; Zpět keeps the choice.
        click(&ctx, &mut app, &tr("welcome-separate"));
        click(&ctx, &mut app, &next);
        assert!(app.welcome_separate && backend.0.borrow().is_empty());
        click(&ctx, &mut app, &tr("welcome-back"));
        assert_eq!(app.welcome_choice, Some(AccountChoice::Separate));
        click(&ctx, &mut app, &tr("welcome-this-account"));
        click(&ctx, &mut app, &next);
        assert_eq!(*backend.0.borrow(), [AccountChoice::ThisAccount]);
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
