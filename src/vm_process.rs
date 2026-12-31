//! The emulator process: command line, isolation and serial ports (spec
//! features/sandbox/linux.md §Emulátor, runtime.md). On Windows it runs in
//! an AppContainer without capabilities inside a job; there is no other way
//! to start it. On Linux it restricts itself, see `vm_isolation`.

use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::pin::Pin;
use std::sync::{Arc, Mutex};
#[cfg(unix)]
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

#[cfg(unix)]
use tokio::io::ReadBuf;
use tokio::io::{AsyncRead, AsyncWrite};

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

/// Files of the emulator in the installation; a Mac has no QEMU.
#[cfg_attr(target_os = "macos", allow(dead_code))]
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
#[cfg(not(target_os = "macos"))]
pub const SWAP: &str = "swap.qcow2";
/// On a Mac the disks are sparse raw files (spec macos.md).
#[cfg(target_os = "macos")]
pub const SWAP: &str = "swap.img";

/// The writable layer of the system part (spec features/sandbox/linux.md
/// §Disky): packages of `install_package` and add-ons.
pub const SYSTEM_DISK: &str = "system.qcow2";

/// The system disk to use at this start (`sandbox/R16`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemDisk {
    /// Id of the image the disk is now made for.
    pub image_id: String,
    /// The disk was made for another image and is new and empty now.
    pub replaced: bool,
}

/// Makes `system.qcow2` for the image of `folder`: a disk made for another
/// image (`known`, `system_image_id` in state.yaml) is deleted and a new
/// empty one is made; the homes in `data.qcow2` do not change. `None` for an
/// image without its id or an empty disk (a Mac), which keeps the system
/// layer in memory.
pub fn prepare_system(
    folder: &Path,
    data: &Path,
    known: Option<&str>,
) -> Result<Option<SystemDisk>, String> {
    let failed = |path: &Path, e: std::io::Error| format!("{}: {e}", path.display());
    let id_file = folder.join("image-id");
    let empty = folder.join("empty-system.qcow2");
    if cfg!(target_os = "macos") || !id_file.exists() || !empty.exists() {
        return Ok(None);
    }
    let image_id = std::fs::read_to_string(&id_file)
        .map_err(|e| failed(&id_file, e))?
        .trim()
        .to_owned();
    if image_id.len() != 64 || !image_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("{}: not an id of an image", id_file.display()));
    }
    let disk = data.join(SYSTEM_DISK);
    let present = disk.exists();
    let replaced = present && known != Some(image_id.as_str());
    if replaced {
        std::fs::remove_file(&disk).map_err(|e| failed(&disk, e))?;
    }
    if replaced || !present {
        let part = data.join("system.new.qcow2");
        std::fs::copy(&empty, &part).map_err(|e| failed(&empty, e))?;
        std::fs::rename(&part, &disk).map_err(|e| failed(&disk, e))?;
    }
    Ok(Some(SystemDisk { image_id, replaced }))
}

/// Whether [`prepare_system`] will delete `system.qcow2` and make it again.
pub fn replaces_system(folder: &Path, data: &Path, known: Option<&str>) -> bool {
    if cfg!(target_os = "macos") || !folder.join("empty-system.qcow2").exists() {
        return false;
    }
    let Ok(id) = std::fs::read_to_string(folder.join("image-id")) else {
        return false;
    };
    data.join(SYSTEM_DISK).exists() && known != Some(id.trim())
}

/// The disk of the homes of projects.
#[cfg(not(target_os = "macos"))]
pub const DATA_DISK: &str = "data.qcow2";
#[cfg(target_os = "macos")]
pub const DATA_DISK: &str = "data.img";

/// Sizes of the sparse disks of a Mac, the same as the empty qcow2 files.
#[cfg(target_os = "macos")]
const DATA_SIZE: u64 = 32 << 30;
#[cfg(target_os = "macos")]
const SWAP_SIZE: u64 = 2 << 30;

/// Space a disk file takes on the disk of the computer, not its length: a
/// sparse file is long but small.
pub fn disk_usage(path: &Path) -> u64 {
    let Ok(meta) = std::fs::metadata(path) else {
        return 0;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        meta.blocks() * 512
    }
    #[cfg(not(unix))]
    meta.len()
}

/// Space the disks of Linux with data take on the computer: the homes and
/// the system part (spec linux.md §Místo na disku).
pub fn disks_usage(data: &Path) -> u64 {
    disk_usage(&data.join(DATA_DISK)) + disk_usage(&data.join(SYSTEM_DISK))
}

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
#[cfg_attr(target_os = "macos", allow(dead_code))]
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
    /// Windows Hypervisor Platform instead of TCG (`sandbox/R14`).
    pub whpx: bool,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            processors: processors(),
            cycle_counter: false,
            // Test builds may force TCG to measure it on a machine with WHPX.
            #[cfg(windows)]
            whpx: crate::win32::whpx::available()
                && !(cfg!(feature = "test-hooks")
                    && std::env::var_os("BOXMYBOT_TEST_TCG").is_some()),
            #[cfg(not(windows))]
            whpx: false,
        }
    }
}

/// How Linux runs (entities.md §VmAcceleration, `sandbox/R15`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acceleration {
    Whpx,
    Kvm,
    Apple,
    Tcg,
}

