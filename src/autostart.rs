//! Start after sign-in (SPEC.md §Běh na pozadí s ikonou). The system is the
//! only source of truth (the registry on Windows, `~/.config/autostart` on
//! Linux, `~/Library/LaunchAgents` on macOS); the choice is not kept in `settings.yaml`.

use std::path::Path;

use crate::store::{State, change_state};

/// Command written to the registry.
pub fn command(exe: &Path) -> String {
    format!("\"{}\" --background", exe.display())
}

/// Id of the LaunchAgent on macOS; the file name is `<id>.plist`.
pub fn agent_id() -> String {
    format!("cz.naseapka.{}", crate::APP_NAME)
}

/// LaunchAgent for macOS. `AbandonProcessGroup`: without it the end of the
/// core would also kill the new version started by an update.
pub fn launch_agent(exe: &Path) -> String {
    let escape = |text: &str| {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>{label}</string>
	<key>ProgramArguments</key>
	<array>
		<string>{exe}</string>
		<string>--background</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
	<key>AbandonProcessGroup</key>
	<true/>
	<key>ProcessType</key>
	<string>Interactive</string>
</dict>
</plist>
"#,
        label = escape(&agent_id()),
        exe = escape(&exe.display().to_string()),
    )
}

#[cfg(windows)]
pub mod system {
    use std::io::{self, ErrorKind};

    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    use crate::i18n::tr_args;

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    fn own_command() -> io::Result<String> {
        Ok(super::command(&std::env::current_exe()?))
    }

    /// On only when the entry starts this very binary.
    pub fn enabled() -> Result<bool, String> {
        let read = || -> io::Result<bool> {
            let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(RUN_KEY)?;
            let value: String = key.get_value(crate::APP_NAME)?;
            Ok(value == own_command()?)
        };
        match read() {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            other => other
                .map_err(|e| tr_args("autostart-read-failed", &[("reason", e.to_string().into())])),
        }
    }

    pub fn set(enabled: bool) -> Result<(), String> {
        let write = || -> io::Result<()> {
            let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY)?;
            if enabled {
                return key.set_value(crate::APP_NAME, &own_command()?);
            }
            match key.delete_value(crate::APP_NAME) {
                Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
                other => other,
            }
        };
        write().map_err(|e| {
            tr_args(
                "autostart-write-failed",
                &[("reason", e.to_string().into())],
            )
        })
    }
}

/// Turns the start after sign-in on once, at the first start after the
/// installation; then only the user changes it (spec ui.md §Nastavení).
pub fn initialize(
    state_path: &Path,
    set: impl FnOnce(bool) -> Result<(), String>,
) -> Result<(), String> {
    change_state(state_path, |state| {
        if !state.autostart_initialized {
            set(true)?;
            state.autostart_initialized = true;
        }
        Ok(())
    })
}

/// Uninstalling: the next installation turns it on again. A broken file is
/// left alone, it must not stop the uninstallation (`platform/R13`).
pub fn forget_initialized(state_path: &Path) -> Result<(), String> {
    let mut state = match State::load(state_path) {
        Ok(state) => state,
        Err(e) => {
            // The clean-up keeps no records (spec features/app/logging.md).
            let _ = e;
            return Ok(());
        }
    };
    let before = state.clone();
    state.autostart_initialized = false;
    if state == before {
        return Ok(());
    }
    state.save(state_path)
}

#[cfg(target_os = "linux")]
pub mod system {
    use crate::desktop;
    use crate::i18n::tr_args;

    fn own_entry() -> Result<String, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        Ok(desktop::entry(&exe, &["--background"], true))
    }

    /// On only when the entry starts this very binary.
    pub fn enabled() -> Result<bool, String> {
        let path = desktop::system::autostart_file()?;
        match std::fs::read_to_string(&path) {
            Ok(text) => Ok(text == own_entry()?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(tr_args(
                "autostart-read-failed",
                &[("reason", e.to_string().into())],
            )),
        }
    }

    pub fn set(enabled: bool) -> Result<(), String> {
        let path = desktop::system::autostart_file()?;
        let written = if enabled {
            desktop::system::write(&path, own_entry()?.as_bytes())
        } else {
            desktop::system::remove(&path)
        };
        written.map_err(|e| {
            tr_args(
                "autostart-write-failed",
                &[("reason", e.to_string().into())],
            )
        })
    }
}

#[cfg(target_os = "macos")]
pub mod system {
    use std::io::{self, ErrorKind};
    use std::path::PathBuf;

    use crate::i18n::{tr, tr_args};

    fn file() -> Result<PathBuf, String> {
        let dirs = directories::BaseDirs::new().ok_or_else(|| tr("home-not-found"))?;
        Ok(dirs
            .home_dir()
            .join("Library/LaunchAgents")
            .join(format!("{}.plist", super::agent_id())))
    }

    fn own_agent() -> io::Result<String> {
        Ok(super::launch_agent(&std::env::current_exe()?))
    }

    /// On only when the agent starts this very binary.
    pub fn enabled() -> Result<bool, String> {
        let path = file()?;
        let read = || -> io::Result<bool> { Ok(std::fs::read_to_string(&path)? == own_agent()?) };
        match read() {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            other => other
                .map_err(|e| tr_args("autostart-read-failed", &[("reason", e.to_string().into())])),
        }
    }

    /// The system reads the directory at sign-in; nothing starts or stops now.
    pub fn set(enabled: bool) -> Result<(), String> {
        let path = file()?;
        let write = || -> io::Result<()> {
            if enabled {
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                return std::fs::write(&path, own_agent()?);
            }
            match std::fs::remove_file(&path) {
                Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
                other => other,
            }
        };
        write().map_err(|e| {
            tr_args(
                "autostart-write-failed",
                &[("reason", e.to_string().into())],
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_agent_escapes_the_path_and_survives_an_update() {
        let agent = launch_agent(Path::new("/Users/jan/A & B/app"));
        assert!(agent.contains("<string>/Users/jan/A &amp; B/app</string>"));
        assert!(agent.contains("<string>--background</string>"));
        assert!(agent.contains("<key>AbandonProcessGroup</key>\n\t<true/>"));
    }

    #[test]
    fn turned_on_once_and_again_after_reinstalling() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data/state.yaml");
        let calls = std::cell::RefCell::new(Vec::new());
        let start = || {
            initialize(&path, |on| {
                calls.borrow_mut().push(on);
                Ok(())
            })
            .unwrap();
        };
        forget_initialized(&path).unwrap();
        assert!(!path.exists());
        start();
        start(); // the user may have turned it off meanwhile
        assert_eq!(*calls.borrow(), [true]);
        forget_initialized(&path).unwrap();
        start();
        assert_eq!(*calls.borrow(), [true, true]);
    }

    #[test]
    fn broken_state_does_not_stop_the_uninstallation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.yaml");
        std::fs::write(&path, "nonsense: [").unwrap();
        forget_initialized(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "nonsense: [");
    }

    #[test]
    fn failure_is_tried_again_at_the_next_start() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.yaml");
        assert!(initialize(&path, |_| Err("registry".into())).is_err());
        assert!(!State::load(&path).unwrap().autostart_initialized);
    }

    #[test]
    fn path_is_quoted_and_starts_in_background() {
        assert_eq!(
            command(Path::new(r"C:\Users\Jan Novák\app.exe")),
            r#""C:\Users\Jan Novák\app.exe" --background"#
        );
    }
}
