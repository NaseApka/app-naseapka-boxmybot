//! Where the app is installed outside Windows, its replacement by an update
//! and its removal (SPEC.md §Instalace na Linuxu a macOS). On Windows the
//! installer does all of it.

use std::path::{Path, PathBuf};

/// Linux: `~/.local/lib/<app-id>/<app-id>` gives the directory. A binary
/// anywhere else (a build, an unpacked archive) is not installed.
pub fn linux_dir(exe: &Path, home: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    let expected = home.join(".local/lib").join(crate::APP_NAME);
    (exe.file_name()? == crate::APP_NAME && dir == expected).then(|| dir.to_path_buf())
}

/// macOS: `…/<Name>.app/Contents/MacOS/<app-id>` gives the bundle. A bundle
/// run from the disk image or from a translocated copy is not installed.
pub fn macos_bundle(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let installed = exe.file_name()? == crate::APP_NAME
        && macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app"
        && !bundle.starts_with("/Volumes")
        && !bundle.to_string_lossy().contains("/AppTranslocation/");
    installed.then(|| bundle.to_path_buf())
}

/// What the uninstall removes as the program: the directory on Linux, the
/// bundle on macOS. `None` on Windows and when the app is not installed.
pub fn program_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    if cfg!(target_os = "linux") {
        linux_dir(&exe, directories::BaseDirs::new()?.home_dir())
    } else if cfg!(target_os = "macos") {
        macos_bundle(&exe)
    } else {
        None
    }
}

/// Sibling of the program directory, `<dir>.<suffix>`.
fn sibling(dir: &Path, suffix: &str) -> PathBuf {
    let mut name = dir.file_name().unwrap_or_default().to_os_string();
    name.push(".");
    name.push(suffix);
    dir.with_file_name(name)
}

fn remove_dir(path: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("{}: {e}", path.display()))
        }
        _ => Ok(()),
    }
}

/// Unpacks `archive` (the Linux `.tar.gz` of a release) next to `dir` and
/// swaps the directories; the previous version stays in `<dir>.old` until
/// the new one starts. On failure `dir` is as before. Returns the new binary.
pub fn replace(dir: &Path, archive: &Path) -> Result<PathBuf, String> {
    let (new, old) = (sibling(dir, "new"), sibling(dir, "old"));
    remove_dir(&new)?;
    remove_dir(&old)?;
    std::fs::create_dir(&new).map_err(|e| format!("{}: {e}", new.display()))?;
    let unpacked = std::process::Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(&new)
        .args(["--strip-components=1", "--no-same-owner"])
        .status()
        .map_err(|e| format!("tar: {e}"))?;
    let exe = new.join(crate::APP_NAME);
    if !unpacked.success() || !exe.is_file() {
        let _ = std::fs::remove_dir_all(&new);
        return Err(format!("tar: {unpacked}, {} missing", exe.display()));
    }
    std::fs::rename(dir, &old).map_err(|e| format!("{}: {e}", dir.display()))?;
    if let Err(e) = std::fs::rename(&new, dir) {
        let back = std::fs::rename(&old, dir);
        return Err(format!("{}: {e} (back: {back:?})", dir.display()));
    }
    Ok(dir.join(crate::APP_NAME))
}

/// Removes the previous version left by `replace`; the new one calls it
/// right after the update.
pub fn remove_previous() {
    if let Some(dir) = program_dir()
        && let Err(e) = remove_dir(&sibling(&dir, "old"))
    {
        eprintln!("cannot remove the previous version: {e}");
    }
}

/// Uninstall from the window (Linux and macOS, SPEC.md §Instalace na Linuxu
/// a macOS): the same clean-up as the Windows uninstaller, the app list
/// entry, the program and, when chosen, the user's data. The caller has
/// already stopped the running app. Goes on after a failed item and reports
/// all of them.
pub fn uninstall(delete_data: bool) -> Result<(), String> {
    let program = program_dir().ok_or_else(|| crate::i18n::tr("uninstall-not-installed"))?;
    let mut failed = vec![];
    if let Err(e) = crate::cleanup::run(delete_data) {
        failed.push(e);
    }
    #[cfg(target_os = "linux")]
    if let Err(e) = crate::desktop::system::unregister() {
        failed.push(e);
    }
    if let Err(e) = remove_dir(&program) {
        failed.push(e);
    }
    if delete_data {
        use crate::paths::{self, Kind};
        for kind in [Kind::Config, Kind::Data, Kind::LocalData, Kind::Cache] {
            match paths::dir(kind) {
                Ok(dir) => failed.extend(remove_dir(&dir).err()),
                Err(e) => failed.push(e.to_string()),
            }
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: &str = crate::APP_NAME;

    #[test]
    fn linux_install_is_only_the_agreed_place() {
        let home = Path::new("/home/jan");
        let dir = home.join(".local/lib").join(APP);
        assert_eq!(linux_dir(&dir.join(APP), home), Some(dir.clone()));
        assert_eq!(linux_dir(&dir.join("other"), home), None);
        assert_eq!(linux_dir(&home.join("Stažené").join(APP), home), None);
    }

    #[test]
    fn macos_bundle_but_not_from_the_disk_image() {
        let exe = |bundle: &str| PathBuf::from(format!("{bundle}/Contents/MacOS/{APP}"));
        let apps = "/Users/jan/Applications/X.app";
        assert_eq!(macos_bundle(&exe(apps)), Some(PathBuf::from(apps)));
        assert_eq!(macos_bundle(&exe("/Volumes/X/X.app")), None);
        assert_eq!(
            macos_bundle(&exe("/private/var/folders/x/AppTranslocation/1/d/X.app")),
            None
        );
        assert_eq!(macos_bundle(Path::new("/usr/bin/x")), None);
    }

    #[test]
    fn replace_swaps_and_keeps_the_previous_version() {
        let root = std::env::temp_dir().join(format!("installation-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (dir, source) = (root.join(APP), root.join("pkg"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(APP), "old").unwrap();
        std::fs::create_dir_all(&source).unwrap();
        std::fs::write(source.join(APP), "new").unwrap();
        let archive = root.join("pkg.tar.gz");
        let packed = std::process::Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(&root)
            .arg("pkg")
            .status()
            .unwrap();
        assert!(packed.success());

        let exe = replace(&dir, &archive).unwrap();
        assert_eq!(std::fs::read_to_string(exe).unwrap(), "new");
        assert_eq!(
            std::fs::read_to_string(sibling(&dir, "old").join(APP)).unwrap(),
            "old"
        );

        // A broken archive leaves the installed version alone.
        std::fs::write(&archive, "not gzip").unwrap();
        assert!(replace(&dir, &archive).is_err());
        assert_eq!(std::fs::read_to_string(dir.join(APP)).unwrap(), "new");
        assert!(!sibling(&dir, "new").exists());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
