//! The built binary answers `--version` without opening a window.

use std::process::Command;

#[test]
fn version_flag_prints_name_and_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_naseapka-mcp-buddy"))
        .arg("--version")
        .output()
        .expect("binary runs");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf-8");
    assert_eq!(
        stdout.trim(),
        format!("naseapka-mcp-buddy {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn unknown_argument_fails() {
    let status = Command::new(env!("CARGO_BIN_EXE_naseapka-mcp-buddy"))
        .arg("--nope")
        .status()
        .expect("binary runs");
    assert!(!status.success());
}
