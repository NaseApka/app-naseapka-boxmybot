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
}

pub struct App {
    /// Folders the root directory must not touch.
    app_dirs: Vec<PathBuf>,
    /// The folder being chosen; `None` when one is set and available.
    choice: Option<RootChoice>,
    projects: Option<Projects>,
    about_open: bool,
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
        egui::Window::new(tr_args(
            "uninstall-title",
            &[("app", crate::APP_NAME.into())],
        ))
        .id(egui::Id::new("uninstall"))
        .default_pos([40.0, 70.0])
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.label(tr("uninstall-text"));
            ui.checkbox(&mut delete_data, tr("uninstall-delete-data"));
            ui.horizontal(|ui| {
                confirmed = ui.button(tr("uninstall-confirm")).clicked();
                cancelled = ui.button(tr("uninstall-cancel")).clicked();
            });
        });
        self.uninstall_confirm = (!cancelled).then_some(delete_data);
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
        let mut open = self.about_open;
        egui::Window::new(tr("about"))
            .id(egui::Id::new("about"))
            // Below the top bar. Without a size egui first reserves 600x400,
            // which a small window pushes over the bar.
            .default_pos([40.0, 70.0])
            .default_size([300.0, 160.0])
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .show(ctx, |ui| {
                let banner = self.banner.get_or_insert_with(|| {
                    ctx.load_texture("banner", banner_image(), egui::TextureOptions::LINEAR)
                });
                let width = ui.available_width().min(200.0);
                let size = banner.size_vec2() * (width / banner.size_vec2().x);
                ui.add(egui::Image::new((banner.id(), size)).corner_radius(6.0));
                ui.heading(crate::DISPLAY_NAME);
                ui.label(tr_args(
                    "about-version",
                    &[("version", crate::VERSION.into())],
                ));
                ui.hyperlink_to(tr("about-author"), "https://naseapka.cz");
                ui.separator();
                ui.strong(tr("about-news"));
                if self.changelog.is_empty() {
                    ui.label(tr("about-no-news"));
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for entry in &self.changelog {
                        ui.label(format!("{}: {}", entry.kind.label(), entry.title));
                        ui.label(entry.text.as_str());
                        ui.add_space(6.0);
                    }
                });
            });
        self.about_open = open;
    }

    /// Choices of the user; every change applies and is saved at once. The
    /// app adds its own below.
    fn settings_window(&mut self, ctx: &egui::Context) {
        let mut open = self.settings_open;
        let before = self.settings.clone();
        egui::Window::new(tr("settings"))
            .id(egui::Id::new("settings"))
            .default_pos([20.0, 50.0])
            .default_size([300.0, 160.0])
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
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
                            ui.radio_value(
                                chosen,
                                Some(code.to_owned()),
                                i18n::language_name(code),
                            );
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
                ui.label(tr("request-reason"));
                // The agent's words, set apart from the app's texts.
                egui::Frame::NONE
                    .fill(ui.visuals().extreme_bg_color)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(&request.reason).italics())
                    });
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
                ui.horizontal(|ui| {
                    if ui.button(tr("request-allow")).clicked() {
                        choice = Some(Choice::Allow);
                    }
                    if ui.button(tr("request-deny")).clicked() {
                        choice = Some(Choice::Deny);
                    }
                });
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
                Action::OpenFile(path) => {
                    if let Err(e) = open_folder(&path) {
                        self.error = Some(e.to_string());
                    }
                }
            }
        }
    }

    fn main_content(&mut self, ui: &mut egui::Ui, root: &Path) {
        self.domain_requests(ui);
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
                    // The detail of the project opens by its name.
                    if ui.link(name).clicked() {
                        opened = Some(root.join(name));
                    }
                }
            }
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

    /// The whole content of the window; tests draw it without a display.
    fn show(&mut self, ctx: &egui::Context) {
        if !self.check_running(ctx) {
            return;
        }
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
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
        let _ = ctx.run(egui::RawInput::default(), |ctx| app.show(ctx));
        let output = ctx.run(egui::RawInput::default(), |ctx| app.show(ctx));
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
    fn windows_do_not_cover_the_top_bar() {
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, Settings::default(), Box::new(Fake(Running::Yes)));
        app.settings_open = true;
        app.about_open = true;
        // The size `main.rs` opens the window with.
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, [480.0, 320.0].into());
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| app.show(ctx));
        }
        for id in ["settings", "about"] {
            let rect = ctx.memory(|m| m.area_rect(egui::Id::new(id))).unwrap();
            assert!(rect.top() >= 40.0, "{id}: {rect:?}");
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
