//! A part of the app the system refused to run or that is missing: most
//! likely an antivirus (spec features/app/distribution.md §Antivirus,
//! `platform/R9`, `platform/R10`). Plain code: which file, and the text for
//! an AI the user copies from the window.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::i18n::tr_args;

/// Windows errors of a refused start: a virus found (225), a potentially
/// unwanted program (226), blocked by a policy (1260), by application
/// control (4551).
const REFUSED_ERRORS: [&str; 4] = [
    "os error 225",
    "os error 226",
    "os error 1260",
    "os error 4551",
];

/// Files of Linux in the installation, relative to its `vm` folder.
fn linux_files() -> Vec<&'static str> {
    if cfg!(target_os = "macos") {
        // No QEMU and no empty disks on a Mac (spec macos.md).
        return vec!["kernel", "initramfs", "linux.img"];
    }
    vec![
        if cfg!(windows) {
            "qemu/qemu-system-x86_64.exe"
        } else {
            "qemu/qemu-system-x86_64"
        },
        "kernel",
        "initramfs",
        "linux.img",
        "empty-data.qcow2",
        "empty-system.qcow2",
    ]
}

/// What did not run, for the window and the text for an AI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blocked {
    /// Path in the installation, e.g. `vm/qemu/qemu-system-x86_64.exe`.
    pub component: String,
    /// Missing or refused, with the system's words.
    pub reason: String,
    /// Antivirus reported by the system; empty when none was found.
    pub antivirus: String,
    /// Folder of the app.
    pub folder: String,
    /// SHA-256 of the file by `release.json` of this version, if known.
    pub sha256: Option<String>,
    /// The whole `vm` folder is missing, or there is no antivirus to blame
    /// (outside Windows): the installation is incomplete (U-25).
    #[serde(default)]
    pub incomplete: bool,
}

/// Why Linux did not start, when it looks like an antivirus: a file of
/// the installation is missing or cannot be read, or the system refused to
/// start the emulator. `vm` is the `vm` folder of the installation.
pub fn diagnose(vm: &Path, error: &str) -> Option<Blocked> {
    let folder = vm.parent().unwrap_or(vm);
    let no_folder = !vm.is_dir();
    let blocked = |file: &str, reason: String, incomplete: bool| Blocked {
        component: format!("vm/{file}"),
        reason,
        antivirus: String::new(),
        folder: folder.display().to_string(),
        sha256: None,
        incomplete,
    };
    for file in linux_files() {
        if let Err(e) = std::fs::File::open(vm.join(file)) {
            let missing = e.kind() == std::io::ErrorKind::NotFound;
            let incomplete = no_folder || (missing && !cfg!(windows));
            return Some(blocked(file, e.to_string(), incomplete));
        }
    }
    REFUSED_ERRORS
        .iter()
        .any(|code| error.contains(code))
        .then(|| blocked(linux_files()[0], error.to_owned(), false))
}

/// Text the user gives an AI: how to check the file and allow just the
/// folder of the app, never to turn the antivirus off.
pub fn ai_text(blocked: &Blocked, version: &str, release_url: &str) -> String {
    let antivirus = if blocked.antivirus.is_empty() {
        crate::i18n::tr("antivirus-unknown")
    } else {
        blocked.antivirus.clone()
    };
    let sha256 = blocked
        .sha256
        .clone()
        .unwrap_or_else(|| crate::i18n::tr("antivirus-sha-unknown"));
    tr_args(
        "antivirus-ai-text",
        &[
            ("component", blocked.component.as_str().into()),
            ("reason", blocked.reason.as_str().into()),
            ("antivirus", antivirus.into()),
            ("folder", blocked.folder.as_str().into()),
            ("version", version.into()),
            ("release", release_url.into()),
            ("sha", sha256.into()),
        ],
    )
}

/// Page of this version on GitHub, from the address of the latest release.
pub fn release_page(update_url: &str, version: &str) -> String {
    match update_url.strip_suffix("/latest/download") {
        Some(releases) => format!("{releases}/tag/v{version}"),
        None => update_url.to_owned(),
    }
}

/// Address of `release.json` of this version.
pub fn release_json_url(update_url: &str, version: &str) -> Option<String> {
    update_url
        .strip_suffix("/latest/download")
        .map(|releases| format!("{releases}/download/v{version}/release.json"))
}

