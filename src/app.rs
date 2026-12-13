//! The window (eframe/egui): draws the state, logic is in plain modules.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui;

#[cfg(feature = "mcp")]
use crate::agents::{self, AgentClient};
use crate::backend::{Backend, Running};
use crate::changelog::{self, Entry};
use crate::i18n::{self, tr, tr_args};
use crate::list_count::counted_title;
use crate::root_choice::{self, RootChoice};
use crate::root_dir::RootProblem;
use crate::settings::{self, Settings, Theme};

/// How often the list of projects is read again.
const REFRESH: Duration = Duration::from_secs(2);

struct Projects {
    read_at: Instant,
    names: Result<Vec<String>, RootProblem>,
    #[cfg(feature = "mcp")]
    agents: Result<Vec<AgentClient>, String>,
    /// Allowed projects with their folders (`mcp/R22`).
    grants: Result<Vec<(crate::project_access::ProjectGrant, Option<PathBuf>)>, String>,
    /// Last known sizes in Linux (`sandbox/R13`).
    sizes: Option<crate::linux_sizes::Sizes>,
}

/// What the core saved about Zastavit práci; it may not have saved it yet.
fn load_stopped() -> Option<crate::project_access::WorkStopped> {
    let state = crate::store::State::load(&crate::store::state_path().ok()?).ok()?;
    state.work_stopped
}

/// Grants of agents with the folders of their projects, from the state the
/// core writes.
fn load_grants() -> Result<Vec<(crate::project_access::ProjectGrant, Option<PathBuf>)>, String> {
    let state = crate::store::State::load(&crate::store::state_path()?)?;
    let now = crate::project_access::now();
    Ok(state
        .project_grants
        .iter()
        .filter(|g| g.is_valid(now))
        .map(|g| {
            (
                g.clone(),
                state.folder_of(&g.project_id).map(Path::to_owned),
            )
        })
        .collect())
}

/// Size the window opens with (spec ui.md §Dialogy a vzhled, `ui/R15`).
pub const WINDOW_SIZE: [f32; 2] = [900.0, 640.0];
/// The window never gets smaller (`ui/R15`), unless the screen is.
pub const MIN_WINDOW_SIZE: [f32; 2] = [800.0, 600.0];
/// The smallest window of the template, also on a small screen.
pub const TEMPLATE_MIN_WINDOW_SIZE: [f32; 2] = [480.0, 360.0];
/// Width of the content of a dialog.
const DIALOG_WIDTH: f32 = 360.0;

/// Modal dialog inside the window (template SPEC.md §Dialogy): dims and
/// blocks the rest of the window, scrolls when its content is taller than
/// the window. Returns `false` when the user closed it (button, Esc, click
/// outside).
pub fn dialog(ctx: &egui::Context, id: &str, title: &str, add: impl FnOnce(&mut egui::Ui)) -> bool {
    let mut close = false;
    let max_height = ctx.screen_rect().height() * 0.8;
    let response = egui::Modal::new(egui::Id::new(id)).show(ctx, |ui| {
        ui.set_width(DIALOG_WIDTH);
        ui.heading(title);
        ui.separator();
        egui::ScrollArea::vertical()
            .max_height(max_height - 80.0)
            .show(ui, add);
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = ui.button(tr("close")).clicked();
        });
    });
    !(close || response.should_close())
}

pub struct App {
    /// Folders the root directory must not touch.
    app_dirs: Vec<PathBuf>,
    /// The folder being chosen; `None` when one is set and available.
    choice: Option<RootChoice>,
    projects: Option<Projects>,
    about_open: bool,
    /// What Zastavit práci interrupted, read once from the state.
    stopped_details: Option<Option<crate::project_access::WorkStopped>>,
    /// The text for an AI about a blocked part is in the clipboard.
    blocked_copied: bool,
    missing_dialog: crate::missing_dialog::MissingDialog,
    /// The window is fitted to a small screen (`fit_screen`).
    screen_fitted: bool,
    banner: Option<egui::TextureHandle>,
    settings_open: bool,
    changelog: Vec<Entry>,
    settings: Settings,
    error: Option<String>,
    backend: Box<dyn Backend>,
    detail: Option<crate::project_detail::ProjectDetail>,
    /// Start after sign-in; read from the registry when the window opens.
    #[cfg(core_process)]
    autostart: bool,
    /// Uninstall from Settings (Linux and macOS): offered only when the app is
    /// installed in the usual place; `Some` while the confirmation is open,
    /// with the "delete data" choice.
    #[cfg(unix)]
    installed: bool,
    #[cfg(unix)]
    uninstall_confirm: Option<bool>,
}

