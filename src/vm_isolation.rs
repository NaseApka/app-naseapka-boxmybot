//! Isolation of the emulator on Linux (spec ubuntu.md §Spuštění v izolaci,
//! `sandbox/R7`). The core starts this program again with a hidden switch; the
//! new process restricts itself and turns into the bundled emulator. There is
//! no way to start the emulator without it.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::ErrorKind;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use landlock::{
    ABI, Access, AccessFs, AccessNet, BitFlags, CompatLevel, Compatible, PathBeneath, PathFd,
    Ruleset, RulesetAttr, RulesetCreatedAttr, RulesetStatus, Scope,
};
use nix::libc;
use seccompiler::{
    BpfProgram, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter,
    SeccompRule, TargetArch,
};

/// First argument of the isolated process; not in the help.
pub const SWITCH: &str = "--isolated-emulator";
pub const LOADER: &str = "ld-musl-x86_64.so.1";
pub const EMULATOR: &str = "qemu-system-x86_64";
pub const KVM: &str = "/dev/kvm";

/// What the isolated process may reach, from the arguments of the core.
struct Place {
    /// Process id of the core.
    parent: i32,
    /// Folder `vm` of the installation.
    image: PathBuf,
    /// Disks of Linux.
    data: PathBuf,
    /// Where the emulator makes the sockets of its ports.
    sockets: PathBuf,
}

/// The program of the bundled QEMU run by the bundled loader, with the
/// bundled libraries only.
pub fn bundled(qemu: &Path, program: &str) -> Command {
    let mut command = Command::new(qemu.join(LOADER));
    command
        .env_clear()
        .arg("--library-path")
        .arg(qemu.join("lib"))
        .arg(qemu.join(program));
    command
}

/// The command the core starts; `args` are for the emulator.
pub fn command(launcher: &Path, image: &Path, data: &Path, sockets: &Path) -> Command {
    let mut command = Command::new(launcher);
    command
        .env_clear()
        .arg(SWITCH)
        .arg(std::process::id().to_string())
        .args([image, data, sockets]);
    command
}

/// Whether the processor can run Linux directly (`sandbox/R2`).
pub fn kvm_available() -> bool {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(KVM)
        .is_ok()
}

/// The isolated process: returns only when something failed.
pub fn enter(args: impl Iterator<Item = OsString>) -> String {
    match prepare(args) {
        Ok(mut command) => format!("the emulator did not start: {}", command.exec()),
        Err(e) => format!("the emulator cannot be isolated: {e}"),
    }
}

fn prepare(mut args: impl Iterator<Item = OsString>) -> Result<Command, String> {
    let mut next = || args.next().ok_or("missing argument");
    let parent = next()?;
    let place = Place {
        parent: parent
            .to_str()
            .and_then(|p| p.parse().ok())
            .ok_or("wrong parent")?,
        image: next()?.into(),
        data: next()?.into(),
        sockets: next()?.into(),
    };
    // Only the emulator of this installation; tests have theirs elsewhere.
    let own = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("vm");
    if !cfg!(debug_assertions) && place.image != own {
        return Err("not the emulator of this installation".into());
    }
    end_with_parent(place.parent)?;
    close_inherited()?;
    nix::sys::prctl::set_no_new_privs().map_err(|e| format!("no_new_privs: {e}"))?;
    limit_files(&place).map_err(|e| format!("Landlock: {e}"))?;
    let filter = socket_filter().map_err(|e| format!("seccomp: {e}"))?;
    seccompiler::apply_filter(&filter).map_err(|e| format!("seccomp: {e}"))?;
    verify()?;
    let mut command = bundled(&place.image.join("qemu"), EMULATOR);
    command
        .args(args)
        .args(["-sandbox", "on,elevateprivileges=deny,spawn=deny"]);
    Ok(command)
}

fn end_with_parent(parent: i32) -> Result<(), String> {
    nix::sys::prctl::set_pdeathsig(nix::sys::signal::Signal::SIGKILL)
        .map_err(|e| format!("pdeathsig: {e}"))?;
    // It may have ended before the line above.
    if nix::unistd::getppid().as_raw() != parent {
        return Err("the app has ended".into());
    }
    Ok(())
}

fn close_inherited() -> Result<(), String> {
    let open: Vec<i32> = std::fs::read_dir("/proc/self/fd")
        .map_err(|e| format!("/proc/self/fd: {e}"))?
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
        .collect();
    for fd in open.into_iter().filter(|fd| *fd > 2) {
        // The one of the listing is closed by now.
        let _ = nix::unistd::close(fd);
    }
    Ok(())
}

