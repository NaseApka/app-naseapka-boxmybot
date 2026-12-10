//! Application logic kept apart from the window so it is testable without
//! a display (SPEC.md §Testy).

pub mod app;
#[cfg(feature = "tray")]
pub mod autostart;
pub mod backend;
#[cfg(feature = "tray")]
pub mod background;
pub mod changelog;
pub mod cleanup;
pub mod cli;
pub mod domain_requests;
pub mod domains;
pub mod file_tools;
pub mod i18n;
#[cfg(feature = "tray")]
pub mod ipc;
pub mod list_count;
pub mod output;
pub mod paths;
pub mod ports;
pub mod project_fs;
pub mod projects;
pub mod protected;
pub mod proxy_policy;
pub mod root_choice;
pub mod root_dir;
pub mod secrets;
pub mod settings;
pub mod store;
pub mod tray;
pub mod update;

/// Technical id: directories, registry, pipe and file names.
pub const APP_NAME: &str = "naseapka-mcp-buddy";

/// Name shown to the user.
pub const DISPLAY_NAME: &str = "MCP Buddy";

/// Application version from `Cargo.toml` (SPEC.md §Changelog a verze).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