impl App {
    pub fn new(ctx: &egui::Context, settings: Settings, backend: Box<dyn Backend>) -> Self {
        // The system does not say: light.
        ctx.options_mut(|options| options.fallback_theme = egui::Theme::Light);
        crate::style::apply(ctx);
        ctx.set_theme(theme_preference(settings.theme));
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
            stopped_details: None,
            blocked_copied: false,
            missing_dialog: Default::default(),
            screen_fitted: false,
            banner: None,
            settings_open: false,
            changelog: changelog::entries(),
            settings,
            error,
            backend,
            detail: None,
            #[cfg(core_process)]
            autostart,
            #[cfg(unix)]
            installed: crate::installation::program_dir().is_some(),
            #[cfg(unix)]
            uninstall_confirm: None,
        }
    }

    /// Confirmation of the uninstall; the work runs in a new process of the
    /// app (`--uninstall`), which first stops this one.
    #[cfg(unix)]
    fn uninstall_window(&mut self, ctx: &egui::Context) {
        let Some(mut delete_data) = self.uninstall_confirm else {
            return;
        };
        let (mut confirmed, mut cancelled) = (false, false);
        let title = tr_args("uninstall-title", &[("app", crate::APP_NAME.into())]);
        // Over the Settings dialog: the topmost modal gets the input.
        let open = dialog(ctx, "uninstall", &title, |ui| {
            ui.label(tr("uninstall-text"));
            ui.checkbox(&mut delete_data, tr("uninstall-delete-data"));
            ui.horizontal(|ui| {
                confirmed = ui.button(tr("uninstall-confirm")).clicked();
                cancelled = ui.button(tr("uninstall-cancel")).clicked();
            });
        });
        self.uninstall_confirm = (open && !cancelled).then_some(delete_data);
        if !confirmed {
            return;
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
            for entry in changelog {
                ui.label(format!("{}: {}", entry.kind.label(), entry.title));
                ui.label(entry.text.as_str());
                ui.add_space(6.0);
            }
        });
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
                    let chosen = &mut self.settings.language;
                    ui.radio_value(chosen, None, tr("language-system"));
                    for code in i18n::languages() {
                        ui.radio_value(chosen, Some(code.to_owned()), i18n::language_name(code));
                    }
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
            #[cfg(unix)]
            if self.installed && ui.button(tr("settings-uninstall")).clicked() {
                self.uninstall_confirm = Some(false);
            }
        });
        // While uninstall asks, Esc or a click outside belongs to it.
        #[cfg(unix)]
        let open = open || self.uninstall_confirm.is_some();
        self.settings_open = open;
        if self.settings != before {
            i18n::apply(self.settings.language.as_deref());
            ctx.set_theme(theme_preference(self.settings.theme));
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
                            ui.spinner();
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
                    if ui.button(tr("close")).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                false
            }
        }
    }
}

/// Who has connected and when (`ui/R1`).
#[cfg(feature = "mcp")]
fn show_agents(ui: &mut egui::Ui, agents: &Result<Vec<AgentClient>, String>, now: u64) {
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
    ui.separator();
}

/// The agent's words, set apart from the app's texts; a long text scrolls
/// in a low box so that the buttons of the request stay in view.
fn agent_words(ui: &mut egui::Ui, id: impl std::hash::Hash, text: &str) {
    egui::Frame::NONE
        .fill(ui.visuals().extreme_bg_color)
        .inner_margin(6.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(("agent-words", id))
                .max_height(90.0)
                .show(ui, |ui| ui.label(egui::RichText::new(text).italics()));
        });
}

