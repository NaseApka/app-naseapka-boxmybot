//! The emulator process: command line, isolation and serial ports (spec
//! features/sandbox/linux.md §Emulátor, runtime.md). On Windows it runs in
//! an AppContainer without capabilities inside a job; there is no other way
//! to start it. On Linux it restricts itself, see `vm_isolation`.

use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use crate::store::random_u64;
use crate::vm_link::{CIPHERS, Keys, Link};

/// Ports of one virtio-serial device. QEMU keeps number 0 for a console, so
/// the control port is 1.
pub const LAST_PORT: u8 = 31;

/// An emulator that opened one port and not the next one for this long never
/// will (see `connect` on Windows), so it is started again.
const STALL: Duration = Duration::from_secs(10);
const ATTEMPTS: u32 = 3;

const KEY_FILES: [&str; 2] = ["host_key", "client_key"];

/// Mounts the project folder over the standard input and output of SSH.
pub const MOUNT: &str = "exec sshfs -f :/ project -o passive,idmap=none,default_permissions,uid=$(id -u),gid=$(id -g),dcache_timeout=1,attr_timeout=1,entry_timeout=1,negative_timeout=0,max_conns=1";

/// Files of the emulator in the installation.
struct Files {
    emulator: PathBuf,
    firmware: PathBuf,
    kernel: PathBuf,
    initramfs: PathBuf,
    image: PathBuf,
    empty_data: PathBuf,
    /// Without it (an older image) Linux runs without swap.
    empty_swap: PathBuf,
}

impl Files {
    fn new(folder: &Path) -> Self {
        let qemu = folder.join("qemu");
        Self {
            emulator: qemu.join(if cfg!(windows) {
                "qemu-system-x86_64.exe"
            } else {
                "qemu-system-x86_64"
            }),
            firmware: qemu.join("share"),
            kernel: folder.join("kernel"),
            initramfs: folder.join("initramfs"),
            image: folder.join("linux.img"),
            empty_data: folder.join("empty-data.qcow2"),
            empty_swap: folder.join("empty-swap.qcow2"),
        }
    }
}

/// The swap disk in the data of Linux; deleted after Linux ends and at
/// the start of the core (`sandbox/R12`).
pub const SWAP: &str = "swap.qcow2";

/// Deletes the swap disk; nothing when there is none.
pub fn remove_swap(data: &Path) {
    let swap = data.join(SWAP);
    if let Err(e) = std::fs::remove_file(&swap)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        crate::logbook::warning(
            crate::logbook::Component::Linux,
            "swap_not_deleted",
            "linux/swap_removal",
        )
        .detail(&e)
        .log();
    }
}

/// `C:\disk` as `\\?\C:\disk`. From a path with a drive letter QEMU asks for the
/// sector size of the whole drive, which an AppContainer may not read, and
/// fails; without the letter it uses 512 bytes.
fn without_drive(path: &str) -> String {
    if path.as_bytes().get(1) == Some(&b':') {
        format!(r"\\?\{}", path.replace('/', r"\"))
    } else {
        path.to_owned()
    }
}

/// Settings the prototype compares.
#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    pub processors: usize,
    /// Linux sees the counter of cycles of the processor. It comes straight
    /// from the host; in a virtual Windows it ran several times faster than
    /// the timers and Linux hung or did not start. Without it Linux uses the
    /// emulated clock.
    pub cycle_counter: bool,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            processors: processors(),
            cycle_counter: false,
        }
    }
}

