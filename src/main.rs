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

fn main() -> ExitCode {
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
            .with_inner_size([480.0, 320.0]),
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

#[cfg(not(all(windows, feature = "tray")))]
fn run() -> Result<(), String> {
    use naseapka_mcp_buddy::backend::Local;
    show_window(|ctx, settings| Box::new(Local::start(ctx, settings)))
}

#[cfg(all(windows, feature = "tray"))]
fn run() -> Result<(), String> {
    background(true)
}

// `cli::parse` refuses these arguments without the core process.
#[cfg(not(all(windows, feature = "tray")))]
fn background(_open_window: bool) -> Result<(), String> {
    Err(cli::no_background())
}

#[cfg(not(all(windows, feature = "tray")))]
fn window() -> Result<(), String> {
    Err(cli::no_background())
}

// Without the core there is nobody to ask: the user closes the window.
#[cfg(not(all(windows, feature = "tray")))]
fn quit() -> Result<(), String> {
    Ok(())
}

#[cfg(all(windows, feature = "tray"))]
fn quit() -> Result<(), String> {
    use naseapka_mcp_buddy::{ipc, paths};

    let dir = paths::dir(paths::Kind::Cache).map_err(|e| e.to_string())?;
    ipc::request_quit(&dir, std::time::Duration::from_secs(10))
}

/// Becomes the core, or hands over to the one already running (SPEC.md §Běh
/// na pozadí s ikonou).
#[cfg(all(windows, feature = "tray"))]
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
            let mcp = start_mcp()?;
            return background::system::run(primary, &settings, open_window, |core| {
                let initialized = store::state_path()
                    .and_then(|path| autostart::initialize(&path, autostart::system::set));
                if let Err(e) = initialized {
                    eprintln!("cannot turn on the start after sign-in: {e}");
                    core.notify(&e);
                }
                #[cfg(feature = "mcp")]
                core.serve_mcp(mcp.clone());
                Box::new(move || {
                    #[cfg(feature = "mcp")]
                    mcp.stop();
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

#[cfg(all(windows, feature = "mcp"))]
fn start_mcp() -> Result<std::sync::Arc<naseapka_mcp_buddy::mcp::Host>, String> {
    use std::sync::Arc;

    use naseapka_mcp_buddy::{mcp::Host, store, tools::Tools};

    // Read for every call: the user may choose another folder meanwhile.
    let root = Arc::new(|| {
        settings::load()?
            .root_dir
            .ok_or_else(|| naseapka_mcp_buddy::tools::ROOT_NOT_CHOSEN.to_owned())
    });
    Host::start(Tools::new(root, store::state_path()?)).map(Arc::new)
}

#[cfg(all(windows, feature = "tray"))]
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
