//! Measurement for the prototype: many small files in the project folder,
//! with different ways of connecting it to Linux. Not used by the app.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use russh::cipher::{self, Name};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::project_fs::ProjectFs;
use crate::sftp::{self, Stats};
use crate::vm_link::{CIPHERS, Keys, Link};
use crate::vm_process::{MOUNT, Machine};

const START: Duration = Duration::from_secs(60);
/// The longest time of one command.
const LIMIT: Duration = Duration::from_secs(300);
const FILES: u32 = 500;
/// From here on ports are not served in Linux, so a program can be connected
/// to them directly.
const FREE_PORT: u8 = 20;
const ECHO_PORT: u8 = 19;

const STEPS: [(&str, &str); 6] = [
    (
        "write",
        "python3 -c 'import os
for i in range(10):
    os.mkdir(f\"d{i}\")
    for j in range(50): open(f\"d{i}/f{j}\", \"w\").write(f\"{i} {j}\" * 100)'",
    ),
    (
        "write by 4 at once",
        "for p in 1 2 3 4; do python3 -c 'import os, sys
p = sys.argv[1]
os.mkdir(f\"p{p}\")
for j in range(125): open(f\"p{p}/f{j}\", \"w\").write(f\"{p} {j}\" * 100)' $p & done; wait",
    ),
    ("read", "cat d*/f* | wc -c"),
    ("git add", "git add d0 d1 d2 d3 d4 d5 d6 d7 d8 d9"),
    ("git status", "git status --short | wc -l"),
    ("delete", "rm -r d*"),
];

/// One way of connecting the folder.
enum Way {
    /// The app's way with the given cipher.
    Ssh(&'static [Name]),
    /// `sshfs` reads the port itself, without SSH.
    Direct,
}

async fn run(link: &Link, command: &str) -> Result<String, String> {
    let output = tokio::time::timeout(LIMIT, link.run(command))
        .await
        .map_err(|_| format!("`{command}` hangs"))??;
    if output.exit_code == Some(0) {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("{:?}: {}", output.exit_code, stderr.trim()))
    }
}

/// Measures every way on the port of the project `user`, whose connection
/// must be closed. Lines go to `say` as they are ready.
pub async fn measure(
    machine: &Machine,
    keys: &Keys,
    control: &Link,
    (port, user): (u8, &str),
    projects: &Path,
    mut say: impl FnMut(String),
) -> Result<(), String> {
    let processors = std::thread::available_parallelism().map_or(0, |n| n.get());
    let given = run(control, "nproc").await?;
    say(format!(
        "processors: {processors}, Linux has {}",
        given.trim()
    ));

    // Without Linux: the disk of the computer, then also the rules of the app.
    let folder = projects.join("speed-disk");
    let started = Instant::now();
    write_here(&folder).map_err(|e| e.to_string())?;
    say(line("files in Windows, no rules", "write", started, None));
    let folder = projects.join("speed-rules");
    std::fs::create_dir(&folder).map_err(|e| e.to_string())?;
    let fs = ProjectFs::open(&folder).map_err(|e| e.to_string())?;
    let started = Instant::now();
    for i in 0..10 {
        fs.create_dir(&format!("d{i}")).map_err(|e| e.to_string())?;
        for j in 0..50 {
            let mode = crate::project_fs::WriteMode {
                create_new: true,
                ..Default::default()
            };
            fs.open_write(&format!("d{i}/f{j}"), mode)
                .map_err(|e| e.to_string())?;
        }
    }
    say(line(
        "files in Windows, rules of the app",
        "write",
        started,
        None,
    ));

    let link = machine.connect(port, keys, user, Some(START)).await?;
    let stream = link.stream("exec cat").await?;
    say(ping("one message through SSH", stream).await?);
    let free = port_file(ECHO_PORT);
    run(
        control,
        &format!("setsid sh -c 'exec cat <>{free} >&0' >/dev/null 2>&1 & sleep 0.5"),
    )
    .await?;
    say(ping("one message without SSH", machine.port(ECHO_PORT)?).await?);
    let home = "cd ~/tmp && rm -rf speed && mkdir speed && cd speed && git init -q && ";
    for (name, command) in STEPS {
        let prefix = if name == "write" {
            home
        } else {
            "cd ~/tmp/speed && "
        };
        let started = Instant::now();
        run(&link, &format!("{prefix}{command}")).await?;
        say(line("disk of Linux", name, started, None));
    }
    link.close().await?;

    let ways = [
        ("app", Way::Ssh(CIPHERS)),
        ("app, AES", Way::Ssh(&[cipher::AES_256_GCM])),
        ("app, files without SSH", Way::Direct),
    ];
    for (number, (name, way)) in ways.into_iter().enumerate() {
        // A used port keeps the remainder of its connection.
        let free_port = FREE_PORT + number as u8;
        let folder = projects.join(format!("speed-{number}"));
        std::fs::create_dir(&folder).map_err(|e| e.to_string())?;
        let fs = Arc::new(ProjectFs::open(&folder).map_err(|e| e.to_string())?);
        fs.init_git().map_err(|e| e.to_string())?;
        let stats = Arc::new(Stats::default());
        let ciphers = match &way {
            Way::Ssh(ciphers) => ciphers,
            Way::Direct => CIPHERS,
        };
        let link = machine
            .connect_with(port, keys, user, Some(START), ciphers)
            .await?;
        match &way {
            Way::Ssh(_) => serve(link.stream(MOUNT).await?, fs, stats.clone()),
            Way::Direct => {
                serve(machine.port(free_port)?, fs, stats.clone());
                let command = direct(user, port, free_port);
                run(control, &command).await?;
            }
        }
        if let Err(e) = one(&link, name, &stats, &mut say).await {
            let log = run(control, "cat /run/boxmybot/direct.log").await;
            say(format!("{name}: {e}; {}", log.unwrap_or_default()));
        }
        let unmount = "cd / && umount -l ~/project || fusermount3 -uz ~/project";
        match way {
            Way::Ssh(..) => run(&link, unmount).await?,
            Way::Direct => {
                run(
                    control,
                    &format!("{} umount -l /home/{user}/project", inside(port)),
                )
                .await?
            }
        };
        link.close().await?;
    }
    Ok(())
}

/// The few numbers that tell one setting of the emulator from another.
pub async fn quick(
    machine: &Machine,
    keys: &Keys,
    control: &Link,
    (port, user): (u8, &str),
    folder: &Path,
    mut say: impl FnMut(String),
) -> Result<(), String> {
    let link = machine.connect(port, keys, user, Some(START)).await?;
    let stream = link.stream("exec cat").await?;
    say(ping("one message through SSH", stream).await?);
    run(
        control,
        &format!(
            "setsid sh -c 'exec cat <>{} >&0' >/dev/null 2>&1 & sleep 0.5",
            port_file(ECHO_PORT)
        ),
    )
    .await?;
    say(ping("one message without SSH", machine.port(ECHO_PORT)?).await?);
    let read = "python3 -c 'import time
a = time.perf_counter()
for _ in range(20000): time.monotonic()
print(round((time.perf_counter() - a) * 50, 2))'";
    let read = run(&link, read).await?;
    say(format!(
        "one look at the clock in Linux: {} us",
        read.trim()
    ));
    let started = Instant::now();
    for _ in 0..200 {
        run(&link, "true").await?;
    }
    let each = started.elapsed().as_secs_f64() * 5.0;
    say(format!("one command: {each:.1} ms"));
    let fs = Arc::new(ProjectFs::open(folder).map_err(|e| e.to_string())?);
    let stats = Arc::new(Stats::default());
    serve(link.stream(MOUNT).await?, fs, stats.clone());
    mounted(&link).await?;
    stats.take();
    let (name, command) = STEPS[0];
    let started = Instant::now();
    run(&link, &format!("cd ~/project && {command}")).await?;
    say(line("app", name, started, Some(&stats)));
    Ok(())
}

fn serve(
    stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
    fs: Arc<ProjectFs>,
    stats: Arc<Stats>,
) {
    tokio::spawn(sftp::serve(stream, fs, stats));
}

const PINGS: u32 = 200;

/// The shortest way there and back, one byte at a time.
async fn ping(
    name: &str,
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
) -> Result<String, String> {
    let mut times = Vec::new();
    let all = async {
        for _ in 0..PINGS {
            let started = Instant::now();
            stream.write_all(b"x").await?;
            stream.flush().await?;
            stream.read_u8().await?;
            times.push(started.elapsed().as_secs_f64() * 1000.0);
        }
        std::io::Result::Ok(())
    };
    let all = tokio::time::timeout(Duration::from_secs(30), all).await;
    all.map_err(|_| format!("{name}: no answer"))?
        .map_err(|e| format!("{name}: {e}"))?;
    times.sort_by(f64::total_cmp);
    let at = |part: usize| times[(times.len() - 1) * part / 100];
    Ok(format!(
        "{name:<35} half {:.2} ms, 10 % {:.2} ms, 90 % {:.2} ms",
        at(50),
        at(10),
        at(90)
    ))
}

/// Shell expression with the device of a port.
fn port_file(port: u8) -> String {
    format!("/dev/vport$(echo /sys/class/virtio-ports/vport*p{port} | sed 's/.*vport//')")
}

/// Runs a program where the project sees its mounts.
fn inside(port: u8) -> String {
    format!("nsenter -t $(pgrep -f 'serve-port {port} ' | head -n 1) -m")
}

/// `sshfs` started by the control connection for the user of the project.
fn direct(user: &str, port: u8, free_port: u8) -> String {
    let options = MOUNT
        .split_once("-o ")
        .map_or("", |(_, options)| options)
        .replace("$(id -u)", &format!("$(id -u {user})"))
        .replace("$(id -g)", &format!("$(id -g {user})"));
    format!(
        "exec 3<>{} </dev/null; \
         setsid {} sshfs -f :/ /home/{user}/project -o allow_other,{options} <&3 >&3 2>/run/boxmybot/direct.log &",
        port_file(free_port),
        inside(port)
    )
}

async fn mounted(link: &Link) -> Result<(), String> {
    let started = Instant::now();
    while run(link, "mountpoint -q ~/project").await.is_err() {
        if started.elapsed() > Duration::from_secs(15) {
            return Err("the folder was not mounted".to_owned());
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Ok(())
}

async fn one(
    link: &Link,
    way: &str,
    stats: &Stats,
    say: &mut impl FnMut(String),
) -> Result<(), String> {
    mounted(link).await?;
    stats.take();
    for (name, command) in STEPS {
        let started = Instant::now();
        run(link, &format!("cd ~/project && {command}")).await?;
        say(line(way, name, started, Some(stats)));
    }
    Ok(())
}

fn write_here(folder: &Path) -> std::io::Result<()> {
    for i in 0..10 {
        let folder = folder.join(format!("d{i}"));
        std::fs::create_dir_all(&folder)?;
        for j in 0..50 {
            std::fs::write(folder.join(format!("f{j}")), format!("{i} {j}").repeat(100))?;
        }
    }
    Ok(())
}

/// `way | step | seconds | ms per file | messages per file | ms of the app`
fn line(way: &str, step: &str, started: Instant, stats: Option<&Stats>) -> String {
    let took = started.elapsed();
    let per_file = |time: Duration| time.as_secs_f64() * 1000.0 / f64::from(FILES);
    let mut text = format!(
        "{way:<35} {step:<19} {:6.1} s {:6.2} ms/file",
        took.as_secs_f64(),
        per_file(took)
    );
    if let Some(stats) = stats {
        let stats = stats.take();
        let count: u32 = stats.values().map(|(n, _)| n).sum();
        let time: Duration = stats.values().map(|(_, t)| *t).sum();
        text += &format!(
            "  {:5.1} messages, app {:5.2} ms;",
            f64::from(count) / f64::from(FILES),
            per_file(time)
        );
        for (kind, (count, time)) in stats {
            if count >= FILES / 10 {
                text += &format!(
                    " {kind} {count}×{:.2}",
                    time.as_secs_f64() * 1000.0 / f64::from(count)
                );
            }
        }
    }
    text
}
