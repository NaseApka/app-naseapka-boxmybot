//! Linux of the app with a real emulator (spec features/sandbox/commands.md
//! §Akceptační kritéria). Needs `BOXMYBOT_VM`, the folder made by
//! `scripts/test_vm.sh`; without it nothing runs.
#![cfg(feature = "mcp")]

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use boxmybot::linux::{Call, Command, Config, Linux, NotReady, Project};
use boxmybot::project_fs::ProjectFs;

/// The folder of `BOXMYBOT_VM`; the built app isolates its emulator.
fn image() -> Option<PathBuf> {
    #[cfg(unix)]
    boxmybot::vm_process::LAUNCHER.get_or_init(|| env!("CARGO_BIN_EXE_boxmybot").into());
    std::env::var_os("BOXMYBOT_VM").map(PathBuf::from)
}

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
    let Some(image) = image() else {
        eprintln!("BOXMYBOT_VM is not set, nothing tested");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: None,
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

    // Homes survive, ~/tmp does not (sandbox/R13), Linux ends in time.
    run(&call, &web, "echo kept > ~/kept", 60).await;
    drop(call);
    let started = Instant::now();
    linux.stop(Duration::from_secs(4)).await;
    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(!linux.is_on());
    let call = ready(&linux).await;
    let (out, ..) = run(&call, &web, "cat ~/kept; ls -A ~/tmp", 60).await;
    assert_eq!(out, "kept\n");
    linux.stop(Duration::from_secs(4)).await;
}

/// The way of an agent: messages of MCP, a shortened output read from a file.
#[tokio::test(flavor = "multi_thread")]
async fn agent_runs_a_command() {
    use boxmybot::tools::Tools;
    use rmcp::ServiceExt;
    use serde_json::{Value, json};
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    let Some(image) = image() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("root");
    std::fs::create_dir_all(root.join("Můj web")).unwrap();
    // The user allowed the project (features/mcp/project-access.md).
    let token = boxmybot::store::change_state(&dir.path().join("state.yaml"), |s| {
        s.grant(
            &root.join("Můj web"),
            "test",
            boxmybot::project_access::now(),
        )
    })
    .unwrap();
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: None,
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
            let first = result["content"][0]["text"].as_str().unwrap().to_owned();
            if first.starts_with("user_stopped") {
                return (Value::Null, result);
            }
            assert_ne!(result["isError"], true, "{result}");
            if !first.contains("linux_starting") {
                let about: Value = serde_json::from_str(&first).unwrap_or(Value::Null);
                return (about, result);
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    };
    let command = "echo ahoj > soubor.txt; seq 1 20000; echo chyba >&2";
    let (about, result) = tool("run_command", json!({"token": token, "command": command})).await;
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
    let input = json!({"token": token, "path": path, "tail_lines": 2});
    let (_, result) = tool("read_file", input).await;
    assert_eq!(result["content"][0]["text"], "19999\n20000\n");
    let input = json!({"token": token, "path": "soubor.txt"});
    assert_eq!(
        tool("read_file", input).await.1["content"][0]["text"],
        "ahoj\n"
    );
    // Uzavřít projekt (`projects/R19`, kritérium 1): the background command
    // ends, the answer names it and the same token works again.
    let input = json!({"token": token, "command": "sleep 300"});
    tool("start_background_command", input).await;
    assert_eq!(linux.current().unwrap().running_commands().len(), 1);
    let (closed, _) = tool("close_project", json!({"token": token})).await;
    assert_eq!(closed["status"], "closed", "{closed}");
    assert_eq!(closed["ended_commands"][0], "sleep 300", "{closed}");
    assert!(closed["git"].is_object(), "{closed}");
    let call = linux.current().unwrap();
    assert!(call.running_commands().is_empty());
    assert!(
        call.logged_in().is_empty(),
        "the project is still connected"
    );
    let ps = json!({"token": token, "command": "ps -o comm= -u $(id -u) | grep -c sleep || true"});
    let (_, result) = tool("run_command", ps).await;
    assert_eq!(result["content"][1]["text"], "stdout:\n0\n", "{result}");
    // Zastavit práci ends a command in the foreground too (`ui/R14`).
    let work = linux.work().clone();
    let presses = tokio::spawn(async move {
        while work.running().is_empty() {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
        let running = work.running();
        work.stop_all();
        (running, Instant::now())
    });
    let input = json!({"token": token, "command": "sleep 100"});
    let (_, result) = tool("run_command", input).await;
    let (running, pressed) = presses.await.unwrap();
    assert!(pressed.elapsed() < Duration::from_secs(5));
    assert_eq!(result["isError"], true, "{result}");
    assert_eq!(running[0].command, "sleep 100");
    assert_eq!(running[0].project, "Můj web");
    let stopping = Instant::now();
    linux.stop(Duration::from_secs(4)).await;
    eprintln!("stop: {:?}", stopping.elapsed());
    drop(tool);
    server.abort();
}

/// HTTP GET from this computer; `None` when the connection is refused.
async fn get(port: u16, path: &str) -> Option<String> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
        .await
        .ok()?;
    let request = format!("GET {path} HTTP/1.0\r\nHost: localhost\r\n\r\n");
    stream.write_all(request.as_bytes()).await.ok()?;
    let mut answer = Vec::new();
    let read = stream.read_to_end(&mut answer);
    tokio::time::timeout(Duration::from_secs(20), read)
        .await
        .ok()?
        .ok()?;
    Some(String::from_utf8_lossy(&answer).into_owned())
}

