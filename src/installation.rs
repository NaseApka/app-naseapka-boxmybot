//! Where the app is installed outside Windows, its replacement by an update
//! and its removal (SPEC.md §Instalace na Linuxu a macOS). On Windows the
//! installer does all of it.

use std::path::{Path, PathBuf};

use crate::cleanup::Left;

/// Linux: `~/.local/lib/<app-id>/<app-id>` gives the directory. A binary
/// anywhere else (a build, an unpacked archive) is not installed.
pub fn linux_dir(exe: &Path, home: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    let expected = home.join(".local/lib").join(crate::APP_NAME);
    (exe.file_name()? == crate::APP_NAME && dir == expected).then(|| dir.to_path_buf())
}

/// macOS: `…/<Name>.app/Contents/MacOS/<app-id>` gives the bundle.
fn bundle_of(exe: &Path) -> Option<&Path> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    (exe.file_name()? == crate::APP_NAME
        && macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app")
        .then_some(bundle)
}

/// The installed bundle: in `~/Applications` (install script) or in
/// `/Applications` (dragged there from the disk image).
pub fn macos_bundle(exe: &Path, home: &Path) -> Option<PathBuf> {
    let bundle = bundle_of(exe)?;
    let dir = bundle.parent()?;
    (dir == home.join("Applications") || dir == Path::new("/Applications"))
        .then(|| bundle.to_path_buf())
}

/// A bundle run right from the disk image, or from the temporary place macOS
/// moves a downloaded app to (App Translocation). It must not run there.
pub fn macos_misplaced(exe: &Path) -> bool {
    bundle_of(exe).is_some_and(|bundle| {
        bundle.starts_with("/Volumes") || bundle.to_string_lossy().contains("/AppTranslocation/")
    })
}

/// What the uninstall removes as the program: the directory on Linux, the
/// bundle on macOS. `None` on Windows and when the app is not installed.
pub fn program_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    if cfg!(target_os = "linux") {
        linux_dir(&exe, directories::BaseDirs::new()?.home_dir())
    } else if cfg!(target_os = "macos") {
        macos_bundle(&exe, directories::BaseDirs::new()?.home_dir())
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

fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let status = std::process::Command::new(program)
        .args(args)
        .status()
        .map_err(|e| format!("{program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program}: {status}"))
    }
}

/// Linux: the `.tar.xz` of a release into `new`.
fn unpack_archive(archive: &Path, new: &Path) -> Result<(), String> {
    std::fs::create_dir(new).map_err(|e| format!("{}: {e}", new.display()))?;
    run(
        "tar",
        &[
            "-xf".as_ref(),
            archive.as_ref(),
            "-C".as_ref(),
            new.as_ref(),
            "--strip-components=1".as_ref(),
            "--no-same-owner".as_ref(),
        ],
    )
}

/// macOS: the bundle from the `.dmg` of a release into `new`, with its
/// signature checked.
fn unpack_image(image: &Path, new: &Path) -> Result<(), String> {
    let mount = sibling(image, "mnt");
    std::fs::create_dir_all(&mount).map_err(|e| format!("{}: {e}", mount.display()))?;
    run(
        "hdiutil",
        &[
            "attach".as_ref(),
            "-nobrowse".as_ref(),
            "-readonly".as_ref(),
            "-quiet".as_ref(),
            "-mountpoint".as_ref(),
            mount.as_ref(),
            image.as_ref(),
        ],
    )?;
    let bundle = mount.join(format!("{}.app", crate::APP_NAME));
    let copied = run("ditto", &[bundle.as_ref(), new.as_ref()]);
    if let Err(e) = run(
        "hdiutil",
        &["detach".as_ref(), "-quiet".as_ref(), mount.as_ref()],
    ) {
        crate::events::warning("installation", "detach-image-failed")
            .detail(e)
            .send();
    }
    copied?;
    run(
        "codesign",
        &[
            "--verify".as_ref(),
            "--deep".as_ref(),
            "--strict".as_ref(),
            new.as_ref(),
        ],
    )
}

/// Puts the version from `package` (`.tar.xz` on Linux, `.dmg` on macOS) in
/// place of `dir`; the previous one stays in `<dir>.old` until the new one
/// starts. On failure `dir` is as before. Returns the new binary. An
/// interruption at any moment leaves a complete version in `dir`
/// (SPEC.md §Přerušená výměna).
pub fn replace(dir: &Path, package: &Path) -> Result<PathBuf, String> {
    if cfg!(target_os = "macos") {
        let exe = Path::new("Contents/MacOS").join(crate::APP_NAME);
        replace_with(dir, &exe, |new| unpack_image(package, new))
    } else {
        let exe = Path::new(crate::APP_NAME);
        replace_with(dir, exe, |new| unpack_archive(package, new))
    }
}