impl Acceleration {
    pub fn code(self) -> &'static str {
        match self {
            Acceleration::Whpx => "whpx",
            Acceleration::Kvm => "kvm",
            Acceleration::Apple => "apple",
            Acceleration::Tcg => "tcg",
        }
    }

    pub fn fast(self) -> bool {
        self != Acceleration::Tcg
    }
}

/// Arguments of QEMU. No network card, shared folder, USB, sound or screen.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn arguments(
    files: &Files,
    data: &Path,
    memory_mb: u32,
    tuning: Tuning,
    qmp: String,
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
        // The emulated HPET wakes the emulator a thousand times a second even
        // when Linux does nothing; Linux keeps time by the ACPI timer.
        "q35,usb=off,hpet=off",
        "-cpu",
        // The counter of KVM is reliable.
        if tuning.cycle_counter || kvm {
            "max"
        } else {
            "max,tsc=off"
        },
        "-append",
        // The check of the timer measures the speed of the host and panics.
        // Without use Linux sleeps (spec runtime.md §Zátěž v klidu): KFENCE
        // samples allocations for debugging of the kernel and rewrites its
        // code ten times a second, the watchdog wakes every processor.
        "console=ttyS0 quiet panic=-1 no_timer_check kfence.sample_interval=0 nowatchdog",
        "-device",
        "virtio-rng-pci",
    ]
    .map(str::to_owned)
    .into();
    args.extend([
        "-device".to_owned(),
        // Without ioeventfd QEMU on Windows reads a port twice as fast;
        // writing is slower but within sandbox/R17 and the start of Linux
        // is the same (dist/experiment/tatka/ioeventfd-off, start-times.md).
        if cfg!(windows) {
            "virtio-serial-pci,max_ports=32,ioeventfd=off"
        } else {
            "virtio-serial-pci,max_ports=32"
        }
        .to_owned(),
    ]);
    let mut add = |name: &str, value: String| args.extend([name.to_owned(), value]);
    if kvm {
        add("-accel", "kvm".into());
    }
    if tuning.whpx {
        // Alone: when it does not start, the core starts TCG itself and
        // knows why (spec linux.md §Rychlá virtualizace ve Windows).
        add("-accel", "whpx".into());
    } else {
        add("-accel", "tcg,thread=multi".into());
    }
    add("-L", files.firmware.display().to_string());
    add("-m", memory_mb.to_string());
    add("-smp", tuning.processors.to_string());
    add("-kernel", files.kernel.display().to_string());
    add("-initrd", files.initramfs.display().to_string());
    // Every disk as a device in this order: Linux sees the image as vda,
    // the homes as vdb and the swap as vdc; the system disk it finds by its
    // serial.
    let mut disks = vec![(
        "image",
        format!("file={},format=raw,readonly=on", disk(&files.image)),
    )];
    disks.push((
        "data",
        format!(
            "file={},format=qcow2,discard=unmap",
            disk(&data.join("data.qcow2"))
        ),
    ));
    let swap = data.join(SWAP);
    if swap.exists() {
        disks.push((
            "swap",
            format!("file={},format=qcow2,discard=unmap", disk(&swap)),
        ));
    }
    for (id, drive) in disks {
        add("-drive", format!("{drive},if=none,id={id}"));
        add("-device", format!("virtio-blk-pci,drive={id},serial={id}"));
    }
    // The system part as named nodes: QMP switches their flushing during the
    // installation of an add-on (spec features/app/addons.md §Instalace).
    let system = data.join(SYSTEM_DISK);
    if system.exists() {
        add(
            "-blockdev",
            format!(
                "driver=file,node-name={SYSTEM_FILE_NODE},filename={},discard=unmap",
                disk(&system)
            ),
        );
        add(
            "-blockdev",
            format!("driver=qcow2,node-name={SYSTEM_NODE},file={SYSTEM_FILE_NODE},discard=unmap"),
        );
        add(
            "-device",
            format!("virtio-blk-pci,drive={SYSTEM_NODE},serial={SYSTEM_NODE}"),
        );
    }
    add("-chardev", qmp);
    add("-object", "monitor-qmp,id=qmp-monitor,chardev=qmp".into());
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
type RawPort = tokio::io::DuplexStream;

/// The longest path of an AF_UNIX socket Windows accepts (`sun_path`).
const SOCKET_PATH_LIMIT: usize = 107;

/// The socket of a port in the data folder of the emulator. On Windows ports
/// are AF_UNIX sockets, not named pipes: QEMU looks at a pipe only when
/// something else wakes its main loop, so with the interrupt controller in the
/// hypervisor the bytes of the core stayed in the pipe and Linux never
/// answered (dist/experiment/tatka/socket). A too long path fails fast.
pub fn port_socket(data: &Path, port: u8) -> Result<PathBuf, String> {
    let path = data.join(format!("p{port}"));
    let length = path.as_os_str().len();
    if length > SOCKET_PATH_LIMIT {
        return Err(format!(
            "socket path of port {port} has {length} bytes, the limit is {SOCKET_PATH_LIMIT}: {}",
            path.display()
        ));
    }
    Ok(path)
}

