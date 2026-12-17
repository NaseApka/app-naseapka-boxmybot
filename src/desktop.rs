//! Freedesktop entries on Linux (SPEC.md §Instalace na Linuxu): the app in
//! the app list and its start after sign-in. The entry text is plain code
//! tested everywhere; `system` writes the files.

use std::path::Path;

/// Id of the app on the desktop: name of the entries and of the icon, and
/// the window's app id (Wayland) and class (X11), so the desktop pairs the
/// window with the entry.
pub fn desktop_id() -> String {
    format!("cz.naseapka.{}", crate::APP_NAME)
}

/// File name of the app list entry and of the autostart entry.
pub fn file_name() -> String {
    format!("{}.desktop", desktop_id())
}

/// One argument of `Exec=`: always quoted, with the escapes of the Desktop
/// Entry Specification (inside quotes, then once more for the string value).
fn exec_argument(arg: &str) -> String {
    let mut quoted = String::from("\"");
    for c in arg.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted.push('"');
    quoted.replace('\\', "\\\\")
}

/// `Exec=` value starting `exe` with `args`.
pub fn exec_line(exe: &Path, args: &[&str]) -> String {
    std::iter::once(exec_argument(&exe.to_string_lossy()))
        .chain(args.iter().map(|a| exec_argument(a)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Text of an entry. `autostart`: the start after sign-in, without the app
/// list.
pub fn entry(exe: &Path, args: &[&str], autostart: bool) -> String {
    let mut text = format!(
        "[Desktop Entry]\nType=Application\nVersion=1.5\nName={name}\nExec={exec}\n\
         Icon={id}\nTerminal=false\nStartupWMClass={id}\n",
        name = crate::APP_NAME,
        id = desktop_id(),
        exec = exec_line(exe, args),
    );
    if autostart {
        text.push_str("NoDisplay=true\nX-GNOME-Autostart-enabled=true\n");
    } else {
        text.push_str("Categories=Utility;\n");
    }
    text
}

#[cfg(target_os = "linux")]
pub mod system {
    use std::io;
    use std::path::PathBuf;

    use directories::BaseDirs;

    use crate::i18n::tr;

    fn base() -> Result<BaseDirs, String> {
        BaseDirs::new().ok_or_else(|| tr("home-not-found"))
    }

    /// `~/.config/autostart/<entry>`.
    pub fn autostart_file() -> Result<PathBuf, String> {
        Ok(base()?
            .config_dir()
            .join("autostart")
            .join(super::file_name()))
    }

    /// `~/.local/share/applications/<entry>`.
    pub fn app_list_file() -> Result<PathBuf, String> {
        Ok(base()?
            .data_dir()
            .join("applications")
            .join(super::file_name()))
    }

    /// `~/.local/share/icons/hicolor/256x256/apps/<id>.png`.
    pub fn icon_file() -> Result<PathBuf, String> {
        Ok(base()?
            .data_dir()
            .join("icons/hicolor/256x256/apps")
            .join(format!("{}.png", super::desktop_id())))
    }

    /// Writes through a temporary file: a reader never sees half of it.
    pub fn write(path: &std::path::Path, bytes: &[u8]) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temp = path.with_extension("tmp");
        std::fs::write(&temp, bytes)?;
        std::fs::rename(&temp, path)
    }

    /// Missing is not an error.
    pub fn remove(path: &std::path::Path) -> io::Result<()> {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }

    /// Puts this binary into the app list with the app's icon
    /// (`--register`, run by the install script).
    pub fn register() -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let describe = |path: &std::path::Path, e: io::Error| format!("{}: {e}", path.display());
        let icon = icon_file()?;
        write(&icon, include_bytes!("../assets/media/app.png")).map_err(|e| describe(&icon, e))?;
        let entry = app_list_file()?;
        write(&entry, super::entry(&exe, &[], false).as_bytes()).map_err(|e| describe(&entry, e))
    }

    /// Removes the app list entry and the icon (uninstall).
    pub fn unregister() -> Result<(), String> {
        for path in [app_list_file()?, icon_file()?] {
            remove(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exec_quotes_and_escapes_twice() {
        assert_eq!(
            exec_line(Path::new("/home/jan $x/app"), &["--background"]),
            r#""/home/jan \\$x/app" "--background""#
        );
        assert_eq!(exec_argument(r"a\b"), r#""a\\\\b""#);
    }

    #[test]
    fn autostart_entry_is_hidden_from_the_app_list() {
        let text = entry(Path::new("/x/app"), &["--background"], true);
        assert!(text.starts_with("[Desktop Entry]\n"));
        assert!(text.contains("\nExec=\"/x/app\" \"--background\"\n"));
        assert!(text.contains("\nNoDisplay=true\n"));
        assert!(!entry(Path::new("/x/app"), &[], false).contains("NoDisplay"));
    }
}