/// spec features/network/published-servers.md §Akceptační kritéria 2, 6, 7.
#[tokio::test(flavor = "multi_thread")]
async fn servers_are_published_on_this_computer() {
    use boxmybot::published::Published;

    let Some(image) = image() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: None,
    });
    let published = Published::new(linux.clone(), dir.path().join("state.yaml"));
    let call = ready(&linux).await;
    let project = |name: &str| {
        let folder = dir.path().join(name);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("who.txt"), name).unwrap();
        Project {
            fs: Arc::new(ProjectFs::open(&folder).unwrap()),
            user: name.to_owned(),
            folder,
        }
    };
    let (web, api) = (project("web"), project("api"));

    // 6: no server, no address.
    let error = published.publish(&call, &web, 8000).await.unwrap_err();
    assert!(error.contains("nothing listens on port 8000"), "{error}");

    // 2, 7: the same port in two projects, one only on 127.0.0.1.
    let wait = "for i in $(seq 40); do curl -sf http://127.0.0.1:8000/who.txt >/dev/null && exit; sleep 0.5; done; exit 1";
    let mut ids = Vec::new();
    for (p, bind) in [(&web, "127.0.0.1"), (&api, "0.0.0.0")] {
        let server = format!("python3 -u -m http.server 8000 --bind {bind}");
        ids.push(call.start(p, command(&server)).await.unwrap());
        assert_eq!(run(&call, p, wait, 60).await.2, Some(0));
    }
    let a = published.publish(&call, &web, 8000).await.unwrap();
    let b = published.publish(&call, &api, 8000).await.unwrap();
    assert_ne!(a.port, b.port);
    assert_eq!(published.publish(&call, &web, 8000).await.unwrap(), a);
    assert!(
        get(a.port, "/who.txt")
            .await
            .unwrap()
            .ends_with("\r\n\r\nweb")
    );
    assert!(
        get(b.port, "/who.txt")
            .await
            .unwrap()
            .ends_with("\r\n\r\napi")
    );

    // Stopping the server ends the address; publishing again gives it back.
    call.stop(&web, &ids[0]).await.unwrap();
    let started = Instant::now();
    while published.list().iter().any(|s| s.folder == web.folder) {
        assert!(
            started.elapsed() < Duration::from_secs(15),
            "still published"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    assert!(get(a.port, "/").await.is_none());
    call.start(&web, command("python3 -u -m http.server 8000"))
        .await
        .unwrap();
    assert_eq!(run(&call, &web, wait, 60).await.2, Some(0));
    assert_eq!(published.publish(&call, &web, 8000).await.unwrap(), a);

    // Turning Linux off ends all of them.
    drop(call);
    linux.stop(Duration::from_secs(4)).await;
    let started = Instant::now();
    while !published.list().is_empty() {
        assert!(
            started.elapsed() < Duration::from_secs(15),
            "still published"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    assert!(get(b.port, "/").await.is_none());
}

/// The way to the internet through the gate (spec features/network/domains.md
/// §Akceptační kritéria 1, 5, 6, 11). Needs access to deb.debian.org.
#[tokio::test(flavor = "multi_thread")]
async fn projects_reach_only_allowed_addresses() {
    use boxmybot::domains::Reason;
    use boxmybot::gate::{Gate, World};

    let Some(image) = image() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let gate = Arc::new(Gate::new(
        dir.path().join("projects.yaml"),
        dir.path().join("state.yaml"),
        World::real(),
    ));
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: Some(gate.clone()),
    });
    let call = ready(&linux).await;
    let folder = dir.path().join("web");
    std::fs::create_dir_all(&folder).unwrap();
    let web = Project {
        fs: Arc::new(ProjectFs::open(&folder).unwrap()),
        user: "web".to_owned(),
        folder: folder.clone(),
    };
    // macos.md criterion 2: no interface but loopback and the route of the
    // gate, and no file of the computer outside the project.
    let (out, err, _, _) = run(&call, &web, "ls /sys/class/net | xargs", 60).await;
    assert_eq!(out.trim(), "gate0 lo", "{err}");
    let outside = dir.path().join("outside.txt");
    std::fs::write(&outside, "outside").unwrap();
    let probe = format!("test -e '{}' || echo absent", outside.display());
    let (out, _, _, _) = run(&call, &web, &probe, 60).await;
    assert_eq!(out.trim(), "absent");
    let started = Instant::now();
    // 11: the default list, without any setting (`network/R17`).
    let (out, err, code, _) = run(
        &call,
        &web,
        "curl -sS -o /dev/null -w '%{http_code}' https://deb.debian.org/debian/",
        60,
    )
    .await;
    assert_eq!((out.as_str(), code), ("200", Some(0)), "{err}");
    // 1, 6: refused within a second, with the reason.
    let begin = Instant::now();
    let (_, _, code, _) = run(&call, &web, "curl -sS https://example.com/", 60).await;
    assert_ne!(code, Some(0));
    assert!(begin.elapsed() < Duration::from_secs(3));
    let (out, _, _, _) = run(&call, &web, "curl -s http://example.com/", 60).await;
    assert!(
        out.contains("BoxMyBot blocked access to example.com (port 80, protocol http)"),
        "{out}"
    );
    let (_, _, code, _) = run(&call, &web, "curl -sS https://no-such-name.invalid/", 60).await;
    assert_eq!(code, Some(6), "a name that does not exist");
    // UDP other than DNS goes nowhere.
    let (_, _, code, _) = run(&call, &web, "echo x | nc -u -w1 192.0.2.1 9; true", 60).await;
    assert_eq!(code, Some(0));
    let blocked = gate.blocked_since(&folder, started);
    let reasons: Vec<_> = blocked
        .iter()
        .map(|b| (b.domain.as_str(), b.port, b.reason))
        .collect();
    assert!(
        reasons.contains(&("example.com", 443, Reason::NotAllowed)),
        "{reasons:?}"
    );
    assert!(
        reasons.contains(&("example.com", 80, Reason::NotAllowed)),
        "{reasons:?}"
    );
    drop(call);
    linux.stop(Duration::from_secs(4)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn homes_follow_the_projects() {
    let Some(image) = image() else {
        eprintln!("BOXMYBOT_VM is not set, nothing tested");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: None,
    });
    let removed = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let told = removed.clone();
    linux.set_users(
        || Ok(["web".to_owned()].into()),
        || Ok(["gone".to_owned()].into()),
        move |user| told.lock().unwrap().push(user.to_owned()),
    );
    let call = ready(&linux).await;
    let project = |name: &str| {
        let folder = dir.path().join(name);
        std::fs::create_dir_all(&folder).unwrap();
        Project {
            fs: Arc::new(ProjectFs::open(&folder).unwrap()),
            user: name.to_owned(),
            folder,
        }
    };
    let (web, ghost) = (project("web"), project("ghost"));

    // A new home is told once; ~/tmp is in memory (sandbox/R13).
    let (out, _, code, _) = run(&call, &web, "stat -f -c %T ~/tmp; echo x > ~/tmp/t", 60).await;
    assert_eq!((out.as_str(), code), ("tmpfs\n", Some(0)));
    assert_eq!(call.take_home_made(&web.folder), Some(true));
    assert_eq!(call.take_home_made(&web.folder), None);

    // A user the app has no project for goes with its home (projects/R17).
    run(&call, &ghost, "echo data > ~/keep", 60).await;
    call.end_project(&ghost.folder).await.unwrap();
    removed.lock().unwrap().clear();
    call.compare_users().await;
    // "gone" waited for the removal, but is not in Linux any more.
    assert_eq!(*removed.lock().unwrap(), ["gone", "ghost"]);
    assert_eq!(call.project_users().await.unwrap(), ["web"]);
    let (_, _, code, _) = run(&call, &ghost, "test -e ~/keep", 60).await;
    assert_eq!(code, Some(1));
    assert_eq!(call.take_home_made(&ghost.folder), Some(true));
    drop(call);
    linux.stop(Duration::from_secs(20)).await;

    // ~/tmp is gone after Linux turns off, the home stays.
    let call = ready(&linux).await;
    let (out, _, _, _) = run(&call, &web, "ls ~/tmp; ls ~", 60).await;
    assert_eq!(out, "project\ntmp\n");
    assert_eq!(call.take_home_made(&web.folder), Some(false));
}

/// Git of a project in Linux: the author and the redirect of the backup are
/// written by root and the agent cannot change them (spec
/// features/github/backup.md §Cesta k GitHubu, §Autor; criteria 3, 11).
#[tokio::test(flavor = "multi_thread")]
async fn git_of_projects_is_set_by_the_app() {
    use boxmybot::linux::GitSetup;
    let Some(image) = image() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("web");
    std::fs::create_dir(&folder).unwrap();
    let fs = Arc::new(ProjectFs::open(&folder).unwrap());
    fs.init_git_with(Some("https://github.com/jan/web.git"))
        .unwrap();
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: None,
    });
    let setup = Arc::new(std::sync::Mutex::new(GitSetup {
        name: "Jan O'Neil".into(),
        email: "7+jan@users.noreply.github.com".into(),
        repository: Some("jan/web".into()),
    }));
    let current = setup.clone();
    linux.set_git(move |_| current.lock().unwrap().clone());
    let call = ready(&linux).await;
    let project = Project {
        folder: folder.clone(),
        user: "p-git".into(),
        fs,
    };
    let (out, err, code, _) = run(
        &call,
        &project,
        "cd ~/project && git config user.name && git config user.email \
         && git ls-remote --get-url origin && git config core.fileMode \
         && git config core.symlinks && git config core.checkStat",
        60,
    )
    .await;
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(
        out,
        "Jan O'Neil\n7+jan@users.noreply.github.com\nhttp://git.boxmybot.internal/backup.git\nfalse\nfalse\nminimal\n"
    );
    let (_, _, code, _) = run(
        &call,
        &project,
        "echo x >> /etc/boxmybot/users/p-git.gitconfig || echo x >> /etc/gitconfig",
        30,
    )
    .await;
    assert_ne!(code, Some(0), "read-only for the agent");
    // A repository cloned elsewhere keeps 644 and its own core.fileMode
    // (U-96): git still sees no change.
    let config = folder.join(".git/config");
    let text = std::fs::read_to_string(&config).unwrap();
    std::fs::write(&config, text.replace("filemode = false", "filemode = true")).unwrap();
    let (out, err, code, _) = run(
        &call,
        &project,
        "cd ~/project && echo a > plain && git add plain && git update-index --chmod=-x plain \
         && git commit -qm plain && git status --porcelain --untracked-files=no",
        60,
    )
    .await;
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(out, "", "modes of files are no change");
    let (out, _, _, _) = run(
        &call,
        &project,
        "cd ~/tmp && git init -q other && cd other && git config user.email \
         && git config --file /etc/boxmybot/users/p-git.gitconfig \
            includeIf.gitdir:/home/p-git/project/.path \
         && { git config core.checkStat || echo none; }",
        30,
    )
    .await;
    assert_eq!(
        out, "7+jan@users.noreply.github.com\n/etc/boxmybot/project.gitconfig\nnone\n",
        "repositories in the home keep inode checks"
    );
    // Turned off: no redirect, the author stays; the next command sees it.
    setup.lock().unwrap().repository = None;
    let (out, _, _, _) = run(
        &call,
        &project,
        "cd ~/project && git ls-remote --get-url origin",
        30,
    )
    .await;
    assert_eq!(out, "https://github.com/jan/web.git\n");
}

