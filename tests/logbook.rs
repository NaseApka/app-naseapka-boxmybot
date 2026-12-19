//! Records of what the app did, from the call of an agent to the saved file
//! (spec features/app/logging.md, criteria 1, 2 and 7). The only test here:
//! the records belong to the whole process and to its home.
#![cfg(all(feature = "mcp", target_os = "linux"))]

use std::sync::Arc;
use std::time::Duration;

use boxmybot::events;
use boxmybot::linux::{Config, Linux};
use boxmybot::logbook::{self, Process};
use boxmybot::tools::Tools;
use rmcp::ServiceExt;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[test]
fn records_tell_what_failed_and_nothing_secret() {
    let home = tempfile::tempdir().unwrap();
    // Nothing else runs yet that could read the environment.
    let again = std::env::var_os("LOGBOOK_TEST_HOME");
    if again.is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .env("LOGBOOK_TEST_HOME", "1")
            .env("HOME", home.path())
            .env_remove("XDG_DATA_HOME")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_CACHE_HOME")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    tokio::runtime::Runtime::new().unwrap().block_on(work());
}

async fn work() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("root");
    let project = root.join("Tajny projekt");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(project.join("denik.txt"), "obsah-souboru").unwrap();
    let state = dir.path().join("state.yaml");
    let token = boxmybot::store::change_state(&state, |s| {
        s.grant(&project, "test", boxmybot::project_access::now())
    })
    .unwrap();
    let folder = logbook::folder().unwrap();
    logbook::connect(Process::Core);
    logbook::secret("hunter2");
    boxmybot::health::core_starts(&folder, None);
    // An installation failed before this start, then another record is broken
    // (criteria 11 and 12).
    let cache = dir.path().join("cache");
    std::fs::create_dir(&cache).unwrap();
    let failure = cache.join(events::INSTALL_FAILURE_FILE);
    std::fs::write(
        &failure,
        "time=2026-12-16T08:00:00Z\nversion=0.0.9\nsource=script\nstep=replace\ncode=app-running\n",
    )
    .unwrap();
    events::take_install_failure(&cache);
    events::take_install_failure(&cache);
    std::fs::write(&failure, "step=/home/tajna-cesta\n").unwrap();
    events::take_install_failure(&cache);
    assert!(!failure.exists());
    events::warning("window", "send-to-core-failed")
        .detail("/home/tajna-cesta of Tajny")
        .send();

    let linux = Linux::new(Config {
        image: dir.path().join("no-image"),
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: None,
    });
    let tools = Tools::new(Arc::new(move || Ok(root.clone())), state, linux);
    let (ours, theirs) = tokio::io::duplex(1 << 16);
    let server = tokio::spawn(async move { tools.serve(theirs).await.unwrap().waiting().await });
    let (read, mut write) = tokio::io::split(ours);
    let mut read = BufReader::new(read).lines();
    let mut id = 0;
    let mut ask = async |method: &str, params: Value| {
        id += 1;
        let message = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        write
            .write_all(format!("{message}\n").as_bytes())
            .await
            .unwrap();
        loop {
            let line = read.next_line().await.unwrap().unwrap();
            let answer: Value = serde_json::from_str(&line).unwrap();
            if answer["id"] == id {
                return answer["result"].clone();
            }
        }
    };
    ask(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "agent-hunter2", "version": "1"}}),
    )
    .await;
    let calls = [
        ("read_file", json!({"token": token, "path": "denik.txt"})),
        (
            "read_file",
            json!({"token": token, "path": "../../tajna-cesta"}),
        ),
        (
            "write_file",
            json!({"token": token, "path": ".mcp.json", "content": "tajny-obsah"}),
        ),
        (
            "read_file",
            json!({"token": "cizi-token", "path": "denik.txt"}),
        ),
        (
            "run_command",
            json!({"token": token, "command": "X=\"a b\" python3 tajny-argument"}),
        ),
    ];
    for (name, arguments) in calls {
        ask("tools/call", json!({"name": name, "arguments": arguments})).await;
    }
    drop(ask);
    server.abort();
    // GitHub refuses to create the repository of the backup.
    struct Refusing;
    impl boxmybot::github::Http for Refusing {
        fn send(
            &self,
            _: &str,
            _: &str,
            _: Option<&str>,
            _: Option<&Value>,
        ) -> Result<(u16, String), String> {
            Ok((500, "{}".into()))
        }
    }
    assert!(boxmybot::github::create_private_repo(&Refusing, "t", "Tajny projekt").is_err());
    tokio::time::sleep(Duration::from_millis(300)).await;
    logbook::finish();

    let saved = logbook::export(&folder).unwrap();
    let records: Vec<Value> = saved
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let find = |event: &str, code: &str| {
        records
            .iter()
            .find(|r| r["event"] == event && (code.is_empty() || r["error_code"] == code))
            .unwrap_or_else(|| panic!("{event} {code} is not in {saved}"))
    };
    for (event, code) in [
        ("tool_called", "files/path_outside_project"),
        ("tool_called", "files/protected_file"),
        ("tool_called", "mcp/invalid_project_token"),
        ("tool_called", "linux/start_failed"),
        ("boundary_rejected", "path_outside_project"),
        ("boundary_rejected", "protected_file"),
        ("boundary_rejected", "invalid_project_token"),
        ("repository_created", "github/create_repository_failed"),
    ] {
        find(event, code);
    }
    let failed: Vec<_> = records
        .iter()
        .filter(|r| r["event"] == "install_failed")
        .collect();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0]["cause"], "app_running");
    assert_eq!(failed[0]["step"], "replace");
    assert_eq!(failed[0]["failed_at"], "2026-12-16T08:00:00.000Z");
    assert_eq!(failed[0]["failed_version"], "0.0.9");
    find("record_unreadable", "install/record_unreadable");
    find("send_to_core_failed", "window/send_to_core_failed");
    // The call that started Linux and the failure of the start are joined.
    let failed = find("start_failed", "linux/emulator_start_failed");
    let request = failed["request_id"].as_str().unwrap();
    let call = records
        .iter()
        .find(|r| r["event"] == "tool_called" && r["request_id"] == request)
        .unwrap();
    assert_eq!(call["tool"], "run_command");
    assert!(call["project_id"].is_string() && call["duration_ms"].is_number());

    let mut all = saved.clone();
    for file in std::fs::read_dir(&folder).unwrap().flatten() {
        all += &std::fs::read_to_string(file.path()).unwrap();
    }
    for secret in [
        "Tajny",
        "denik",
        "obsah-souboru",
        "tajna-cesta",
        "tajny-obsah",
        "cizi-token",
        "tajny-argument",
        "hunter2",
        ".mcp.json",
        token.as_str(),
        "no-image",
        dir.path().to_str().unwrap(),
    ] {
        assert!(!all.contains(secret), "{secret} is in {all}");
    }
}
