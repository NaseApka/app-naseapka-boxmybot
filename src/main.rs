// Release builds on Windows run without a console window (SPEC.md §Build
// a výstupy); debug builds keep it for logs and panics.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use boxmybot::app::App;
use boxmybot::backend::Backend;
use boxmybot::cleanup;
use boxmybot::cli::{self, Action};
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

/// Without a console a panic would leave no trace: append it to
/// `crash.log` in the local data (`doc/operations.md`) and keep the default output.
fn log_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default(info);
        let backtrace = std::backtrace::Backtrace::force_capture();
        write_crash_log(&format!("{info}\n{backtrace}"));
    }));
}

/// Appends a line to `crash.log` in the local data (`doc/operations.md`).
fn write_crash_log(text: &str) {
    let Ok(dir) = boxmybot::paths::dir(boxmybot::paths::Kind::LocalData) else {
        return;
    };
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let line = format!(
        "{seconds} {} {}: {text}\n",
        boxmybot::VERSION,
        std::env::args().skip(1).collect::<Vec<_>>().join(" ")
    );
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("crash.log"))
    {
        let _ = std::io::Write::write_all(&mut file, line.as_bytes());
    }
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
    log_panics();
    #[cfg(all(windows, feature = "vm"))]
    boxmybot::log_aborts(write_crash_log);
    // Errors before the settings are loaded speak the system language.
    i18n::apply(None);
    let args: Vec<String> = std::env::args().skip(1).collect();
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
            eprintln!("state.yaml: {e}");
        }
    }
    let action = cli::parse(args.iter().filter(|a| *a != cli::SEPARATE_ACCOUNT));
    #[cfg(target_os = "macos")]
    if matches!(action, Action::Run | Action::Background) && misplaced() {
        return ExitCode::FAILURE;
    }
    // The installer calls the others and reports their errors itself.
    let for_user = matches!(action, Action::Run | Action::Background | Action::Window);
    let result = match action {
        Action::Version => {
            println!("{}", cli::version_line());
            Ok(())
        }
        Action::Error(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
        Action::Run => run(),
        Action::Background => background(false),
        Action::Window => window(),
        Action::Quit => quit(),
        Action::Test => return test(),
        Action::UninstallCleanup {
            delete_data,
            report,
        } => {
            let result = cleanup::run(delete_data);
            if let (Err(reason), Some(path)) = (&result, report)
                && let Err(e) = cleanup::write_report(&path, reason)
            {
                eprintln!("{}: {e}", path.display());
            }
            result
        }
        Action::Register => register(),
        Action::AfterUpdate => {
            #[cfg(unix)]
            boxmybot::installation::remove_previous();
            run()
        }
        Action::Uninstall { delete_data } => uninstall(delete_data),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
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
                Err(e) => eprintln!("cannot show the icon in the taskbar: {e}"),
            }
        }
    });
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
    // The texts are arguments, not a part of the script.
    let shown = std::process::Command::new("osascript")
        .args(["-e", "on run argv"])
        .args([
            "-e",
            "display alert (item 1 of argv) message (item 2 of argv)",
        ])
        .args(["-e", "end run", boxmybot::APP_NAME, &message])
        .status();
    if let Err(e) = shown {
        eprintln!("osascript: {e}");
    }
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
/// running app, then removes it. What was left is printed and shown in a
/// window of its own: the one of the app is already closed.
#[cfg(unix)]
fn uninstall(delete_data: bool) -> Result<(), String> {
    use boxmybot::uninstall_report::{self, Report};

    // The settings may be deleted below.
    if let Ok(settings) = settings::load() {
        i18n::apply(settings.language.as_deref());
    }
    let failed = |reason: String| tr_args("uninstall-failed", &[("reason", reason.into())]);
    let notified = |message: String| {
        #[cfg(core_process)]
        let _ = boxmybot::tray::system::notify(boxmybot::APP_NAME, &message, || {});
        message
    };
    quit().map_err(|e| notified(failed(e)))?;
    let left = boxmybot::installation::uninstall(delete_data).map_err(|e| notified(failed(e)))?;
    if left.is_empty() {
        return Ok(());
    }
    let text = uninstall_report::text(&left);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(boxmybot::DISPLAY_NAME)
            .with_icon(boxmybot::app_icon())
            .with_inner_size(uninstall_report::WINDOW_SIZE),
        ..Default::default()
    };
    let shown = eframe::run_native(
        boxmybot::APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(Report::new(&cc.egui_ctx, left)))),
    );
    if let Err(e) = shown {
        eprintln!("cannot show the window: {e}");
        return Err(notified(text));
    }
    Err(text)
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
        // The core hides from the Dock (LSUIElement), the window does not.
        #[cfg(all(core_process, target_os = "macos"))]
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
            builder.with_activation_policy(ActivationPolicy::Regular);
        })),
        ..Default::default()
    };
    eframe::run_native(
        boxmybot::APP_NAME,
        options,
        Box::new(|cc| {
            let backend = backend(&cc.egui_ctx, &settings);
            Ok(Box::new(App::new(&cc.egui_ctx, settings, backend)))
        }),
    )
    .map_err(|e| tr_args("window-failed", &[("reason", e.to_string().into())]))
}