/// Antivirus the system reports (Windows Security Center); empty elsewhere
/// or when none is found.
pub fn reported_antivirus() -> String {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let output = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "(Get-CimInstance -Namespace root/SecurityCenter2 -ClassName AntiVirusProduct).displayName -join ', '",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        if let Ok(output) = output {
            return String::from_utf8_lossy(&output.stdout).trim().to_owned();
        }
    }
    // Security extensions of the system (spec macos.md §Antivirus a diagnostika).
    #[cfg(target_os = "macos")]
    if let Ok(output) = std::process::Command::new("/usr/bin/systemextensionsctl")
        .arg("list")
        .output()
    {
        return security_extensions(&String::from_utf8_lossy(&output.stdout));
    }
    String::new()
}

/// Names of active endpoint security extensions in `systemextensionsctl list`.
#[cfg(any(target_os = "macos", test))]
fn security_extensions(listing: &str) -> String {
    let mut security = false;
    let mut names = Vec::new();
    for line in listing.lines() {
        if let Some(category) = line.strip_prefix("--- ") {
            security = category.trim().ends_with("endpoint_security");
        } else if security
            && line.contains("[activated enabled]")
            && let Some(name) = line
                .split('\t')
                .nth(4)
                .map(str::trim)
                .filter(|n| !n.is_empty())
        {
            names.push(name.to_owned());
        }
    }
    names.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_security_extensions_of_a_mac_are_named() {
        let listing = "2 extension(s)\n--- com.apple.system_extension.endpoint_security\n\
            enabled\tactive\tteamID\tbundleID (version)\tname\t[state]\n\
            *\t*\tABCD\tcom.example.av (1.0/1)\tExample AV\t[activated enabled]\n\
            \t\tABCD\tcom.example.old (0.9/1)\tOld AV\t[terminated waiting to uninstall on reboot]\n\
            --- com.apple.system_extension.network_extension\n\
            *\t*\tEFGH\tcom.example.vpn (2/2)\tVPN\t[activated enabled]\n";
        assert_eq!(security_extensions(listing), "Example AV");
        assert_eq!(security_extensions("0 extension(s)\n"), "");
    }

    fn installation() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let vm = dir.path().join("vm");
        std::fs::create_dir_all(vm.join("qemu")).unwrap();
        for file in linux_files() {
            std::fs::write(vm.join(file), b"x").unwrap();
        }
        dir
    }

    #[test]
    fn missing_file_is_named() {
        let dir = installation();
        let vm = dir.path().join("vm");
        assert_eq!(diagnose(&vm, "whatever"), None);
        std::fs::remove_file(vm.join(linux_files()[0])).unwrap();
        let blocked = diagnose(&vm, "whatever").unwrap();
        assert_eq!(blocked.component, format!("vm/{}", linux_files()[0]));
        assert_eq!(blocked.folder, dir.path().display().to_string());
        // One file was most likely taken by an antivirus, all of them not.
        assert_eq!(blocked.incomplete, !cfg!(windows));
        std::fs::remove_dir_all(&vm).unwrap();
        assert!(diagnose(&vm, "whatever").unwrap().incomplete);
    }

    // A Mac starts Linux without an emulator (Virtualization.framework).
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn refused_start_is_named_by_the_emulator() {
        let dir = installation();
        let vm = dir.path().join("vm");
        let blocked = diagnose(&vm, "qemu: Operation did not complete (os error 225)").unwrap();
        assert!(blocked.component.starts_with("vm/qemu/"));
        assert_eq!(diagnose(&vm, "port 1: timed out"), None);
    }

    #[test]
    fn text_has_the_hash_and_asks_not_to_turn_the_antivirus_off() {
        let blocked = Blocked {
            component: "vm/kernel".into(),
            reason: "not found".into(),
            antivirus: "Microsoft Defender".into(),
            folder: r"C:\Apps\BoxMyBot".into(),
            sha256: Some("ab12".into()),
            incomplete: false,
        };
        let page = release_page("https://github.com/o/r/releases/latest/download", "1.2.0");
        assert_eq!(page, "https://github.com/o/r/releases/tag/v1.2.0");
        let text = ai_text(&blocked, "1.2.0", &page);
        for part in [
            "vm/kernel",
            "Microsoft Defender",
            "ab12",
            &page,
            r"C:\Apps\BoxMyBot",
        ] {
            assert!(text.contains(part), "{part} in {text}");
        }
        assert!(text.contains("nevypínat"), "{text}");
        assert_eq!(
            release_json_url("https://github.com/o/r/releases/latest/download", "1.2.0").unwrap(),
            "https://github.com/o/r/releases/download/v1.2.0/release.json"
        );
    }
}
