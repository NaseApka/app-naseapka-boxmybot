//! Application logic kept apart from the window so it is testable without
//! a display (SPEC.md §Testy).

pub mod app;
pub mod changelog;
pub mod cli;
pub mod list_count;

/// Human-readable application name shown in the window title.
pub const APP_NAME: &str = "naseapka-mcp-buddy";

/// Application version from `Cargo.toml` (SPEC.md §Changelog a verze).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Greeting for the given name; an empty name greets the world.
pub fn greeting(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        "Ahoj, světe!".to_owned()
    } else {
        format!("Ahoj, {name}!")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(greeting(" Jana "), "Ahoj, Jana!");
    }

    #[test]
    fn empty_name_greets_world() {
        assert_eq!(greeting("   "), "Ahoj, světe!");
    }
}