/// The image has every tool of its `tools.yaml`, an encrypted swap, the
/// clock of the computer, and a command killed for lack of memory says so
/// (spec features/sandbox/linux.md, mcp/R16, sandbox/R12).
#[tokio::test(flavor = "multi_thread")]
async fn image_tools_swap_clock_and_memory() {
    let Some(image) = image() else {
        return;
    };
    let tools = boxmybot::linux::tools(&image);
    assert!(
        tools.iter().any(|t| t.command == "magick"),
        "tools.yaml of the image: {tools:?}"
    );
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("p");
    std::fs::create_dir(&folder).unwrap();
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: None,
    });
    let call = ready(&linux).await;
    let project = Project {
        folder: folder.clone(),
        user: "p-tools".into(),
        fs: Arc::new(ProjectFs::open(&folder).unwrap()),
    };
    for tool in &tools {
        let (_, err, code, _) =
            run(&call, &project, &format!("command -v {}", tool.command), 30).await;
        assert_eq!(code, Some(0), "{}: {err}", tool.command);
    }
    // ImageMagick reads and writes the promised formats.
    let (out, err, code, _) = run(
        &call,
        &project,
        "cd ~/tmp && magick -size 8x8 xc:red a.png && magick a.png -rotate 90 a.jpg \
         && magick a.jpg -resize 4x4 a.webp && magick identify -format '%m ' a.png a.jpg a.webp \
         && magick -list format | grep -E '^ *HEIC +HEIC +r'",
        60,
    )
    .await;

    assert_eq!(code, Some(0), "{err}");
    assert!(out.starts_with("PNG JPEG WEBP "), "{out}");
    assert!(out.contains("HEIC"), "photos of a phone can be read: {out}");
    assert!(
        dir.path()
            .join("data")
            .join(boxmybot::vm_process::SWAP)
            .exists()
    );
    let (out, _, _, _) = run(&call, &project, "cat /proc/swaps", 30).await;
    assert!(
        out.contains("/dev/dm-") || out.contains("/dev/mapper/swap"),
        "encrypted swap: {out}"
    );
    let (out, _, _, _) = run(&call, &project, "date +%s", 30).await;
    let host = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let linux_now: u64 = out.trim().parse().unwrap();
    assert!(host.abs_diff(linux_now) < 30, "clock {linux_now} vs {host}");
    // Linux must not stand still when memory runs out.
    let (out, _, _, _) = run(&call, &project, "cat /sys/kernel/mm/lru_gen/min_ttl_ms", 30).await;
    assert_eq!(out, "1000\n");
    // More memory than Linux has, in one piece.
    let eat = Command {
        text: "python3 -c $'l = []\nwhile True: l.append(bytearray(64 * 1024 ** 2))'".into(),
        secrets: Vec::new(),
    };
    let done = call
        .run(
            &project,
            &eat,
            Duration::from_secs(300),
            std::future::pending(),
        )
        .await
        .unwrap();
    assert!(done.out_of_memory, "{done:?}");
    drop(call);
    linux.stop(Duration::from_secs(20)).await;
    assert!(
        !dir.path()
            .join("data")
            .join(boxmybot::vm_process::SWAP)
            .exists(),
        "swap goes"
    );
}

const PAGE: &str = r#"<!doctype html><html><head><title>Start</title><meta name="viewport" content="width=device-width">
<style>@media (max-width: 500px) { body { background: rgb(255, 0, 0); } }</style></head>
<body><div id="app"></div>
<img src="https://blocked.example/x.png">
<script>
document.getElementById('app').textContent = 'made by script';
document.title = (matchMedia('(max-width: 500px)').matches ? 'narrow' : 'wide') + innerWidth;
console.error('something is wrong');
undefinedFunction();
</script></body></html>"#;

/// The add-on `browser` in Linux: installed with apt through the gate,
/// Chromium under bmb-browser with its sandbox sees the server of the
/// project only, nothing of other projects, files of the project or ports;
/// removed again it gives the space back (spec features/browser/page.md
/// criteria 1–5, 8; features/app/addons.md criteria 4, 5;
/// features/sandbox/linux.md §Systémové balíčky). Needs the internet and
/// `BOXMYBOT_ADDONS`.
#[tokio::test(flavor = "multi_thread")]
async fn browser_addon_installs_works_isolated_and_goes() {
    use boxmybot::gate::{Gate, World};
    let (Some(image), Some(_)) = (image(), std::env::var_os("BOXMYBOT_ADDONS")) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let gate = Arc::new(Gate::new(
        dir.path().join("projects.yaml"),
        dir.path().join("state.yaml"),
        World::real(),
    ));
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(1024)),
        gate: Some(gate.clone()),
    });
    let call = ready(&linux).await;
    let project = |name: &str| {
        let folder = dir.path().join(name);
        std::fs::create_dir_all(&folder).unwrap();
        Project {
            folder: folder.clone(),
            user: format!("p-{name}"),
            fs: Arc::new(ProjectFs::open(&folder).unwrap()),
        }
    };
    let (web, other) = (project("web"), project("other"));
    let started = Instant::now();
    std::fs::write(web.folder.join("index.html"), PAGE).unwrap();
    std::fs::write(web.folder.join("secret.txt"), "private").unwrap();
    // A package of the agent stays after the add-on goes.
    call.install_package("jq").await.unwrap();
    let before = vm_disks(&dir.path().join("data"));
    let addon = boxmybot::addons::find("browser").unwrap();
    let (packages, size) = call
        .install_addon(addon, &Default::default())
        .await
        .unwrap();
    assert!(
        packages.iter().any(|p| p.name == "chromium"),
        "{packages:?}"
    );
    assert!(size > 100 << 20, "{size}");
    assert!(call.addon_present(addon).await.unwrap());
    call.check_addon(addon).await.unwrap();

    let serve = Command {
        text: "python3 -m http.server 8000 --bind 127.0.0.1 --directory ~/project".into(),
        secrets: Vec::new(),
    };
    call.start(&web, serve).await.unwrap();
    while !call.listening(&web, 8000).await.unwrap() {
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    let desktop = boxmybot::browser::Viewport::of(None, None, None).unwrap();
    let mobile = boxmybot::browser::Viewport::of(Some("mobile"), None, None).unwrap();
    use boxmybot::browser::visit_project as visit;
    // 1, 2: content made by a script; the error of the script is reported.
    let (report, shot) = visit(&call, &web, 8000, "/", desktop, Some(false))
        .await
        .unwrap();
    assert_eq!(report.title, "wide1280", "{report:?}");
    assert!(shot.unwrap().png.len() > 1000);
    let text = serde_json::to_string(&report).unwrap();
    assert!(text.contains("undefinedFunction"), "{text}");
    // Only what the page asked for is blocked, nothing of Chromium itself.
    let blocked: Vec<_> = gate
        .blocked_since(&web.folder, started)
        .into_iter()
        .map(|b| b.domain)
        .filter(|d| d != "blocked.example")
        .collect();
    assert!(blocked.is_empty(), "{blocked:?}");
    // 4: the narrow rule on mobile only.
    let (report, _) = visit(&call, &web, 8000, "/", mobile, None).await.unwrap();
    assert_eq!(report.title, "narrow390", "{report:?}");
    // 5: another project has no server on the port.
    let (report, _) = visit(&call, &other, 8000, "/", desktop, None)
        .await
        .unwrap();
    assert_ne!(report.title, "wide1280", "{report:?}");
    // 3: nothing of Chromium stays.
    let (out, _, _, _) = run(
        &call,
        &web,
        "pgrep -u bmb-browser | wc -l; ls /run/browser 2>/dev/null | wc -l",
        30,
    )
    .await;
    assert_eq!(
        out.split_whitespace().collect::<Vec<_>>(),
        ["0", "0"],
        "{out}"
    );

    call.uninstall_addon(addon.packages).await.unwrap();
    assert!(!call.addon_present(addon).await.unwrap());
    let (out, _, code, _) = run(&call, &web, "command -v jq", 30).await;
    assert_eq!(code, Some(0), "jq stays: {out}");
    linux.stop(Duration::from_secs(20)).await;
    let after = vm_disks(&dir.path().join("data"));
    assert!(after <= before + (200 << 20), "{before} -> {after}");
}

