//! The tray icon visible directly in the taskbar after the installation, once
//! (spec ui.md §Ikona v oznamovací oblasti, `ui/R6`). Windows 11 keeps the
//! choice per program in `HKCU\Control Panel\NotifyIconSettings\<id>`, an entry
//! it creates after the icon is shown the first time. The app sets
//! `IsPromoted` once and then leaves the user's choice alone.

use std::path::Path;

use crate::store::change_state;

/// The entry of this program among `(key, ExecutablePath)` pairs. Windows
/// writes the path as it was started, letters may differ in case.
pub fn own_entry<'a>(entries: &'a [(String, String)], exe: &Path) -> Option<&'a str> {
    let exe = exe.to_string_lossy().to_lowercase();
    let found = entries.iter().find(|(_, path)| path.to_lowercase() == exe);
    found.map(|(key, _)| key.as_str())
}

/// Promotes the icon, unless it was done already. `promote` returns false
/// when Windows has no entry for the program (yet, or Windows 10): it is tried
/// again at the next start, without telling the user.
pub fn initialize(
    state_path: &Path,
    promote: impl FnOnce() -> Result<bool, String>,
) -> Result<(), String> {
    change_state(state_path, |state| {
        if !state.tray_promoted && promote()? {
            state.tray_promoted = true;
        }
        Ok(())
    })
}

#[cfg(windows)]
pub mod system {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};

    const SETTINGS: &str = r"Control Panel\NotifyIconSettings";

    /// Sets `IsPromoted` of this program; false when there is no entry.
    pub fn promote() -> Result<bool, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let Ok(settings) = hkcu.open_subkey_with_flags(SETTINGS, KEY_READ) else {
            return Ok(false); // Windows 10 has no such key
        };
        let entries: Vec<(String, String)> = settings
            .enum_keys()
            .filter_map(Result::ok)
            .filter_map(|name| {
                let key = settings.open_subkey(&name).ok()?;
                let path: String = key.get_value("ExecutablePath").ok()?;
                Some((name, path))
            })
            .collect();
        let Some(name) = super::own_entry(&entries, &exe) else {
            return Ok(false);
        };
        let key = settings
            .open_subkey_with_flags(name, KEY_SET_VALUE)
            .map_err(|e| format!("{SETTINGS}\\{name}: {e}"))?;
        key.set_value("IsPromoted", &1u32)
            .map_err(|e| format!("{SETTINGS}\\{name}: {e}"))?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::State;

    #[test]
    fn own_entry_is_found_by_path_in_any_case() {
        let entries = [
            ("1".to_owned(), r"C:\Other\a.exe".to_owned()),
            (
                "2".to_owned(),
                r"C:\Users\Jan\AppData\Local\Programs\B\b.exe".to_owned(),
            ),
        ];
        let exe = Path::new(r"c:\users\jan\appdata\local\programs\b\B.EXE");
        assert_eq!(own_entry(&entries, exe), Some("2"));
        assert_eq!(own_entry(&entries, Path::new(r"C:\c.exe")), None);
    }

    #[test]
    fn promoted_once_and_tried_again_while_windows_has_no_entry() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.yaml");
        initialize(&path, || Ok(false)).unwrap();
        assert!(!State::load(&path).unwrap().tray_promoted);
        initialize(&path, || Ok(true)).unwrap();
        assert!(State::load(&path).unwrap().tray_promoted);
        // The user may have hidden it since: it is not promoted again.
        initialize(&path, || panic!("promoted twice")).unwrap();
    }
}