/// Arguments of QEMU. No network card, shared folder, USB, sound or screen.
fn arguments(
    files: &Files,
    data: &Path,
    memory_mb: u32,
    tuning: Tuning,
    chardev: impl Fn(u8) -> String,
) -> Vec<String> {
    #[cfg(target_os = "linux")]
    let kvm = crate::vm_isolation::kvm_available();
    #[cfg(not(target_os = "linux"))]
    let kvm = false;
    // A comma in a value is doubled.
    let path = |p: &Path| p.display().to_string().replace(',', ",,");
    let disk = |p: &Path| path(Path::new(&without_drive(&p.display().to_string())));
    let mut args: Vec<String> = [
        "-nodefaults",
        "-no-user-config",
        "-display",
        "none",
        "-nic",
        "none",
        "-no-reboot",
        "-M",
        "q35,usb=off",
        "-cpu",
        // The counter of KVM is reliable.
        if tuning.cycle_counter || kvm {
            "max"
        } else {
            "max,tsc=off"
        },
        "-append",
        // The check of the timer measures the speed of the host and panics.
        "console=ttyS0 quiet panic=-1 no_timer_check",
        "-device",
        "virtio-rng-pci",
        "-device",
        "virtio-serial-pci,max_ports=32",
    ]
    .map(str::to_owned)
    .into();
    let mut add = |name: &str, value: String| args.extend([name.to_owned(), value]);
    if kvm {
        add("-accel", "kvm".into());
    }
    add("-accel", "tcg,thread=multi".into());
    add("-L", files.firmware.display().to_string());
    add("-m", memory_mb.to_string());
    add("-smp", tuning.processors.to_string());
    add("-kernel", files.kernel.display().to_string());
    add("-initrd", files.initramfs.display().to_string());
    add(
        "-drive",
        format!(
            "file={},if=virtio,format=raw,readonly=on",
            disk(&files.image)
        ),
    );
    add(
        "-drive",
        format!(
            "file={},if=virtio,format=qcow2,discard=unmap",
            disk(&data.join("data.qcow2"))
        ),
    );
    let swap = data.join(SWAP);
    if swap.exists() {
        add(
            "-drive",
            format!("file={},if=virtio,format=qcow2,discard=unmap", disk(&swap)),
        );
    }
    for name in ["host_key", "client_key"] {
        let file = path(&data.join(name));
        add("-fw_cfg", format!("name=opt/boxmybot/{name},file={file}"));
    }
    add("-serial", "stdio".into());
    for port in 1..=LAST_PORT {
        add("-chardev", chardev(port));
        add(
            "-device",
            format!("virtserialport,chardev=port{port},nr={port}"),
        );
    }
    args
}

/// Half of the logical processors, 1 to 4.
fn processors() -> usize {
    std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, 4))
}

#[cfg(unix)]
type RawPort = tokio::net::UnixStream;
#[cfg(windows)]
type RawPort = tokio::net::windows::named_pipe::NamedPipeClient;

/// A serial port stays connected for the whole life of the emulator; SSH
/// connections take turns on it.
#[derive(Clone)]
struct Port(Arc<Mutex<RawPort>>);

impl Port {
    fn with<T>(&self, use_it: impl FnOnce(Pin<&mut RawPort>) -> T) -> T {
        use_it(Pin::new(&mut *self.0.lock().expect("port lock")))
    }
}

impl AsyncRead for Port {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        self.with(|port| port.poll_read(cx, buf))
    }
}

impl AsyncWrite for Port {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        self.with(|port| port.poll_write(cx, buf))
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        self.with(|port| port.poll_flush(cx))
    }

    /// The end of one SSH connection must not close the port.
    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

/// Why the ports are not open.
enum NoPort {
    /// The emulator runs, but does not go on to this port.
    Stalled(u8),
    Failed(u8, std::io::Error),
}

impl std::fmt::Display for NoPort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stalled(number) => write!(f, "port {number}: the emulator did not open it"),
            Self::Failed(number, e) => write!(f, "port {number}: {e}"),
        }
    }
}

/// Nothing is said about the first port: an antivirus may hold the start for
/// long. The others follow each other within milliseconds.
fn stalled(open: usize, since_last: Duration) -> bool {
    open > 0 && since_last > STALL
}

/// QEMU opens the ports one after another and waits for each client.
async fn open_ports(
    process: &mut system::Process,
    data: &Path,
    id: &str,
    late: impl Fn() -> bool,
) -> Result<Vec<Port>, NoPort> {
    let mut ports = Vec::new();
    let mut last = Instant::now();
    while ports.len() < usize::from(LAST_PORT) {
        let number = ports.len() as u8 + 1;
        match process.connect(data, id, number).await {
            Ok(port) => {
                ports.push(Port(Arc::new(Mutex::new(port))));
                last = Instant::now();
            }
            Err(e) if process.ended() || late() => return Err(NoPort::Failed(number, e)),
            Err(_) if stalled(ports.len(), last.elapsed()) => return Err(NoPort::Stalled(number)),
            Err(_) => tokio::time::sleep(Duration::from_millis(20)).await,
        }
    }
    Ok(ports)
}