#[cfg(not(core_process))]
fn run() -> Result<(), String> {
    use boxmybot::backend::Local;
    show_window(|ctx, settings| Box::new(Local::start(ctx, settings)))
}

#[cfg(core_process)]
fn run() -> Result<(), String> {
    background(true)
}

// `cli::parse` refuses these arguments without the core process.
#[cfg(not(core_process))]
fn background(_open_window: bool) -> Result<(), String> {
    Err(cli::no_background())
}

#[cfg(not(core_process))]
fn window() -> Result<(), String> {
    Err(cli::no_background())
}

// Without the core there is nobody to ask: the user closes the window.
#[cfg(not(core_process))]
fn quit() -> Result<(), String> {
    Ok(())
}

#[cfg(core_process)]
fn quit() -> Result<(), String> {
    use boxmybot::{ipc, paths};

    let dir = paths::dir(paths::Kind::Cache).map_err(|e| e.to_string())?;
    ipc::request_quit(&dir, std::time::Duration::from_secs(10))
}

#[cfg(not(all(core_process, feature = "mcp")))]
fn test() -> ExitCode {
    eprintln!("--test needs the background core");
    ExitCode::FAILURE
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
/// na pozadí s ikonou).
#[cfg(core_process)]
fn background(open_window: bool) -> Result<(), String> {
    use std::time::{Duration, Instant};

    use boxmybot::{autostart, background, ipc, paths, store};

    let dir = paths::ensure(paths::Kind::Cache).map_err(|e| e.to_string())?;
    // The running core may be just starting or quitting: keep trying both.
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(primary) = ipc::acquire(&dir)? {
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
            return background::system::run(primary, &settings, open_window, |core| {
                let initialized = store::state_path()
                    .and_then(|path| autostart::initialize(&path, autostart::system::set));
                if let Err(e) = initialized {
                    eprintln!("cannot turn on the start after sign-in: {e}");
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
                #[cfg(feature = "mcp")]
                match (store::projects_path(), store::state_path()) {
                    (Ok(projects), Ok(state)) => {
                        if let Ok(exe) = std::env::current_exe() {
                            core.serve_linux_blocked(&linux, exe.with_file_name("vm"));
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
                                        Err(e) => return eprintln!("diagnostics: {e}"),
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
                                    Err(e) => eprintln!("diagnostics: {e}"),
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
                    (Err(e), _) | (_, Err(e)) => core.notify(&e),
                }
                Box::new(move || {
                    #[cfg(feature = "mcp")]
                    {
                        // The homes are on its disk: first let it save them.
                        // The whole quitting may take 5 seconds.
                        let started = Instant::now();
                        mcp.handle().block_on(linux.stop(Duration::from_secs(4)));
                        let linux_off = started.elapsed();
                        mcp.stop();
                        eprintln!(
                            "quit: Linux off in {linux_off:.1?}, sessions closed in {:.1?}",
                            started.elapsed() - linux_off
                        );
                    }
                })
            });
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
        eprintln!("cannot prepare the connector for Codex: {e}");
    }
    let linux = Linux::new(Config {
        image: exe.with_file_name("vm"),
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
                eprintln!("state.yaml: {e}");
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
            show_window(|ctx, _settings| Box::new(CoreLink::start(ctx, connection)))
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