/// addons.md AK 14 (U-164): packages of the add-on left in the system part
/// by an interrupted purge are the add-on's at the next installation, with
/// their size, and the next uninstallation removes them; a package the
/// agent asked for stays.
#[tokio::test(flavor = "multi_thread")]
async fn an_installation_after_an_interrupted_purge_records_the_packages_there() {
    let (Some(image), Some(_)) = (image(), std::env::var_os("BOXMYBOT_ADDONS")) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let gate = Arc::new(boxmybot::gate::Gate::new(
        dir.path().join("projects.yaml"),
        dir.path().join("state.yaml"),
        boxmybot::gate::World::real(),
    ));
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(1024)),
        gate: Some(gate),
    });
    let call = ready(&linux).await;
    let folder = dir.path().join("web");
    std::fs::create_dir_all(&folder).unwrap();
    let web = Project {
        folder: folder.clone(),
        user: "p-web".into(),
        fs: Arc::new(ProjectFs::open(&folder).unwrap()),
    };
    let addon = boxmybot::addons::find("browser").unwrap();
    let (first, first_size) = call
        .install_addon(addon, &Default::default())
        .await
        .unwrap();
    // A package of the add-on the agent asked for too.
    let asked_name = first
        .iter()
        .map(|p| p.name.clone())
        .find(|n| n != "chromium")
        .unwrap();
    call.install_package(&asked_name).await.unwrap();
    // The purge was interrupted before it removed anything and the record
    // is gone: the packages are still there.
    let asked = [asked_name.clone()].into();
    let (again, size) = call.install_addon(addon, &asked).await.unwrap();
    assert!(again.iter().any(|p| p.name == "chromium"), "{again:?}");
    assert!(!again.iter().any(|p| p.name == asked_name), "{again:?}");
    assert!(
        size > 100 << 20 && size <= first_size,
        "{size} {first_size}"
    );
    let names: Vec<&str> = again.iter().map(|p| p.name.as_str()).collect();
    call.uninstall_addon(&names).await.unwrap();
    assert!(!call.addon_present(addon).await.unwrap());
    // Still there: installing it again adds nothing.
    let out = call.install_package(&asked_name).await.unwrap();
    assert!(!out.contains("ADDED"), "{asked_name} stays: {out}");
    drop(web);
    linux.stop(Duration::from_secs(20)).await;
}

/// Space the disks of Linux take on the computer.
fn vm_disks(data: &std::path::Path) -> u64 {
    ["data.qcow2", "system.qcow2"]
        .iter()
        .map(|n| boxmybot::vm_process::disk_usage(&data.join(n)))
        .sum()
}

/// Nothing stays of the test project of the diagnostics, its home in Linux
/// neither (spec features/app/diagnostics.md, criterion 3).
#[tokio::test(flavor = "multi_thread")]
async fn diagnostics_leave_no_project_and_no_home() {
    use boxmybot::diagnostics::{Probe, Step};
    use boxmybot::{diagnostics_run::Real, published::Published, store::State};

    let Some(image) = image() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: None,
    });
    let call = ready(&linux).await;
    let state = dir.path().join("state.yaml");
    let real = Real::new(
        linux.clone(),
        Published::new(linux.clone(), state.clone()),
        state.clone(),
        dir.path().join("projects.yaml"),
        dir.path(),
        Box::new(|_| {}),
        Duration::from_secs(1),
    )
    .unwrap();
    for step in [Step::Files, Step::Command] {
        assert!(real.step(step).await.is_ok(), "{step:?}");
    }
    let web = real.step(Step::WebServer).await;
    // Without the add-on Prohlížeč the screenshot is skipped (diagnostics.md).
    assert!(
        web.as_ref().is_ok()
            || web
                .as_ref()
                .is_err_and(|f| f.detail == boxmybot::diagnostics::BROWSER_NOT_INSTALLED),
        "{web:?}"
    );
    assert!(real.folder.exists());
    assert_eq!(call.project_users().await.unwrap().len(), 1);
    real.clean_up().await;
    assert!(!real.folder.exists());
    // Windows does not delete a folder the core still holds open.
    #[cfg(not(target_os = "macos"))]
    let held = || {
        std::fs::read_dir("/proc/self/fd")
            .unwrap()
            .filter_map(|fd| std::fs::read_link(fd.ok()?.path()).ok())
            .filter(|target| target.to_string_lossy().contains("diagnostics-project"))
            .count()
    };
    // macOS has no /proc: lsof lists the open files of the process.
    #[cfg(target_os = "macos")]
    let held = || {
        let out = std::process::Command::new("lsof")
            .args(["-Fn", "-p", &std::process::id().to_string()])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|line| line.contains("diagnostics-project"))
            .count()
    };
    let started = Instant::now();
    while held() > 0 && started.elapsed() < Duration::from_secs(2) {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(held(), 0, "the folder is still open");
    assert_eq!(call.project_users().await.unwrap(), [] as [String; 0]);
    let state = State::load(&state).unwrap();
    assert!(state.pending_home_removals.is_empty(), "{state:?}");
    assert!(state.projects.is_empty(), "{state:?}");
    drop(call);
    linux.stop(Duration::from_secs(20)).await;
}

/// Changes run in Linux with few starts of a command, each takes long
/// (spec features/github/changes.md).
#[tokio::test(flavor = "multi_thread")]
async fn changes_are_read_together() {
    use boxmybot::{git_changes::Changes, tools::LinuxGit};

    let Some(image) = image() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: None,
    });
    let call = ready(&linux).await;
    let folder = dir.path().join("web");
    std::fs::create_dir_all(&folder).unwrap();
    let project = Project {
        fs: Arc::new(ProjectFs::open(&folder).unwrap()),
        user: "web".to_owned(),
        folder: folder.clone(),
    };
    project.fs.init_git().unwrap();
    let (_, err, code, _) = run(&call, &project, "git --version", 60).await;
    assert_eq!(code, Some(0), "{err}");
    let git = LinuxGit {
        call: &call,
        project: &project,
    };
    let changes = Changes::new(&git, "2026-12-15".into(), "1000".into());
    let started = Instant::now();
    changes.start_change("Úprava nadpisu").await.unwrap();
    let config = std::fs::read_to_string(folder.join(".git/config")).unwrap();
    assert!(config.contains("description = \"Úprava nadpisu\""));
    eprintln!("start_change: {:?}", started.elapsed());
    std::fs::write(folder.join("a b.txt"), "x").unwrap();
    changes.save_state("Uloženo", None).await.unwrap();
    changes.accept_change().await.unwrap();
    changes.create_version().await.unwrap();
    eprintln!("whole cycle: {:?}", started.elapsed());
    let one = Instant::now();
    let overview = changes.overview().await.unwrap();
    eprintln!("overview: {:?}", one.elapsed());
    assert_eq!(overview.status.last_version.as_deref(), Some("v1"));
    assert_eq!(overview.status.unsaved_files, 0);
    assert_eq!(overview.versions.len(), 1);
    // The content of a version comes from git as bytes (`remote/R1`).
    let big: Vec<u8> = (0..9_000_000u32).map(|i| (i * 7 % 251) as u8).collect();
    std::fs::write(folder.join("big.bin"), &big).unwrap();
    changes
        .save_state("Velký", Some("Velký soubor"))
        .await
        .unwrap();
    changes.accept_change().await.unwrap();
    changes.create_version().await.unwrap();
    std::fs::write(folder.join("a b.txt"), "y").unwrap();
    let version = boxmybot::version_files::VersionFiles::load(&git, "v2")
        .await
        .unwrap();
    let names: Vec<String> = version.files.keys().cloned().collect();
    assert_eq!(names, [".gitignore", "a b.txt", "big.bin"]);
    let mut read = Vec::new();
    for batch in version.batches(&names) {
        read.extend(version.read(&batch).await.unwrap());
    }
    assert!(read[1] == b"x" && read[2] == big);
    // Git has the time zone of the computer.
    let here = std::process::Command::new("date").arg("+%z").output();
    let offset = String::from_utf8(here.unwrap().stdout).unwrap();
    let (shown, ..) = run(&call, &project, "git log -1 --format=%ci", 60).await;
    assert!(shown.trim().ends_with(offset.trim()), "{shown} {offset}");
    drop(call);
    linux.stop(Duration::from_secs(20)).await;
}