/// The chardev of QEMU for a port: it listens, the core connects.
pub fn socket_chardev(path: &Path, port: u8) -> String {
    format!(
        "socket,id=port{port},path={},server=on,wait=off",
        path.display().to_string().replace(',', ",,")
    )
}

/// The nodes of the system part in QEMU.
const SYSTEM_NODE: &str = "system";
const SYSTEM_FILE_NODE: &str = "system-file";
/// The QMP socket next to the sockets of the ports.
#[cfg_attr(target_os = "macos", allow(dead_code))]
const QMP_SOCKET: &str = "qmp";

/// The chardev of the QMP monitor; the core connects when it needs it.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn qmp_chardev(path: &Path) -> String {
    format!(
        "socket,id=qmp,path={},server=on,wait=off",
        path.display().to_string().replace(',', ",,")
    )
}

/// A string in JSON.
fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `blockdev-reopen` of both nodes of the system part with `no_flush`; the
/// other options stay as at the start (spec features/app/addons.md §Instalace).
fn reopen_command(system: &Path, no_flush: bool) -> String {
    let file = json_string(&without_drive(&system.display().to_string()));
    format!(
        concat!(
            r#"{{"execute":"blockdev-reopen","arguments":{{"options":["#,
            r#"{{"driver":"file","node-name":"{file_node}","filename":{file},"discard":"unmap","cache":{{"direct":false,"no-flush":{nf}}}}},"#,
            r#"{{"driver":"qcow2","node-name":"{node}","file":"{file_node}","discard":"unmap","cache":{{"direct":false,"no-flush":{nf}}}}}"#,
            "]}}}}"
        ),
        file_node = SYSTEM_FILE_NODE,
        node = SYSTEM_NODE,
        file = file,
        nf = no_flush
    )
}

/// Sends `commands` over QMP after the handshake; the first error answer
/// fails. Events between answers are skipped. QEMU on macOS is driven
/// without QMP.
#[cfg(not(target_os = "macos"))]
fn qmp_exchange<S: std::io::Read + std::io::Write>(
    stream: S,
    commands: &[String],
) -> Result<Vec<String>, String> {
    use std::io::BufRead;
    let mut reader = std::io::BufReader::new(stream);
    let mut line = String::new();
    let mut next = |reader: &mut std::io::BufReader<S>| -> Result<String, String> {
        loop {
            line.clear();
            let n = reader
                .read_line(&mut line)
                .map_err(|e| format!("QMP: {e}"))?;
            if n == 0 {
                return Err("QMP: the emulator closed the monitor".into());
            }
            if !line.contains("\"event\"") {
                return Ok(line.trim().to_owned());
            }
        }
    };
    let greeting = next(&mut reader)?;
    if !greeting.contains("\"QMP\"") {
        return Err(format!("QMP: unexpected greeting {greeting}"));
    }
    let handshake = r#"{"execute":"qmp_capabilities"}"#.to_owned();
    let mut answers = vec![];
    for command in std::iter::once(&handshake).chain(commands) {
        let stream = reader.get_mut();
        stream
            .write_all(format!("{command}\n").as_bytes())
            .and_then(|()| stream.flush())
            .map_err(|e| format!("QMP: {e}"))?;
        let answer = next(&mut reader)?;
        if !answer.contains("\"return\"") {
            return Err(format!("QMP refused: {answer}"));
        }
        answers.push(answer);
    }
    answers.remove(0);
    Ok(answers)
}

/// Which nodes write without flushing, from `query-named-block-nodes`.
fn nodes_without_flush(answer: &str) -> Result<Vec<String>, String> {
    let value: serde_json::Value =
        serde_json::from_str(answer).map_err(|e| format!("QMP answer: {e}"))?;
    let nodes = value["return"]
        .as_array()
        .ok_or("QMP answer has no nodes")?;
    Ok(nodes
        .iter()
        .filter(|n| n["cache"]["no-flush"].as_bool() == Some(true))
        .filter_map(|n| n["node-name"].as_str().map(str::to_owned))
        .collect())
}

/// tokio has no AF_UNIX on Windows: two threads copy between the socket and
/// an in-memory pipe the core uses.
#[cfg(windows)]
fn bridge(stream: uds_windows::UnixStream) -> std::io::Result<RawPort> {
    use std::io::{Read, Write};
    let (near, far) = tokio::io::duplex(1 << 20);
    let (mut far_read, mut far_write) = tokio::io::split(far);
    let mut to_read = stream.try_clone()?;
    let mut to_write = stream;
    let runtime = tokio::runtime::Handle::current();
    let r2 = runtime.clone();
    std::thread::spawn(move || {
        let mut buf = vec![0u8; 256 << 10];
        while let Ok(n) = to_read.read(&mut buf) {
            if n == 0
                || r2
                    .block_on(tokio::io::AsyncWriteExt::write_all(
                        &mut far_write,
                        &buf[..n],
                    ))
                    .is_err()
            {
                break;
            }
        }
    });
    std::thread::spawn(move || {
        let mut buf = vec![0u8; 256 << 10];
        while let Ok(n) = runtime.block_on(tokio::io::AsyncReadExt::read(&mut far_read, &mut buf)) {
            if n == 0 || to_write.write_all(&buf[..n]).is_err() {
                break;
            }
        }
    });
    Ok(near)
}

