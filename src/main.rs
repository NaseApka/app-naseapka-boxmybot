// Release builds on Windows run without a console window (SPEC.md §Build
// a výstupy); debug builds keep it for logs and panics.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use naseapka_mcp_buddy::cli::{self, Action};

fn main() -> ExitCode {
    match cli::parse(std::env::args().skip(1)) {
        Action::Version => {
            println!("{}", cli::version_line());
            ExitCode::SUCCESS
        }
        Action::Error(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
        Action::Run => run(),
    }
}

fn run() -> ExitCode {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(naseapka_mcp_buddy::APP_NAME)
            .with_inner_size([480.0, 320.0]),
        ..Default::default()
    };
    match eframe::run_native(
        naseapka_mcp_buddy::APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(naseapka_mcp_buddy::app::App::new(cc)))),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("okno se nepodařilo otevřít: {err}");
            ExitCode::FAILURE
        }
    }
}
