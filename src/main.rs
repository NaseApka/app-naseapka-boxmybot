// Release builds on Windows run without a console window (SPEC.md §Build
// a výstupy); debug builds keep it for logs and panics.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use boxmybot::app::App;
use boxmybot::backend::Backend;
use boxmybot::cleanup;
use boxmybot::cli::{self, Action};
use boxmybot::events;
use boxmybot::i18n::{self, tr_args};
use boxmybot::settings::{self, Settings};
use eframe::egui;

/// The release binary has no console on Windows, so an error that stops the
/// app is shown in a dialog (spec ui.md §Chyby).
fn show_error(message: &str) {
    #[cfg(windows)]
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(boxmybot::DISPLAY_NAME)
        .set_description(message)
        .show();
    #[cfg(not(windows))]
    let _ = message;
}

/// Without a console a panic would leave no trace: the records get the place
/// in the code, never the text, which may contain anything (`logging/R2`).
fn log_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default(info);
        #[cfg(feature = "vm")]
        if let Some(place) = info.location() {
            use boxmybot::logbook::{Component, failure, finish};
            let thread = std::thread::current();
            failure(Component::App, "panicked", "app/panic")
                .place(place.file(), place.line())
                .id("thread", thread.name().unwrap_or("unnamed"))
                .log();
            if thread.name() != Some("logbook") {
                finish();
            }
        }
    }));
}

/// `abort()` in linked C code: addresses in the program, to be resolved with
/// the symbols of the same build (`doc/development.md`).
#[cfg(all(windows, feature = "vm"))]
fn log_abort(offsets: &str) {
    use boxmybot::logbook::{Component, failure, finish};
    failure(Component::App, "aborted", "app/native_abort")
        .offsets(offsets)
        .log();
    finish();
}

/// Connects the records to a process that is to be the core or the window;
/// the others give their result to whoever started them (spec
/// features/app/logging.md §Události ze šablony).
fn connect_logbook(action: &Action) {
    #[cfg(feature = "vm")]
    {
        use boxmybot::logbook::{self, Process};
        match action {
            Action::Run | Action::Background | Action::AfterUpdate => {
                logbook::connect(Process::Core);
            }
            Action::Window => logbook::connect(Process::Window),
            _ => {}
        }
    }
    #[cfg(not(feature = "vm"))]
    let _ = action;
}

/// The process has become the core or the window.
#[cfg(feature = "vm")]
fn note_start(process: boxmybot::logbook::Process) {
    use boxmybot::logbook::{self, Component, Process};
    let previous_crash = match (process, logbook::folder()) {
        (Process::Core, Ok(folder)) => boxmybot::health::previous_crash(&folder),
        _ => None,
    };
    let (component, event) = match process {
        Process::Core => (Component::App, "core_started"),
        Process::Window => (Component::Window, "window_started"),
    };
    let cpus = std::thread::available_parallelism().map_or(0, |n| n.get());
    logbook::event(component, event)
        .version("app_version", boxmybot::VERSION)
        .version("system", std::env::consts::OS)
        .version("processor", std::env::consts::ARCH)
        .number("cpus", cpus as u64)
        .number("memory_mb", boxmybot::computer::memory_mb().unwrap_or(0))
        .log();
    if process == Process::Core
        && let Ok(folder) = logbook::folder()
    {
        boxmybot::health::core_starts(&folder, previous_crash);
        logbook::note_version(&folder);
    }
}

/// Signing out ends programs by a signal: the core quits as from the menu,
/// so Linux saves its data and it does not look like a crash.
#[cfg(all(unix, core_process, feature = "mcp"))]
fn quit_on_signal(runtime: &tokio::runtime::Handle) {
    use tokio::signal::unix::{SignalKind, signal};
    runtime.spawn(async {
        let (Ok(mut term), Ok(mut hang_up)) = (
            signal(SignalKind::terminate()),
            signal(SignalKind::hangup()),
        ) else {
            return;
        };
        tokio::select! {
            _ = term.recv() => {}
            _ = hang_up.recv() => {}
        }
        std::thread::spawn(quit);
    });
}