/// A serial port stays connected for the whole life of the emulator; SSH
/// connections take turns on it.
#[cfg(unix)]
#[derive(Clone)]
struct Port(Arc<Mutex<RawPort>>);

/// On Windows a port is read all the time, otherwise QEMU stops (U-114).
#[cfg(windows)]
type Port = crate::pumped_port::PumpedPort<RawPort>;

#[cfg(unix)]
fn new_port(port: RawPort) -> Port {
    Port(Arc::new(Mutex::new(port)))
}

#[cfg(windows)]
fn new_port(port: RawPort) -> Port {
    Port::start(port)
}

#[cfg(unix)]
impl Port {
    fn with<T>(&self, use_it: impl FnOnce(Pin<&mut RawPort>) -> T) -> T {
        use_it(Pin::new(&mut *self.0.lock().expect("port lock")))
    }
}

#[cfg(unix)]
impl AsyncRead for Port {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        self.with(|port| port.poll_read(cx, buf))
    }
}

#[cfg(unix)]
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
                ports.push(new_port(port));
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
    acceleration: Acceleration,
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
        let disk = data.join(DATA_DISK);
        let new_disk = !disk.exists();
        // A new swap at every start (`sandbox/R12`).
        remove_swap(data);
        #[cfg(not(target_os = "macos"))]
        {
            if !disk.exists() {
                std::fs::copy(&files.empty_data, &disk)
                    .map_err(|e| failed(&files.empty_data, e))?;
            }
            if files.empty_swap.exists() {
                std::fs::copy(&files.empty_swap, data.join(SWAP))
                    .map_err(|e| failed(&files.empty_swap, e))?;
            }
        }
        #[cfg(target_os = "macos")]
        {
            let _ = &files.empty_data;
            for (path, size, new) in [
                (&disk, DATA_SIZE, false),
                (&data.join(SWAP), SWAP_SIZE, true),
            ] {
                if new || !path.exists() {
                    let file = std::fs::File::create(path).map_err(|e| failed(path, e))?;
                    file.set_len(size).map_err(|e| failed(path, e))?;
                }
            }
        }
        // The format of the homes (`platform/R5`, `crate::data_format`).
        if new_disk {
            crate::data_format::mark_disk(data).map_err(|e| failed(data, e))?;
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
        let mut tuning = tuning;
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
                    #[cfg(target_os = "macos")]
                    send_keys(&ports[0], keys, limit).await?;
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
                Err(_) if tuning.whpx && !late() => {
                    // Once more without WHPX (`sandbox/R14`).
                    crate::logbook::warning(
                        crate::logbook::Component::Linux,
                        "acceleration_fallback",
                        "linux/whpx_start_failed",
                    )
                    .cause("whpx_start_failed")
                    .detail(messages.lock().expect("messages lock").clone())
                    .log();
                    process.kill();
                    messages.lock().expect("messages lock").clear();
                    tuning.whpx = false;
                }
                Err(e) => {
                    let said = messages.lock().expect("messages lock").clone();
                    let state = process.diagnose(&files, data);
                    return Err(format!("{e}; emulator says: {said}; {state}"));
                }
            }
        };
        #[cfg(target_os = "linux")]
        let kvm = crate::vm_isolation::kvm_available();
        #[cfg(not(target_os = "linux"))]
        let kvm = false;
        let acceleration = if cfg!(target_os = "macos") {
            Acceleration::Apple
        } else if tuning.whpx {
            Acceleration::Whpx
        } else if kvm {
            Acceleration::Kvm
        } else {
            Acceleration::Tcg
        };
        Ok(Self {
            process: Mutex::new(process),
            ports,
            messages,
            acceleration,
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

    /// How this Linux runs.
    pub fn acceleration(&self) -> Acceleration {
        self.acceleration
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

    /// Writes of the system part without (`true`) or with flushing; an error
    /// when the emulator has no system part or refuses (spec
    /// features/app/addons.md §Instalace). Blocks for at most a few seconds.
    pub fn set_system_no_flush(&self, data: &Path, no_flush: bool) -> Result<(), String> {
        let system = data.join(SYSTEM_DISK);
        if !system.exists() {
            return Err("no system part".into());
        }
        let command = reopen_command(&system, no_flush);
        self.process().qmp(data, &[command]).map(|_| ())
    }

    /// The nodes that write without flushing now (for checks).
    pub fn nodes_without_flush(&self, data: &Path) -> Result<Vec<String>, String> {
        let query = r#"{"execute":"query-named-block-nodes"}"#.to_owned();
        let answers = self.process().qmp(data, &[query])?;
        nodes_without_flush(answers.first().ok_or("no QMP answer")?)
    }

    /// Starts this program with `args` in the same isolation as the emulator
    /// and returns its exit code; `None` on Linux, which has no isolation.
    pub fn run_isolated(&self, folder: &Path, args: &str) -> Option<Result<u32, String>> {
        self.process().run_isolated(folder, args)
    }
}

/// A Mac has no `fw_cfg`: Linux asks for the SSH keys on the control port
/// and gets them as one line before `sshd` runs (spec macos.md).
#[cfg(target_os = "macos")]
async fn send_keys(port: &Port, keys: &Keys, limit: Option<Duration>) -> Result<(), String> {
    use base64::Engine as _;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let b64 = |text: String| base64::engine::general_purpose::STANDARD.encode(text);
    let line = format!(
        "KEYS {} {}\n",
        b64(keys.host_file()?),
        b64(keys.client_file()?)
    );
    let mut port = port.clone();
    let asked = async {
        let mut seen = Vec::new();
        while !seen.ends_with(b"BOXMYBOT-KEYS") {
            seen.push(port.read_u8().await?);
            if seen.len() > 64 {
                seen.remove(0);
            }
        }
        port.write_all(line.as_bytes()).await
    };
    match limit {
        None => asked.await,
        Some(limit) => tokio::time::timeout(limit, asked)
            .await
            .unwrap_or_else(|_| Err(std::io::ErrorKind::TimedOut.into())),
    }
    .map_err(|e| format!("keys for Linux: {e}"))
}

/// Counts ends of the output: an emulator has probably ended, so nobody has
/// to ask about it again and again.
pub static OUTPUT_ENDS: std::sync::LazyLock<tokio::sync::watch::Sender<u64>> =
    std::sync::LazyLock::new(|| tokio::sync::watch::Sender::new(0));

/// Collects the output of the emulator, the last part of it.
fn collect(mut from: impl std::io::Read + Send + 'static, into: Arc<Mutex<String>>) {
    std::thread::spawn(move || {
        let mut buffer = [0; 4096];
        // EXPERIMENT (not for release): a copy of the console for diagnosis.
        let mut copy = std::env::var_os("BOXMYBOT_EXPERIMENT_CONSOLE_LOG").and_then(|path| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .ok()
        });
        while let Ok(n @ 1..) = from.read(&mut buffer) {
            if let Some(file) = copy.as_mut() {
                let _ = std::io::Write::write_all(file, &buffer[..n]);
            }
            let mut text = into.lock().expect("messages lock");
            text.push_str(&String::from_utf8_lossy(&buffer[..n]));
            if text.len() > 64 << 10 {
                let half = text.ceil_char_boundary(text.len() / 2);
                text.drain(..half);
            }
        }
        OUTPUT_ENDS.send_modify(|ends| *ends += 1);
    });
}

/// The program that isolates the emulator: this app, in tests the built one.
#[cfg(unix)]
pub static LAUNCHER: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

#[cfg(all(unix, not(target_os = "macos")))]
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
        let qmp = qmp_chardev(&sockets.join(QMP_SOCKET));
        let args = arguments(files, data, memory_mb, tuning, qmp, |port| {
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
        pub fn qmp(&self, _: &Path, commands: &[String]) -> Result<Vec<String>, String> {
            let stream = std::os::unix::net::UnixStream::connect(self.sockets.join(QMP_SOCKET))
                .map_err(|e| format!("QMP: {e}"))?;
            let limit = Some(Duration::from_secs(10));
            stream
                .set_read_timeout(limit)
                .and_then(|()| stream.set_write_timeout(limit))
                .map_err(|e| format!("QMP: {e}"))?;
            qmp_exchange(stream, commands)
        }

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

/// `qemu-img check -r all` of `system.qcow2` (spec features/app/repair.md
/// §Poškozená systémová část); `None` without the tool or the disk (a Mac).
/// Only when Linux is off.
pub fn check_system(folder: &Path, data: &Path) -> Option<crate::repair::DiskCheck> {
    use crate::repair::DiskCheck;
    let tool = Files::new(folder)
        .emulator
        .with_file_name(if cfg!(windows) {
            "qemu-img.exe"
        } else {
            "qemu-img"
        });
    if !tool.exists() || !data.join(SYSTEM_DISK).exists() {
        return None;
    }
    let checked = system::qemu_img(
        &tool,
        folder,
        data,
        &["check", "-r", "all", "--output=json", SYSTEM_DISK],
    );
    Some(match checked {
        Err(e) => DiskCheck::Damaged(e),
        Ok(out) => read_check(&out),
    })
}

/// The JSON of `qemu-img check`: what is left is damage, what was fixed a
/// repair.
fn read_check(out: &str) -> crate::repair::DiskCheck {
    use crate::repair::DiskCheck;
    let Ok(v) = serde_json::from_str::<serde_json::Value>(out) else {
        return DiskCheck::Damaged(format!("qemu-img check: {out}"));
    };
    let count = |key: &str| v[key].as_u64().unwrap_or(0);
    if count("corruptions") > 0 || v["check-errors"].as_u64().unwrap_or(0) > 0 {
        DiskCheck::Damaged(format!("qemu-img check: {out}"))
    } else if count("corruptions-fixed") > 0 || count("leaks-fixed") > 0 {
        DiskCheck::Repaired
    } else {
        DiskCheck::Healthy
    }
}

#[cfg(test)]
mod check_tests {
    use super::read_check;
    use crate::repair::DiskCheck;

    #[test]
    fn what_is_left_is_damage_and_what_was_fixed_a_repair() {
        assert_eq!(read_check(r#"{"check-errors": 0}"#), DiskCheck::Healthy);
        assert_eq!(
            read_check(r#"{"check-errors": 0, "leaks-fixed": 3}"#),
            DiskCheck::Repaired
        );
        assert!(matches!(
            read_check(r#"{"corruptions": 2}"#),
            DiskCheck::Damaged(_)
        ));
        assert!(matches!(read_check("garbage"), DiskCheck::Damaged(_)));
    }
}

/// Above this much free space in `data.qcow2` the file is rewritten after
/// Linux is off (spec sandbox/R13).
const COMPACT_ABOVE: u64 = 1 << 30;

/// Rewrites `data.qcow2` and `system.qcow2` without the space Linux has
/// freed, each when it saves more than 1 GB (spec linux.md §Místo na disku);
/// returns how much it saved. A failure or an interruption leaves the
/// original file. Only when Linux is off.
pub fn compact(folder: &Path, data: &Path) -> Result<Option<u64>, String> {
    let mut saved = None;
    for name in ["data", "system"] {
        if let Some(bytes) = compact_disk(folder, data, name)? {
            saved = Some(saved.unwrap_or(0) + bytes);
        }
    }
    Ok(saved)
}

fn compact_disk(folder: &Path, data: &Path, name: &str) -> Result<Option<u64>, String> {
    let (file, new_file) = (format!("{name}.qcow2"), format!("{name}.new.qcow2"));
    let files = Files::new(folder);
    let tool = files.emulator.with_file_name(if cfg!(windows) {
        "qemu-img.exe"
    } else {
        "qemu-img"
    });
    let disk = data.join(&file);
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
        &["measure", "--output=json", "-O", "qcow2", &file],
    )?;
    let required = serde_json::from_str::<serde_json::Value>(&measured)
        .ok()
        .and_then(|v| v["required"].as_u64())
        .ok_or_else(|| format!("qemu-img measure: {measured}"))?;
    if size.saturating_sub(required) <= COMPACT_ABOVE {
        return Ok(None);
    }
    let new = data.join(&new_file);
    let _ = std::fs::remove_file(&new);
    let converted = system::qemu_img(
        &tool,
        folder,
        data,
        &["convert", "-O", "qcow2", &file, &new_file],
    );
    if let Err(e) = converted {
        let _ = std::fs::remove_file(&new);
        return Err(e);
    }
    let after = std::fs::metadata(&new).map_err(|e| e.to_string())?.len();
    std::fs::rename(&new, &disk).map_err(|e| e.to_string())?;
    Ok(Some(size.saturating_sub(after)))
}

/// Linux in Virtualization.framework (spec macos.md §Virtuální počítač). The
/// machine belongs to the process of the core and ends with it.
#[cfg(target_os = "macos")]
mod system {
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;

    use super::*;
    use crate::macos_vz::{Setup, Vm};

    pub struct Process {
        vm: Option<Vm>,
        /// Our ends of the ports, taken one by one by `connect`.
        ports: Vec<Option<UnixStream>>,
    }

    /// The same command line as on Windows, the console on the virtio port.
    const COMMAND_LINE: &str = "console=hvc0 quiet panic=-1 kfence.sample_interval=0 nowatchdog";

    const BUFFER: usize = 1 << 20;

    /// macOS gives a process 256 open files; the ports of Linux take 64 of
    /// them, Chromium and the projects more. The hard limit is the most we may
    /// take; a refusal leaves the old limit and the start goes on.
    fn raise_file_limit() {
        use nix::sys::resource::{Resource, getrlimit, setrlimit};
        if let Ok((soft, hard)) = getrlimit(Resource::RLIMIT_NOFILE) {
            // The kernel refuses more than OPEN_MAX even with an unlimited hard limit.
            let wanted = hard.min(10_240);
            if soft < wanted {
                let _ = setrlimit(Resource::RLIMIT_NOFILE, wanted, hard);
            }
        }
    }

    fn pair() -> Result<(UnixStream, OwnedFd), String> {
        use nix::sys::socket::{setsockopt, sockopt};
        let (ours, theirs) = UnixStream::pair().map_err(|e| format!("port: {e}"))?;
        // The default 8 KiB of a socket pair is too little for SFTP.
        for end in [&ours, &theirs] {
            for result in [
                setsockopt(end, sockopt::SndBuf, &BUFFER),
                setsockopt(end, sockopt::RcvBuf, &BUFFER),
            ] {
                result.map_err(|e| format!("port: {e}"))?;
            }
        }
        Ok((ours, theirs.into()))
    }

    pub fn start(
        files: &Files,
        _folder: &Path,
        data: &Path,
        _id: &str,
        memory_mb: u32,
        tuning: Tuning,
        messages: Arc<Mutex<String>>,
    ) -> Result<Process, String> {
        raise_file_limit();
        let (console_ours, console) = pair()?;
        collect(console_ours, messages);
        let mut ours = Vec::new();
        let mut theirs = Vec::new();
        for _ in 1..=LAST_PORT {
            let (mine, other) = pair()?;
            ours.push(Some(mine));
            theirs.push(other);
        }
        let swap = data.join(SWAP);
        let mut disks = vec![data.join(DATA_DISK)];
        if swap.exists() {
            disks.push(swap);
        }
        let vm = Vm::start(&Setup {
            kernel: files.kernel.clone(),
            initramfs: files.initramfs.clone(),
            command_line: COMMAND_LINE.into(),
            image: files.image.clone(),
            disks,
            memory_mb,
            processors: tuning.processors,
            console,
            ports: theirs,
        })?;
        Ok(Process {
            vm: Some(vm),
            ports: ours,
        })
    }

    impl Process {
        pub async fn connect(&mut self, _: &Path, _: &str, port: u8) -> std::io::Result<RawPort> {
            let slot = self.ports.get_mut(usize::from(port) - 1);
            let stream = slot
                .and_then(Option::take)
                .ok_or(std::io::ErrorKind::NotFound)?;
            stream.set_nonblocking(true)?;
            RawPort::from_std(stream)
        }

        /// The configuration was checked before the start (`macos_vz::check`).
        pub fn check_isolation(&self) -> Result<(), String> {
            Ok(())
        }

        pub fn qmp(&self, _: &Path, _: &[String]) -> Result<Vec<String>, String> {
            Err("a Mac has no QMP".into())
        }

        pub fn diagnose(&self, _: &Files, _: &Path) -> String {
            String::new()
        }

        pub fn ended(&mut self) -> bool {
            self.vm.as_ref().is_none_or(Vm::ended)
        }

        pub fn kill(&mut self) {
            if let Some(vm) = self.vm.take() {
                vm.kill();
            }
        }

        /// The system runs the machine in a process of its own.
        pub fn memory(&self) -> String {
            "unknown".into()
        }

        pub fn run_isolated(&self, _: &Path, _: &str) -> Option<Result<u32, String>> {
            None
        }
    }

    /// No qemu-img on a Mac; `compact` stops before it for lack of the tool.
    pub fn qemu_img(tool: &Path, _: &Path, _: &Path, _: &[&str]) -> Result<String, String> {
        Err(format!("{}: not on a Mac", tool.display()))
    }
}

#[cfg(windows)]
mod system {
    use std::ffi::OsString;

    use rappct::AppContainerProfile;
    use rappct::acl::{AccessMask, ResourcePath, grant_to_package};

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
            hypervisor: false,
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
        _id: &str,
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
        let mut sockets = Vec::new();
        for port in 1..=LAST_PORT {
            let path = port_socket(data, port)?;
            // A socket of the last run would make QEMU refuse to listen.
            match std::fs::remove_file(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("old socket {}: {e}", path.display())),
            }
            sockets.push(path);
        }
        let qmp = data.join(QMP_SOCKET);
        match std::fs::remove_file(&qmp) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("old socket {}: {e}", qmp.display())),
        }
        let args = arguments(files, data, memory_mb, tuning, qmp_chardev(&qmp), |port| {
            socket_chardev(&sockets[usize::from(port) - 1], port)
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
            hypervisor: tuning.whpx,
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

        pub async fn connect(&self, data: &Path, _: &str, port: u8) -> std::io::Result<RawPort> {
            let path = port_socket(data, port).map_err(std::io::Error::other)?;
            bridge(uds_windows::UnixStream::connect(path)?)
        }

        /// What is known about an emulator that did not open its ports.
        pub fn qmp(&self, data: &Path, commands: &[String]) -> Result<Vec<String>, String> {
            let stream = uds_windows::UnixStream::connect(data.join(QMP_SOCKET))
                .map_err(|e| format!("QMP: {e}"))?;
            let limit = Some(Duration::from_secs(10));
            stream
                .set_read_timeout(limit)
                .and_then(|()| stream.set_write_timeout(limit))
                .map_err(|e| format!("QMP: {e}"))?;
            qmp_exchange(stream, commands)
        }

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
                hypervisor: false,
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
                    hypervisor: false,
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

    /// linux.md §Akceptační kritéria 11: a new image gets a new empty system
    /// disk; the same image keeps it; the data disk never changes.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn a_new_image_replaces_the_system_disk_only() {
        let dir = tempfile::tempdir().unwrap();
        let (folder, data) = (dir.path().join("image"), dir.path().join("data"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        assert_eq!(prepare_system(&folder, &data, None).unwrap(), None);
        let first = "a".repeat(64);
        std::fs::write(folder.join("image-id"), format!("{first}\n")).unwrap();
        std::fs::write(folder.join("empty-system.qcow2"), b"empty").unwrap();
        std::fs::write(data.join(DATA_DISK), b"homes").unwrap();
        let made = prepare_system(&folder, &data, None).unwrap().unwrap();
        assert_eq!(
            (made.image_id.as_str(), made.replaced),
            (first.as_str(), false)
        );
        std::fs::write(data.join(SYSTEM_DISK), b"packages").unwrap();
        let same = prepare_system(&folder, &data, Some(&first))
            .unwrap()
            .unwrap();
        assert!(!same.replaced);
        assert_eq!(std::fs::read(data.join(SYSTEM_DISK)).unwrap(), b"packages");
        let second = "b".repeat(64);
        std::fs::write(folder.join("image-id"), &second).unwrap();
        let new = prepare_system(&folder, &data, Some(&first))
            .unwrap()
            .unwrap();
        assert_eq!(
            (new.image_id.as_str(), new.replaced),
            (second.as_str(), true)
        );
        assert_eq!(std::fs::read(data.join(SYSTEM_DISK)).unwrap(), b"empty");
        assert_eq!(std::fs::read(data.join(DATA_DISK)).unwrap(), b"homes");
        std::fs::write(folder.join("image-id"), "nonsense").unwrap();
        assert!(prepare_system(&folder, &data, Some(&second)).is_err());
    }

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
        let args = arguments(
            &files,
            Path::new("/d"),
            512,
            Tuning::default(),
            "null,id=qmp".into(),
            |p| format!("null,id=port{p}"),
        );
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

    #[test]
    fn the_system_part_is_a_named_node_and_qmp_listens() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(SYSTEM_DISK), b"").unwrap();
        let files = Files::new(Path::new("/app"));
        let args = arguments(
            &files,
            dir.path(),
            512,
            Tuning::default(),
            qmp_chardev(Path::new("/s/qmp")),
            |p| format!("null,id=port{p}"),
        );
        let all = args.join(" ");
        assert!(all.contains("-blockdev driver=file,node-name=system-file,filename="));
        assert!(
            all.contains("-blockdev driver=qcow2,node-name=system,file=system-file,discard=unmap")
        );
        assert!(all.contains("virtio-blk-pci,drive=system,serial=system"));
        // The homes are never switched: they stay a plain drive.
        assert!(all.contains("format=qcow2,discard=unmap,if=none,id=data"));
        assert!(!all.contains("no-flush"));
        assert!(all.contains("-chardev socket,id=qmp,path=/s/qmp,server=on,wait=off"));
        assert!(all.contains("-object monitor-qmp,id=qmp-monitor,chardev=qmp"));
    }

    #[test]
    fn reopen_switches_flushing_of_both_system_nodes_only() {
        let on = reopen_command(Path::new("/d/\"x\"/system.qcow2"), true);
        assert!(on.starts_with(r#"{"execute":"blockdev-reopen","arguments":{"options":["#));
        assert_eq!(on.matches(r#""no-flush":true"#).count(), 2);
        assert!(on.contains(r#""node-name":"system-file","filename":"/d/\"x\"/system.qcow2""#));
        assert!(on.contains(r#""node-name":"system","file":"system-file""#));
        assert!(!on.contains("data"));
        let off = reopen_command(Path::new("/d/system.qcow2"), false);
        assert_eq!(off.matches(r#""no-flush":false"#).count(), 2);
    }

    #[test]
    fn nodes_without_flush_are_read_from_the_query() {
        let answer = r##"{"return": [{"node-name": "system", "cache": {"no-flush": true, "direct": false}}, {"node-name": "#block1", "cache": {"no-flush": false}}]}"##;
        assert_eq!(nodes_without_flush(answer).unwrap(), ["system"]);
        assert!(nodes_without_flush("{}").is_err());
    }

    /// A QMP peer: answers come from `input`, what was sent goes to `sent`.
    #[cfg(not(target_os = "macos"))]
    struct FakeQmp {
        input: std::io::Cursor<Vec<u8>>,
        sent: Vec<u8>,
    }

    #[cfg(not(target_os = "macos"))]
    impl std::io::Read for FakeQmp {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.input.read(buf)
        }
    }

    #[cfg(not(target_os = "macos"))]
    impl std::io::Write for FakeQmp {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.sent.write(buf)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn fake(answers: &str) -> FakeQmp {
        FakeQmp {
            input: std::io::Cursor::new(answers.as_bytes().to_vec()),
            sent: vec![],
        }
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn qmp_handshakes_skips_events_and_fails_on_an_error() {
        let greeting = "{\"QMP\": {\"version\": {}}}\n";
        let mut peer = fake(&format!(
            "{greeting}{{\"return\": {{}}}}\n{{\"event\": \"X\"}}\n{{\"return\": {{}}}}\n"
        ));
        let answers = qmp_exchange(&mut peer, &["CMD".to_owned()]).unwrap();
        assert_eq!(answers, ["{\"return\": {}}"]);
        let sent = String::from_utf8(peer.sent).unwrap();
        assert_eq!(sent, "{\"execute\":\"qmp_capabilities\"}\nCMD\n");
        let mut refused = fake(&format!(
            "{greeting}{{\"return\": {{}}}}\n{{\"error\": {{\"desc\": \"no\"}}}}\n"
        ));
        let e = qmp_exchange(&mut refused, &["CMD".to_owned()]).unwrap_err();
        assert!(e.contains("refused"), "{e}");
        let e = qmp_exchange(fake(greeting), &["CMD".to_owned()]).unwrap_err();
        assert!(e.contains("closed"), "{e}");
    }

    #[test]
    fn a_port_is_a_socket_in_the_data_folder() {
        let data = Path::new("data");
        let path = port_socket(data, 7).unwrap();
        assert_eq!(path, data.join("p7"));
        let chardev = socket_chardev(Path::new("a,b/p7"), 7);
        assert_eq!(chardev, "socket,id=port7,path=a,,b/p7,server=on,wait=off");
    }

    #[test]
    fn a_too_long_socket_path_fails_with_its_length() {
        let data = PathBuf::from("x".repeat(SOCKET_PATH_LIMIT));
        let error = port_socket(&data, LAST_PORT).unwrap_err();
        assert!(error.contains("the limit is 107"), "{error}");
        assert!(port_socket(&PathBuf::from("x".repeat(SOCKET_PATH_LIMIT - 4)), LAST_PORT).is_ok());
    }
}
