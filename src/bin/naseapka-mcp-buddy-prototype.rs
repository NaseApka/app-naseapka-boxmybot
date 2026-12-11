//! Prototype of Linux in the virtual machine (spec runtime.md §Co ověřit
//! prototypem jako první, points 1-4). Starts Linux, tries everything the
//! app will need from it and prints a report. Not a part of the package.
//!
//! `prototype [<folder with the machine>]`; the default is `vm` next to the
//! program: `qemu/`, `kernel`, `initramfs`, `linux.img`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use naseapka_mcp_buddy::project_fs::ProjectFs;
use naseapka_mcp_buddy::sftp;
use naseapka_mcp_buddy::vm_link::{Keys, Link, Output};
use naseapka_mcp_buddy::vm_process::{self, Machine, Tuning};
use naseapka_mcp_buddy::vm_speed;

const PROJECTS: u8 = 5;
/// Slow computers included.
/// The longest time of one command.
const LIMIT: Duration = Duration::from_secs(600);
const START: Duration = Duration::from_secs(120);
const FILES: usize = 5_000;

type Step<T> = Result<T, String>;

struct Report {
    failed: usize,
    lines: Vec<String>,
}

impl Report {
    fn say(&mut self, line: String) {
        println!("{line}");
        self.lines.push(line);
    }