#[cfg(feature = "vm")]
fn end_logbook(component: boxmybot::logbook::Component, event: &'static str, ok: bool) {
    use boxmybot::logbook;
    let reason = if ok { "requested" } else { "error" };
    logbook::event(component, event).tag("reason", reason).log();
    logbook::finish();
}

/// A smaller failure the app goes on without; the text stays out of the
/// records (`logging/R2`).
fn note(event: &'static str, code: &'static str, detail: &str) {
    #[cfg(feature = "vm")]
    {
        use boxmybot::logbook::{Component, warning};
        warning(Component::App, event, code).detail(detail).log();
    }
    #[cfg(not(feature = "vm"))]
    let _ = (event, code, detail);
}

#[cfg(feature = "mcp")]
fn no_diagnostics(detail: &str) {
    use boxmybot::logbook::{Component, failure};
    failure(
        Component::Diagnostics,
        "not_started",
        "diagnostics/prepare_failed",
    )
    .detail(detail)
    .log();
}

fn main() -> ExitCode {
    // Before anything else, also before another thread (spec ubuntu.md
    // §Spuštění v izolaci).
    #[cfg(all(target_os = "linux", feature = "vm"))]
    {
        use boxmybot::vm_isolation;
        let mut args = std::env::args_os().skip(1);
        if args.next().is_some_and(|a| a == vm_isolation::SWITCH) {
            eprintln!("{}", vm_isolation::enter(args));
            return ExitCode::FAILURE;
        }
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Errors before the settings are loaded speak the system language.
    i18n::apply(None);
    let action = cli::parse(args.iter().filter(|a| *a != cli::SEPARATE_ACCOUNT));
    connect_logbook(&action);
    log_panics();
    #[cfg(all(windows, feature = "vm"))]
    boxmybot::log_aborts(log_abort);
    // The first start after installing for a separate account skips the
    // welcome screen (`ui/R11`); later starts keep the saved choice.
    if args.iter().any(|a| a == cli::SEPARATE_ACCOUNT) {
        let _ = boxmybot::paths::ensure(boxmybot::paths::Kind::LocalData);
        let saved = boxmybot::store::state_path().and_then(|path| {
            boxmybot::store::change_state(&path, |s| {
                s.account_choice
                    .get_or_insert(boxmybot::store::AccountChoice::Separate);
                Ok(())
            })
        });
        if let Err(e) = saved {
            note("account_choice_not_saved", "app/state_write", &e);
        }
    }
    #[cfg(target_os = "macos")]
    if matches!(action, Action::Run | Action::Background) && misplaced() {
        #[cfg(feature = "vm")]
        boxmybot::logbook::finish();
        return ExitCode::FAILURE;
    }
    // The installer calls the others and reports their errors itself.
    let for_user = matches!(action, Action::Run | Action::Background | Action::Window);
    let failed = match &action {
        Action::Run | Action::AfterUpdate => "run-failed",
        Action::Background => "background-failed",
        Action::Window => "window-failed",
        Action::Quit => "quit-failed",
        Action::UninstallCleanup { .. } | Action::Uninstall { .. } => "uninstall-failed",
        Action::Register => "register-failed",
        Action::Version | Action::Test | Action::Error(_) => "cli-failed",
    };
    let result = match action {
        Action::Version => {
            println!("{}", cli::version_line());
            Ok(())
        }
        Action::Error(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
        Action::Run => run(false),
        Action::Background => background(false, false),
        Action::Window => window(),
        Action::Quit => match quit() {
            // The installer starts a stopped app again after a failure.
            Ok(true) => return ExitCode::from(cli::QUIT_STOPPED),
            Ok(false) => Ok(()),
            Err(e) => Err(e),
        },
        Action::Test => return test(),
        Action::UninstallCleanup {
            delete_data,
            report,
        } => {
            let result = cleanup::run(delete_data);
            if let (Err(reason), Some(path)) = (&result, report)
                && let Err(e) = cleanup::write_report(&path, reason)
            {
                events::warning("main", "cleanup-report-failed")
                    .io(&e)
                    .send();
            }
            result
        }
        Action::Register => register(),
        Action::AfterUpdate => run(true),
        Action::Uninstall { delete_data } => uninstall(delete_data),
    };
    if let Err(message) = &result {
        eprintln!("{message}");
        events::error("main", failed).detail(message).send_printed();
    }
    #[cfg(feature = "vm")]
    {
        boxmybot::health::core_ends();
        boxmybot::logbook::finish();
    }
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            if for_user {
                show_error(&message);
            }
            ExitCode::FAILURE
        }
    }
}