fn replace_with(
    dir: &Path,
    exe: &Path,
    unpack: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let (new, old) = (sibling(dir, "new"), sibling(dir, "old"));
    remove_dir(&new)?;
    remove_dir(&old)?;
    let unpacked = unpack(&new).and_then(|()| {
        let exe = new.join(exe);
        if exe.is_file() {
            Ok(())
        } else {
            Err(format!("{} missing", exe.display()))
        }
    });
    if let Err(e) = unpacked.and_then(|()| put_in_place(&new, dir)) {
        let _ = std::fs::remove_dir_all(&new);
        return Err(e);
    }
    // `new` now holds the previous version; it is complete, so a rename is
    // safe at any moment.
    std::fs::rename(&new, &old).map_err(|e| format!("{}: {e}", new.display()))?;
    Ok(dir.join(exe))
}

/// Writes `new` to disk and puts it at `dir` in one step: swaps them when
/// `dir` exists (the previous version ends up in `new`), renames otherwise.
/// A file system that cannot swap fails with `atomic-swap-unsupported` and
/// leaves both as they were.
pub fn put_in_place(new: &Path, dir: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use rustix::fs::{CWD, RenameFlags, renameat_with};
        rustix::fs::sync();
        if !dir.exists() {
            return std::fs::rename(new, dir).map_err(|e| format!("{}: {e}", dir.display()));
        }
        renameat_with(CWD, new, CWD, dir, RenameFlags::EXCHANGE).map_err(|e| {
            if e == rustix::io::Errno::INVAL || e == rustix::io::Errno::NOTSUP {
                format!("atomic-swap-unsupported: {}: {e}", dir.display())
            } else {
                format!("{}: {e}", dir.display())
            }
        })?;
        rustix::fs::sync();
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let _ = (new, dir);
        Err("atomic-swap-unsupported".into())
    }
}

/// Puts back the previous version left by `replace` when the new one cannot
/// be started; swaps them in one step as well.
pub fn restore(dir: &Path) -> Result<(), String> {
    let (new, old) = (sibling(dir, "new"), sibling(dir, "old"));
    put_in_place(&old, dir)?;
    std::fs::rename(&old, &new).map_err(|e| format!("{}: {e}", old.display()))?;
    remove_dir(&new)
}

/// Removes what an update or an interrupted one left next to the program
/// (`<dir>.old`, `<dir>.new`). The installed app calls it at every start once
/// it is the only running instance.
pub fn remove_previous() {
    if let Some(dir) = program_dir() {
        for suffix in ["old", "new"] {
            if let Err(e) = remove_dir(&sibling(&dir, suffix)) {
                crate::events::warning("installation", "remove-previous-failed")
                    .detail(e)
                    .send();
            }
        }
    }
}

/// `--swap-installation` for the install script: the binary run from
/// `<dir>.new` puts its directory at `<dir>` in one step. The previous
/// version, if any, ends up in `<dir>.new`, which the script deletes.
pub fn swap_installation() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // macOS: `<Name>.app.new/Contents/MacOS/<app-id>`.
    let levels = if cfg!(target_os = "macos") { 3 } else { 1 };
    let new = exe
        .ancestors()
        .nth(levels)
        .map(Path::to_path_buf)
        .ok_or_else(|| format!("{}: not in a program directory", exe.display()))?;
    let dir = staged_target(&new).ok_or_else(|| format!("{}: not <dir>.new", new.display()))?;
    put_in_place(&new, &dir)
}

/// `<dir>.new` gives `<dir>`.
fn staged_target(new: &Path) -> Option<PathBuf> {
    let name = new.file_name()?.to_str()?;
    let base = name.strip_suffix(".new").filter(|b| !b.is_empty())?;
    Some(new.with_file_name(base))
}

/// Bytes the user's data take on the disk: the directories that `uninstall`
/// deletes with the data. Disks of Linux are sparse, so allocated blocks count.
pub fn user_data_size() -> u64 {
    use crate::paths::{self, Kind};
    let mut dirs: Vec<PathBuf> = vec![];
    for kind in [Kind::Config, Kind::Data, Kind::LocalData, Kind::Cache] {
        if let Ok(dir) = paths::dir(kind)
            && !dirs.contains(&dir)
        {
            dirs.push(dir);
        }
    }
    dirs.iter().map(|dir| allocated(dir)).sum()
}

