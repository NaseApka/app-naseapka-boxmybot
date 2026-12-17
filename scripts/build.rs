//! Settings from Cargo.toml, the `core_process` cfg and the icon of the
//! Windows binaries (SPEC.md §Ikona appky, §Běh na pozadí s ikonou).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    release_settings();
    core_process();
    macos_dock();
    windows_icon();
}

/// `cfg(core_process)`: the `tray` feature on a system where the core
/// process exists.
fn core_process() {
    println!("cargo::rustc-check-cfg=cfg(core_process)");
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if env::var_os("CARGO_FEATURE_TRAY").is_some()
        && matches!(os.as_str(), "windows" | "linux" | "macos")
    {
        println!("cargo::rustc-cfg=core_process");
    }
}

/// `LSUIElement` in Info.plist hides the core from the Dock; without the core
/// it would hide the window too (SPEC.md §Běh na pozadí s ikonou).
fn macos_dock() {
    println!("cargo::rerun-if-changed=installer/Info.plist");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos")
        || env::var("PROFILE").as_deref() != Ok("release")
    {
        return;
    }
    let plist: String = fs::read_to_string("installer/Info.plist")
        .expect("installer/Info.plist is readable")
        .split_whitespace()
        .collect();
    let tray = env::var_os("CARGO_FEATURE_TRAY").is_some();
    assert!(
        plist.contains("<key>LSUIElement</key><true/>") == tray,
        "installer/Info.plist: LSUIElement must be <true/> with the tray feature and missing without it"
    );
}

/// `UPDATE_URL` for src/update.rs from `[package.metadata.release]` in
/// Cargo.toml. A release build with auto-update needs the address and real
/// release keys (SPEC.md §Automatická aktualizace).
fn release_settings() {
    println!("cargo::rerun-if-changed=Cargo.toml");
    println!("cargo::rerun-if-changed=installer/release-keys");
    let manifest = fs::read_to_string("Cargo.toml").expect("Cargo.toml is readable");
    let url =
        metadata_value(&manifest, "package.metadata.release", "update_url").unwrap_or_default();
    println!("cargo::rustc-env=UPDATE_URL={url}");
    if env::var_os("CARGO_FEATURE_AUTO_UPDATE").is_none()
        || env::var("PROFILE").as_deref() != Ok("release")
    {
        return;
    }
    let channel =
        metadata_value(&manifest, "package.metadata.release", "channel").unwrap_or_default();
    assert!(
        matches!(channel.as_str(), "github" | "private"),
        "auto-update: channel in [package.metadata.release] must be \"github\" or \"private\" (SPEC.md §Cesty vydání)"
    );
    assert!(
        url.starts_with("https://"),
        "auto-update: update_url in [package.metadata.release] must be an https:// address"
    );
    for key in ["primary", "backup"] {
        let pem = fs::read_to_string(format!("installer/release-keys/{key}.pem"))
            .expect("release key is readable");
        assert!(
            pem.contains("-----BEGIN PUBLIC KEY-----"),
            "auto-update: installer/release-keys/{key}.pem is not a public key (scripts/release.py keygen)"
        );
    }
}

/// `key = "value"` in the `[section]` of a TOML file; only plain strings.
fn metadata_value(toml: &str, section: &str, key: &str) -> Option<String> {
    let mut inside = false;
    for line in toml.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == format!("[{section}]");
        } else if inside
            && let Some((k, v)) = line.split_once('=')
            && k.trim() == key
        {
            return Some(v.trim().trim_matches('"').to_string());
        }
    }
    None
}

fn windows_icon() {
    println!("cargo::rerun-if-changed=scripts/build.rs");
    println!("cargo::rerun-if-changed=scripts/make_icon.py");
    println!("cargo::rerun-if-changed=assets/media/app.png");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    let arch = env::var("CARGO_CFG_TARGET_ARCH").expect("cargo sets the processor");
    run(Command::new("python3")
        .args(["scripts/make_icon.py", "assets/media/app.png"])
        .arg(out.join("app.ico")));
    // Windows shows the icon with the lowest number as the icon of the file.
    fs::write(out.join("app.rc"), "1 ICON \"app.ico\"\n").expect("OUT_DIR is writable");
    let resource = out.join("app.res.o");
    run(Command::new(format!("{arch}-w64-mingw32-windres"))
        .current_dir(&out)
        .args(["-O", "coff", "app.rc"])
        .arg(&resource));
    println!("cargo::rustc-link-arg-bins={}", resource.display());
}

fn run(command: &mut Command) {
    match command.status() {
        Ok(status) if status.success() => {}
        Ok(status) => panic!("{command:?} failed: {status}"),
        Err(error) => panic!("{command:?} cannot be started: {error}"),
    }
}