/// Allowed projects with Odebrat; returns the grant the user removed.
fn show_grants(
    ui: &mut egui::Ui,
    grants: &Result<Vec<(crate::project_access::ProjectGrant, Option<PathBuf>)>, String>,
) -> Option<String> {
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
            revoked = Some(grant.grant_id.clone());
        }
    }
    ui.separator();
    revoked
}

/// Opens the folder in the file manager.
fn open_folder(folder: &Path) -> std::io::Result<()> {
    let program = if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program)
        .arg(folder)
        .spawn()
        .map(|mut child| {
            // Explorer returns a nonzero code even on success; only reap it.
            std::thread::spawn(move || child.wait());
        })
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
    #[cfg(windows)]
    fn pick_folder(&mut self) {
        let mut dialog = rfd::FileDialog::new().set_title(tr("root-choose"));
        if let Some(home) = directories::UserDirs::new() {
            dialog = dialog.set_directory(home.home_dir());
        }
        if let Some(folder) = dialog.pick_folder() {
            self.choice = Some(RootChoice::new(folder, &self.app_dirs));
        }
    }

    /// Linux is only for development: offers the default folder again.
    #[cfg(not(windows))]
    fn pick_folder(&mut self) {
        self.choice = root_choice::default_folder().map(|f| RootChoice::new(f, &self.app_dirs));
    }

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
            if ui.button(tr("root-choose")).clicked() {
                self.pick_folder();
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

    fn stop_bar(&mut self, ui: &mut egui::Ui) {
        if !self.backend.work_stopped() {
            let red = crate::style::stop_fill(ui.visuals());
            let button = egui::Button::new(
                egui::RichText::new(tr("stop-work"))
                    .color(egui::Color32::WHITE)
                    .strong(),
            )
            .fill(red);
            if ui.add(button).clicked() {
                self.backend.stop_work();
                self.stopped_details = None;
            }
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
                    ui.label(tr_args(
                        "work-stopped-command",
                        &[
                            ("project", item.project.as_str().into()),
                            ("command", item.command.as_str().into()),
                            ("minutes", (item.ran_seconds / 60).into()),
                        ],
                    ));
                }
            }
            if ui.button(tr("resume-work")).clicked() {
                self.backend.resume_work();
                self.stopped_details = None;
            }
        });
    }

    /// Requests of agents for a project, at the top
    /// (features/mcp/project-access.md §Žádost o projekt).
    fn project_requests(&mut self, ui: &mut egui::Ui) {
        for request in self.backend.project_requests() {
            let project = request.folder.file_name().unwrap_or_default();
            let mut allow = None;
            egui::Frame::group(ui.style()).show(ui, |ui| {
                let client = request.client.as_str();
                let name = project.to_string_lossy().into_owned();
                let title = if request.create {
                    tr_args(
                        "project-request-create",
                        &[("client", client.into()), ("project", name.into())],
                    )
                } else {
                    tr_args(
                        "project-request-open",
                        &[("client", client.into()), ("project", name.into())],
                    )
                };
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
                Action::RevokeGrant(grant_id) => self.backend.revoke_grant(grant_id),
                Action::OpenFile(path) => {
                    if let Err(e) = open_folder(&path) {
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
            .is_none_or(|p| p.read_at.elapsed() >= REFRESH)
        {
            self.projects = Some(Projects {
                read_at: Instant::now(),
                names: root_choice::projects(root),
                #[cfg(feature = "mcp")]
                agents: agents::load(),
                grants: load_grants(),
                sizes: crate::linux_sizes::linux_data()
                    .and_then(|data| crate::linux_sizes::Sizes::load(&data)),
            });
        }
        ui.ctx().request_repaint_after(REFRESH);
        let Some(projects) = &self.projects else {
            return;
        };
        let (mut retry, mut choose, mut open) = (false, false, false);
        let mut opened = None;
        #[cfg(feature = "mcp")]
        show_agents(ui, &projects.agents, agents::now());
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
                    choose = ui.button(tr("root-choose")).clicked();
                });
            }
            Ok(names) => {
                ui.horizontal(|ui| {
                    open = ui.button(tr("root-open")).clicked();
                    choose = ui.button(tr("root-change")).clicked();
                });
                ui.separator();
                ui.heading(counted_title(&tr("projects"), Some(names.len())));
                if names.is_empty() {
                    ui.label(tr("projects-empty"));
                }
                for name in names {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        // The detail of the project opens by its name.
                        if ui.link(name).clicked() {
                            opened = Some(root.join(name));
                        }
                    });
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
            }
        }
        if let Some(grant_id) = revoked {
            self.backend.revoke_grant(grant_id);
            // Shown without it at once.
            self.projects = None;
        }
        if let Some(folder) = opened {
            self.open_detail(folder);
        }
        if retry {
            self.projects = None;
        }
        if choose {
            self.pick_folder();
        }
        if open && let Err(e) = open_folder(root) {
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
        self.fit_screen(ctx);
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            self.stop_bar(ui);
            // Requests stay above the scrolled content (`ui/R15`); many of
            // them scroll on their own.
            let requests = !self.backend.project_requests().is_empty()
                || !self.backend.domain_requests().is_empty();
            if requests && self.settings.root_dir.is_some() {
                self.project_requests(ui);
                self.domain_requests(ui);
            }
            self.blocked_bar(ui);
            ui.horizontal(|ui| {
                if ui.button(tr("settings")).clicked() {
                    self.settings_open = true;
                }
                if ui.button(tr("about")).clicked() {
                    self.about_open = true;
                }
                // The desktop may not show the icon with its "Ukončit".
                #[cfg(all(core_process, target_os = "linux"))]
                if ui.button(tr("window-quit")).clicked() {
                    self.backend.quit_app();
                }
            });
            self.update_bar(ui);
            if let Some(e) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, e);
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| match self.settings.root_dir.clone() {
                Some(root) if self.choice.is_none() => self.main_content(ui, &root),
                _ => self.root_content(ui),
            });
        });
        self.settings_window(ctx);
        self.about_window(ctx);
        if let Some(choice) = self.missing_dialog.show(ctx, &self.backend.missing()) {
            self.backend.resolve_missing(choice);
            self.projects = None;
        }
        #[cfg(unix)]
        self.uninstall_window(ctx);
    }
}

