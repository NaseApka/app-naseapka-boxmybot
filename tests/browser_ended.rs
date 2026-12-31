//! Chromium that ends right after its start (spec features/browser/page.md
//! §Předčasné ukončení Chromia, criteria 6 and 7): the agent gets the code,
//! the exit code and the end of stderr; the record has only the code.
#![cfg(feature = "mcp")]

use boxmybot::browser::{self, Chrome, Viewport};
use boxmybot::logbook::{self, Process};
use serde_json::Value;

/// Chromium that writes `stderr` and ends with `code`, as `browser-run`
/// hands it over from Linux.
fn fake_chromium(stderr: &str, code: i32) -> Chrome {
    let (out_send, stdout) = std::sync::mpsc::channel();
    let (err_send, errors) = std::sync::mpsc::channel();
    let status = std::sync::Arc::new(std::sync::Mutex::new(None));
    let ended = status.clone();
    let text = format!("{stderr}\n").into_bytes();
    std::thread::spawn(move || {
        err_send.send(text).unwrap();
        drop(err_send);
        drop(out_send);
        *ended.lock().unwrap() = Some(code);
    });
    Chrome::new(
        Box::new(std::io::sink()),
        stdout,
        errors,
        Box::new(move || status.lock().unwrap().map(|c| (Some(c), None))),
        Box::new(|| {}),
    )
}

#[test]
fn early_end_gives_code_exit_code_and_stderr_but_no_text_in_the_record() {
    let home = tempfile::tempdir().unwrap();
    // The records go to a home of this test only.
    if std::env::var_os("BROWSER_ENDED_HOME").is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "early_end_gives_code_exit_code_and_stderr_but_no_text_in_the_record",
            ])
            .env("BROWSER_ENDED_HOME", "1")
            .env("HOME", home.path())
            .env_remove("XDG_DATA_HOME")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_CACHE_HOME")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let folder = logbook::folder().unwrap();
    logbook::connect(Process::Core);
    logbook::secret("hunter2");
    let viewport = Viewport::of(None, None, None).unwrap();

    let chrome = fake_chromium("something broke token=hunter2", 3);
    let error = browser::visit(chrome, "http://localhost:1/", viewport, None).unwrap_err();
    assert!(error.starts_with("browser/exited_early: "), "{error}");
    assert!(error.contains("exit code: 3"), "{error}");
    assert!(error.contains("something broke token=***"), "{error}");
    assert!(!error.contains("hunter2"), "{error}");

    let chrome = fake_chromium(
        "[1:1:1223/104122.734035:FATAL:zygote_host_impl_linux.cc:145] No usable sandbox!",
        133,
    );
    let error = browser::visit(chrome, "http://localhost:1/", viewport, None).unwrap_err();
    assert!(
        error.starts_with("browser/sandbox_unavailable: "),
        "{error}"
    );
    assert!(error.contains("sandbox"), "{error}");

    logbook::finish();
    let saved = logbook::export(&folder).unwrap();
    let ended: Vec<Value> = saved
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|r| r["error_code"] == "browser/process_ended")
        .collect();
    assert_eq!(ended.len(), 2, "{saved}");
    // Written from two threads: in either order.
    let early = ended.iter().find(|r| r["cause"] == "exited_early");
    assert_eq!(
        early.map(|r| r["exit_code"].clone()),
        Some(3.into()),
        "{saved}"
    );
    assert!(
        ended.iter().any(|r| r["cause"] == "sandbox_unavailable"),
        "{saved}"
    );
    for text in ["something broke", "No usable sandbox", "zygote", "hunter2"] {
        assert!(!saved.contains(text), "{text} in {saved}");
    }
}