fn limit_files(place: &Place) -> Result<(), Box<dyn std::error::Error>> {
    let read: BitFlags<AccessFs> = AccessFs::ReadFile.into();
    let write = read | AccessFs::WriteFile | AccessFs::Truncate;
    let qemu = place.image.join("qemu");
    let mut allowed = vec![
        (qemu.clone(), read | AccessFs::ReadDir),
        (qemu.join(LOADER), read | AccessFs::Execute),
        (place.image.join("kernel"), read),
        (place.image.join("initramfs"), read),
        (place.image.join("linux.img"), read),
        (place.data.join("host_key"), read),
        (place.data.join("client_key"), read),
        (place.data.join("data.qcow2"), write),
        (
            place.sockets.clone(),
            read | AccessFs::WriteFile | AccessFs::MakeSock | AccessFs::RemoveFile,
        ),
        ("/dev/urandom".into(), read),
    ];
    for disk in [crate::vm_process::SWAP, crate::vm_process::SYSTEM_DISK] {
        let disk = place.data.join(disk);
        if disk.exists() {
            allowed.push((disk, write));
        }
    }
    if kvm_available() {
        allowed.push((KVM.into(), write | AccessFs::IoctlDev));
    }
    let mut rules = Ruleset::default()
        // Without these the emulator does not start.
        .set_compatibility(CompatLevel::HardRequirement)
        .handle_access(AccessFs::from_all(ABI::V4))?
        .handle_access(AccessNet::from_all(ABI::V4))?
        // What only newer systems can do.
        .set_compatibility(CompatLevel::BestEffort)
        .handle_access(AccessFs::IoctlDev)?
        .scope(Scope::from_all(ABI::V6))?
        .create()?;
    for (path, access) in allowed {
        let file = PathFd::new(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        rules = rules.add_rule(PathBeneath::new(file, access))?;
    }
    if rules.restrict_self()?.ruleset == RulesetStatus::NotEnforced {
        return Err("not supported by this system".into());
    }
    Ok(())
}

/// Sockets only local streams, and no connecting: the emulator only listens,
/// while the services of the user (D-Bus) are local sockets too.
fn socket_filter() -> Result<BpfProgram, seccompiler::BackendError> {
    /// The second way to call the system on x86-64 (x32) has this bit.
    const X32: i64 = 0x4000_0000;
    let when = |argument, op, value| {
        SeccompCondition::new(argument, SeccompCmpArgLen::Dword, op, value)
            .and_then(|condition| SeccompRule::new(vec![condition]))
    };
    let mut sockets = vec![when(0, SeccompCmpOp::Ne, libc::AF_UNIX as u64)?];
    for kind in [
        libc::SOCK_DGRAM,
        libc::SOCK_RAW,
        libc::SOCK_RDM,
        libc::SOCK_SEQPACKET,
        libc::SOCK_DCCP,
        10, // SOCK_PACKET, obsolete
    ] {
        sockets.push(when(1, SeccompCmpOp::MaskedEq(0xf), kind as u64)?);
    }
    // An empty list of rules matches every call.
    let mut denied = BTreeMap::new();
    for (call, rules) in [
        (libc::SYS_socket, sockets),
        (libc::SYS_connect, vec![]),
        // Would do the same past the filter.
        (libc::SYS_io_uring_setup, vec![]),
    ] {
        denied.insert(call, rules.clone());
        denied.insert(call | X32, rules);
    }
    SeccompFilter::new(
        denied,
        SeccompAction::Allow,
        SeccompAction::Errno(libc::EPERM as u32),
        TargetArch::x86_64,
    )?
    .try_into()
}

/// The limits really hold: each of these must be refused.
fn verify() -> Result<(), String> {
    let refused = |what: &str, result: std::io::Result<()>| match result {
        Err(e) if e.kind() == ErrorKind::PermissionDenied => Ok(()),
        Err(e) => Err(format!("{what}: {e}")),
        Ok(()) => Err(format!("{what} is not refused")),
    };
    refused(
        "a file outside",
        std::fs::File::open("/etc/passwd").map(drop),
    )?;
    refused(
        "a network socket",
        std::net::UdpSocket::bind("127.0.0.1:0").map(drop),
    )?;
    refused(
        "a network connection",
        std::net::TcpListener::bind("127.0.0.1:0").map(drop),
    )?;
    refused(
        "a local service",
        std::os::unix::net::UnixStream::connect("/run/no-such-service").map(drop),
    )
}

/// The running emulator is restricted (checked by the core before the first
/// request).
pub fn is_isolated(pid: u32) -> Result<(), String> {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status"))
        .map_err(|e| format!("/proc/{pid}/status: {e}"))?;
    let has = |name: &str, value: &str| {
        status
            .lines()
            .filter_map(|line| line.split_once(':'))
            .any(|(n, v)| n == name && v.trim() == value)
    };
    if has("Seccomp", "2") && has("NoNewPrivs", "1") {
        Ok(())
    } else {
        Err("the emulator runs without isolation".into())
    }
}
