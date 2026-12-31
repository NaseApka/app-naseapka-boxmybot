//! The built binary answers `--version` without opening a window.

use std::process::Command;

const APP: &str = env!("CARGO_BIN_EXE_boxmybot");

#[test]
fn version_flag_prints_name_and_version() {
    let output = Command::new(APP)
        .arg("--version")
        .output()
        .expect("binary runs");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf-8");
    assert_eq!(
        stdout.trim(),
        concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn unknown_argument_fails() {
    let status = Command::new(APP)
        .arg("--nope")
        .status()
        .expect("binary runs");
    assert!(!status.success());
}

/// Before the welcome screen is passed `--test` does nothing and exits 1
/// (spec features/app/diagnostics.md, `ui/R11`).
#[cfg(target_os = "linux")]
#[test]
fn test_flag_before_setup_fails_with_a_hint() {
    let home = std::env::temp_dir().join(format!("boxmybot-cli-{}", std::process::id()));
    std::fs::create_dir_all(&home).expect("temp home");
    let output = Command::new(APP)
        .arg("--test")
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .output()
        .expect("binary runs");
    let _ = std::fs::remove_dir_all(&home);
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).expect("utf-8");
    assert_eq!(stdout.trim(), "Finish setup in the BoxMyBot window first.");
}