pub struct Machine {
    process: Mutex<system::Process>,
    ports: Vec<Port>,
    /// What the emulator and the console of Linux printed.
    messages: Arc<Mutex<String>>,
}

impl Machine {
    /// Starts the emulator; Linux is ready when port 1 answers. Without a
    /// `limit` waits as long as the emulator runs: the first start may be
    /// slow, an antivirus reads all the new files.
    pub async fn start(
        folder: &Path,
        data: &Path,
        keys: &Keys,
        memory_mb: u32,
        limit: Option<Duration>,
    ) -> Result<Self, String> {
        Self::start_with(folder, data, keys, memory_mb, limit, Tuning::default()).await
    }

    pub async fn start_with(
        folder: &Path,
        data: &Path,
        keys: &Keys,
        memory_mb: u32,
        limit: Option<Duration>,
        tuning: Tuning,
    ) -> Result<Self, String> {
        let files = Files::new(folder);
        let failed = |path: &Path, e: std::io::Error| format!("{}: {e}", path.display());
        let disk = data.join("data.qcow2");
        if !disk.exists() {
            std::fs::copy(&files.empty_data, &disk).map_err(|e| failed(&files.empty_data, e))?;
        }
        // A new swap at every start (`sandbox/R12`).
        remove_swap(data);
        if files.empty_swap.exists() {
            std::fs::copy(&files.empty_swap, data.join(SWAP))
                .map_err(|e| failed(&files.empty_swap, e))?;
        }
        for (name, text) in [
            ("host_key", keys.host_file()?),
            ("client_key", keys.client_file()?),
        ] {
            let path = data.join(name);
            std::fs::write(&path, text).map_err(|e| failed(&path, e))?;
        }
        let id = format!("{:016x}", random_u64().map_err(|e| e.to_string())?);
        let messages = Arc::new(Mutex::new(String::new()));
        let started = Instant::now();
        let mut attempt = 1;
        let (process, ports) = loop {
            let mut process = system::start(
                &files,
                folder,
                data,
                &id,
                memory_mb,
                tuning,
                messages.clone(),
            )?;
            let late = || limit.is_some_and(|limit| started.elapsed() > limit);
            match open_ports(&mut process, data, &id, late).await {
                Ok(ports) => {
                    process.check_isolation()?;
                    break (process, ports);
                }
                Err(NoPort::Stalled(number)) if attempt < ATTEMPTS && !late() => {
                    crate::logbook::warning(
                        crate::logbook::Component::Linux,
                        "emulator_started_again",
                        "linux/port_stalled",
                    )
                    .number("port_number", number as u64)
                    .log();
                    process.kill();
                    attempt += 1;
                }
                Err(e) => {
                    let said = messages.lock().expect("messages lock").clone();
                    let state = process.diagnose(&files, data);
                    return Err(format!("{e}; emulator says: {said}; {state}"));
                }
            }
        };
        Ok(Self {
            process: Mutex::new(process),
            ports,
            messages,
        })
    }

    /// SSH on the port; `limit` includes the start of Linux.
    pub async fn connect(
        &self,
        port: u8,
        keys: &Keys,
        user: &str,
        limit: Option<Duration>,
    ) -> Result<Link, String> {
        self.connect_with(port, keys, user, limit, CIPHERS).await
    }

    pub async fn connect_with(
        &self,
        port: u8,
        keys: &Keys,
        user: &str,
        limit: Option<Duration>,
        ciphers: &'static [russh::cipher::Name],
    ) -> Result<Link, String> {
        let stream = self.port(port)?;
        let link = Link::open(stream, keys, user, ciphers);
        match limit {
            None => link.await,
            Some(limit) => tokio::time::timeout(limit, link)
                .await
                .map_err(|_| format!("port {port} does not answer"))?,
        }
    }

    /// Like [`Machine::connect`], with channels forwarded from Linux.
    pub async fn connect_forwarding(
        &self,
        port: u8,
        keys: &Keys,
        user: &str,
        limit: Duration,
    ) -> Result<(Link, crate::vm_link::Forwards), String> {
        let stream = self.port(port)?;
        let link = Link::open_forwarding(stream, keys, user, CIPHERS);
        tokio::time::timeout(limit, link)
            .await
            .map_err(|_| format!("port {port} does not answer"))?
    }

