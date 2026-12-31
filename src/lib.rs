//! Application logic kept apart from the window so it is testable without
//! a display (SPEC.md §Testy).

pub mod acceleration;
#[cfg(feature = "mcp")]
pub mod access;
#[cfg(feature = "mcp")]
pub mod activity;
#[cfg(feature = "mcp")]
pub mod addon_service;
pub mod addons;
#[cfg(feature = "mcp")]
pub mod agent_setup;
#[cfg(feature = "mcp")]
pub mod agent_setup_ui;
#[cfg(feature = "mcp")]
pub mod agents;
pub mod antivirus;
pub mod app;
#[cfg(feature = "tray")]
pub mod autostart;
pub mod backend;
#[cfg(feature = "tray")]
pub mod background;
#[cfg(feature = "mcp")]
pub mod backup;
#[cfg(feature = "mcp")]
pub mod backup_crypto;
#[cfg(feature = "mcp")]
pub mod backup_requests;
#[cfg(feature = "mcp")]
pub mod backup_side;
pub mod backup_sync;
#[cfg(feature = "mcp")]
pub mod browser;
#[cfg(feature = "mcp")]
pub mod browser_profile_ops;
pub mod browser_profiles;
#[cfg(feature = "mcp")]
pub mod browser_session;
#[cfg(feature = "mcp")]
pub mod browser_window;
#[cfg(feature = "mcp")]
pub mod changelog;
pub mod cleanup;
pub mod cli;
#[cfg(feature = "mcp")]
pub mod closing;
pub mod computer;
#[cfg(feature = "mcp")]
pub mod connect;
pub mod data_format;
pub mod data_format_ui;
#[cfg(feature = "mcp")]
pub mod data_port;
pub mod decisions;
pub mod desktop;
pub mod diagnostics;
#[cfg(feature = "mcp")]
pub mod diagnostics_run;
pub mod domain_requests;
pub mod domains;
#[cfg(feature = "mcp")]
pub mod downloads;
pub mod events;
pub mod file_tools;
pub mod file_watch;
#[cfg(feature = "vm")]
pub mod folder_watch;
#[cfg(feature = "vm")]
pub mod gate;
#[cfg(feature = "mcp")]
pub mod git_changes;
pub mod git_relay;
#[cfg(feature = "mcp")]
pub mod git_relay_http;
pub mod github;
pub mod github_ui;
#[cfg(feature = "vm")]
pub mod health;
pub mod i18n;
#[cfg(unix)]
pub mod installation;
#[cfg(feature = "tray")]
pub mod ipc;
#[cfg(feature = "vm")]
pub mod linux;
pub mod linux_sizes;
pub mod list_count;
#[cfg(feature = "vm")]
pub mod logbook;
#[cfg(feature = "mcp")]
pub mod logs_ui;
#[cfg(all(core_process, target_os = "macos"))]
pub mod macos;
#[cfg(all(target_os = "macos", feature = "vm"))]
#[path = "macos/vz.rs"]
pub mod macos_vz;
#[cfg(feature = "mcp")]
pub mod mcp;
pub mod missing;
pub mod missing_dialog;
pub mod output;
pub mod paths;
pub mod picker;
pub mod ports;
#[cfg(feature = "mcp")]
pub mod profiles_ui;
pub mod project_access;
pub mod project_detail;
pub mod project_fs;
pub mod project_health;
pub mod project_requests;
pub mod project_secrets;
pub mod projects;
pub mod protected;
pub mod proxy_policy;
#[cfg(feature = "vm")]
pub mod published;
pub mod pulse;
pub mod pumped_port;
#[cfg(feature = "mcp")]
pub mod recovery_code;
#[cfg(feature = "mcp")]
pub mod remote;
#[cfg(feature = "mcp")]
pub mod remote_client;
#[cfg(feature = "mcp")]
pub mod remote_service;
pub mod repair;
pub mod report_problem;
#[cfg(feature = "mcp")]
pub mod restore;
#[cfg(feature = "mcp")]
pub mod restore_ui;
pub mod resume;
pub mod root_choice;
pub mod root_dir;
#[cfg(feature = "vm")]
pub mod running_work;
pub mod secrets;
pub mod settings;
#[cfg(feature = "mcp")]
pub mod settings_backup;
#[cfg(feature = "mcp")]
pub mod settings_backup_ui;
#[cfg(feature = "vm")]
pub mod sftp;
pub mod starting;
#[cfg(feature = "tray")]
pub mod starting_ui;
pub mod store;
pub mod style;
#[cfg(feature = "mcp")]
pub mod template_source;
#[cfg(feature = "mcp")]
pub mod template_updates;
#[cfg(feature = "mcp")]
pub mod templates;
#[cfg(feature = "mcp")]
pub mod templates_ui;
#[cfg(feature = "mcp")]
pub mod tools;
pub mod tray;
#[cfg(feature = "tray")]
pub mod tray_promote;
#[cfg(unix)]
pub mod uninstall_report;
pub mod update;
pub mod vault;
#[cfg(any(target_os = "macos", test))]
pub mod vault_file;
#[cfg(feature = "mcp")]
pub mod version_files;
#[cfg(all(target_os = "linux", feature = "vm"))]
pub mod vm_isolation;
#[cfg(feature = "vm")]
pub mod vm_link;
#[cfg(feature = "vm")]
pub mod vm_process;
#[cfg(feature = "vm")]
pub mod vm_speed;
#[cfg(all(windows, feature = "vm"))]
mod win32;
pub mod window_watch;
#[cfg(feature = "mcp")]
pub mod withheld;

/// Technical id: directories, registry, pipe and file names.
pub const APP_NAME: &str = "boxmybot";

/// Name shown to the user.
pub const DISPLAY_NAME: &str = "BoxMyBot";

/// Application version from `Cargo.toml` (SPEC.md §Changelog a verze).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Icon of the window (SPEC.md §Ikona appky); the Windows binary and installer
/// get theirs from the same file at build time.
pub fn app_icon() -> eframe::egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/media/app.png"))
        .expect("assets/media/app.png is checked by a test")
}

/// `--test` writes to the console it was started from (spec
/// features/app/diagnostics.md).
#[cfg(all(windows, feature = "vm"))]
pub fn attach_parent_console() {
    win32::attach_parent_console();
}

/// `abort()` in linked C code ends the process without a Rust panic
/// (Windows event 0x40000015): `write` gets the return addresses relative to
/// the program, to be resolved with the symbols of the same build.
#[cfg(all(windows, feature = "vm"))]
pub fn log_aborts(write: fn(&str)) {
    win32::log_aborts(write);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_icon_is_a_large_enough_square() {
        let icon = app_icon();
        assert_eq!(icon.width, icon.height);
        assert!(icon.width >= 256);
    }
}