/// Spec ubuntu.md criteria 1 and 4: the emulator is restricted and does not
/// outlive the process that started it.
#[cfg(target_os = "linux")]
#[test]
fn emulator_is_isolated_and_ends_with_the_app() {
    use boxmybot::vm_isolation;
    let Some(image) = image() else { return };
    let dir = tempfile::tempdir().unwrap();
    let (data, sockets) = (dir.path().join("data"), dir.path().join("sockets"));
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&sockets).unwrap();
    std::fs::copy(image.join("empty-data.qcow2"), data.join("data.qcow2")).unwrap();
    let launcher = std::path::Path::new(env!("CARGO_BIN_EXE_boxmybot"));
    let outside = dir.path().join("outside");
    std::fs::write(&outside, "x").unwrap();

    let start = |args: &[&str]| {
        let mut command = vm_isolation::command(launcher, &image, &data, &sockets);
        command.args(args).output().unwrap()
    };
    // A missing file of the list stops the start.
    let out = start(&["--version"]);
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!out.status.success() && said.contains("host_key"), "{said}");
    for key in ["host_key", "client_key"] {
        std::fs::write(data.join(key), "x").unwrap();
    }
    let out = start(&["--version"]);
    assert!(out.status.success(), "{out:?}");

    // What the emulator is asked to do outside is refused.
    let base = ["-nodefaults", "-display", "none", "-S", "-M", "none"];
    let drive = format!("file={},format=raw,if=none", outside.display());
    let local = dir.path().join("service");
    let _service = std::os::unix::net::UnixListener::bind(&local).unwrap();
    let client = format!("socket,id=a,path={}", local.display());
    let elsewhere = format!(
        "socket,id=a,server=on,wait=off,path={}",
        dir.path().join("s").display()
    );
    for extra in [
        ["-drive", drive.as_str()],
        ["-chardev", client.as_str()],
        ["-chardev", elsewhere.as_str()],
        [
            "-chardev",
            "socket,id=a,host=127.0.0.1,port=0,server=on,wait=off",
        ],
        ["-chardev", "udp,id=a,host=127.0.0.1,port=9"],
    ] {
        let out = start(&[&base[..], &extra[..]].concat());
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!out.status.success(), "{extra:?}");
        // UDP fails already when the address is looked up, without a socket.
        let refused = [
            "ermission denied",
            "not permitted",
            "address resolution failed",
        ];
        assert!(
            refused.iter().any(|r| said.contains(r)),
            "{extra:?}: {said}"
        );
    }

    // A shell stands for the app: killed, it takes the emulator with it.
    let script = format!(
        "\"{}\" {} $$ \"{}\" \"{}\" \"{}\" {} & echo $!; wait",
        launcher.display(),
        vm_isolation::SWITCH,
        image.display(),
        data.display(),
        sockets.display(),
        base.join(" "),
    );
    let mut app = std::process::Command::new("sh")
        .args(["-c", &script])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    let mut output = std::io::BufReader::new(app.stdout.take().unwrap());
    std::io::BufRead::read_line(&mut output, &mut line).unwrap();
    let pid: u32 = line.trim().parse().unwrap();
    std::thread::sleep(Duration::from_secs(2));
    vm_isolation::is_isolated(pid).unwrap();
    app.kill().unwrap();
    app.wait().unwrap();
    std::thread::sleep(Duration::from_millis(500));
    let state = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    assert!(state.is_empty() || state.contains(") Z "), "{state}");
}

/// Saves every event over the project folder with the names it then has.
const WATCH: &str = r#"
import ctypes, os, select, struct, sys, time
libc = ctypes.CDLL(None)
fd = libc.inotify_init()
os.chdir(os.path.expanduser('~/project'))
for path in ['.', 'src', 'src/a.js']:
    libc.inotify_add_watch(fd, path.encode(), 0x4 | 0x8)
print('ready', flush=True)
end = time.time() + 60
while time.time() < end:
    if not select.select([fd], [], [], 1)[0]:
        continue
    data, at = os.read(fd, 65536), 0
    while at < len(data):
        _, mask, _, size = struct.unpack_from('iIII', data, at)
        name = data[at + 16:at + 16 + size].rstrip(b'\\0').decode()
        at += 16 + size
        print('event', hex(mask & 0xfff), name, sorted(os.listdir('src')), flush=True)
"#;