    /// The port itself, for a program in Linux that reads it directly.
    pub fn port(
        &self,
        port: u8,
    ) -> Result<impl AsyncRead + AsyncWrite + Unpin + Send + 'static, String> {
        let port = self.ports.get(usize::from(port) - 1);
        Ok(port.ok_or("no such port")?.clone())
    }

    pub fn messages(&self) -> String {
        self.messages.lock().expect("messages lock").clone()
    }

    fn process(&self) -> std::sync::MutexGuard<'_, system::Process> {
        self.process.lock().expect("process lock")
    }

    pub fn memory(&self) -> String {
        self.process().memory()
    }

    pub fn ended(&self) -> bool {
        self.process().ended()
    }

    /// Why Linux will never be ready: the emulator has ended or the init
    /// script reported an error.
    pub fn failure(&self) -> Option<String> {
        let messages = self.messages();
        if let Some(line) = messages.lines().find(|l| l.contains("BOXMYBOT-FAIL")) {
            return Some(format!("Linux did not start: {}", line.trim()));
        }
        self.ended().then(|| {
            let last: Vec<&str> = messages.trim().lines().rev().take(5).collect();
            let last: Vec<&str> = last.into_iter().rev().collect();
            format!("Linux ended while starting: {}", last.join(" | "))
        })
    }

    /// Removes the keys passed to Linux; it has read them by now.
    pub fn forget_keys(&self, data: &Path) {
        for name in KEY_FILES {
            if let Err(e) = std::fs::remove_file(data.join(name)) {
                crate::logbook::warning(
                    crate::logbook::Component::Linux,
                    "keys_not_deleted",
                    "linux/key_removal",
                )
                .detail(&e)
                .log();
            }
        }
    }

    /// Waits until the emulator ends by itself.
    pub async fn wait(&self, limit: Duration) -> Result<(), String> {
        let deadline = Instant::now() + limit;
        while !self.ended() {
            if Instant::now() > deadline {
                return Err(format!("still running after {} s", limit.as_secs()));
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        Ok(())
    }

    pub fn kill(&self) {
        self.process().kill();
    }

    /// Starts this program with `args` in the same isolation as the emulator
    /// and returns its exit code; `None` on Linux, which has no isolation.
    pub fn run_isolated(&self, folder: &Path, args: &str) -> Option<Result<u32, String>> {
        self.process().run_isolated(folder, args)
    }
}

/// Collects the output of the emulator, the last part of it.
fn collect(mut from: impl std::io::Read + Send + 'static, into: Arc<Mutex<String>>) {
    std::thread::spawn(move || {
        let mut buffer = [0; 4096];
        while let Ok(n @ 1..) = from.read(&mut buffer) {
            let mut text = into.lock().expect("messages lock");
            text.push_str(&String::from_utf8_lossy(&buffer[..n]));
            if text.len() > 64 << 10 {
                let half = text.ceil_char_boundary(text.len() / 2);
                text.drain(..half);
            }
        }
    });
}

/// The program that isolates the emulator: this app, in tests the built one.
#[cfg(unix)]
pub static LAUNCHER: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

#[cfg(unix)]
mod system {
    use std::process::{Child, Command, Stdio};

    use super::*;

    pub struct Process {
        child: Child,
        sockets: PathBuf,
        /// Dropped with this: lets the thread that started the emulator end.
        _alive: std::sync::mpsc::Sender<()>,
    }

    pub fn start(
        files: &Files,
        folder: &Path,
        data: &Path,
        id: &str,
        memory_mb: u32,
        tuning: Tuning,
        messages: Arc<Mutex<String>>,
    ) -> Result<Process, String> {
        let sockets = socket_folder(id)?;
        let args = arguments(files, data, memory_mb, tuning, |port| {
            format!(
                "socket,id=port{port},server=on,wait=on,path={}",
                sockets.join(port.to_string()).display()
            )
        });
        let mut command = isolated(folder, data, &sockets)?;
        command
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let (mut child, alive) = spawn(command)?;
        if let Some(out) = child.stdout.take() {
            collect(out, messages.clone());
        }
        if let Some(err) = child.stderr.take() {
            collect(err, messages);
        }
        Ok(Process {
            child,
            sockets,
            _alive: alive,
        })
    }

    /// Only for the user, in the cache (spec ubuntu.md §Emulátor).
    fn socket_folder(id: &str) -> Result<PathBuf, String> {
        use std::os::unix::fs::DirBuilderExt;
        let cache = crate::paths::ensure(crate::paths::Kind::Cache).map_err(|e| e.to_string())?;
        let folder = cache.join(format!("ports-{}", &id[..8]));
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&folder)
            .map_err(|e| format!("{}: {e}", folder.display()))?;
        Ok(folder)
    }

    #[cfg(target_os = "linux")]
    fn isolated(folder: &Path, data: &Path, sockets: &Path) -> Result<Command, String> {
        // The link leads to this program even after an update replaced it.
        let launcher = LAUNCHER
            .get()
            .map_or(Path::new("/proc/self/exe"), PathBuf::as_path);
        Ok(crate::vm_isolation::command(
            launcher, folder, data, sockets,
        ))
    }

    #[cfg(not(target_os = "linux"))]
    fn isolated(_: &Path, _: &Path, _: &Path) -> Result<Command, String> {
        Err("Linux does not run on this system yet".into())
    }

    /// The emulator ends with the thread that started it (`PR_SET_PDEATHSIG`),
    /// so it gets its own, which lives as long as the emulator.
    fn spawn(mut command: Command) -> Result<(Child, std::sync::mpsc::Sender<()>), String> {
        let (alive, until_dropped) = std::sync::mpsc::channel::<()>();
        let (tell, started) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tell.send(command.spawn().map_err(|e| format!("emulator: {e}")));
            let _ = until_dropped.recv();
        });
        let child = started.recv().map_err(|e| e.to_string())??;
        Ok((child, alive))
    }

    impl Process {
        pub async fn connect(&self, _: &Path, _: &str, port: u8) -> std::io::Result<RawPort> {
            RawPort::connect(self.sockets.join(port.to_string())).await
        }

        /// Before the first request; it ends when dropped.
        pub fn check_isolation(&self) -> Result<(), String> {
            #[cfg(target_os = "linux")]
            crate::vm_isolation::is_isolated(self.child.id())?;
            Ok(())
        }

        pub fn diagnose(&self, _: &Files, _: &Path) -> String {
            String::new()
        }

        pub fn ended(&mut self) -> bool {
            !matches!(self.child.try_wait(), Ok(None))
        }

        pub fn kill(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }

        pub fn memory(&self) -> String {
            let status = std::fs::read_to_string(format!("/proc/{}/status", self.child.id()));
            let status = status.unwrap_or_default();
            let line = status.lines().find(|l| l.starts_with("VmRSS"));
            line.unwrap_or("unknown").to_owned()
        }

        pub fn run_isolated(&self, _: &Path, _: &str) -> Option<Result<u32, String>> {
            None
        }
    }

    /// Runs `qemu-img` in `data` and returns what it prints.
    pub fn qemu_img(tool: &Path, _: &Path, data: &Path, args: &[&str]) -> Result<String, String> {
        #[cfg(target_os = "linux")]
        let mut command = {
            let qemu = tool.parent().ok_or("no folder of qemu-img")?;
            crate::vm_isolation::bundled(qemu, "qemu-img")
        };
        #[cfg(not(target_os = "linux"))]
        let mut command = Command::new(tool);
        let output = command
            .args(args)
            .current_dir(data)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("{}: {e}", tool.display()))?;
        if !output.status.success() {
            return Err(format!(
                "qemu-img {}: {}",
                args[0],
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    impl Drop for Process {
        fn drop(&mut self) {
            self.kill();
            let _ = std::fs::remove_dir_all(&self.sockets);
        }
    }
}

#[cfg(windows)]
pub use system::delete_profile;

/// Above this much free space in `data.qcow2` the file is rewritten after
/// Linux is off (spec sandbox/R13).
const COMPACT_ABOVE: u64 = 1 << 30;

/// Rewrites `data.qcow2` without the space Linux has freed, when it saves
/// more than 1 GB; returns how much it saved. A failure or an interruption
/// leaves the original file. Only when Linux is off.
pub fn compact(folder: &Path, data: &Path) -> Result<Option<u64>, String> {
    let files = Files::new(folder);
    let tool = files.emulator.with_file_name(if cfg!(windows) {
        "qemu-img.exe"
    } else {
        "qemu-img"
    });
    let disk = data.join("data.qcow2");
    if !tool.exists() || !disk.exists() {
        return Ok(None);
    }
    let size = std::fs::metadata(&disk).map_err(|e| e.to_string())?.len();
    if size <= COMPACT_ABOVE {
        // Cannot save that much; quitting does not wait for the tool.
        return Ok(None);
    }
    let measured = system::qemu_img(
        &tool,
        folder,
        data,
        &["measure", "--output=json", "-O", "qcow2", "data.qcow2"],
    )?;
    let required = serde_json::from_str::<serde_json::Value>(&measured)
        .ok()
        .and_then(|v| v["required"].as_u64())
        .ok_or_else(|| format!("qemu-img measure: {measured}"))?;
    if size.saturating_sub(required) <= COMPACT_ABOVE {
        return Ok(None);
    }
    let new = data.join("data.new.qcow2");
    let _ = std::fs::remove_file(&new);
    let converted = system::qemu_img(
        &tool,
        folder,
        data,
        &["convert", "-O", "qcow2", "data.qcow2", "data.new.qcow2"],
    );
    if let Err(e) = converted {
        let _ = std::fs::remove_file(&new);
        return Err(e);
    }
    let after = std::fs::metadata(&new).map_err(|e| e.to_string())?.len();
    std::fs::rename(&new, &disk).map_err(|e| e.to_string())?;
    Ok(Some(size.saturating_sub(after)))
}

#[cfg(windows)]
mod system {
    use std::ffi::OsString;

    use rappct::AppContainerProfile;
    use rappct::acl::{AccessMask, ResourcePath, grant_to_package};
    use tokio::net::windows::named_pipe::ClientOptions;

    use super::*;
    use crate::win32::isolated::{Isolated, Program};

    const PROFILE: &str = "cz.naseapka.boxmybot.vm";

    /// Windows needs the description: without it the profile is not created and
    /// the library silently goes on.
    fn profile() -> rappct::Result<AppContainerProfile> {
        AppContainerProfile::ensure(PROFILE, crate::DISPLAY_NAME, Some("Linux"))
    }

    /// The profile with its folder and rights; a missing one is not an error.
    pub fn delete_profile() -> Result<(), String> {
        let profile = profile().map_err(|e| format!("AppContainer: {}", text(e)))?;
        let deleted = profile.delete();
        deleted.map_err(|e| format!("AppContainer: {}", text(e)))
    }

    /// Runs `qemu-img` in `data`, isolated like the emulator: it reads the
    /// disk Linux wrote. Returns what it prints.
    pub fn qemu_img(
        tool: &Path,
        folder: &Path,
        data: &Path,
        args: &[&str],
    ) -> Result<String, String> {
        let profile = profile().map_err(|e| format!("AppContainer: {}", text(e)))?;
        let grant = |path: &Path, mask| {
            let path = ResourcePath::Directory(path.to_owned());
            grant_to_package(path, &profile.sid, mask).map_err(text)
        };
        grant(folder, AccessMask(AccessMask::FILE_GENERIC_READ.0 | 0x20))?;
        grant(data, AccessMask::GENERIC_ALL)?;
        let mut command = format!("\"{}\"", tool.display());
        for arg in args {
            command.push_str(&format!(" \"{arg}\""));
        }
        let container = profile.sid.as_string().to_owned();
        let (child, mut output) = Isolated::start(&Program {
            container: &container,
            exe: tool,
            command: &command,
            folder: data,
            variables: &environment(),
        })
        .map_err(|e| format!("qemu-img in AppContainer: {e}"))?;
        let reader = std::thread::spawn(move || {
            let mut text = Vec::new();
            let _ = std::io::Read::read_to_end(&mut output, &mut text);
            String::from_utf8_lossy(&text).into_owned()
        });
        // Converting a large disk takes minutes.
        let code = child
            .wait(Duration::from_secs(3600))?
            .ok_or_else(|| "qemu-img still runs after an hour".to_owned())?;
        drop(child);
        let text = reader.join().unwrap_or_default();
        if code != 0 {
            return Err(format!("qemu-img {}: {}", args[0], text.trim()));
        }
        Ok(text)
    }

    type Environment = Vec<(OsString, OsString)>;

    /// Only what Windows needs to start a program: the emulator has no reason
    /// to see the variables of the user, such as access keys.
    fn environment() -> Environment {
        // Sorted, as Windows expects.
        const NAMES: [&str; 11] = [
            "APPDATA",
            "ComSpec",
            "LOCALAPPDATA",
            "PATHEXT",
            "ProgramData",
            "SystemDrive",
            "SystemRoot",
            "TEMP",
            "TMP",
            "USERPROFILE",
            "windir",
        ];
        NAMES
            .iter()
            .filter_map(|name| Some((OsString::from(name), std::env::var_os(name)?)))
            .collect()
    }

    /// With the cause: the message of the library alone does not say what
    /// Windows answered.
    fn text(error: rappct::AcError) -> String {
        let mut text = error.to_string();
        let mut source = std::error::Error::source(&error);
        while let Some(cause) = source {
            text.push_str(&format!(": {cause}"));
            source = cause.source();
        }
        text
    }

    pub struct Process {
        /// Dropping it ends the emulator, also when the core crashes.
        running: Option<Isolated>,
        container: String,
    }

    pub fn start(
        files: &Files,
        folder: &Path,
        data: &Path,
        id: &str,
        memory_mb: u32,
        tuning: Tuning,
        messages: Arc<Mutex<String>>,
    ) -> Result<Process, String> {
        let profile = profile().map_err(|e| format!("AppContainer: {}", text(e)))?;
        // An update replaces the folder, so the rights are set every time.
        let grant = |path: &Path, mask| {
            let path = ResourcePath::Directory(path.to_owned());
            grant_to_package(path, &profile.sid, mask).map_err(text)
        };
        let read = AccessMask(AccessMask::FILE_GENERIC_READ.0 | 0x20); // and execute
        grant(folder, read)?;
        grant(data, AccessMask::GENERIC_ALL)?;
        let args = arguments(files, data, memory_mb, tuning, |port| {
            format!("pipe,id=port{port},path=LOCAL\\{id}-{port}")
        });
        let mut command = format!("\"{}\"", files.emulator.display());
        for arg in &args {
            // Paths and our own values contain no quotes.
            command.push_str(&format!(" \"{}\"", arg.trim_end_matches('\\')));
        }
        let container = profile.sid.as_string().to_owned();
        let (running, output) = Isolated::start(&Program {
            container: &container,
            exe: &files.emulator,
            command: &command,
            folder: data,
            variables: &environment(),
        })
        .map_err(|e| format!("emulator in AppContainer: {e}"))?;
        collect(output, messages);
        Ok(Process {
            running: Some(running),
            container,
        })
    }

    fn tasklist(pid: u32) -> Option<String> {
        let output = std::process::Command::new("tasklist")
            .args(["/NH", "/FO", "CSV", "/FI", &format!("PID eq {pid}")])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        text.contains(&format!("\"{pid}\"")).then_some(text)
    }

    impl Drop for Process {
        fn drop(&mut self) {
            self.kill();
        }
    }

    impl Process {
        /// Windows refuses to start it without the AppContainer.
        pub fn check_isolation(&self) -> Result<(), String> {
            Ok(())
        }

        pub async fn connect(&self, _: &Path, id: &str, port: u8) -> std::io::Result<RawPort> {
            // `LOCAL\` of an AppContainer is seen from outside under a longer
            // name, so the pipe is looked up by its random ending.
            let ending = format!("{id}-{port}");
            for pipe in std::fs::read_dir(r"\\.\pipe\")? {
                let name = pipe?.file_name();
                let name = name.to_string_lossy();
                if name.ends_with(&ending) {
                    // QEMU creates the pipe and only then starts to wait for
                    // a client. One that comes in between leaves it waiting
                    // forever, and the pipe does not tell the two states
                    // apart. After the last port nothing would show it.
                    let settle = if port == LAST_PORT { 500 } else { 30 };
                    tokio::time::sleep(Duration::from_millis(settle)).await;
                    return ClientOptions::new().open(format!(r"\\.\pipe\{name}"));
                }
            }
            Err(std::io::ErrorKind::NotFound.into())
        }

        /// What is known about an emulator that did not open its ports.
        pub fn diagnose(&self, files: &Files, data: &Path) -> String {
            let mut lines = Vec::new();
            let pid = self.running.as_ref().map_or(0, Isolated::pid);
            // The title of a window would be a message of Windows.
            for args in [["/V", "/FO", "LIST"], ["/M", "/FO", "LIST"]] {
                let output = std::process::Command::new("tasklist")
                    .args(args)
                    .args(["/FI", &format!("PID eq {pid}")])
                    .output();
                lines.push(match output {
                    Ok(output) => String::from_utf8_lossy(&output.stdout).trim().to_owned(),
                    Err(e) => e.to_string(),
                });
            }
            let own = std::fs::read_dir(r"\\.\pipe\").map(|pipes| {
                let names = pipes.flatten().map(|p| p.file_name());
                let names = names.map(|n| n.to_string_lossy().into_owned());
                names
                    .filter(|n| n.contains("AppContainer") || n.contains("LOCAL"))
                    .collect::<Vec<_>>()
            });
            lines.push(format!("pipes of containers: {own:?}"));
            let version = Isolated::start(&Program {
                container: &self.container,
                exe: &files.emulator,
                command: &format!("\"{}\" --version", files.emulator.display()),
                folder: data,
                variables: &environment(),
            });
            lines.push(match version {
                Ok((program, output)) => {
                    let printed = Arc::new(Mutex::new(String::new()));
                    collect(output, printed.clone());
                    let code = program.wait(Duration::from_secs(20));
                    std::thread::sleep(Duration::from_millis(200));
                    let printed = printed.lock().expect("messages lock");
                    format!("emulator --version: {code:x?}, {}", printed.trim())
                }
                Err(e) => format!("emulator --version: {e}"),
            });
            lines.join("\n")
        }

        pub fn ended(&mut self) -> bool {
            // An error means that the process cannot be watched any more.
            self.running
                .as_ref()
                .is_none_or(|p| !matches!(p.wait(Duration::ZERO), Ok(None)))
        }

        pub fn kill(&mut self) {
            if let Some(running) = self.running.take()
                && let Err(e) = running.end()
            {
                crate::logbook::warning(
                    crate::logbook::Component::Linux,
                    "emulator_not_ended",
                    "linux/emulator_end",
                )
                .detail(&e)
                .log();
            }
        }

        pub fn memory(&self) -> String {
            let pid = self.running.as_ref().map(Isolated::pid);
            pid.and_then(tasklist).unwrap_or_else(|| "unknown".into())
        }

        pub fn run_isolated(&self, folder: &Path, args: &str) -> Option<Result<u32, String>> {
            let run = || {
                let exe = std::env::current_exe().map_err(|e| e.to_string())?;
                // A copy in the folder the container may read.
                let copy = folder.join("probe.exe");
                std::fs::copy(&exe, &copy).map_err(|e| e.to_string())?;
                let (child, _output) = Isolated::start(&Program {
                    container: &self.container,
                    exe: &copy,
                    command: &format!("\"{}\" {args}", copy.display()),
                    folder,
                    variables: &environment(),
                })?;
                child
                    .wait(Duration::from_secs(60))?
                    .ok_or_else(|| "still running after 60 s".to_owned())
            };
            Some(run())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disk_path_does_not_start_with_a_drive_letter() {
        assert_eq!(without_drive(r"C:\a/linux.img"), r"\\?\C:\a\linux.img");
        assert_eq!(without_drive("/a/linux.img"), "/a/linux.img");
        assert_eq!(without_drive(r"\\?\C:\a"), r"\\?\C:\a");
    }

    #[test]
    fn only_a_stop_between_ports_starts_the_emulator_again() {
        let long = STALL * 2;
        assert!(stalled(1, long) && stalled(30, long));
        assert!(!stalled(0, long), "the first port may take long");
        assert!(!stalled(15, STALL / 2));
    }

    #[test]
    fn emulator_has_no_network_and_one_device_per_port() {
        let files = Files::new(Path::new("/app, data"));
        let args = arguments(&files, Path::new("/d"), 512, Tuning::default(), |p| {
            format!("null,id=port{p}")
        });
        let all = args.join(" ");
        assert!(all.contains("-nic none") && all.contains("-nodefaults"));
        for banned in ["netdev", "virtfs", "fsdev", "hostfwd", "usb-"] {
            assert!(!all.contains(banned), "{banned}");
        }
        assert!(all.contains("-cpu max,tsc=off"));
        assert_eq!(all.matches("virtserialport").count(), 31);
        assert!(!all.contains("nr=0"));
        assert!(all.contains("file=/app,, data/linux.img,"));
    }
}
