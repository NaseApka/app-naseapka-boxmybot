//! Application logic kept apart from the window so it is testable without
//! a display (SPEC.md §Testy).

#[cfg(feature = "mcp")]
pub mod access;
#[cfg(feature = "mcp")]
pub mod agents;
pub mod antivirus;
pub mod app;
#[cfg(feature = "tray")]
pub mod autostart;
pub mod backend;
#[cfg(feature = "tray")]
pub mod background;
pub mod changelog;
pub mod cleanup;
pub mod cli;
#[cfg(feature = "mcp")]
pub mod connect;
pub mod desktop;
pub mod domain_requests;
pub mod domains;
pub mod file_tools;
#[cfg(feature = "vm")]
pub mod gate;
pub mod i18n;
#[cfg(unix)]
pub mod installation;
#[cfg(feature = "tray")]
pub mod ipc;
#[cfg(feature = "vm")]
pub mod linux;
pub mod linux_sizes;
pub mod list_count;
#[cfg(feature = "mcp")]
pub mod mcp;
pub mod missing;
pub mod missing_dialog;
pub mod output;
pub mod paths;
pub mod ports;
pub mod project_access;
pub mod project_detail;
pub mod project_fs;
pub mod project_requests;
pub mod projects;
pub mod protected;
pub mod proxy_policy;
#[cfg(feature = "vm")]
pub mod published;
pub mod root_choice;
pub mod root_dir;
pub mod secrets;
pub mod settings;
#[cfg(feature = "vm")]
pub mod sftp;
pub mod store;
pub mod style;
#[cfg(feature = "mcp")]
pub mod tools;
pub mod tray;
#[cfg(feature = "tray")]
pub mod tray_promote;
pub mod update;
pub mod vault;
#[cfg(feature = "vm")]
pub mod vm_link;
#[cfg(feature = "vm")]
pub mod vm_process;
#[cfg(feature = "vm")]
pub mod vm_speed;
#[cfg(all(windows, feature = "vm"))]
mod win32;

/// Technical id: directories, registry, pipe and file names.
pub const APP_NAME: &str = "naseapka-mcp-buddy";

/// Name shown to the user.
pub const DISPLAY_NAME: &str = "MCP Buddy";

/// Application version from `Cargo.toml` (SPEC.md §Changelog a verze).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Icon of the window (SPEC.md §Ikona appky); the Windows binary and installer
/// get theirs from the same file at build time.
pub fn app_icon() -> eframe::egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/app.png"))
        .expect("assets/app.png is checked by a test")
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
