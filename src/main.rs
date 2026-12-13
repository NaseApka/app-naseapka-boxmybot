// Release builds on Windows run without a console window (SPEC.md §Build
// a výstupy); debug builds keep it for logs and panics.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use eframe::egui;
use naseapka_mcp_buddy::app::App;
use naseapka_mcp_buddy::backend::Backend;
use naseapka_mcp_buddy::cleanup;
use naseapka_mcp_buddy::cli::{self, Action};
use naseapka_mcp_buddy::i18n::{self, tr_args};
use naseapka_mcp_buddy::settings::{self, Settings};

/// The release binary has no console on Windows, so an error that stops the
/// app is shown in a dialog (spec ui.md §Chyby).
fn show_error(message: &str) {
    #[cfg(windows)]
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(naseapka_mcp_buddy::DISPLAY_NAME)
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
        let Ok(dir) = naseapka_mcp_buddy::paths::dir(naseapka_mcp_buddy::paths::Kind::LocalData)
        else {
            return;
        };
        let backtrace = std::backtrace::Backtrace::force_capture();
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default();
        let line = format!(
            "{seconds} {} {}: {info}\n{backtrace}\n",
            naseapka_mcp_buddy::VERSION,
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
    }));
}

fn main() -> ExitCode {
    log_panics();
    // Errors before the settings are loaded speak the system language.
    i18n::apply(None);
    let action = cli::parse(std::env::args().skip(1));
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
            naseapka_mcp_buddy::installation::remove_previous();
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
    use naseapka_mcp_buddy::tray_promote;
    std::thread::spawn(|| {
        for wait in [5, 30, 120] {
            std::thread::sleep(std::time::Duration::from_secs(wait));
            let promoted = naseapka_mcp_buddy::store::state_path().and_then(|path| {
                tray_promote::initialize(&path, tray_promote::system::promote)?;
                Ok(naseapka_mcp_buddy::store::State::load(&path)?.tray_promoted)
            });
            match promoted {
                Ok(true) => return,
                Ok(false) => {}
                Err(e) => eprintln!("cannot show the icon in the taskbar: {e}"),
            }
        }
    });
}

#[cfg(target_os = "linux")]
fn register() -> Result<(), String> {
    naseapka_mcp_buddy::desktop::system::register()
}

// `cli::parse` accepts `--register` only on Linux.
#[cfg(not(target_os = "linux"))]
fn register() -> Result<(), String> {
    Err(cli::no_background())
}

/// Started by the window (SPEC.md §Instalace na Linuxu a macOS): stops the
/// running app, then removes it. A failure is shown as a notification where
/// the core can show one, and always printed.
#[cfg(unix)]
fn uninstall(delete_data: bool) -> Result<(), String> {
    quit()?;
    naseapka_mcp_buddy::installation::uninstall(delete_data).map_err(|reason| {
        let message = tr_args("uninstall-failed", &[("reason", reason.into())]);
        #[cfg(core_process)]
        let _ =
            naseapka_mcp_buddy::tray::system::notify(naseapka_mcp_buddy::APP_NAME, &message, || {});
        message
    })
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
            .with_title(naseapka_mcp_buddy::DISPLAY_NAME)
            // Pairs the window with its entry in the app list (Linux).
            .with_app_id(naseapka_mcp_buddy::desktop::desktop_id())
            .with_icon(naseapka_mcp_buddy::app_icon())
            .with_inner_size(naseapka_mcp_buddy::app::WINDOW_SIZE)
            // Dialogs open inside the window (template SPEC.md §Dialogy);
            // a smaller screen lowers it (`App::fit_screen`).
            .with_min_inner_size(naseapka_mcp_buddy::app::MIN_WINDOW_SIZE),
        #[cfg(windows)]
        wgpu_options: direct3d(),
        ..Default::default()
    };
    eframe::run_native(
        naseapka_mcp_buddy::APP_NAME,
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
    use naseapka_mcp_buddy::backend::Local;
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
    use naseapka_mcp_buddy::{ipc, paths};

    let dir = paths::dir(paths::Kind::Cache).map_err(|e| e.to_string())?;
    ipc::request_quit(&dir, std::time::Duration::from_secs(10))
}

/// Becomes the core, or hands over to the one already running (SPEC.md §Běh
/// na pozadí s ikonou).
#[cfg(core_process)]
fn background(open_window: bool) -> Result<(), String> {
    use std::time::{Duration, Instant};

    use naseapka_mcp_buddy::{autostart, background, ipc, paths, store};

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
                #[cfg(feature = "mcp")]
                core.serve_mcp(mcp.clone());
                #[cfg(feature = "mcp")]
                match (store::projects_path(), store::state_path()) {
                    (Ok(projects), Ok(state)) => {
                        if let Ok(exe) = std::env::current_exe() {
                            core.serve_linux_blocked(&linux, exe.with_file_name("vm"));
                        }
                        core.serve_project_access(naseapka_mcp_buddy::access::Access {
                            requests: project_requests,
                            domain_requests: requests.clone(),
                            published: published.clone(),
                            linux: linux.clone(),
                            runtime: mcp.handle().clone(),
                            state: state.clone(),
                        });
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
                        mcp.handle().block_on(linux.stop(Duration::from_secs(4)));
                        mcp.stop();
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
    host: std::sync::Arc<naseapka_mcp_buddy::mcp::Host>,
    linux: naseapka_mcp_buddy::linux::Linux,
    requests: std::sync::Arc<naseapka_mcp_buddy::domain_requests::DomainRequests>,
    published: naseapka_mcp_buddy::published::Published,
    project_requests: std::sync::Arc<naseapka_mcp_buddy::project_requests::ProjectRequests>,
}

#[cfg(all(core_process, feature = "mcp"))]
fn start_mcp() -> Result<McpParts, String> {
    use std::sync::Arc;

    use naseapka_mcp_buddy::linux::{Config, Linux};
    use naseapka_mcp_buddy::{mcp::Host, paths, store, tools::Tools};

    // Read for every call: the user may choose another folder meanwhile.
    let root = Arc::new(|| {
        settings::load()?
            .root_dir
            .ok_or_else(|| naseapka_mcp_buddy::tools::ROOT_NOT_CHOSEN.to_owned())
    });
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let linux = Linux::new(Config {
        image: exe.with_file_name("vm"),
        data: paths::dir(paths::Kind::LocalData)
            .map_err(|e| e.to_string())?
            .join("linux"),
        memory_mb: Box::new(|| Ok(settings::load()?.vm_memory_mb.mb())),
        gate: Some(Arc::new(naseapka_mcp_buddy::gate::Gate::new(
            store::projects_path()?,
            store::state_path()?,
            naseapka_mcp_buddy::gate::World::real(),
        ))),
    });
    let state = store::state_path()?;
    let known = state.clone();
    let removed = state.clone();
    linux.set_users(
        move || Ok(store::State::load(&known)?.linux_users()),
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
    let tools = Tools::new(root, store::state_path()?, linux.clone());
    let requests = tools.domain_requests();
    let published = tools.published();
    let project_requests = tools.project_requests();
    Ok(McpParts {
        host: Arc::new(Host::start(tools)?),
        linux,
        requests,
        published,
        project_requests,
    })
}

#[cfg(core_process)]
fn window() -> Result<(), String> {
    use naseapka_mcp_buddy::backend::{self, CoreLink};
    use naseapka_mcp_buddy::paths;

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
