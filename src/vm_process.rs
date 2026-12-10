//! The emulator process: command line, isolation and serial ports (spec
//! features/sandbox/linux.md §Emulátor, runtime.md). On Windows it runs in
//! an AppContainer without capabilities inside a job; there is no other way
//! to start it. On Linux (development only) it runs as a plain process.

use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use crate::store::random_u64;
use crate::vm_link::{Keys, Link};

/// Ports of one virtio-serial device. QEMU keeps number 0 for a console, so
/// the control port is 1.
pub const LAST_PORT: u8 = 31;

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
        }
    }
}

/// Arguments of QEMU. No network card, shared folder, USB, sound or screen.
fn arguments(
    files: &Files,
    data: &Path,
    memory_mb: u32,
    processors: usize,
    chardev: impl Fn(u8) -> String,
) -> Vec<String> {
    // A comma in a value is doubled.
    let path = |p: &Path| p.display().to_string().replace(',', ",,");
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
        "-accel",
        "tcg,thread=multi",
        "-cpu",
        "max",
        "-append",
        "console=ttyS0 quiet panic=-1",
        "-device",
        "virtio-rng-pci",
        "-device",
        "virtio-serial-pci,max_ports=32",
    ]
    .map(str::to_owned)
    .into();
    let mut add = |name: &str, value: String| args.extend([name.to_owned(), value]);
    add("-L", files.firmware.display().to_string());
    add("-m", memory_mb.to_string());
    add("-smp", processors.to_string());
    add("-kernel", files.kernel.display().to_string());
    add("-initrd", files.initramfs.display().to_string());
    add(
        "-drive",
        format!(
            "file={},if=virtio,format=raw,readonly=on",
            path(&files.image)
        ),
    );
    add(
        "-drive",
        format!(
            "file={},if=virtio,format=qcow2,discard=unmap",
            path(&data.join("data.qcow2"))
        ),
    );
    for name in ["host_key", "client_key"] {
        let file = path(&data.join(name));
        add("-fw_cfg", format!("name=opt/buddy/{name},file={file}"));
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

pub struct Machine {
    process: system::Process,
    ports: Vec<Port>,
    /// What the emulator and the console of Linux printed.
    messages: Arc<Mutex<String>>,
}

impl Machine {
    /// Starts the emulator; Linux is ready when port 1 answers.
    pub async fn start(
        folder: &Path,
        data: &Path,
        keys: &Keys,
        memory_mb: u32,
    ) -> Result<Self, String> {
        let files = Files::new(folder);
        let failed = |path: &Path, e: std::io::Error| format!("{}: {e}", path.display());
        let disk = data.join("data.qcow2");
        if !disk.exists() {
            std::fs::copy(&files.empty_data, &disk).map_err(|e| failed(&files.empty_data, e))?;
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
        let mut process = system::start(&files, folder, data, &id, memory_mb, messages.clone())?;

        // QEMU opens the ports one after another and waits for each client.
        let mut ports = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(30);
        while ports.len() < usize::from(LAST_PORT) {
            let number = ports.len() as u8 + 1;
            match system::connect(data, &id, number).await {
                Ok(port) => ports.push(Port(Arc::new(Mutex::new(port)))),
                Err(e) if process.ended() || Instant::now() > deadline => {
                    let said = messages.lock().expect("messages lock").clone();
                    return Err(format!("port {number}: {e}; emulator says: {said}"));
                }
                Err(_) => tokio::time::sleep(Duration::from_millis(20)).await,
            }
        }
        Ok(Self {
            process,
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
        limit: Duration,
    ) -> Result<Link, String> {
        let stream = self
            .ports
            .get(usize::from(port) - 1)
            .ok_or("no such port")?
            .clone();
        tokio::time::timeout(limit, Link::open(stream, keys, user))
            .await
            .map_err(|_| format!("port {port} does not answer"))?
    }

    pub fn messages(&self) -> String {
        self.messages.lock().expect("messages lock").clone()
    }

    pub fn memory(&self) -> String {
        self.process.memory()
    }

    /// Waits until the emulator ends by itself.
    pub async fn wait(&mut self, limit: Duration) -> Result<(), String> {
        let deadline = Instant::now() + limit;
        while !self.process.ended() {
            if Instant::now() > deadline {
                return Err(format!("still running after {} s", limit.as_secs()));
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        Ok(())
    }

    pub fn kill(&mut self) {
        self.process.kill();
    }

    /// Starts this program with `args` in the same isolation as the emulator
    /// and returns its exit code; `None` on Linux, which has no isolation.
    pub fn run_isolated(&self, folder: &Path, args: &str) -> Option<Result<u32, String>> {
        self.process.run_isolated(folder, args)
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

#[cfg(unix)]
mod system {
    use std::process::{Child, Command, Stdio};

    use super::*;

    pub struct Process(Child);

    pub fn start(
        files: &Files,
        _: &Path,
        data: &Path,
        id: &str,
        memory_mb: u32,
        messages: Arc<Mutex<String>>,
    ) -> Result<Process, String> {
        let args = arguments(files, data, memory_mb, processors(), |port| {
            let path = socket(data, id, port);
            format!(
                "socket,id=port{port},server=on,wait=on,path={}",
                path.display()
            )
        });
        let mut child = Command::new(&files.emulator)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{}: {e}", files.emulator.display()))?;
        if let Some(out) = child.stdout.take() {
            collect(out, messages.clone());
        }
        if let Some(err) = child.stderr.take() {
            collect(err, messages);
        }
        Ok(Process(child))
    }

    fn socket(data: &Path, id: &str, port: u8) -> PathBuf {
        data.join(format!("{}-{port}", &id[..6]))
    }

    pub async fn connect(data: &Path, id: &str, port: u8) -> std::io::Result<RawPort> {
        RawPort::connect(socket(data, id, port)).await
    }

    impl Process {
        pub fn ended(&mut self) -> bool {
            !matches!(self.0.try_wait(), Ok(None))
        }

        pub fn kill(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }

        pub fn memory(&self) -> String {
            let status = std::fs::read_to_string(format!("/proc/{}/status", self.0.id()));
            let status = status.unwrap_or_default();
            let line = status.lines().find(|l| l.starts_with("VmRSS"));
            line.unwrap_or("unknown").to_owned()
        }

        pub fn run_isolated(&self, _: &Path, _: &str) -> Option<Result<u32, String>> {
            None
        }
    }

    impl Drop for Process {
        fn drop(&mut self) {
            self.kill();
        }
    }
}

#[cfg(windows)]
mod system {
    use rappct::acl::{AccessMask, ResourcePath, grant_to_package};
    use rappct::launch::{JobLimits, LaunchedIo, StdioConfig, launch_in_container_with_io};
    use rappct::{
        AppContainerProfile, LaunchOptions, SecurityCapabilities, SecurityCapabilitiesBuilder,
    };
    use tokio::net::windows::named_pipe::ClientOptions;

    use super::*;

    const PROFILE: &str = "cz.naseapka.mcp-buddy.vm";

    pub struct Process {
        pid: u32,
        /// Closing the job ends the emulator, also when the core crashes.
        running: Option<LaunchedIo>,
        security: SecurityCapabilities,
    }

    pub fn start(
        files: &Files,
        folder: &Path,
        data: &Path,
        id: &str,
        memory_mb: u32,
        messages: Arc<Mutex<String>>,
    ) -> Result<Process, String> {
        let text = |e: rappct::AcError| e.to_string();
        let profile = AppContainerProfile::ensure(PROFILE, crate::DISPLAY_NAME, None)
            .map_err(|e| format!("AppContainer: {e}"))?;
        // An update replaces the folder, so the rights are set every time.
        let grant = |path: &Path, mask| {
            let path = ResourcePath::Directory(path.to_owned());
            grant_to_package(path, &profile.sid, mask).map_err(text)
        };
        let read = AccessMask(AccessMask::FILE_GENERIC_READ.0 | 0x20); // and execute
        grant(folder, read)?;
        grant(data, AccessMask::GENERIC_ALL)?;
        let security = SecurityCapabilitiesBuilder::new(&profile.sid)
            .build()
            .map_err(text)?;

        let args = arguments(files, data, memory_mb, processors(), |port| {
            format!("pipe,id=port{port},path=LOCAL\\{id}-{port}")
        });
        let mut command = format!("\"{}\"", files.emulator.display());
        for arg in &args {
            // Paths and our own values contain no quotes.
            command.push_str(&format!(" \"{}\"", arg.trim_end_matches('\\')));
        }
        let options = LaunchOptions {
            exe: files.emulator.clone(),
            cmdline: Some(command),
            cwd: Some(data.to_owned()),
            stdio: StdioConfig::Pipe,
            join_job: Some(JobLimits {
                kill_on_job_close: true,
                ..JobLimits::default()
            }),
            ..LaunchOptions::default()
        };
        let mut running = launch_in_container_with_io(&security, &options)
            .map_err(|e| format!("emulator in AppContainer: {e}"))?;
        if let Some(out) = running.stdout.take() {
            collect(out, messages.clone());
        }
        if let Some(err) = running.stderr.take() {
            collect(err, messages);
        }
        Ok(Process {
            pid: running.pid,
            security,
            running: Some(running),
        })
    }

    /// `LOCAL\` of an AppContainer is seen from outside under a longer name,
    /// so the pipe is looked up by its random ending.
    pub async fn connect(_: &Path, id: &str, port: u8) -> std::io::Result<RawPort> {
        let ending = format!("{id}-{port}");
        for pipe in std::fs::read_dir(r"\\.\pipe\")? {
            let name = pipe?.file_name();
            let name = name.to_string_lossy();
            if name.ends_with(&ending) {
                return ClientOptions::new().open(format!(r"\\.\pipe\{name}"));
            }
        }
        Err(std::io::ErrorKind::NotFound.into())
    }

    fn tasklist(pid: u32) -> Option<String> {
        let output = std::process::Command::new("tasklist")
            .args(["/NH", "/FO", "CSV", "/FI", &format!("PID eq {pid}")])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        text.contains(&format!("\"{pid}\"")).then_some(text)
    }

    impl Process {
        pub fn ended(&mut self) -> bool {
            self.running.is_none() || tasklist(self.pid).is_none()
        }

        pub fn kill(&mut self) {
            self.running = None;
        }

        pub fn memory(&self) -> String {
            tasklist(self.pid).unwrap_or_else(|| "unknown".into())
        }

        pub fn run_isolated(&self, folder: &Path, args: &str) -> Option<Result<u32, String>> {
            let run = || {
                let exe = std::env::current_exe().map_err(|e| e.to_string())?;
                // A copy in the folder the container may read.
                let copy = folder.join("probe.exe");
                std::fs::copy(&exe, &copy).map_err(|e| e.to_string())?;
                let options = LaunchOptions {
                    cmdline: Some(format!("\"{}\" {args}", copy.display())),
                    exe: copy,
                    cwd: Some(folder.to_owned()),
                    ..LaunchOptions::default()
                };
                let child = launch_in_container_with_io(&self.security, &options)
                    .map_err(|e| e.to_string())?;
                child
                    .wait(Some(Duration::from_secs(60)))
                    .map_err(|e| e.to_string())
            };
            Some(run())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emulator_has_no_network_and_one_device_per_port() {
        let files = Files::new(Path::new("/app, data"));
        let args = arguments(&files, Path::new("/d"), 512, 2, |p| {
            format!("null,id=port{p}")
        });
        let all = args.join(" ");
        assert!(all.contains("-nic none") && all.contains("-nodefaults"));
        for banned in ["netdev", "virtfs", "fsdev", "hostfwd", "usb-"] {
            assert!(!all.contains(banned), "{banned}");
        }
        assert_eq!(all.matches("virtserialport").count(), 31);
        assert!(!all.contains("nr=0"));
        assert!(all.contains("file=/app,, data/linux.img,"));
    }
}
