//! The built connector answers `--version` and needs a running app.
#![cfg(feature = "mcp")]

use std::process::{Command, Stdio};

const CONNECTOR: &str = env!("CARGO_BIN_EXE_naseapka-mcp-buddy-connect");

#[test]
fn version_flag_prints_name_and_version() {
    let output = Command::new(CONNECTOR).arg("--version").output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn unknown_argument_fails_and_stdout_stays_clean() {
    let output = Command::new(CONNECTOR)
        .arg("--nope")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}