/// Windows creates the entry of the icon only after showing it, so the icon
/// is promoted a moment later; a failure only goes to the log (`ui/R6`).
#[cfg(windows)]
fn promote_tray_icon() {
    use boxmybot::tray_promote;
    std::thread::spawn(|| {
        for wait in [5, 30, 120] {
            std::thread::sleep(std::time::Duration::from_secs(wait));
            let promoted = boxmybot::store::state_path().and_then(|path| {
                tray_promote::initialize(&path, tray_promote::system::promote)?;
                Ok(boxmybot::store::State::load(&path)?.tray_promoted)
            });
            match promoted {
                Ok(true) => return,
                Ok(false) => {}
                Err(e) => note("tray_icon_not_promoted", "app/tray_promote", &e),
            }
        }
    });
}

/// The menu of the window in the menu bar, with the app name and texts in
/// the current language (SPEC.md §Běh na pozadí s ikonou). With a core, Cmd+Q
/// ends only the window process, so the item says it closes the window.
#[cfg(target_os = "macos")]
fn window_menu() {
    use muda::{AboutMetadata, Menu, PredefinedMenuItem, Submenu};
    let name = boxmybot::DISPLAY_NAME;
    let about = AboutMetadata {
        name: Some(name.into()),
        version: Some(boxmybot::VERSION.into()),
        ..Default::default()
    };
    let last = if cfg!(core_process) {
        i18n::tr("menu-close-window")
    } else {
        i18n::tr_args("menu-quit", &[("app", name.into())])
    };
    let submenu = Submenu::with_items(
        name,
        true,
        &[
            &PredefinedMenuItem::about(
                Some(&i18n::tr_args("menu-about", &[("app", name.into())])),
                Some(about),
            ),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(Some(&i18n::tr_args("menu-hide", &[("app", name.into())]))),
            &PredefinedMenuItem::hide_others(Some(&i18n::tr("menu-hide-others"))),
            &PredefinedMenuItem::show_all(Some(&i18n::tr("menu-show-all"))),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::quit(Some(&last)),
        ],
    );
    let menu = Menu::new();
    match submenu.and_then(|submenu| menu.append(&submenu)) {
        Ok(()) => {
            menu.init_for_nsapp();
            // The menu lives as long as the window process.
            std::mem::forget(menu);
        }
        Err(e) => events::warning("main", "menu-failed")
            .detail(e.to_string())
            .send(),
    }
}

/// Run from the disk image or a temporary place: says so and the app ends
/// (SPEC.md §Instalace na Linuxu a macOS).
#[cfg(target_os = "macos")]
fn misplaced() -> bool {
    let exe = std::env::current_exe().unwrap_or_default();
    if !boxmybot::installation::macos_misplaced(&exe) {
        return false;
    }
    let message = i18n::tr("misplaced");
    eprintln!("{message}");
    events::error("main", "misplaced").send_printed();
    // The icon of the bundle instead of the one of osascript.
    alert(&message, Some(&exe.with_file_name("../Resources/app.icns")));
    true
}

#[cfg(target_os = "linux")]
fn register() -> Result<(), String> {
    boxmybot::desktop::system::register()
}

// `cli::parse` accepts `--register` only on Linux.
#[cfg(not(target_os = "linux"))]
fn register() -> Result<(), String> {
    Err(cli::no_background())
}

