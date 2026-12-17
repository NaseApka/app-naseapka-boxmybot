//! Clean-up before uninstalling (SPEC.md §Instalátor pro Windows): removes
//! what the app created outside its own directories. The uninstaller deletes
//! the directories itself afterwards.

use std::path::Path;

/// What the clean-up could not remove.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Left {
    /// Why passwords stayed in the store of the system.
    pub passwords: Option<String>,
    /// The other items with the reason.
    pub others: Vec<String>,
}

impl Left {
    pub fn is_empty(&self) -> bool {
        self.passwords.is_none() && self.others.is_empty()
    }
}

/// Can be repeated; an item that no longer exists is not an error. Goes on
/// after a failed item (spec macos.md §Odinstalace). `delete_data`: the user
/// also chose to delete data.
pub fn clean(delete_data: bool) -> Left {
    let _ = delete_data;
    #[cfg_attr(not(core_process), allow(unused_mut))]
    let mut left = Left::default();
    #[cfg(core_process)]
    {
        let others = &mut left.others;
        others.extend(crate::autostart::system::set(false).err());
        #[cfg(windows)]
        others.extend(crate::tray::sender::unregister().err());
        #[cfg(feature = "mcp")]
        match crate::paths::dir(crate::paths::Kind::LocalData) {
            Ok(dir) => others.extend(crate::agent_setup::remove_copy(&dir).err()),
            Err(e) => others.push(e.to_string()),
        }
        // The installer has already ended the app and the emulator with it.
        #[cfg(all(windows, feature = "vm"))]
        others.extend(crate::vm_process::delete_profile().err());
        let forgotten =
            crate::store::state_path().and_then(|path| crate::autostart::forget_initialized(&path));
        others.extend(forgotten.err());
        left.passwords = crate::vault::open().and_then(|v| v.clear()).err();
    }
    left
}

/// [`clean`] for the uninstaller of Windows, which shows one line.
pub fn run(delete_data: bool) -> Result<(), String> {
    let left = clean(delete_data);
    if left.is_empty() {
        return Ok(());
    }
    let all: Vec<String> = left.passwords.into_iter().chain(left.others).collect();
    Err(all.join("; "))
}

/// Writes the reason of a failure for the uninstaller. NSIS reads UTF-16LE.
pub fn write_report(path: &Path, reason: &str) -> std::io::Result<()> {
    let bytes: Vec<u8> = std::iter::once(0xFEFF)
        .chain(reason.encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect();
    std::fs::write(path, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_is_utf16le_with_bom() {
        let path = std::env::temp_dir().join(format!("cleanup-{}.txt", std::process::id()));
        write_report(&path, "ž").unwrap();
        let bytes = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(bytes, [0xFF, 0xFE, 0x7E, 0x01]);
    }
}