/// The logo banner of the About window, decoded from `assets/banner.png`.
fn banner_image() -> egui::ColorImage {
    let decoder = png::Decoder::new(std::io::Cursor::new(include_bytes!("../assets/banner.png")));
    let mut reader = decoder
        .read_info()
        .expect("assets/banner.png is checked by a test");
    let mut buf = vec![0; reader.output_buffer_size().expect("banner fits in memory")];
    let info = reader
        .next_frame(&mut buf)
        .expect("assets/banner.png is checked by a test");
    assert_eq!(info.color_type, png::ColorType::Rgba, "banner must be RGBA");
    buf.truncate(info.buffer_size());
    egui::ColorImage::from_rgba_unmultiplied([info.width as usize, info.height as usize], &buf)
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
        let _ = ctx.run(input(vec![escape]), |ctx| app.show(ctx));
        assert!(!app.settings_open);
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
        app.uninstall_confirm = Some(false);
        let texts = draw(&ctx, &mut app);
        assert!(texts.contains(&tr("uninstall-delete-data")), "{texts}");
        assert!(texts.contains(&tr("uninstall-confirm")));
    }

    #[test]
    fn lost_core_leaves_only_the_error() {
        let ctx = egui::Context::default();
        let lost = Running::Lost(tr("core-lost"));
        let mut app = App::new(&ctx, Settings::default(), Box::new(Fake(lost)));
        let texts = draw(&ctx, &mut app);
        assert!(texts.contains(&tr("core-lost")));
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
                egui::CentralPanel::default().show(ctx, |ui| show_agents(ui, &agents, 1_300));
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
}