/// Started by the window (SPEC.md §Instalace na Linuxu a macOS): stops the
/// running app, removes it and shows the result with an OK button. The
/// result is always printed too, which is all that is left without a
/// graphical session.
#[cfg(unix)]
fn uninstall(delete_data: bool) -> Result<(), String> {
    // The settings may be deleted below.
    if let Ok(settings) = settings::load() {
        i18n::apply(settings.language.as_deref());
    }
    // The program and its icon are gone after the uninstall.
    let icon = boxmybot::installation::keep_icon();
    let result = quit().and_then(|_| boxmybot::installation::uninstall(delete_data));
    let report = boxmybot::installation::uninstall_report(&result, delete_data);
    let clean = matches!(&result, Ok(left) if left.is_empty());
    if clean {
        println!("{report}");
    }
    show_result(&report, icon.as_deref());
    if let Some(icon) = icon {
        let _ = std::fs::remove_file(icon);
    }
    if clean { Ok(()) } else { Err(report) }
}

/// The system alert with the app name and icon (SPEC.md §Instalace na
/// Linuxu a macOS). The texts are arguments, not a part of the script.
#[cfg(target_os = "macos")]
fn alert(message: &str, icon: Option<&std::path::Path>) {
    let script = match icon {
        Some(_) => {
            "display dialog (item 2 of argv) with title (item 1 of argv) \
             with icon POSIX file (item 3 of argv) buttons {\"OK\"} default button 1"
        }
        None => {
            "display dialog (item 2 of argv) with title (item 1 of argv) \
             buttons {\"OK\"} default button 1"
        }
    };
    let shown = std::process::Command::new("osascript")
        .args(["-e", "on run argv", "-e", script])
        .args(["-e", "end run", boxmybot::DISPLAY_NAME, message])
        .args(icon)
        .status();
    if let Err(e) = shown {
        events::warning("main", "alert-failed").io(&e).send();
    }
}

#[cfg(target_os = "macos")]
fn show_result(message: &str, icon: Option<&std::path::Path>) {
    alert(message, icon);
}

/// A small window of the app with the text and OK.
#[cfg(target_os = "linux")]
fn show_result(message: &str, _icon: Option<&std::path::Path>) {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(boxmybot::DISPLAY_NAME)
            .with_icon(boxmybot::app_icon())
            .with_inner_size([480.0, 260.0])
            .with_resizable(false),
        ..Default::default()
    };
    let message = message.to_owned();
    let shown = eframe::run_simple_native(boxmybot::APP_NAME, options, move |ctx, _| {
        egui::CentralPanel::default().show(ctx, |ui| {
            boxmybot::app::scroll_area(ctx).show(ui, |ui| {
                ui.label(&message);
                ui.add_space(12.0);
                if ui.button(i18n::tr("uninstall-ok")).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
    });
    if let Err(e) = shown {
        note("uninstall_report_not_shown", "app/window", &e.to_string());
    }
}

// `cli::parse` accepts `--uninstall` only outside Windows.
#[cfg(not(unix))]
fn uninstall(_delete_data: bool) -> Result<(), String> {
    Err(cli::no_background())
}

/// Opens the window and blocks until it closes. Broken settings stop the app
/// with a clear error (SPEC.md §Uživatelská data a nastavení: fail fast).
fn show_window(
    backend: impl FnOnce(&egui::Context, &Settings) -> Box<dyn Backend> + 'static,
) -> Result<(), String> {
    let settings = settings::load()?;
    i18n::apply(settings.language.as_deref());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(boxmybot::DISPLAY_NAME)
            // Pairs the window with its entry in the app list (Linux).
            .with_app_id(boxmybot::desktop::desktop_id())
            .with_icon(boxmybot::app_icon())
            .with_inner_size(boxmybot::app::WINDOW_SIZE)
            // Dialogs open inside the window (template SPEC.md §Dialogy);
            // a smaller screen lowers it (`App::fit_screen`).
            .with_min_inner_size(boxmybot::app::MIN_WINDOW_SIZE),
        #[cfg(windows)]
        wgpu_options: direct3d(),
        // The window builds its own menu (window_menu). The core hides from
        // the Dock (LSUIElement), the window does not.
        #[cfg(target_os = "macos")]
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            builder.with_default_menu(false);
            #[cfg(core_process)]
            builder.with_activation_policy(winit::platform::macos::ActivationPolicy::Regular);
        })),
        ..Default::default()
    };
    eframe::run_native(
        boxmybot::APP_NAME,
        options,
        Box::new(|cc| {
            #[cfg(target_os = "macos")]
            window_menu();
            let backend = backend(&cc.egui_ctx, &settings);
            boxmybot::window_watch::start(&cc.egui_ctx);
            Ok(Box::new(App::new(&cc.egui_ctx, settings, backend)))
        }),
    )
    .map_err(|e| tr_args("window-failed", &[("reason", e.to_string().into())]))
}