#[cfg(unix)]
fn allocated(path: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    let inside = if meta.is_dir() {
        std::fs::read_dir(path)
            .map(|entries| entries.flatten().map(|e| allocated(&e.path())).sum())
            .unwrap_or(0)
    } else {
        0
    };
    meta.blocks() * 512 + inside
}

/// Uninstall from the window (Linux and macOS, SPEC.md §Instalace na Linuxu
/// a macOS): the same clean-up as the Windows uninstaller, the app list
/// entry, the program and, when chosen, the user's data. The caller has
/// already stopped the running app. Goes on after a failed item and reports
/// all of them.
pub fn uninstall(delete_data: bool) -> Result<Left, String> {
    let program = program_dir().ok_or_else(|| crate::i18n::tr("uninstall-not-installed"))?;
    let mut left = crate::cleanup::clean(delete_data);
    #[cfg(target_os = "linux")]
    left.others
        .extend(crate::desktop::system::unregister().err());
    left.others.extend(remove_dir(&program).err());
    if delete_data {
        use crate::paths::{self, Kind};
        for kind in [Kind::Config, Kind::Data, Kind::LocalData, Kind::Cache] {
            match paths::dir(kind) {
                Ok(dir) => left.others.extend(remove_dir(&dir).err()),
                Err(e) => left.others.push(e.to_string()),
            }
        }
    }
    Ok(left)
}

/// Copy of the app icon for the result of the uninstall, which removes the
/// program (macOS: `Contents/Resources/app.icns`). The caller deletes it.
pub fn keep_icon() -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let icon = program_dir()?.join("Contents/Resources/app.icns");
    let copy = std::env::temp_dir().join(format!("{}-uninstall.icns", crate::APP_NAME));
    std::fs::copy(icon, &copy).ok()?;
    Some(copy)
}

