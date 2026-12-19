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
/// §Akceptační kritéria 1, 5, 6, 11). Needs access to dl-cdn.alpinelinux.org.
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
        "curl -sS -o /dev/null -w '%{http_code}' https://dl-cdn.alpinelinux.org/alpine/",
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
         && git ls-remote --get-url origin && git config core.fileMode",
        60,
    )
    .await;
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(
        out,
        "Jan O'Neil\n7+jan@users.noreply.github.com\nhttp://git.boxmybot.internal/backup.git\nfalse\n"
    );
    let (_, _, code, _) = run(
        &call,
        &project,
        "echo x >> /etc/boxmybot/users/p-git.gitconfig || echo x >> /etc/gitconfig",
        30,
    )
    .await;
    assert_ne!(code, Some(0), "read-only for the agent");
    let (out, _, _, _) = run(
        &call,
        &project,
        "cd ~/tmp && git init -q other && cd other && git config user.email",
        30,
    )
    .await;
    assert_eq!(
        out, "7+jan@users.noreply.github.com\n",
        "repositories in the home"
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
    assert!(out.contains("/dev/dm-"), "encrypted swap: {out}");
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

/// The built-in browser sees a server of the project in Linux and nothing
/// of other projects (spec features/browser/page.md, criteria 1 and 5).
#[tokio::test(flavor = "multi_thread")]
async fn built_in_browser_sees_the_server_of_the_project() {
    let (Some(image), Some(_)) = (image(), std::env::var_os("BOXMYBOT_CHROMIUM")) else {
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
    std::fs::write(
        web.folder.join("index.html"),
        "<title>x</title><script>document.title = 'from script'</script>",
    )
    .unwrap();
    let serve = Command {
        text: "python3 -m http.server 8000 --bind 127.0.0.1 --directory ~/project".into(),
        secrets: Vec::new(),
    };
    call.start(&web, serve).await.unwrap();
    while !call.listening(&web, 8000).await.unwrap() {
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    let viewport = boxmybot::browser::Viewport::of(None, None, None).unwrap();
    let (report, shot) =
        boxmybot::browser::visit_project(&linux, &web, None, 8000, "/", viewport, Some(false))
            .await
            .unwrap();
    assert_eq!(report.title, "from script", "{report:?}");
    assert!(shot.unwrap().png.len() > 100);
    // The same port in another project has no server.
    let (report, _) =
        boxmybot::browser::visit_project(&linux, &other, None, 8000, "/", viewport, None)
            .await
            .unwrap();
    assert_ne!(report.title, "from script", "{report:?}");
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
    // Without Chromium this step fails after its server has started.
    let web = real.step(Step::WebServer).await;
    assert!(web.is_ok() || std::env::var_os("BOXMYBOT_CHROMIUM").is_none());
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