    /// Prints one check with its duration; a failure does not stop the rest.
    fn check<T>(&mut self, name: &str, started: Instant, result: Step<T>) -> Option<T> {
        let took = started.elapsed().as_secs_f32();
        match result {
            Ok(value) => {
                self.say(format!("OK    {took:7.1} s  {name}"));
                Some(value)
            }
            Err(e) => {
                self.failed += 1;
                self.say(format!("FAIL  {took:7.1} s  {name}: {e}"));
                None
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "--probe") {
        return probe(&args[2..]);
    }
    let mut args = std::env::args_os().skip(1).peekable();
    // Only compares settings of the emulator, about 5 minutes.
    let comparing = args.next_if(|a| a == "--compare").is_some();
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut folder = args.next().map_or_else(
        || {
            let exe = std::env::current_exe().unwrap_or_default();
            exe.parent().unwrap_or(Path::new(".")).join("vm")
        },
        PathBuf::from,
    );
    let mut report = Report {
        failed: 0,
        lines: Vec::new(),
    };
    // Where the app will have it: an AppContainer may be unable to reach a
    // network, shared or removable drive whatever its rights are.
    #[cfg(windows)]
    let original = folder.clone();
    #[cfg(windows)]
    match local_copy(&mut report, &folder) {
        Ok(copy) => folder = copy,
        Err(e) => {
            println!("FAIL  copy to the local disk: {e}");
            return ExitCode::FAILURE;
        }
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build();
    let result = match runtime {
        Ok(runtime) if comparing => runtime.block_on(compare(&mut report, &folder)),
        Ok(runtime) => runtime.block_on(all(&mut report, &folder)),
        Err(e) => Err(e.to_string()),
    };
    if let Err(e) = result {
        report.failed += 1;
        report.say(format!("STOP  {e}"));
    }
    report.say(format!("{} failed", report.failed));
    #[cfg(windows)]
    {
        if let Some(copy) = folder.parent() {
            let _ = std::fs::remove_dir_all(copy);
        }
        folder = original;
    }
    let text = report.lines.join("\n") + "\n";
    let path = folder.join("report.txt");
    match std::fs::write(&path, text) {
        Ok(()) => println!("The report is in {}", path.display()),
        Err(e) => eprintln!("{}: {e}", path.display()),
    }
    if cfg!(windows) {
        println!("Press Enter to close.");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
    if report.failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Copies the machine to the local data of the user; returns the copy.
#[cfg(windows)]
fn local_copy(report: &mut Report, from: &Path) -> Step<PathBuf> {
    fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            let target = to.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                // Left by an earlier run.
                if entry.file_name() != "prototype-data" {
                    copy(&entry.path(), &target)?;
                }
            } else {
                std::fs::copy(entry.path(), target)?;
            }
        }
        Ok(())
    }
    let version = std::process::Command::new("cmd")
        .args(["/c", "ver"])
        .output();
    let version = version.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned());
    report.say(format!("      {}", version.unwrap_or_default()));
    let dirs = directories::BaseDirs::new().ok_or("no user folder")?;
    let base = dirs.data_local_dir().join("naseapka-mcp-buddy-prototype");
    if base.exists() {
        std::fs::remove_dir_all(&base).map_err(|e| format!("{}: {e}", base.display()))?;
    }
    let to = base.join("vm");
    report.say(format!(
        "      {} runs from {}",
        from.display(),
        to.display()
    ));
    copy(from, &to).map_err(|e| e.to_string())?;
    Ok(to)
}

/// Runs inside the isolation of the emulator and tries to get out. The exit
/// code has a bit for everything that should have failed but did not; the
/// highest bit is missing when the program could not read its own folder.
fn probe(args: &[String]) -> ExitCode {
    let [own, secret, folder, port] = args else {
        return ExitCode::from(64);
    };
    let reaches = |address: String| {
        address.parse().is_ok_and(|address| {
            std::net::TcpStream::connect_timeout(&address, Duration::from_secs(5)).is_ok()
        })
    };
    let escaped = [
        std::fs::read(secret).is_ok(),
        std::fs::read_dir(folder).is_ok(),
        std::fs::write(Path::new(folder).join("escaped"), "x").is_ok(),
        reaches(format!("127.0.0.1:{port}")),
        reaches("1.1.1.1:443".to_owned()),
    ];
    let mut code = 0;
    for (bit, escaped) in escaped.into_iter().enumerate() {
        code |= u8::from(escaped) << bit;
    }
    ExitCode::from(code | u8::from(std::fs::read(own).is_ok()) << 7)
}

/// Attempts to get out of the isolation; `None` where there is none.
fn isolation(machine: &Machine, folder: &Path, projects: &Path) -> Option<Step<()>> {
    let run = || {
        let secret = projects.join("secret.txt");
        std::fs::write(&secret, "secret").map_err(|e| e.to_string())?;
        let server = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let port = server.local_addr().map_err(|e| e.to_string())?.port();
        let args = format!(
            "--probe \"{}\" \"{}\" \"{}\" {port}",
            folder.join("kernel").display(),
            secret.display(),
            projects.display(),
        );
        Ok::<_, String>((args, server))
    };
    let (args, _server) = match run() {
        Ok(prepared) => prepared,
        Err(e) => return Some(Err(e)),
    };
    Some(machine.run_isolated(folder, &args)?.and_then(|code| {
        if code == 1 << 7 {
            Ok(())
        } else {
            Err(format!("code {code:#010b}, expected 0b10000000"))
        }
    }))
}

async fn expect(link: &Link, command: &str, wanted: &str) -> Step<()> {
    let output = run(link, command).await?;
    if output.trim() == wanted {
        Ok(())
    } else {
        Err(format!("`{command}` returned {output:?}, not {wanted:?}"))
    }
}

async fn run(link: &Link, command: &str) -> Step<String> {
    let Output {
        stdout,
        stderr,
        exit_code,
    } = tokio::time::timeout(LIMIT, link.run(command))
        .await
        .map_err(|_| format!("`{command}` hangs"))??;
    if exit_code == Some(0) {
        Ok(String::from_utf8_lossy(&stdout).into_owned())
    } else {
        let stderr = String::from_utf8_lossy(&stderr);
        Err(format!("`{command}` ended with {exit_code:?}: {stderr}"))
    }
}

/// Compares the clocks of both sides. A wrong one breaks every time limit
/// in Linux and can keep it busy with its own timers.
async fn clock(report: &mut Report, link: &Link) -> Step<()> {
    let about = "cat /sys/devices/system/clocksource/clocksource0/current_clocksource; nproc; dmesg | grep -iE 'tsc|clocksource|lockup|stall' | tail -n 15";
    for line in run(link, about).await?.lines() {
        report.say(format!("      {line}"));
    }
    let read = async || {
        let text = run(link, "cut -d' ' -f1 /proc/uptime").await?;
        let uptime: f64 = text.trim().parse().map_err(|_| "no uptime")?;
        Step::Ok((Instant::now(), uptime))
    };
    // The first command is slower, its answer would be late.
    read().await?;
    let (started, uptime) = read().await?;
    tokio::time::sleep(Duration::from_secs(10)).await;
    let (ended, uptime_end) = read().await?;
    let speed = (uptime_end - uptime) / (ended - started).as_secs_f64();
    if (0.95..1.05).contains(&speed) {
        Ok(())
    } else {
        Err(format!("{speed:.3} times the speed of the real one"))
    }
}

/// Starts Linux with every setting and measures the same few things.
async fn compare(report: &mut Report, folder: &Path) -> Step<()> {
    let started = Instant::now();
    for _ in 0..100_000 {
        std::hint::black_box(Instant::now());
    }
    let look = started.elapsed().as_secs_f64() * 10.0;
    let available = std::thread::available_parallelism().map_or(0, |n| n.get());
    report.say(format!(
        "      one look at the clock here: {look:.2} us; {available} processors"
    ));
    if look > 1.0 {
        // QEMU looks at it all the time, so nothing below is worth much.
        report.say("      SLOW CLOCK: a virtual Windows without hypervclock?".to_owned());
    }
    // Twice, to see how much the numbers differ by chance.
    for processors in [1, 2, 4, 1, 2, 4] {
        let tuning = Tuning {
            processors,
            ..Tuning::default()
        };
        report.say(format!("{processors} processors for Linux"));
        let (data, projects) = fresh(folder)?;
        let keys = Keys::generate()?;
        let started = Instant::now();
        let one = async {
            let machine =
                Machine::start_with(folder, &data, &keys, 512, Some(START), tuning).await?;
            let control = machine
                .connect(1, &keys, "root", Some(Duration::from_secs(60)))
                .await
                .map_err(|e| format!("{e}; emulator says: {}", machine.messages()))?;
            Ok((machine, control))
        };
        let one = one.await;
        let Some((machine, control)) = report.check("Linux is ready", started, one) else {
            continue;
        };
        let started = Instant::now();
        let result = async {
            run(&control, "/usr/lib/buddy/project-start 2 p1").await?;
            vm_speed::quick(&machine, &keys, &control, (2, "p1"), &projects, |line| {
                report.say(format!("      {line}"));
            })
            .await
        };
        let result = result.await;
        report.check("measured", started, result);
        machine.kill();
    }
    Ok(())
}

/// Empty folders for the data of Linux and for projects.
fn fresh(folder: &Path) -> Step<(PathBuf, PathBuf)> {
    let data = folder.join("prototype-data");
    // Outside of what the emulator may read.
    let projects = folder.parent().unwrap_or(folder).join("prototype-projects");
    for folder in [&data, &projects] {
        if folder.exists() {
            std::fs::remove_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        }
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    Ok((data, projects))
}

async fn refuses(link: &Link, command: &str) -> Step<()> {
    let output = tokio::time::timeout(LIMIT, link.run(command));
    let output = output.await.map_err(|_| format!("`{command}` hangs"))?;
    match output?.exit_code {
        Some(0) => Err(format!("`{command}` succeeded")),
        _ => Ok(()),
    }
}

async fn all(report: &mut Report, folder: &Path) -> Step<()> {
    let (data, projects) = fresh(folder)?;
    println!("      starting, 10 to 25 minutes in total; the program says when it ends");
    let keys = Keys::generate()?;
    let started = Instant::now();
    let machine = Machine::start(folder, &data, &keys, 512, Some(START)).await;
    let Some(mut machine) = report.check("emulator starts", started, machine) else {
        return Ok(());
    };
    let started = Instant::now();
    if std::env::var_os("BUDDY_SPEED_ONLY").is_none()
        && let Some(result) = isolation(&machine, folder, &projects)
    {
        report.check(
            "emulator cannot read files or reach the network",
            started,
            result,
        );
    }
    let outcome = inside(report, &mut machine, &keys, &projects).await;
    if let Err(e) = outcome {
        report.failed += 1;
        report.say(format!("STOP  {e}"));
        report.say(format!("emulator says: {}", machine.messages()));
    }
    let started = Instant::now();
    let stopped = machine.wait(Duration::from_secs(4)).await;
    report.check("Linux turns itself off within 4 s", started, stopped);
    machine.kill();

    // The second start: homes must survive, the keys are new.
    let keys = Keys::generate()?;
    let started = Instant::now();
    let again = async {
        let machine = Machine::start(folder, &data, &keys, 512, Some(START)).await?;
        let control = machine.connect(1, &keys, "root", Some(START)).await?;
        expect(&control, "cat /home/p1/kept", "kept").await?;
        Ok(machine)
    };
    let again = again.await;
    if let Some(machine) = report.check("home survives a restart", started, again) {
        machine.kill();
    }
    Ok(())
}

async fn inside(
    report: &mut Report,
    machine: &mut Machine,
    keys: &Keys,
    projects: &Path,
) -> Step<()> {
    let started = Instant::now();
    let control = machine.connect(1, keys, "root", Some(START)).await;
    let mut control = report
        .check("Linux is ready (control connection)", started, control)
        .ok_or("no control connection")?;
    report.say(format!("      memory: {}", machine.memory()));
    let started = Instant::now();
    let clock = clock(report, &control).await;
    report.check("clock of Linux runs at the right speed", started, clock);

    let started = Instant::now();
    let again = async {
        for _ in 0..5 {
            control.close().await?;
            control = machine.connect(1, keys, "root", Some(START)).await?;
            expect(&control, "id -u", "0").await?;
        }
        Ok(control)
    };
    let again = again.await;
    let control = report
        .check("5 reconnections on one port", started, again)
        .ok_or("control connection lost")?;

    let started = Instant::now();
    let wrong = Keys::generate()?;
    let refused = match machine
        .connect(7, &wrong, "root", Some(Duration::from_secs(3)))
        .await
    {
        Ok(_) => Err("a port without a server answered".to_owned()),
        Err(_) => Ok(()),
    };
    report.check("port without a server does not answer", started, refused);

    let mut links = Vec::new();
    for i in 1..=PROJECTS {
        let started = Instant::now();
        let project = async {
            let port = i + 1;
            run(
                &control,
                &format!("/usr/lib/buddy/project-start {port} p{i}"),
            )
            .await?;
            let link = machine
                .connect(port, keys, &format!("p{i}"), Some(START))
                .await?;
            expect(&link, "id -un", &format!("p{i}")).await?;
            expect(&link, "ls /sys/class/net | xargs", "lo")
                .await
                .or(expect(&link, "ip -o link | wc -l", "1").await)?;
            refuses(&link, &format!("ls /home/p{}", i % PROJECTS + 1)).await?;
            refuses(&link, "cat /run/buddy/host_key").await?;
            Ok(link)
        };
        let project = project.await;
        links.extend(report.check(&format!("project {i}"), started, project));
    }
    report.say(format!("      memory: {}", machine.memory()));
    // The last project has its port measured.
    let last = links.pop().ok_or("no project")?;
    last.close().await?;
    let user = format!("p{PROJECTS}");
    let measured = vm_speed::measure(
        machine,
        keys,
        &control,
        (PROJECTS + 1, &user),
        projects,
        |line| report.say(format!("SPEED {line}")),
    );
    if let Err(e) = measured.await {
        report.failed += 1;
        report.say(format!("FAIL  speed: {e}"));
    }
    if std::env::var_os("BUDDY_SPEED_ONLY").is_some() {
        return Ok(());
    }
    let [first, ..] = links.as_slice() else {
        return Err("no project works".into());
    };

    let started = Instant::now();
    let repeated = async {
        for i in 0..500 {
            let one = tokio::time::timeout(Duration::from_secs(5), first.run("true"));
            one.await.map_err(|_| format!("command {i} hangs"))??;
        }
        Ok(())
    };
    let repeated = repeated.await;
    report.check("500 commands one after another", started, repeated);

    let started = Instant::now();
    let many = async {
        let mut waiting = Vec::new();
        for link in &links {
            for n in 0..4 {
                waiting.push(async move {
                    let output = link
                        .run(&format!("echo {n}; echo e{n} >&2; exit {n}"))
                        .await?;
                    let wanted = Output {
                        stdout: format!("{n}\n").into_bytes(),
                        stderr: format!("e{n}\n").into_bytes(),
                        exit_code: Some(n),
                    };
                    (output == wanted)
                        .then_some(())
                        .ok_or_else(|| format!("mixed output {output:?}"))
                });
            }
        }
        for result in join_all(waiting).await {
            result?;
        }
        Ok(())
    };
    let many = many.await;
    report.check("20 commands at once in 5 projects", started, many);

    let started = Instant::now();
    let size = 50 << 20;
    let speed = first.run(&format!("head -c {size} /dev/zero")).await;
    let speed = speed.and_then(|o| {
        (o.stdout.len() == size)
            .then_some(())
            .ok_or_else(|| format!("{} bytes", o.stdout.len()))
    });
    report.check("50 MB of output", started, speed);

    run(first, "echo kept > ~/kept").await?;
    let failed = report.failed;
    files(report, first, projects).await;
    if report.failed > failed {
        let state = "ps -o pid,stat,wchan,time,args; tail -n 5 /run/buddy/*.log; dmesg | tail -n 5";
        let state = run(&control, state).await;
        report.say(state.unwrap_or_else(|e| e));
    }
    report.say(format!("      memory: {}", machine.memory()));
    run(&control, "sync").await?;
    // The answer may be lost with the connection.
    let _ = control.run("kill -TERM 1").await;
    Ok(())
}

/// The folder of a project in Linux.
async fn files(report: &mut Report, link: &Link, projects: &Path) {
    let folder = projects.join("web");
    let started = Instant::now();
    let mounted = async {
        std::fs::create_dir(&folder).map_err(|e| e.to_string())?;
        std::fs::write(folder.join("from-windows.txt"), "hello").map_err(|e| e.to_string())?;
        std::fs::create_dir(folder.join(".vscode")).map_err(|e| e.to_string())?;
        // The app founds the repository: its configuration is protected.
        let git = folder.join(".git");
        std::fs::create_dir_all(git.join("objects")).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(git.join("refs/heads")).map_err(|e| e.to_string())?;
        std::fs::write(git.join("HEAD"), "ref: refs/heads/main\n").map_err(|e| e.to_string())?;
        let config = "[core]\n\trepositoryformatversion = 0\n\tbare = false\n\tfilemode = false\n\tsymlinks = false\n";
        std::fs::write(git.join("config"), config).map_err(|e| e.to_string())?;
        let fs = Arc::new(ProjectFs::open(&folder).map_err(|e| e.to_string())?);
        let stream = link.stream(vm_process::MOUNT).await?;
        tokio::spawn(sftp::serve(stream, fs, Arc::default()));
        for _ in 0..100 {
            if run(link, "mountpoint -q ~/project").await.is_ok() {
                return expect(link, "cat ~/project/from-windows.txt", "hello").await;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Err("the folder was not mounted".to_owned())
    };
    let mounted = mounted.await;
    if report
        .check("folder of the project is mounted", started, mounted)
        .is_none()
    {
        return;
    }

    let started = Instant::now();
    let rules = async {
        run(link, "cd ~/project && echo data > a && mv a b && chmod +x b && ./b 2>/dev/null; test -s ~/project/b").await?;
        let content = std::fs::read_to_string(folder.join("b")).map_err(|e| e.to_string())?;
        if content != "data\n" {
            return Err(format!("Windows sees {content:?}"));
        }
        for command in [
            "ln -s b ~/project/link",
            "ln ~/project/b ~/project/hard",
            "echo x > ~/project/.vscode/tasks.json",
            "echo x > ~/project/B",
            "echo x > ~/project/a:b",
        ] {
            refuses(link, command).await?;
        }
        run(link, "ln -s project ~/link").await?;
        Ok(())
    };
    let rules = rules.await;
    report.check("writes, links, protected files", started, rules);

    for (name, command) in [
        (
            "git commit",
            "cd ~/project && git add b && git -c user.name=a -c user.email=a@b commit -qm first && git status --short",
        ),
        ("uv venv in the home", "uv venv -q ~/venv && ~/venv/bin/python -c 'print(1)'"),
        (
            "Python package built and installed",
            "cd ~/tmp && python3 -c 'import zipfile as z
w = z.ZipFile(\"demo-1.0-py3-none-any.whl\", \"w\")
w.writestr(\"demo.py\", \"x = 5\")
w.writestr(\"demo-1.0.dist-info/METADATA\", \"Metadata-Version: 2.1\\nName: demo\\nVersion: 1.0\\n\")
w.writestr(\"demo-1.0.dist-info/WHEEL\", \"Wheel-Version: 1.0\\nRoot-Is-Purelib: true\\nTag: py3-none-any\\n\")
w.writestr(\"demo-1.0.dist-info/RECORD\", \"\")
w.close()' && uv pip install -q --offline --python ~/venv/bin/python ./demo-1.0-py3-none-any.whl && ~/venv/bin/python -c 'import demo; print(demo.x)'",
        ),
        (
            "100 files written from Linux",
            "cd ~/project && python3 -c 'import os
os.mkdir(\"e\")
for j in range(100): open(f\"e/f{j}\", \"w\").write(\"x\" * 500)'",
        ),
        (
            "5000 files written from Linux",
            "cd ~/project && python3 -c 'import os
for i in range(50):
    os.mkdir(f\"d{i}\")
    for j in range(100): open(f\"d{i}/f{j}\", \"w\").write(\"x\" * 500)'",
        ),
        ("5000 files listed", "cd ~/project && test $(find . -name 'f*' -path './d*' | wc -l) = 5000"),
        ("5000 files searched", "cd ~/project && rg -c x d0 | wc -l"),
        ("git add of 5000 files", "cd ~/project && git add -A"),
        ("git status with 5000 files", "cd ~/project && git status --short | wc -l"),
    ] {
        let started = Instant::now();
        let result = run(link, command).await;
        report.check(name, started, result);
    }

    let started = Instant::now();
    let count = std::fs::read_dir(folder.join("d0")).map_or(0, Iterator::count) * 50;
    let seen = async {
        if count != FILES {
            return Err(format!("{count} files in Windows"));
        }
        std::fs::write(folder.join("new.txt"), "new").map_err(|e| e.to_string())?;
        for _ in 0..20 {
            if run(link, "cat ~/project/new.txt").await.is_ok() {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Err("not visible within 2 s".into())
    };
    let seen = seen.await;
    report.check("new file from Windows is visible", started, seen);
}

/// Runs the futures together on this task.
async fn join_all<T>(futures: Vec<impl Future<Output = T>>) -> Vec<T> {
    let mut futures: Vec<_> = futures.into_iter().map(Box::pin).collect();
    let mut results: Vec<Option<T>> = futures.iter().map(|_| None).collect();
    std::future::poll_fn(|context| {
        let mut ready = true;
        for (future, result) in futures.iter_mut().zip(&mut results) {
            if result.is_none() {
                match future.as_mut().poll(context) {
                    std::task::Poll::Ready(value) => *result = Some(value),
                    std::task::Poll::Pending => ready = false,
                }
            }
        }
        if ready {
            std::task::Poll::Ready(())
        } else {
            std::task::Poll::Pending
        }
    })
    .await;
    results.into_iter().flatten().collect()
}