/// Text of the result of the uninstall from the window (SPEC.md §Instalace
/// na Linuxu a macOS, spec macos.md §Odinstalace): done, or what was left,
/// or why it failed.
pub fn uninstall_report(result: &Result<Left, String>, delete_data: bool) -> String {
    use crate::i18n::{tr, tr_args};
    match result {
        Ok(left) => {
            let mut parts = if left.is_empty() {
                vec![tr_args(
                    "uninstall-done",
                    &[("app", crate::DISPLAY_NAME.into())],
                )]
            } else {
                vec![crate::uninstall_report::text(left)]
            };
            if !delete_data {
                parts.push(tr("uninstall-data-kept"));
            }
            let note = tr("uninstall-done-note");
            if !note.trim().is_empty() {
                parts.push(note);
            }
            parts.join("\n\n")
        }
        Err(reason) => tr_args("uninstall-failed", &[("reason", reason.clone().into())]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uninstall_report_says_what_stayed() {
        crate::i18n::apply(Some("cs"));
        let done = format!("{} je odinstalovaný.", crate::DISPLAY_NAME);
        let kept = uninstall_report(&Ok(Left::default()), false);
        assert!(kept.starts_with(&done), "{kept}");
        assert!(kept.contains("Nastavení a data zůstala"), "{kept}");
        assert!(kept.contains("Složky projektů zůstaly"), "{kept}");
        let deleted = uninstall_report(&Ok(Left::default()), true);
        assert!(!deleted.contains("Nastavení a data zůstala"), "{deleted}");
        assert!(deleted.contains("Codexu"), "{deleted}");
    }

    #[test]
    fn uninstall_report_lists_all_failures() {
        crate::i18n::apply(Some("cs"));
        let left = Left {
            passwords: None,
            others: vec!["první".into(), "druhá".into()],
        };
        let report = uninstall_report(&Ok(left), true);
        assert!(
            report.contains("první") && report.contains("druhá"),
            "{report}"
        );
        let failed = uninstall_report(&Err("nejde".into()), true);
        assert!(failed.starts_with("Odinstalace se nepovedla"), "{failed}");
    }

    const APP: &str = crate::APP_NAME;

    #[cfg(unix)]
    #[test]
    fn size_counts_nested_files_but_not_the_targets_of_links() {
        let dir = std::env::temp_dir().join(format!("{APP}-size-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("in")).unwrap();
        std::fs::write(dir.join("in/big"), vec![1u8; 1 << 20]).unwrap();
        std::os::unix::fs::symlink(dir.join("in"), dir.join("link")).unwrap();
        let size = allocated(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!((1 << 20..2 << 20).contains(&size), "{size}");
        assert_eq!(allocated(&dir), 0, "a missing directory takes nothing");
    }

    #[test]
    fn linux_install_is_only_the_agreed_place() {
        let home = Path::new("/home/jan");
        let dir = home.join(".local/lib").join(APP);
        assert_eq!(linux_dir(&dir.join(APP), home), Some(dir.clone()));
        assert_eq!(linux_dir(&dir.join("other"), home), None);
        assert_eq!(linux_dir(&home.join("Stažené").join(APP), home), None);
    }

    #[test]
    fn macos_install_is_only_in_applications() {
        let home = Path::new("/Users/jan");
        let exe = |bundle: &str| PathBuf::from(format!("{bundle}/Contents/MacOS/{APP}"));
        for installed in ["/Users/jan/Applications/X.app", "/Applications/X.app"] {
            let found = macos_bundle(&exe(installed), home);
            assert_eq!(found, Some(PathBuf::from(installed)));
            assert!(!macos_misplaced(&exe(installed)));
        }
        for misplaced in [
            "/Volumes/X/X.app",
            "/private/var/folders/x/AppTranslocation/1/d/X.app",
        ] {
            assert_eq!(macos_bundle(&exe(misplaced), home), None);
            assert!(macos_misplaced(&exe(misplaced)));
        }
        // A build runs, but is not installed.
        let build = exe("/Users/jan/src/dist/X.app");
        assert_eq!(macos_bundle(&build, home), None);
        assert!(!macos_misplaced(&build));
        assert!(!macos_misplaced(Path::new("/Volumes/src/target/debug/x")));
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
        let archive = root.join("pkg.tar.xz");
        let packed = std::process::Command::new("tar")
            .arg("-cJf")
            .arg(&archive)
            .arg("-C")
            .arg(&root)
            .arg("pkg")
            .status()
            .unwrap();
        assert!(packed.success());

        let unpack = |new: &Path| unpack_archive(&archive, new);
        let exe = replace_with(&dir, Path::new(APP), unpack).unwrap();
        assert_eq!(std::fs::read_to_string(exe).unwrap(), "new");
        assert_eq!(
            std::fs::read_to_string(sibling(&dir, "old").join(APP)).unwrap(),
            "old"
        );

        // A broken archive leaves the installed version alone.
        std::fs::write(&archive, "not xz").unwrap();
        assert!(replace_with(&dir, Path::new(APP), unpack).is_err());
        assert_eq!(std::fs::read_to_string(dir.join(APP)).unwrap(), "new");
        assert!(!sibling(&dir, "new").exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn restore_brings_the_previous_version_back() {
        let root = std::env::temp_dir().join(format!("restore-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join(APP);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(APP), "old").unwrap();
        replace_with(&dir, Path::new(APP), |new| {
            std::fs::create_dir(new).unwrap();
            std::fs::write(new.join(APP), "new").map_err(|e| e.to_string())
        })
        .unwrap();

        restore(&dir).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join(APP)).unwrap(), "old");
        assert!(!sibling(&dir, "new").exists());
        assert!(!sibling(&dir, "old").exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn put_in_place_swaps_in_one_step() {
        let root = std::env::temp_dir().join(format!("swap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (dir, new) = (root.join(APP), root.join(format!("{APP}.new")));
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(new.join(APP), "v1").unwrap();
        // First install: nothing to swap with.
        put_in_place(&new, &dir).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join(APP)).unwrap(), "v1");
        assert!(!new.exists());

        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(new.join(APP), "v2").unwrap();
        put_in_place(&new, &dir).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join(APP)).unwrap(), "v2");
        assert_eq!(std::fs::read_to_string(new.join(APP)).unwrap(), "v1");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn staged_target_is_the_name_without_new() {
        let p = Path::new("/home/u/.local/lib/app.new");
        assert_eq!(
            staged_target(p),
            Some(PathBuf::from("/home/u/.local/lib/app"))
        );
        let b = Path::new("/Users/u/Applications/App.app.new");
        assert_eq!(
            staged_target(b),
            Some(PathBuf::from("/Users/u/Applications/App.app"))
        );
        assert_eq!(staged_target(Path::new("/x/app")), None);
        assert_eq!(staged_target(Path::new("/x/.new")), None);
    }
}