#[cfg(not(core_process))]
fn run(after_update: bool) -> Result<(), String> {
    use boxmybot::{backend::Local, paths};

    // Without the core nothing waits: the previous version has already quit.
    #[cfg(unix)]
    if after_update {
        boxmybot::installation::remove_previous();
    }
    #[cfg(not(unix))]
    let _ = after_update;

    let cache = paths::dir(paths::Kind::Cache).map_err(|e| e.to_string())?;
    events::take_install_failure(&cache);
    show_window(|ctx, settings| Box::new(Local::start(ctx, settings)))
}

#[cfg(core_process)]
fn run(after_update: bool) -> Result<(), String> {
    background(true, after_update)
}

// `cli::parse` refuses these arguments without the core process.
#[cfg(not(core_process))]
fn background(_open_window: bool, _after_update: bool) -> Result<(), String> {
    Err(cli::no_background())
}

#[cfg(not(core_process))]
fn window() -> Result<(), String> {
    Err(cli::no_background())
}

// Without the core there is nobody to ask: the user closes the window.
#[cfg(not(core_process))]
fn quit() -> Result<bool, String> {
    Ok(false)
}

#[cfg(core_process)]
fn quit() -> Result<bool, String> {
    use boxmybot::{ipc, paths};

    let dir = paths::dir(paths::Kind::Cache).map_err(|e| e.to_string())?;
    ipc::request_quit(&dir, std::time::Duration::from_secs(10))
}

#[cfg(not(all(core_process, feature = "mcp")))]
fn test() -> ExitCode {
    eprintln!("--test needs the background core");
    ExitCode::FAILURE
}

/// Linux of the installation: next to the program, on a Mac in the
/// resources of the app (spec macos.md §Balíček a instalace).
#[cfg(feature = "vm")]
fn vm_folder(exe: &std::path::Path) -> std::path::PathBuf {
    if cfg!(target_os = "macos")
        && let Some(contents) = exe.parent().and_then(std::path::Path::parent)
    {
        return contents.join("Resources").join("vm");
    }
    exe.with_file_name("vm")
}

/// A line of `--test`; a closed console (the caller gave up) is no reason to crash.
#[cfg(all(core_process, feature = "mcp"))]
fn out(line: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stdout(), "{line}");
}

