//! Linux of the app with a real emulator (spec features/sandbox/commands.md
//! §Akceptační kritéria). Needs `BUDDY_VM`, the folder made by
//! `package/vm/build.sh` with `qemu/` next to it; without it nothing runs.
#![cfg(feature = "mcp")]

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use naseapka_mcp_buddy::linux::{Call, Command, Config, Linux, NotReady, Project};
use naseapka_mcp_buddy::project_fs::ProjectFs;

fn command(text: &str) -> Command {
    Command {
        text: text.to_owned(),
        secrets: vec![("TOKEN".to_owned(), "hunter2ž".to_owned())],
    }
}

async fn ready(linux: &Linux) -> Call {
    let started = Instant::now();
    loop {
        match linux.ready() {
            Ok(call) => return call,
            Err(NotReady::Starting) if started.elapsed() < Duration::from_secs(120) => {
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            Err(e) => panic!("{e:?}"),
        }
    }
}

async fn run(
    call: &Call,
    project: &Project,
    text: &str,
    limit: u64,
) -> (String, String, Option<u32>, bool) {
    let limit = Duration::from_secs(limit);
    let never = std::future::pending();
    let done = call
        .run(project, &command(text), limit, never)
        .await
        .unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (
        text(&done.stdout.bytes),
        text(&done.stderr.bytes),
        done.exit_code,
        done.timed_out,
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn commands_in_projects() {
    let Some(image) = std::env::var_os("BUDDY_VM").map(PathBuf::from) else {
        eprintln!("BUDDY_VM is not set, nothing tested");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
    };
    let linux = Linux::new(config);
    assert!(matches!(linux.ready(), Err(NotReady::Starting)));
    let call = ready(&linux).await;
    assert!(!dir.path().join("data/host_key").exists());

    let project = |name: &str| {
        let folder = dir.path().join(name);
        std::fs::create_dir_all(&folder).unwrap();
        Project {
            fs: Arc::new(ProjectFs::open(&folder).unwrap()),
            user: name.to_owned(),
            folder,
        }
    };
    let (web, api) = (project("web"), project("api"));

    // Both streams, the exit code, variables and masking.
    let text =
        "echo out; echo \"err $TOKEN ${#TOKEN}\" >&2; echo 'it'\\''s' > made.txt; pwd; exit 3";
    let (out, err, code, _) = run(&call, &web, text, 60).await;
    assert_eq!(
        (out.as_str(), err.as_str(), code),
        ("out\n/home/web/project\n", "err *** 8\n", Some(3))
    );
    let made = std::fs::read_to_string(web.folder.join("made.txt")).unwrap();
    assert_eq!(made, "it's\n");

    // Ten at once in two projects do not mix.
    let call = Arc::new(call);
    let mut many = tokio::task::JoinSet::new();
    for n in 0..10 {
        let project = if n % 2 == 0 { &web } else { &api }.clone();
        let call = call.clone();
        many.spawn(async move {
            let text = format!("id -un; sleep 0.{n}; echo {n}; exit {n}");
            let (out, _, code, _) = run(&call, &project, &text, 60).await;
            assert_eq!((out, code), (format!("{}\n{n}\n", project.user), Some(n)));
        });
    }
    let started = Instant::now();
    while let Some(one) = many.join_next().await {
        one.unwrap();
    }
    assert!(started.elapsed() < Duration::from_secs(6));

    // Nothing is left after the limit, not even what ignores the request.
    let text = "echo first; (trap '' TERM; setsid sleep 991 & sleep 992 & sleep 993) & sleep 994";
    let started = Instant::now();
    let (out, _, _, timed_out) = run(&call, &web, text, 2).await;
    assert!(timed_out && started.elapsed() < Duration::from_secs(12));
    assert_eq!(out, "first\n");
    let (left, ..) = run(&call, &web, "pgrep -f 'sleep 99[1-4]' | wc -l", 60).await;
    // `pgrep` of its own shell only.
    assert!(left.trim().parse::<u32>().unwrap() <= 1, "{left}");

    // A child that keeps the output open does not hold the answer.
    let started = Instant::now();
    let (out, ..) = run(&call, &web, "sleep 60 & echo done", 30).await;
    assert_eq!(out, "done\n");
    assert!(started.elapsed() < Duration::from_secs(5));

    // In the background: readable, unknown to others, frees the port.
    let server = "python3 -u -m http.server 8000 --bind 127.0.0.1; echo \"$TOKEN\"";
    let id = call.start(&web, command(server)).await.unwrap();
    let get = "for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do curl -sf http://127.0.0.1:8000/made.txt && exit; sleep 0.5; done; exit 1";
    assert_eq!(run(&call, &web, get, 60).await.0, "it's\n");
    assert_eq!(
        run(&call, &api, "curl -s http://127.0.0.1:8000/", 60)
            .await
            .2,
        Some(7)
    );
    assert_eq!(call.list(&web).len(), 1);
    assert!(call.list(&api).is_empty());
    assert!(call.read(&api, &id, 0, 100).is_err());
    call.stop(&web, &id).await.unwrap();
    call.stop(&web, &id).await.unwrap();
    let mut report = call.read(&web, &id, 0, 10_000).unwrap();
    for _ in 0..50 {
        if !report.running {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
        report = call.read(&web, &id, 0, 10_000).unwrap();
    }
    assert!(!report.running);
    assert!(report.part.text.contains("GET /made.txt"), "{report:?}");
    assert!(!report.part.text.contains("hunter2"));
    assert_eq!(
        run(&call, &web, "curl -s http://127.0.0.1:8000/", 60)
            .await
            .2,
        Some(7)
    );

    // Large output and files in the home.
    let path = call
        .save_output(&web, "x.txt", &vec![b'a'; 3_000_000])
        .await
        .unwrap();
    assert_eq!(path, "~/tmp/output/x.txt");
    let read = call
        .read_home(&web, "tmp/output/x.txt", 5_000_000)
        .await
        .unwrap();
    assert_eq!(read.len(), 3_000_000);
    assert!(call.read_home(&web, "tmp/no", 10).await.is_err());

    // Homes survive, Linux ends in time.
    drop(call);
    let started = Instant::now();
    linux.stop(Duration::from_secs(4)).await;
    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(!linux.is_on());
    let call = ready(&linux).await;
    let (out, ..) = run(&call, &web, "wc -c < ~/tmp/output/x.txt", 60).await;
    assert_eq!(out, "3000000\n");
    linux.stop(Duration::from_secs(4)).await;
}

/// The way of an agent: messages of MCP, a shortened output read from a file.
#[tokio::test(flavor = "multi_thread")]
async fn agent_runs_a_command() {
    use naseapka_mcp_buddy::tools::Tools;
    use rmcp::ServiceExt;
    use serde_json::{Value, json};
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    let Some(image) = std::env::var_os("BUDDY_VM").map(PathBuf::from) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("root");
    std::fs::create_dir_all(root.join("Můj web")).unwrap();
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
    });
    let tools = Tools::new(
        Arc::new(move || Ok(root.clone())),
        dir.path().join("state.yaml"),
        linux.clone(),
    );
    let (ours, theirs) = tokio::io::duplex(1 << 16);
    let server = tokio::spawn(async move { tools.serve(theirs).await.unwrap().waiting().await });
    let (read, mut write) = tokio::io::split(ours);
    let mut read = BufReader::new(read).lines();
    let mut ask = async |message: Value| {
        write
            .write_all(format!("{message}\n").as_bytes())
            .await
            .unwrap();
        loop {
            if message.get("id").is_none() {
                return Value::Null;
            }
            let line = read.next_line().await.unwrap().unwrap();
            let answer: Value = serde_json::from_str(&line).unwrap();
            if answer["id"] == message["id"] {
                return answer["result"].clone();
            }
        }
    };
    ask(
        json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": {"name": "test", "version": "1"}}}),
    )
    .await;
    ask(json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).await;
    let mut id = 0;
    let mut tool = async |name: &str, arguments: Value| {
        loop {
            id += 1;
            let result = ask(json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
                "params": {"name": name, "arguments": arguments}}))
            .await;
            assert_ne!(result["isError"], true, "{result}");
            let first = result["content"][0]["text"].as_str().unwrap().to_owned();
            if !first.contains("linux_starting") {
                let about: Value = serde_json::from_str(&first).unwrap_or(Value::Null);
                return (about, result);
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    };
    let command = "echo ahoj > soubor.txt; seq 1 20000; echo chyba >&2";
    let (about, result) = tool(
        "run_command",
        json!({"project": "Můj web", "command": command}),
    )
    .await;
    assert_eq!(about["exit_code"], 0);
    assert_eq!(result["content"][2]["text"], "stderr:\nchyba\n");
    let hint = about["stdout"]["how_to_continue"].as_str().unwrap();
    let path = hint
        .split("path=")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap();
    let input = json!({"project": "Můj web", "path": path, "tail_lines": 2});
    let (_, result) = tool("read_file", input).await;
    assert_eq!(result["content"][0]["text"], "19999\n20000\n");
    let input = json!({"project": "Můj web", "path": "soubor.txt"});
    assert_eq!(
        tool("read_file", input).await.1["content"][0]["text"],
        "ahoj\n"
    );
    linux.stop(Duration::from_secs(4)).await;
    drop(tool);
    server.abort();
}
