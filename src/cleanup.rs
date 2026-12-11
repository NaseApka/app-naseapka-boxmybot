//! Clean-up before uninstalling (SPEC.md §Instalátor pro Windows): removes
//! what the app created outside its own directories. The uninstaller deletes
//! the directories itself afterwards.

use std::path::Path;

/// Can be repeated; an item that no longer exists is not an error. The app
/// adds its own items; `delete_data`: the user also chose to delete data.
pub fn run(delete_data: bool) -> Result<(), String> {
    let _ = delete_data;
    #[cfg(core_process)]
    {
        crate::autostart::system::set(false)?;
        crate::vault::open()?.clear()?;
        // The installer has already ended the app and the emulator with it.
        #[cfg(all(windows, feature = "vm"))]
        crate::vm_process::delete_profile()?;
        crate::autostart::forget_initialized(&crate::store::state_path()?)?;
    }
    Ok(())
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