/// Spec projects/files.md criterion 4: programs in Linux that watch files
/// notice changes made on the computer within a second, not their own twice.
#[tokio::test(flavor = "multi_thread")]
async fn changes_on_the_computer_are_noticed_in_linux() {
    let Some(image) = image() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("web");
    std::fs::create_dir_all(folder.join("src")).unwrap();
    std::fs::write(folder.join("src/a.js"), "1").unwrap();
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: None,
    });
    let call = ready(&linux).await;
    let project = Project {
        fs: Arc::new(ProjectFs::open(&folder).unwrap()),
        user: "web".to_owned(),
        folder: folder.clone(),
    };
    let watching = command(&format!("python3 -c '{}'", WATCH.replace('\'', "'\\''")));
    let id = call.start(&project, watching).await.unwrap();
    let seen = async |from: u64| {
        let report = call.read(&project, &id, from, 1_000_000).unwrap();
        (report.part.text, report.part.next_offset)
    };
    let wait = async |from: u64, what: &str, limit: Duration| {
        let started = Instant::now();
        loop {
            let (text, next) = seen(from).await;
            if text.contains(what) {
                eprintln!("{what}: {:?}", started.elapsed());
                return next;
            }
            assert!(started.elapsed() < limit, "{what} not in {text:?}");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let second = Duration::from_secs(1);
    let mut at = wait(0, "ready", Duration::from_secs(30)).await;
    tokio::time::sleep(second).await;
    // Closed after writing, as inotifywait and editors' watchers expect.
    std::fs::write(folder.join("src/a.js"), "22").unwrap();
    at = wait(at, "0x8 a.js", second).await;
    tokio::time::sleep(second).await;
    std::fs::write(folder.join("src/new.js"), "1").unwrap();
    at = wait(at, "'new.js'", second).await;
    tokio::time::sleep(second).await;
    std::fs::rename(folder.join("src/new.js"), folder.join("src/b.js")).unwrap();
    at = wait(at, "['a.js', 'b.js']", second).await;
    tokio::time::sleep(second).await;
    std::fs::remove_file(folder.join("src/b.js")).unwrap();
    at = wait(at, "['a.js']", second).await;
    // What Linux writes itself comes once.
    tokio::time::sleep(second).await;
    at = seen(at).await.1;
    run(&call, &project, "echo 333 > src/a.js", 30).await;
    tokio::time::sleep(2 * second).await;
    let own = seen(at).await.0;
    assert_eq!(own.matches("0x8 a.js").count(), 1, "{own}");
    assert_eq!(std::fs::read(folder.join("src/a.js")).unwrap(), b"333\n");
    drop(call);
    linux.stop(Duration::from_secs(20)).await;
}

/// The folder on a data port (spec runtime.md §Datový port složky projektu,
/// §Co ověřit 12): it keeps its port, a write cut by the end of the session
/// stays in its own project, another project never gets the port and a
/// moved folder gets another one.
#[tokio::test(flavor = "multi_thread")]
async fn project_folders_use_data_ports() {
    let Some(image) = image() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(512)),
        gate: None,
    });
    let call = ready(&linux).await;
    let project = |name: &str, folder: &str| {
        let folder = dir.path().join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        Project {
            fs: Arc::new(ProjectFs::open(&folder).unwrap()),
            user: name.to_owned(),
            folder,
        }
    };
    let (web, api) = (project("web", "web"), project("api", "api"));
    let text = "head -c 3000000 /dev/urandom > big && sha256sum big | cut -d' ' -f1";
    let (out, _, code, _) = run(&call, &web, text, 120).await;
    assert_eq!(code, Some(0));
    let port = call
        .data_port(&web.folder)
        .expect("the folder is on a data port");
    let big = std::fs::read(web.folder.join("big")).unwrap();
    assert_eq!(big.len(), 3_000_000);
    let local = std::process::Command::new("sha256sum")
        .arg(web.folder.join("big"))
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&local.stdout).starts_with(out.trim()));

    // Ended during a write: whatever arrived is in web only.
    let writing = command("while :; do echo x >> slow.txt; sleep 0.01; done");
    call.start(&web, writing).await.unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    call.end_project(&web.folder).await.unwrap();
    assert_eq!(call.data_port(&web.folder), None);
    let (_, _, code, _) = run(&call, &api, "ls ~/project", 60).await;
    assert_eq!(code, Some(0));
    assert_ne!(call.data_port(&api.folder), Some(port), "the port is web's");
    assert!(!api.folder.join("slow.txt").exists());
    tokio::time::sleep(Duration::from_secs(6)).await;
    let written = std::fs::read_to_string(web.folder.join("slow.txt")).unwrap();
    assert!(written.lines().all(|l| l == "x"), "{written:?}");

    // Again: the same port, the files are there.
    let (out, _, _, _) = run(&call, &web, "wc -c < big", 60).await;
    assert_eq!(out.trim(), "3000000");
    assert_eq!(call.data_port(&web.folder), Some(port));

    // The agent ended the connection of the folder (U-97): the project
    // closes with its background commands, and the next command connects
    // the folder again and runs (commands.md kritérium 5).
    call.start(&web, command("sleep 300")).await.unwrap();
    assert_eq!(call.list(&web).len(), 1);
    run(&call, &web, "pkill -9 -u \"$USER\" sshfs; sleep 1", 60).await;
    let (out, err, code, _) = run(&call, &web, "wc -c < big", 60).await;
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(out.trim(), "3000000");
    assert!(call.list(&web).is_empty(), "the background command ended");
    run(&call, &web, "pkill -9 -u \"$USER\" sshfs; sleep 1", 60).await;
    let id = call.start(&web, command("touch background")).await.unwrap();
    let _ = id;
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert!(web.folder.join("background").exists());

    // The same project in another folder: another port.
    call.end_project(&web.folder).await.unwrap();
    tokio::time::sleep(Duration::from_secs(1)).await;
    let moved = project("web", "web-moved");
    run(&call, &moved, "touch here", 60).await;
    let new = call.data_port(&moved.folder).expect("a data port");
    assert_ne!(new, port);
    assert!(moved.folder.join("here").exists());
    drop(call);
    linux.stop(Duration::from_secs(20)).await;
}

const FORM: &str = r#"<!doctype html><html><head><title>Form</title></head><body>
<form action="/done.html" method="get"><label>Name <input name="name"></label>
<select name="size"><option value="s">Small</option><option value="l">Large</option></select>
<button type="submit">Send</button></form>
<a href="/file.bin" download>Get file</a>
<script>document.cookie = "signed=yes; max-age=3600";</script>
</body></html>"#;

const DONE: &str = r#"<!doctype html><html><head><title>x</title></head><body>
<script>document.title = "got " + location.search + " " + document.cookie;</script></body></html>"#;