/// `--test`: the running core does the work, or one started for the test
/// (spec features/app/diagnostics.md). Exit code 0 when all passed.
#[cfg(all(core_process, feature = "mcp"))]
fn test() -> ExitCode {
    use boxmybot::diagnostics::{Outcome, console_line};
    use boxmybot::ipc::{self, Message};
    use boxmybot::paths;
    use std::time::{Duration, Instant};

    #[cfg(windows)]
    boxmybot::attach_parent_console();
    let advanced =
        settings::load().is_ok_and(|s| s.ui_mode == boxmybot::settings::UiMode::Advanced);
    let dir = match paths::ensure(paths::Kind::Cache) {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut started = None;
    let deadline = Instant::now() + Duration::from_secs(30);
    let (sender, mut receiver) = loop {
        match ipc::connect(&dir) {
            Ok(connection) => break connection,
            Err(_) if Instant::now() < deadline => {
                if started.is_none()
                    && let Ok(exe) = std::env::current_exe()
                {
                    started = std::process::Command::new(exe)
                        .arg("--background")
                        .spawn()
                        .ok();
                }
                std::thread::sleep(Duration::from_millis(300));
            }
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
    };
    if let Err(e) = sender.send(&Message::RunDiagnostics) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    let mut printed = std::collections::HashSet::new();
    let mut url_told = false;
    let ok = loop {
        let report = match receiver.receive() {
            Ok(Some(Message::Diagnostics(report))) => report,
            Ok(Some(_)) => continue,
            Ok(None) => {
                eprintln!("the background core ended during the test");
                break false;
            }
            Err(e) => {
                eprintln!("{e}");
                break false;
            }
        };
        if report.work_stopped {
            out(&i18n::tr("diag-work-stopped"));
            break false;
        }
        if let Some(url) = &report.url
            && !url_told
        {
            url_told = true;
            out(&i18n::tr_args(
                "diag-test-url",
                &[("url", url.as_str().into())],
            ));
        }
        for (step, outcome) in &report.results {
            if *outcome != Outcome::Running
                && printed.insert(*step)
                && let Some(line) = console_line(*step, outcome, advanced)
            {
                out(&line);
            }
        }
        if let Some(ok) = report.finished {
            if let Some(text) = &report.ai_text {
                out(&format!("\n{text}"));
            }
            break ok;
        }
    };
    // The core started only for the test ends with it.
    if started.is_some() {
        let _ = ipc::request_quit(&dir, Duration::from_secs(10));
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Becomes the core, or hands over to the one already running (SPEC.md §Běh
/// na pozadí s ikonou). After an update it waits for the previous version
/// instead, which quits only after starting this one (SPEC.md §Aktualizace na
/// Linuxu).
#[cfg(core_process)]
fn background(open_window: bool, after_update: bool) -> Result<(), String> {
    use std::time::{Duration, Instant};

    use boxmybot::{autostart, background, ipc, paths, store};

    let dir = paths::ensure(paths::Kind::Cache).map_err(|e| e.to_string())?;
    // The running core may be just starting or quitting: keep trying both.
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let acquired = if after_update {
            Some(ipc::acquire_after_update(&dir, Duration::from_secs(60))?)
        } else {
            ipc::acquire(&dir)?
        };
        if let Some(primary) = acquired {
            // Deleted only once it has ended (SPEC.md §Aktualizace na Linuxu).
            #[cfg(unix)]
            if after_update {
                boxmybot::installation::remove_previous();
            }
            #[cfg(feature = "vm")]
            note_start(boxmybot::logbook::Process::Core);
            events::take_install_failure(&dir);
            let settings = settings::load()?;
            i18n::apply(settings.language.as_deref());
            // The app starts its background work here and returns a function
            // that stops it; the core calls it when quitting.
            #[cfg(feature = "mcp")]
            let McpParts {
                host: mcp,
                linux,
                requests,
                published,
                project_requests,
                backup_requests,
                activity,
            } = start_mcp()?;
            let ended = background::system::run(primary, &settings, open_window, |core| {
                let initialized = store::state_path()
                    .and_then(|path| autostart::initialize(&path, autostart::system::set));
                if let Err(e) = initialized {
                    note("autostart_not_set", "app/autostart", &e);
                    core.notify(&e);
                }
                #[cfg(windows)]
                promote_tray_icon();
                core.set_onboarding(!store::setup_finished());
                #[cfg(feature = "mcp")]
                {
                    let (linux, host) = (linux.clone(), mcp.clone());
                    let activity = activity.clone();
                    core.serve_activity(Box::new(move || {
                        let logged_in = linux.current().map(|c| c.logged_in()).unwrap_or_default();
                        let background: Vec<_> = linux
                            .current()
                            .map(|c| {
                                // The test server of the diagnostics is not
                                // of an agent (U-40).
                                let test = boxmybot::diagnostics_run::FOLDER;
                                c.running_commands()
                                    .into_iter()
                                    .map(|(f, _, _)| f)
                                    .filter(|f| !f.ends_with(test))
                                    .collect()
                            })
                            .unwrap_or_default();
                        boxmybot::activity::snapshot(
                            activity.agents(),
                            linux.state(),
                            &logged_in,
                            &background,
                            host.connected(),
                        )
                    }));
                }
                #[cfg(feature = "mcp")]
                core.serve_mcp(mcp.clone());
                #[cfg(all(unix, feature = "mcp"))]
                quit_on_signal(mcp.handle());
                #[cfg(feature = "mcp")]
                match (store::projects_path(), store::state_path()) {
                    (Ok(projects), Ok(state)) => {
                        if let Ok(exe) = std::env::current_exe() {
                            core.serve_linux_blocked(&linux, vm_folder(&exe));
                        }
                        core.serve_project_access(boxmybot::access::Access {
                            requests: project_requests,
                            backup_requests,
                            domain_requests: requests.clone(),
                            published: published.clone(),
                            linux: linux.clone(),
                            runtime: mcp.handle().clone(),
                            state: state.clone(),
                            activity: activity.clone(),
                        });
                        if let Ok(data) = boxmybot::paths::dir(boxmybot::paths::Kind::LocalData) {
                            // A test that did not finish (diagnostics criterion 3).
                            boxmybot::diagnostics_run::clean_up_files(
                                &projects,
                                &state,
                                &data.join(boxmybot::diagnostics_run::FOLDER),
                            );
                        }
                        {
                            let (linux, published) = (linux.clone(), published.clone());
                            let (projects, state) = (projects.clone(), state.clone());
                            let runtime = mcp.handle().clone();
                            core.serve_diagnostics(std::sync::Arc::new(move |report, window| {
                                let data =
                                    match boxmybot::paths::dir(boxmybot::paths::Kind::LocalData) {
                                        Ok(data) => data,
                                        Err(e) => return no_diagnostics(&e.to_string()),
                                    };
                                let real = boxmybot::diagnostics_run::Real::new(
                                    linux.clone(),
                                    published.clone(),
                                    state.clone(),
                                    projects.clone(),
                                    &data,
                                    Box::new(|_| {}),
                                    // The window waits for the click, then 30 s
                                    // (`ui/R10`); `--test` says it waits 60 s.
                                    Duration::from_secs(if window { 600 } else { 60 }),
                                );
                                match real {
                                    Ok(real) => {
                                        runtime.spawn(boxmybot::diagnostics_run::run_all(
                                            real, report,
                                        ));
                                    }
                                    Err(e) => no_diagnostics(&e),
                                }
                            }));
                        }
                        core.serve_settings_backup(state.clone());
                        core.serve_missing(
                            || settings::load().ok().and_then(|s| s.root_dir),
                            projects.clone(),
                            state.clone(),
                        );
                        core.serve_domain_requests(requests, published, projects, state)
                    }
                    (Err(e), _) | (_, Err(e)) => {
                        core.notify_error(boxmybot::logbook::Component::App, "app/data_folder", &e)
                    }
                }
                Box::new(move || {
                    #[cfg(feature = "mcp")]
                    {
                        // The homes are on its disk: first let it save them.
                        // The whole quitting may take 5 seconds.
                        let started = Instant::now();
                        mcp.handle().block_on(linux.stop(Duration::from_secs(4)));
                        mcp.stop();
                        boxmybot::logbook::event(boxmybot::logbook::Component::App, "work_stopped")
                            .took(started.elapsed())
                            .log();
                    }
                })
            });
            #[cfg(feature = "vm")]
            end_logbook(
                boxmybot::logbook::Component::App,
                "core_ended",
                ended.is_ok(),
            );
            return ended;
        }
        if !open_window {
            return Ok(());
        }
        match ipc::request_open(&dir) {
            Ok(()) => return Ok(()),
            Err(e) if Instant::now() >= deadline => {
                return Err(tr_args(
                    "core-not-responding",
                    &[("reason", e.to_string().into())],
                ));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}

/// What the MCP server consists of, for the core.
#[cfg(all(core_process, feature = "mcp"))]
struct McpParts {
    host: std::sync::Arc<boxmybot::mcp::Host>,
    linux: boxmybot::linux::Linux,
    requests: std::sync::Arc<boxmybot::domain_requests::DomainRequests>,
    published: boxmybot::published::Published,
    project_requests: std::sync::Arc<boxmybot::project_requests::ProjectRequests>,
    backup_requests: std::sync::Arc<boxmybot::backup_requests::BackupRequests>,
    activity: boxmybot::activity::Activity,
}

#[cfg(all(core_process, feature = "mcp"))]
fn start_mcp() -> Result<McpParts, String> {
    use std::sync::Arc;

    use boxmybot::linux::{Config, Linux};
    use boxmybot::{mcp::Host, paths, store, tools::Tools};

    // Read for every call: the user may choose another folder meanwhile.
    let root = Arc::new(|| {
        settings::load()?
            .root_dir
            .ok_or_else(|| boxmybot::tools::ROOT_NOT_CHOSEN.to_owned())
    });
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // Codex runs a copy of the connector; the app works without it.
    let copied = boxmybot::agent_setup::installed_connector().and_then(|installed| {
        let local = paths::ensure(paths::Kind::LocalData).map_err(|e| e.to_string())?;
        boxmybot::agent_setup::update_copy(&installed, &local)
    });
    if let Err(e) = copied {
        note("codex_connector_not_prepared", "app/connector_copy", &e);
    }
    let linux = Linux::new(Config {
        image: vm_folder(&exe),
        data: paths::dir(paths::Kind::LocalData)
            .map_err(|e| e.to_string())?
            .join("linux"),
        memory_mb: Box::new(|| {
            let chosen = settings::load()?.vm_memory_mb;
            Ok(chosen.within(boxmybot::computer::memory_mb()).mb())
        }),
        gate: Some(Arc::new(boxmybot::gate::Gate::new(
            store::projects_path()?,
            store::state_path()?,
            boxmybot::gate::World::real(),
        ))),
    });
    let state = store::state_path()?;
    let for_git = state.clone();
    linux.set_git(move |folder| {
        let state = store::State::load(&for_git).unwrap_or_default();
        boxmybot::github::git_setup(&state, folder)
    });
    let known = state.clone();
    let pending = state.clone();
    let removed = state.clone();
    linux.set_users(
        move || Ok(store::State::load(&known)?.linux_users()),
        move || Ok(store::State::load(&pending)?.pending_home_removals),
        move |user| {
            let user = user.to_owned();
            if let Err(e) = store::change_state(&removed, |s| {
                s.pending_home_removals.remove(&user);
                Ok(())
            }) {
                note("home_removal_not_saved", "app/state_write", &e);
            }
        },
    );
    let packages = state.clone();
    linux.set_packages(move || Ok(store::State::load(&packages)?.installed_packages));
    let tools = Tools::new(root, store::state_path()?, linux.clone());
    let requests = tools.domain_requests();
    let published = tools.published();
    let project_requests = tools.project_requests();
    let backup_requests = tools.backup_requests();
    let activity = tools.activity();
    Ok(McpParts {
        host: Arc::new(Host::start_with(move || tools.for_session())?),
        linux,
        requests,
        published,
        project_requests,
        backup_requests,
        activity,
    })
}

#[cfg(core_process)]
fn window() -> Result<(), String> {
    use boxmybot::backend::{self, CoreLink};
    use boxmybot::paths;

    let dir = paths::dir(paths::Kind::Cache).map_err(|e| e.to_string())?;
    match backend::connect(&dir)? {
        Some(connection) => {
            #[cfg(feature = "vm")]
            note_start(boxmybot::logbook::Process::Window);
            let shown = show_window(|ctx, _settings| Box::new(CoreLink::start(ctx, connection)));
            #[cfg(feature = "vm")]
            end_logbook(
                boxmybot::logbook::Component::Window,
                "window_ended",
                shown.is_ok(),
            );
            shown
        }
        None => Ok(()),
    }
}

/// Direct3D 12 only: without a graphics driver Windows has no OpenGL 2.0, but
/// it has a software Direct3D device (SPEC.md §Vykreslování okna).
#[cfg(windows)]
fn direct3d() -> eframe::egui_wgpu::WgpuConfiguration {
    use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};
    WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(WgpuSetupCreateNew {
            instance_descriptor: wgpu::InstanceDescriptor {
                backends: wgpu::Backends::DX12,
                ..Default::default()
            },
            power_preference: wgpu::PowerPreference::LowPower,
            ..Default::default()
        }),
        ..Default::default()
    }
}