/// Profiles of the browser, the browser of the agent and the window of the
/// user (spec features/browser/control.md criteria 1, 3, 4, 7, 8, 10 in
/// parts): the form is filled and sent, the sign-in stays in the profile
/// across browsers and is not readable by commands of projects, the export
/// is the same for the same content and has no caches, and the window
/// serves noVNC only in the network of the project. Needs the internet and
/// `BOXMYBOT_ADDONS`.
#[tokio::test(flavor = "multi_thread")]
async fn browser_profiles_agent_and_window() {
    use boxmybot::browser_profiles::{self as bp, AgentMode};
    let (Some(image), Some(_)) = (image(), std::env::var_os("BOXMYBOT_ADDONS")) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let gate = Arc::new(boxmybot::gate::Gate::new(
        dir.path().join("projects.yaml"),
        dir.path().join("state.yaml"),
        boxmybot::gate::World::real(),
    ));
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(1024)),
        gate: Some(gate),
    });
    let call = ready(&linux).await;
    let folder = dir.path().join("shop");
    std::fs::create_dir_all(&folder).unwrap();
    let web = Project {
        folder: folder.clone(),
        user: "p-shop".to_owned(),
        fs: Arc::new(ProjectFs::open(&folder).unwrap()),
    };
    std::fs::write(folder.join("form.html"), FORM).unwrap();
    std::fs::write(folder.join("done.html"), DONE).unwrap();
    std::fs::write(folder.join("file.bin"), vec![7u8; 4096]).unwrap();
    let addon = boxmybot::addons::find("browser").unwrap();
    call.install_addon(addon, &Default::default())
        .await
        .unwrap();
    call.check_addon(addon).await.unwrap();
    let serve = Command {
        text: "python3 -m http.server 8000 --bind 127.0.0.1 --directory ~/project".into(),
        secrets: Vec::new(),
    };
    call.start(&web, serve).await.unwrap();
    while !call.listening(&web, 8000).await.unwrap() {
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    let mut list = Vec::new();
    let profile = bp::create(
        &mut list,
        "Osobní",
        AgentMode::FullControl,
        "0a1b2c".into(),
        1,
    )
    .unwrap();

    // 4: the agent fills and sends the form of the server of the project.
    let session = boxmybot::browser_session::agent_with(&call, &web, || Some(profile.clone()))
        .await
        .unwrap();
    let live = session.live.clone();
    let downloads = format!("/run/browser/downloads-{}", profile.linux_user);
    let (page, downloaded) = tokio::task::spawn_blocking(move || {
        let mut live = live.lock().unwrap();
        live.open("http://localhost:8000/form.html").unwrap();
        let (_, text) = live.snapshot().unwrap();
        let find = |what: &str| {
            text.lines()
                .find(|l| l.contains(what))
                .and_then(|l| l.rsplit_once("[e"))
                .map(|(_, r)| format!("e{}", r.trim_end_matches(']')))
                .unwrap_or_else(|| panic!("{what} in {text}"))
        };
        let (field, list, link) = (find("textbox"), find("combobox"), find("Get file"));
        live.select(&list, "Large").unwrap();
        let file = live.download(&link, &downloads).unwrap();
        // The page has not changed: the refs still hold.
        let report = live.fill(&field, "Jana", true).unwrap();
        // After the navigation the refs are stale.
        assert_eq!(
            live.click(&field).unwrap_err(),
            boxmybot::browser::STALE_REF
        );
        (report, file)
    })
    .await
    .unwrap();
    assert!(
        page.title.contains("name=Jana") && page.title.contains("size=l"),
        "{page:?}"
    );
    assert!(page.title.contains("signed=yes"), "{page:?}");
    let (path, size) = call
        .fetch_download(
            &web,
            &profile.linux_user,
            &downloaded.guid,
            &downloaded.name,
        )
        .await
        .unwrap();
    assert_eq!((path.as_str(), size), ("~/tmp/downloads/file.bin", 4096));
    assert!(boxmybot::browser_session::close_agent(&folder).await);

    // 7: commands of the project read nothing of the profile.
    let dir_of = format!("/home/.bmb-profiles/{}", profile.profile_id);
    let (out, _, code, _) = run(
        &call,
        &web,
        &format!("ls {dir_of} 2>&1; cat {dir_of}/Default/Cookies 2>&1"),
        30,
    )
    .await;
    assert_ne!(code, Some(0), "{out}");
    assert!(out.contains("Permission denied"), "{out}");

    // 1: the sign-in (cookie) stays for the next browser with the profile.
    let session = boxmybot::browser_session::agent_with(&call, &web, || Some(profile.clone()))
        .await
        .unwrap();
    let live = session.live.clone();
    let again = tokio::task::spawn_blocking(move || {
        live.lock()
            .unwrap()
            .open("http://localhost:8000/done.html")
            .unwrap()
    })
    .await
    .unwrap();
    assert!(again.title.contains("signed=yes"), "{again:?}");
    assert!(boxmybot::browser_session::close_agent(&folder).await);
    tokio::time::sleep(Duration::from_secs(2)).await;

    // 8: the same content gives the same archive, without caches.
    let first = call.export_profile(&profile).await.unwrap();
    let second = call.export_profile(&profile).await.unwrap();
    assert_eq!(
        boxmybot::browser_profile_ops::sha256(&first),
        boxmybot::browser_profile_ops::sha256(&second)
    );
    let names = tar_names(&first);
    assert!(
        names.iter().any(|n| n.ends_with("Default/Cookies")),
        "{names:?}"
    );
    assert!(
        !names
            .iter()
            .any(|n| n.contains("/Cache/") || n.contains("Code Cache")),
        "{names:?}"
    );
    // A restored profile gets the same data under its own user.
    let mut restored = profile.clone();
    restored.profile_id = "0a1b2d".into();
    restored.linux_user = "bmbp-2".into();
    restored.linux_uid = bp::FIRST_UID + 2;
    call.import_profile(&restored, &first).await.unwrap();
    let copy = call.export_profile(&restored).await.unwrap();
    assert_eq!(tar_names(&copy), names);

    // The window: noVNC answers in the network of the project only. Its
    // Chromium signs in on a page (browser/R8, U-106).
    std::fs::write(folder.join("window.html"), WINDOW_SIGN_IN).unwrap();
    let mut switches = boxmybot::browser::window_switches();
    switches.push("http://localhost:8000/window.html".into());
    let spawned = call
        .spawn_browser(&web, Some(&profile), true, &switches)
        .await
        .unwrap();
    spawned.input.send(b"secret12\n40100\n".to_vec()).unwrap();
    let started = Instant::now();
    let mut seen = Vec::new();
    while !seen.windows(5).any(|w| w == b"ready") {
        if let Ok(chunk) = spawned.stdout.recv_timeout(Duration::from_secs(1)) {
            seen.extend(chunk);
        }
        assert!(started.elapsed() < Duration::from_secs(60), "{seen:?}");
    }
    let mut answer = String::new();
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let Ok(mut tunnel) = call.tunnel(&web, 40100).await else {
            continue;
        };
        let _ = tunnel
            .write_all(b"GET /vnc.html HTTP/1.0\r\nHost: x\r\n\r\n")
            .await;
        let mut bytes = Vec::new();
        let _ = tunnel.read_to_end(&mut bytes).await;
        answer = String::from_utf8_lossy(&bytes).into_owned();
        if answer.starts_with("HTTP/1.") && answer.contains(" 200 ") {
            break;
        }
    }
    assert!(answer.contains(" 200 "), "{answer}");
    // The page of the window has loaded and set its cookie.
    tokio::time::sleep(Duration::from_secs(5)).await;
    drop(spawned);
    // 10 (the end): nothing of the browser of the profile stays once
    // Chromium has written the profile (it gets up to 10 s for it).
    let mut out = String::new();
    for _ in 0..15 {
        tokio::time::sleep(Duration::from_secs(1)).await;
        out = run(
            &call,
            &web,
            &format!("pgrep -u {} | wc -l", profile.linux_user),
            30,
        )
        .await
        .0;
        if out.trim() == "0" {
            break;
        }
    }
    assert_eq!(out.trim(), "0", "{out}");

    // browser/R8: the agent sees the sign-in made in the window (U-106).
    let session = boxmybot::browser_session::agent_with(&call, &web, || Some(profile.clone()))
        .await
        .unwrap();
    let live = session.live.clone();
    let seen = tokio::task::spawn_blocking(move || {
        live.lock()
            .unwrap()
            .open("http://localhost:8000/done.html")
            .unwrap()
    })
    .await
    .unwrap();
    assert!(seen.title.contains("window=yes"), "{seen:?}");
    assert!(boxmybot::browser_session::close_agent(&folder).await);

    // U-107: right after the agent, the window starts with its Chromium.
    let spawned = call
        .spawn_browser(
            &web,
            Some(&profile),
            true,
            &boxmybot::browser::window_switches(),
        )
        .await
        .unwrap();
    spawned.input.send(b"secret12\n40100\n".to_vec()).unwrap();
    let mut running = String::new();
    for _ in 0..30 {
        tokio::time::sleep(Duration::from_secs(1)).await;
        running = run(
            &call,
            &web,
            &format!(
                "pgrep -u {} -f /usr/lib/chromium/chromium | wc -l",
                profile.linux_user
            ),
            30,
        )
        .await
        .0;
        if running.trim() != "0" {
            break;
        }
    }
    assert_ne!(running.trim(), "0", "Chromium of the window runs");
    tokio::time::sleep(Duration::from_secs(3)).await;
    let still = run(
        &call,
        &web,
        &format!(
            "pgrep -u {} -f /usr/lib/chromium/chromium | wc -l",
            profile.linux_user
        ),
        30,
    )
    .await
    .0;
    assert_ne!(still.trim(), "0", "the end of the agent's browser left it");
    drop(spawned);
    linux.stop(Duration::from_secs(20)).await;
}

const WINDOW_SIGN_IN: &str = r#"<!doctype html><html><head><title>w</title></head><body>
<script>document.cookie = "window=yes; max-age=86400";</script></body></html>"#;

/// Names in a tar archive (GNU format, no long names expected here beyond
/// the header field of 100 bytes and the GNU `L` records).
fn tar_names(tar: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let mut at = 0;
    let mut long: Option<String> = None;
    while at + 512 <= tar.len() {
        let header = &tar[at..at + 512];
        if header.iter().all(|b| *b == 0) {
            break;
        }
        let field = |from: usize, len: usize| {
            let raw = &header[from..from + len];
            let end = raw.iter().position(|b| *b == 0).unwrap_or(len);
            String::from_utf8_lossy(&raw[..end]).into_owned()
        };
        let size = usize::from_str_radix(field(124, 12).trim(), 8).unwrap_or(0);
        let kind = header[156];
        let body = &tar[at + 512..(at + 512 + size).min(tar.len())];
        if kind == b'L' {
            let end = body.iter().position(|b| *b == 0).unwrap_or(body.len());
            long = Some(String::from_utf8_lossy(&body[..end]).into_owned());
        } else {
            names.push(long.take().unwrap_or_else(|| field(0, 100)));
        }
        at += 512 + size.div_ceil(512) * 512;
    }
    names
}

/// Waits until the add-on shows `want`.
async fn shown(
    service: &boxmybot::addon_service::AddonService,
    want: boxmybot::addons::Shown,
    limit: u64,
) -> boxmybot::addons::Info {
    let started = Instant::now();
    loop {
        let info = service.info();
        if info
            .views
            .iter()
            .any(|v| v.id == "browser" && v.shown == want)
        {
            return info;
        }
        assert!(
            started.elapsed() < Duration::from_secs(limit),
            "{want:?}: {:?}",
            info.views
        );
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
}

/// After a start of Linux: the add-on is not there and dpkg is in order.
async fn left_clean(linux: &Linux, project: &Project) {
    let call = ready(linux).await;
    let addon = boxmybot::addons::find("browser").unwrap();
    assert!(!call.addon_present(addon).await.unwrap());
    let (out, err, code, _) = run(&call, project, "dpkg --audit", 60).await;
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.trim().is_empty(), "dpkg --audit: {out}");
}

/// spec features/app/addons.md §Akceptační kritéria 8.
#[tokio::test(flavor = "multi_thread")]
async fn interrupted_addon_installation_stays_not_installed() {
    use boxmybot::addon_service::{AddonService, linux_ending};
    use boxmybot::addons::{Decision, Interruption, RequestState, Shown, stop_line};
    let (Some(image), Some(_)) = (image(), std::env::var_os("BOXMYBOT_ADDONS")) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state.yaml");
    let gate = Arc::new(boxmybot::gate::Gate::new(
        dir.path().join("projects.yaml"),
        dir.path().join("gate.yaml"),
        boxmybot::gate::World::real(),
    ));
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(1024)),
        gate: Some(gate),
    });
    let folder = dir.path().join("web");
    std::fs::create_dir_all(&folder).unwrap();
    let project = Project {
        folder: folder.clone(),
        user: "p-web".into(),
        fs: Arc::new(ProjectFs::open(&folder).unwrap()),
    };
    let handle = tokio::runtime::Handle::current();
    let mut service = AddonService::new(linux.clone(), state.clone(), handle.clone());
    // As in the core: the clean-up after each start, with the service of
    // the moment (installations wait for it, U-159).
    let current = Arc::new(std::sync::Mutex::new(service.clone()));
    {
        let (l, s, c, h) = (
            linux.clone(),
            state.clone(),
            current.clone(),
            handle.clone(),
        );
        linux.set_ready_listener(move || {
            let (l, s) = (l.clone(), s.clone());
            let a = c.lock().unwrap().clone();
            h.spawn(async move { boxmybot::repair::after_linux_start(&l, &s, &a).await });
        });
    }
    let data = dir.path().join("data");
    let causes = [
        Interruption::TurnedOff,
        Interruption::StoppedWork,
        Interruption::Crashed,
        Interruption::AppEnded,
    ];
    for cause in causes {
        if cause == Interruption::Crashed {
            // U-159: a restart told earlier and taken by nobody does not
            // make the crash a restart.
            linux_ending(Interruption::Restarted, true);
        }
        ready(&linux).await;
        // The first one comes from a request of the agent.
        let asked = (cause == Interruption::TurnedOff).then(|| {
            let s = service.clone();
            tokio::spawn(async move { s.need("browser", "web", "Agent", "web").await })
        });
        if asked.is_some() {
            let started = Instant::now();
            let request = loop {
                if let Some(r) = service.info().requests.first().cloned() {
                    break r;
                }
                assert!(started.elapsed() < Duration::from_secs(20));
                tokio::time::sleep(Duration::from_millis(100)).await;
            };
            service.decide(Decision {
                id: request.id,
                install: true,
            });
        } else {
            service.install("browser");
        }
        let info = shown(&service, Shown::Installing, 20).await;
        assert!(
            stop_line(&info.views)
                .is_some_and(|l| l.contains("nenainstalovan") || l.contains("not installed")),
            "{:?}",
            stop_line(&info.views)
        );
        // apt-get is at work.
        tokio::time::sleep(Duration::from_secs(8)).await;
        match cause {
            Interruption::Crashed => {
                let pattern = data.to_string_lossy().into_owned();
                std::process::Command::new("pkill")
                    .args(["-9", "-f", &pattern])
                    .status()
                    .unwrap();
            }
            Interruption::AppEnded => {
                // The ended process leaves its marker; this one goes on
                // in the test and removes it, so it is put back.
                let marker = state.with_extension("addon-installing");
                let left = std::fs::read(&marker).expect("marker of the installation");
                linux_ending(cause, false);
                linux.stop(Duration::from_secs(20)).await;
                shown(&service, Shown::Interrupted(cause), 60).await;
                std::fs::write(&marker, left).unwrap();
                // The app comes again.
                service = AddonService::new(linux.clone(), state.clone(), handle.clone());
                *current.lock().unwrap() = service.clone();
            }
            Interruption::StoppedWork => {
                linux_ending(cause, false);
                service.stop_work();
                linux.stop(Duration::from_secs(20)).await;
            }
            _ => {
                linux_ending(cause, false);
                linux.stop(Duration::from_secs(20)).await;
            }
        }
        let info = shown(&service, Shown::Interrupted(cause), 60).await;
        assert!(!cause.text().is_empty());
        if let Some(asked) = asked {
            assert_eq!(
                info.requests.first().map(|r| r.state),
                Some(RequestState::Interrupted(cause)),
                "{:?}",
                info.requests
            );
            let _ = asked.await;
            // A waiting call gets addon_preparing and does not start Linux.
            tokio::time::sleep(Duration::from_secs(3)).await;
            let need = service.need("browser", "web", "Agent", "web").await;
            assert!(
                matches!(need, boxmybot::addon_service::Need::Preparing(_)),
                "{need:?}"
            );
            assert!(!linux.is_on(), "the call started Linux");
            assert_eq!(service.info().requests.len(), 1);
        }
        left_clean(&linux, &project).await;
    }

    // A restart for a confirmed change: the installation goes on.
    ready(&linux).await;
    service.install("browser");
    shown(&service, Shown::Installing, 20).await;
    tokio::time::sleep(Duration::from_secs(8)).await;
    linux_ending(Interruption::Restarted, true);
    linux.stop(Duration::from_secs(20)).await;
    shown(&service, Shown::Installed, 900).await;
    let call = ready(&linux).await;
    let addon = boxmybot::addons::find("browser").unwrap();
    assert!(call.addon_present(addon).await.unwrap());
    linux.stop(Duration::from_secs(20)).await;
}

/// spec features/app/addons.md §Akceptační kritéria 9: during the
/// installation of an add-on only the system part writes without flushing;
/// afterwards it flushes again and `system_disk_unsafe_since` is gone.
/// Needs `BOXMYBOT_ADDONS`.
#[tokio::test(flavor = "multi_thread")]
async fn addon_installation_writes_the_system_part_without_flushing() {
    use boxmybot::addon_service::AddonService;
    use boxmybot::addons::Shown;
    let (Some(image), Some(_)) = (image(), std::env::var_os("BOXMYBOT_ADDONS")) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state.yaml");
    let unsafe_since = || {
        boxmybot::store::State::load(&state)
            .unwrap()
            .system_disk_unsafe_since
    };
    let gate = Arc::new(boxmybot::gate::Gate::new(
        dir.path().join("projects.yaml"),
        dir.path().join("gate.yaml"),
        boxmybot::gate::World::real(),
    ));
    let linux = Linux::new(Config {
        image,
        data: dir.path().join("data"),
        memory_mb: Box::new(|| Ok(1024)),
        gate: Some(gate),
    });
    let service = AddonService::new(
        linux.clone(),
        state.clone(),
        tokio::runtime::Handle::current(),
    );
    let call = ready(&linux).await;
    assert_eq!(
        call.nodes_without_flush().await.unwrap(),
        Vec::<String>::new()
    );
    service.install("browser");
    shown(&service, Shown::Installing, 20).await;
    // Switched before apt-get starts.
    let started = Instant::now();
    let during = loop {
        let nodes = call.nodes_without_flush().await.unwrap();
        if !nodes.is_empty() {
            break nodes;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "never switched"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    };
    let mut during = during;
    during.sort();
    assert_eq!(
        during,
        ["system", "system-file"],
        "data.qcow2 is never switched"
    );
    assert!(unsafe_since().is_some());
    shown(&service, Shown::Installed, 900).await;
    assert_eq!(
        call.nodes_without_flush().await.unwrap(),
        Vec::<String>::new()
    );
    assert_eq!(unsafe_since(), None);

    // Interrupted: the record stays for the check at the next start and the
    // new emulator flushes.
    service.uninstall("browser");
    shown(&service, Shown::NotInstalled, 600).await;
    service.install("browser");
    shown(&service, Shown::Installing, 20).await;
    tokio::time::sleep(Duration::from_secs(8)).await;
    linux.stop(Duration::from_secs(20)).await;
    assert!(unsafe_since().is_some());
    drop(call);
    let call = ready(&linux).await;
    assert_eq!(
        call.nodes_without_flush().await.unwrap(),
        Vec::<String>::new()
    );
    linux.stop(Duration::from_secs(20)).await;
}
