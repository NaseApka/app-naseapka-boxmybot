//! Single instance and the pipe between the core and window processes
//! (SPEC.md §Běh na pozadí s ikonou). The protocol is one JSON message per
//! line. The core holds a lock file; the endpoint file next to it carries the
//! address of the pipe: on Windows a random name, so nobody else can guess and
//! occupy it in advance; elsewhere a socket file in a directory only the user
//! may enter.

use std::fs::{File, TryLockError};
#[cfg(windows)]
use std::hash::{BuildHasher, RandomState};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use interprocess::local_socket::{ListenerOptions, Name, Stream, prelude::*};
use serde::{Deserialize, Serialize};

use crate::i18n::{tr, tr_args};
use crate::update::UpdateStatus;

const LOCK_FILE: &str = "core.lock";
const ENDPOINT_FILE: &str = "core.endpoint";
/// Version of the running core; cores before 0.3.0 do not write it.
const VERSION_FILE: &str = "core.version";
/// Directory of the socket outside Windows; only the user may enter it.
#[cfg(unix)]
const SOCKET_DIR: &str = "core-socket";

/// What the user confirms while background commands of agents run
/// (`ui/R6`, `sandbox/R11`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Confirm {
    StopLinux,
    Quit,
}

/// Messages between processes. The app adds its own variants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Message {
    // --- to the core ---
    /// Another start of the app: open or focus the window.
    Open,
    /// The installer or uninstaller needs the app to quit.
    Shutdown,
    /// Like `Shutdown`, but running work of the app is confirmed by the user
    /// first (SPEC.md §Instalátor pro Windows).
    ShutdownConfirm,
    /// The user's answer to `ConfirmQuit`.
    QuitAnswer {
        confirmed: bool,
    },
    /// The window process introduces itself.
    WindowReady,
    /// The window saved settings; the core loads them again.
    SettingsChanged,
    InstallUpdate,
    /// "Repair the app" in Settings.
    RepairApp,
    /// First closing of the window: tell the user the app keeps running.
    CloseHint,
    /// The user decided a request of an agent for a domain.
    DecideDomain(crate::domain_requests::Decision),
    /// The user changed allowed addresses of a project.
    ChangeNetwork {
        folder: std::path::PathBuf,
        change: crate::store::NetworkChange,
    },
    /// The user decided a request of an agent for a project.
    DecideProject(crate::project_requests::Decision),
    /// The user decided a request of an agent for an add-on (`addons/R2`).
    DecideAddon(crate::addons::Decision),
    /// Nainstalovat or Odinstalovat in the settings (`addons/R3`).
    InstallAddon(String),
    /// Opravit at a failed step of the diagnostics (`repair/R3`).
    RepairSystem,
    RepairAddon(String),
    UninstallAddon(String),
    /// Zastavit práci in the window (`ui/R14`).
    StopWork,
    /// Pokračovat after it.
    ResumeWork,
    /// The user added, replaced or deleted a secret of a project.
    ChangeSecret {
        folder: std::path::PathBuf,
        change: crate::project_secrets::SecretChange,
    },
    /// The user changed, tested or confirmed a remote server.
    #[cfg(feature = "mcp")]
    ChangeRemote {
        folder: std::path::PathBuf,
        change: crate::remote_service::RemoteChange,
    },
    /// Obnovit prostředí (`false`) or Smazat projekt (`true`), confirmed.
    #[cfg(feature = "mcp")]
    ProjectOp {
        folder: std::path::PathBuf,
        delete: bool,
        /// Smazat i profil prohlížeče (`projects/R8`).
        #[serde(default)]
        delete_profile: bool,
    },
    /// A choice about profiles of the browser (`browser/R10`, `browser/R8`).
    #[cfg(feature = "mcp")]
    Profile(crate::browser_profiles::ProfileAction),
    /// Its result: the address of the window of the browser, or a refusal.
    #[cfg(feature = "mcp")]
    ProfileDone(Result<Option<String>, String>),
    /// Uzavřít projekt (`projects/R19`).
    #[cfg(feature = "mcp")]
    CloseProject {
        folder: std::path::PathBuf,
    },
    /// Result of closing a project, for its detail.
    #[cfg(feature = "mcp")]
    ProjectClosed(Result<crate::closing::Closed, (std::path::PathBuf, String)>),
    /// The detail of a project opened: measure its home if it is out of
    /// date and Linux runs (`sandbox/R13`).
    #[cfg(feature = "mcp")]
    MeasureHome {
        folder: std::path::PathBuf,
    },
    /// The user added, removed or used a template.
    #[cfg(feature = "mcp")]
    Template(crate::templates_ui::TemplateAction),
    /// A change of a secret failed (U-82).
    SecretFailed(crate::project_secrets::SecretFailed),
    /// Result of Vyzkoušet připojení.
    #[cfg(feature = "mcp")]
    RemoteTested(crate::remote_service::TestResult),
    /// Work on projects for the window (`ui/R13`).
    #[cfg(feature = "mcp")]
    Activity(crate::activity::Snapshot),
    /// Vypnout Linux from the window, confirmed.
    StopLinux,
    /// The icon asked for this while commands of agents run: confirm it.
    Confirm(Confirm),
    /// Choice of the welcome screen (`ui/R11`).
    /// Pokračovat on the welcome screen: the licence is accepted (`ui/R11`).
    AcceptLicense,
    /// The notice about Linux without KVM was read.
    SlowLinuxNoted,
    /// Zapnout git in the detail of a project (`github/R12`).
    InitGit {
        folder: std::path::PathBuf,
    },
    /// Zapnout zálohu (with the chosen repository) or Vypnout zálohu in the
    /// detail of a project (`github/R3`, `github/R9`, `github/R10`).
    Backup {
        folder: std::path::PathBuf,
        on: bool,
        existing: Option<String>,
    },
    /// Přidat a protected file from GitHub the user saw (`github/R11`).
    AddWithheld {
        folder: std::path::PathBuf,
        path: String,
        sha: String,
    },
    /// Změny a verze in the detail: read the status, or carry out `op`
    /// (`github/R15`).
    #[cfg(feature = "mcp")]
    GitView {
        folder: std::path::PathBuf,
        op: Option<crate::git_changes::Op>,
    },
    /// Záloha nastavení: write now, after a change of its setup or Zkusit
    /// znovu (`backup/R6`).
    SettingsBackupNow,
    /// Stáhnout projekty: repositories the user chose (`github/R6`).
    Download(Vec<String>),
    /// Progress of the download, to the window.
    #[cfg(feature = "mcp")]
    Downloads(Vec<crate::downloads::Progress>),
    /// Zamítnout an agent's request for a backup (`github/R10`).
    DenyBackup {
        folder: std::path::PathBuf,
    },
    /// Projects whose agent asks for a backup, to the window.
    BackupRequests(Vec<std::path::PathBuf>),
    /// New versions of templates waiting for the user, to the window.
    #[cfg(feature = "mcp")]
    TemplateRequests(Vec<crate::template_updates::UpdateRequest>),
    /// The preview of a pasted link the core read, to the window; without
    /// the link (`templates/R10`).
    #[cfg(feature = "mcp")]
    TemplatePreview(Result<crate::template_updates::LinkPreview, String>),
    /// Zkontrolovat, že vše funguje (`ui/R5`).
    RunDiagnostics,
    /// The user closed the check (U-40).
    StopDiagnostics,
    #[cfg(feature = "mcp")]
    Problems(Vec<crate::health::Problem>),
    /// Closed by the user.
    #[cfg(feature = "mcp")]
    DismissProblem(crate::health::Problem),
    /// The test page was opened in the user's browser now (`ui/R10`).
    DiagnosticsPageOpened,
    /// Progress of the diagnostics, to the window and to `--test`.
    Diagnostics(crate::diagnostics::Report),
    /// The user removed an agent's access to a project: all its grants.
    RevokeGrants {
        project_id: String,
        /// The name the window shows (`agents::display_name`).
        agent: String,
    },
    /// The user turned a published server off.
    Unpublish {
        folder: std::path::PathBuf,
        linux_port: u16,
    },
    /// A connector introduces itself; after `ConnectorAccepted` the pipe
    /// carries MCP messages (SPEC.md §Místní MCP server). Connectors may be
    /// older than the core: the three messages must not change.
    ConnectorHello {
        version: String,
        protocol: u32,
    },
    // --- from the core ---
    ConnectorAccepted,
    ConnectorRejected {
        reason: String,
    },
    /// Answer to `Open` and `WindowReady`.
    Accepted,
    /// Answer to `WindowReady` when another window is already open.
    Rejected,
    Focus,
    /// The app is quitting, the window must close. To a `ShutdownConfirm`:
    /// confirmed, the core quits now.
    Quit,
    /// To the window: ask the user whether to stop the running work.
    ConfirmQuit {
        text: String,
    },
    /// To a `ShutdownConfirm`: the user is being asked.
    QuitAsked,
    /// To a `ShutdownConfirm`: the user keeps the app running.
    QuitCancelled,
    Update(UpdateStatus),
    /// Requests of agents for a domain waiting for the user, after every change.
    DomainRequests(Vec<crate::domain_requests::View>),
    /// Whether the work is stopped, after every change.
    WorkStopped(bool),
    /// Requests of agents for a project waiting for the user.
    ProjectRequests(Vec<crate::project_requests::View>),
    /// Requests for add-ons and their state, after every change.
    Addons(crate::addons::Info),
    /// Servers of projects published on this computer, after every change.
    Published(Vec<crate::ports::PublishedAddress>),
    /// Projects whose folder disappeared, after every change.
    Missing(Vec<crate::missing::Missing>),
    /// The user's choice for a missing project.
    ResolveMissing(crate::missing::Resolve),
    /// A part of the app the system refused to run, or `None`.
    LinuxBlocked(Option<crate::antivirus::Blocked>),
}

/// The running core; the lock is held until the value is dropped.
#[derive(Debug)]
pub struct Primary {
    lock: File,
    dir: PathBuf,
}

/// Tries to become the only core of this user. `None`: another one runs.
pub fn acquire(dir: &Path) -> Result<Option<Primary>, String> {
    let path = dir.join(LOCK_FILE);
    let describe = |e: io::Error| {
        tr_args(
            "lock-failed",
            &[
                ("path", path.display().to_string().into()),
                ("reason", e.to_string().into()),
            ],
        )
    };
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(describe)?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Error(e)) => return Err(describe(e)),
    }
    // A crashed core may have left its endpoint behind.
    for file in [ENDPOINT_FILE, VERSION_FILE] {
        match std::fs::remove_file(dir.join(file)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(describe(e)),
            _ => {}
        }
    }
    Ok(Some(Primary {
        lock,
        dir: dir.to_path_buf(),
    }))
}

/// Waits until the previous version has ended and takes its place (SPEC.md
/// §Aktualizace na Linuxu). It quits only after starting the new one, so
/// nothing is handed over to it.
pub fn acquire_after_update(dir: &Path, timeout: Duration) -> Result<Primary, String> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(primary) = acquire(dir)? {
            return Ok(primary);
        }
        if Instant::now() >= deadline {
            return Err(tr("previous-version-still-running"));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

impl Drop for Primary {
    fn drop(&mut self) {
        // Leftovers are harmless: the next core removes them.
        let _ = std::fs::remove_file(self.dir.join(ENDPOINT_FILE));
        let _ = std::fs::remove_file(self.dir.join(VERSION_FILE));
        #[cfg(unix)]
        let _ = std::fs::remove_file(self.dir.join(SOCKET_DIR).join("core.sock"));
        // Closing the file is not enough: a process being started right now
        // holds a copy of it until it executes its program.
        let _ = self.lock.unlock();
    }
}

pub type ConnId = u64;

/// What happened on a connection to the core.
#[derive(Debug)]
pub enum ConnEvent {
    Opened(Sender),
    Message(Message),
    /// The connection now belongs to the MCP server; `Closed` follows.
    #[cfg(feature = "mcp")]
    Connector(Connector),
    Closed,
}

/// Connection of a connector that waits for an answer.
#[cfg(feature = "mcp")]
#[derive(Debug)]
pub struct Connector {
    pub sender: Sender,
    pub receiver: Receiver,
    pub version: String,
    pub protocol: u32,
}

/// Sending side of a connection, usable from any thread.
#[derive(Debug, Clone)]
pub struct Sender {
    stream: Arc<Stream>,
    /// Messages of different threads must not mix within a line.
    writing: Arc<Mutex<()>>,
}

impl Sender {
    pub fn send(&self, message: &Message) -> io::Result<()> {
        self.send_line(&serde_json::to_string(message)?)
    }

    /// One line as it is; the line end is added.
    pub fn send_line(&self, line: &str) -> io::Result<()> {
        let line = format!("{}\n", line.trim_end());
        let _writing = self.writing.lock().unwrap();
        (&*self.stream).write_all(line.as_bytes())
    }
}

/// Receiving side of a connection.
#[derive(Debug)]
pub struct Receiver(BufReader<ReadSide>);

#[derive(Debug)]
struct ReadSide(Arc<Stream>);

impl Read for ReadSide {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&*self.0).read(buf)
    }
}

impl Receiver {
    /// Next message; `None` when the other side closed the connection.
    pub fn receive(&mut self) -> io::Result<Option<Message>> {
        match self.receive_line()? {
            Some(line) => Ok(Some(serde_json::from_str(&line)?)),
            None => Ok(None),
        }
    }

    /// Next line as it is; `None` when the other side closed the connection.
    pub fn receive_line(&mut self) -> io::Result<Option<String>> {
        let mut line = String::new();
        match self.0.read_line(&mut line) {
            Ok(0) => Ok(None),
            Ok(_) => Ok(Some(line)),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
                ) =>
            {
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }
}

fn split(stream: Stream) -> (Sender, Receiver) {
    let stream = Arc::new(stream);
    (
        Sender {
            stream: stream.clone(),
            writing: Arc::new(Mutex::new(())),
        },
        Receiver(BufReader::new(ReadSide(stream))),
    )
}

/// Address of a new listener, written into the endpoint file.
#[cfg(windows)]
fn new_address(_dir: &Path) -> io::Result<String> {
    let part = || RandomState::new().hash_one(std::process::id());
    Ok(format!(
        "{}-{:016x}{:016x}",
        crate::APP_NAME,
        part(),
        part()
    ))
}

/// A socket file in a directory of mode 0700: other users cannot reach it.
/// A leftover of a crashed core is removed (the lock is ours).
#[cfg(unix)]
fn new_address(dir: &Path) -> io::Result<String> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    let socket_dir = dir.join(SOCKET_DIR);
    match std::fs::DirBuilder::new().mode(0o700).create(&socket_dir) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
        _ => {}
    }
    // An existing directory may have been made by somebody else.
    std::fs::set_permissions(&socket_dir, std::fs::Permissions::from_mode(0o700))?;
    let path = socket_dir.join("core.sock");
    match std::fs::remove_file(&path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    path.into_os_string()
        .into_string()
        .map_err(|_| io::Error::other("the cache directory is not valid UTF-8"))
}

fn to_name(address: &str) -> io::Result<Name<'_>> {
    #[cfg(windows)]
    return address.to_ns_name::<interprocess::local_socket::GenericNamespaced>();
    #[cfg(unix)]
    return address.to_fs_name::<interprocess::local_socket::GenericFilePath>();
}

/// Only the owner (the signed-in user) may use the pipe.
#[cfg(windows)]
fn owner_only(options: ListenerOptions<'_>) -> io::Result<ListenerOptions<'_>> {
    use interprocess::os::windows::local_socket::ListenerOptionsExt;
    use interprocess::os::windows::security_descriptor::SecurityDescriptor;
    use widestring::u16cstr;
    let sd = SecurityDescriptor::deserialize(u16cstr!("D:P(A;;GA;;;OW)"))?;
    Ok(options.security_descriptor(sd))
}

/// The directory of the socket guards it (`new_address`); the socket itself
/// gets 0600 as well.
#[cfg(all(unix, not(target_os = "macos")))]
fn owner_only(options: ListenerOptions<'_>) -> io::Result<ListenerOptions<'_>> {
    use interprocess::os::unix::local_socket::ListenerOptionsExt;
    Ok(options.mode(0o600))
}

/// macOS cannot set the mode of a socket (fchmod fails): the 0700 directory
/// from `new_address` alone keeps other users out.
#[cfg(target_os = "macos")]
fn owner_only(options: ListenerOptions<'_>) -> io::Result<ListenerOptions<'_>> {
    Ok(options)
}

/// Accepts connections on background threads and reports them to `on_event`.
pub fn serve<F>(primary: &Primary, on_event: F) -> io::Result<()>
where
    F: Fn(ConnId, ConnEvent) + Send + Sync + 'static,
{
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let name = new_address(&primary.dir)?;
    let options = ListenerOptions::new().name(to_name(&name)?);
    let listener = owner_only(options)?.create_sync()?;
    // Write and rename: a client never reads a half-written name.
    let endpoint = primary.dir.join(ENDPOINT_FILE);
    let temp = endpoint.with_extension("tmp");
    std::fs::write(&temp, &name)?;
    std::fs::rename(&temp, &endpoint)?;
    std::fs::write(primary.dir.join(VERSION_FILE), crate::VERSION)?;

    let on_event = Arc::new(on_event);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let stream = match stream {
                Ok(stream) => stream,
                Err(e) => {
                    crate::events::error("ipc", "connection-failed")
                        .io(&e)
                        .send();
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    continue;
                }
            };
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let on_event = on_event.clone();
            std::thread::spawn(move || {
                let (sender, mut receiver) = split(stream);
                #[cfg(feature = "mcp")]
                let connector = sender.clone();
                on_event(id, ConnEvent::Opened(sender));
                loop {
                    match receiver.receive() {
                        #[cfg(feature = "mcp")]
                        Ok(Some(Message::ConnectorHello { version, protocol })) => {
                            on_event(
                                id,
                                ConnEvent::Connector(Connector {
                                    sender: connector,
                                    receiver,
                                    version,
                                    protocol,
                                }),
                            );
                            break;
                        }
                        Ok(Some(message)) => on_event(id, ConnEvent::Message(message)),
                        Ok(None) => break,
                        Err(e) => {
                            crate::events::error("ipc", "invalid-message").io(&e).send();
                            break;
                        }
                    }
                }
                on_event(id, ConnEvent::Closed);
            });
        }
    });
    Ok(())
}

/// Connects to the running core.
pub fn connect(dir: &Path) -> io::Result<(Sender, Receiver)> {
    let name = std::fs::read_to_string(dir.join(ENDPOINT_FILE))?;
    let stream = Stream::connect(to_name(name.trim())?)?;
    Ok(split(stream))
}

/// Asks the running core to open its window; `Ok` only after it confirmed.
pub fn request_open(dir: &Path) -> io::Result<()> {
    let (sender, mut receiver) = connect(dir)?;
    sender.send(&Message::Open)?;
    match receiver.receive()? {
        Some(Message::Accepted) => Ok(()),
        other => Err(io::Error::other(format!("unexpected answer {other:?}"))),
    }
}

pub use crate::cli::QuitOutcome;

/// Whether a core of an older version runs: one that listens but did not
/// write its version (before 0.3.0), or wrote a lower one (spec
/// features/app/distribution.md §Aktualizace).
pub fn older_core_runs(dir: &Path) -> bool {
    if connect(dir).is_err() {
        return false;
    }
    let running = current_version(dir);
    is_older(running.as_deref().map(str::trim), crate::VERSION)
}

/// The version the listening core wrote right after its endpoint. One older
/// than the endpoint was left by a core that did not end cleanly, and the
/// core listening now (before 0.3.0) does not write any (U-119).
fn current_version(dir: &Path) -> Option<String> {
    let written = |name: &str| {
        std::fs::metadata(dir.join(name))
            .and_then(|m| m.modified())
            .ok()
    };
    let (version, endpoint) = (written(VERSION_FILE)?, written(ENDPOINT_FILE)?);
    if version < endpoint {
        return None;
    }
    std::fs::read_to_string(dir.join(VERSION_FILE)).ok()
}

/// `running` is older than `mine`; an unknown or unreadable version counts
/// as older, a newer or equal one does not.
pub fn is_older(running: Option<&str>, mine: &str) -> bool {
    fn parse(v: &str) -> Option<Vec<u64>> {
        let core = v.split(['-', '+']).next()?;
        core.split('.').map(|p| p.parse().ok()).collect()
    }
    match (running.and_then(parse), parse(mine)) {
        (Some(running), Some(mine)) => running < mine,
        (None, _) => true,
        (Some(_), None) => false,
    }
}

/// Asks the running core to quit and waits until it is gone. With `confirm`
/// the core may first ask the user about running work; the wait for the
/// answer has no limit, `timeout` applies to the quitting itself.
/// How long a core may keep silent to `ShutdownConfirm` before it counts
/// as one that does not know it.
const OLD_CORE_SILENCE: Duration = Duration::from_secs(2);

pub fn request_quit(dir: &Path, timeout: Duration, confirm: bool) -> Result<QuitOutcome, String> {
    if !dir.exists() {
        return Ok(QuitOutcome::NotRunning); // the app has never run
    }
    let mut deadline = Some(Instant::now() + timeout);
    // Keep the sender: a closed connection could lose the message.
    let mut asked: Option<(Sender, std::sync::mpsc::Receiver<Message>)> = None;
    // A core older than 0.2.0 does not know `ShutdownConfirm` and keeps
    // silent; it gets the plain `Shutdown` it knows (U-119). It has no
    // background commands to confirm.
    let mut confirm = confirm;
    let mut answered = false;
    let mut asked_at = Instant::now();
    loop {
        // Taking the lock proves that the core has ended.
        if acquire(dir)?.is_some() {
            return Ok(if asked.is_some() {
                QuitOutcome::Stopped
            } else {
                QuitOutcome::NotRunning
            });
        }
        if let Some((_, answers)) = &asked {
            while let Ok(answer) = answers.try_recv() {
                answered = true;
                match answer {
                    Message::QuitAsked => deadline = None,
                    Message::Quit => deadline = Some(Instant::now() + timeout),
                    Message::QuitCancelled => return Ok(QuitOutcome::Cancelled),
                    _ => {}
                }
            }
        }
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return Err(tr("core-still-running"));
        }
        if confirm && asked.is_some() && !answered && asked_at.elapsed() >= OLD_CORE_SILENCE {
            confirm = false;
            asked = None;
        }
        // A core that is just starting does not listen yet, so keep trying.
        if asked.is_none()
            && let Ok((sender, mut receiver)) = connect(dir)
        {
            let message = if confirm {
                Message::ShutdownConfirm
            } else {
                Message::Shutdown
            };
            if sender.send(&message).is_ok() {
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    while let Ok(Some(message)) = receiver.receive() {
                        if tx.send(message).is_err() {
                            return;
                        }
                    }
                });
                asked = Some((sender, rx));
                asked_at = Instant::now();
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn only_an_older_or_unknown_core_counts_as_older() {
        assert!(is_older(None, "0.3.0"));
        assert!(is_older(Some("garbage"), "0.3.0"));
        assert!(is_older(Some("0.2.0"), "0.3.0"));
        assert!(is_older(Some("0.2.9"), "0.10.0"));
        assert!(!is_older(Some("0.3.0"), "0.3.0"));
        assert!(!is_older(Some("0.3.0-rc.1"), "0.3.0"));
        assert!(!is_older(Some("0.4.0"), "0.3.0"));
    }

    #[test]
    fn a_version_left_before_the_endpoint_does_not_count() {
        // U-119: a core before 0.3.0 does not write its version.
        let dir = TempDir::new("stale-version");
        std::fs::write(dir.0.join(VERSION_FILE), crate::VERSION).unwrap();
        std::thread::sleep(Duration::from_millis(50));
        std::fs::write(dir.0.join(ENDPOINT_FILE), "name").unwrap();
        assert_eq!(current_version(&dir.0), None);
        std::thread::sleep(Duration::from_millis(50));
        std::fs::write(dir.0.join(VERSION_FILE), crate::VERSION).unwrap();
        assert_eq!(current_version(&dir.0).as_deref(), Some(crate::VERSION));
    }

    #[test]
    fn no_listening_core_is_not_older() {
        let dir = TempDir::new("older-none");
        assert!(!older_core_runs(&dir.0));
    }

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("ipc-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn only_one_primary_and_released_after_drop() {
        let dir = TempDir::new("lock");
        let first = acquire(&dir.0).unwrap().unwrap();
        assert!(acquire(&dir.0).unwrap().is_none());
        drop(first);
        // Another test may fork a child while the lock is open; the child
        // keeps it only until its exec, so allow a moment.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while acquire(&dir.0).unwrap().is_none() {
            assert!(std::time::Instant::now() < deadline, "lock not released");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// A process being started holds copies of the open files until it executes
    /// its program; a copy of the lock must not keep it held.
    #[test]
    fn lock_is_released_even_with_a_copy_of_its_file_open() {
        let dir = TempDir::new("copy");
        let first = acquire(&dir.0).unwrap().unwrap();
        let _copy = first.lock.try_clone().unwrap();
        drop(first);
        assert!(acquire(&dir.0).unwrap().is_some());
    }

    #[test]
    fn after_update_waits_for_the_previous_version() {
        let dir = TempDir::new("after-update");
        let previous = acquire(&dir.0).unwrap().unwrap();
        let ends = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            drop(previous);
        });
        assert!(acquire_after_update(&dir.0, Duration::from_secs(5)).is_ok());
        ends.join().unwrap();
    }

    #[test]
    fn after_update_reports_a_previous_version_that_does_not_end() {
        let dir = TempDir::new("after-update-stuck");
        let _previous = acquire(&dir.0).unwrap().unwrap();
        assert!(acquire_after_update(&dir.0, Duration::from_millis(300)).is_err());
    }

    #[test]
    fn stale_endpoint_is_removed() {
        let dir = TempDir::new("stale");
        std::fs::write(dir.0.join(ENDPOINT_FILE), "gone").unwrap();
        let _primary = acquire(&dir.0).unwrap().unwrap();
        let err = connect(&dir.0).err().unwrap();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn second_start_is_confirmed_by_the_core() {
        let dir = TempDir::new("open");
        let primary = acquire(&dir.0).unwrap().unwrap();
        let sender = Mutex::new(None);
        serve(&primary, move |_, event| match event {
            ConnEvent::Opened(s) => *sender.lock().unwrap() = Some(s),
            ConnEvent::Message(Message::Open) => {
                let guard = sender.lock().unwrap();
                guard.as_ref().unwrap().send(&Message::Accepted).unwrap();
            }
            _ => {}
        })
        .unwrap();
        request_open(&dir.0).unwrap();
    }

    #[test]
    fn quit_request_waits_for_the_core_to_end() {
        let dir = TempDir::new("quit");
        assert_eq!(
            request_quit(&dir.0.join("missing"), Duration::ZERO, false).unwrap(),
            QuitOutcome::NotRunning
        );
        let primary = acquire(&dir.0).unwrap().unwrap();
        let (tx, rx) = mpsc::channel();
        serve(&primary, move |_, event| {
            if let ConnEvent::Message(message) = event {
                tx.send(message).unwrap();
            }
        })
        .unwrap();
        let core = std::thread::spawn(move || {
            assert_eq!(rx.recv().unwrap(), Message::Shutdown);
            std::thread::sleep(Duration::from_millis(200));
            drop(primary);
        });
        assert_eq!(
            request_quit(&dir.0, Duration::from_secs(5), false).unwrap(),
            QuitOutcome::Stopped
        );
        core.join().unwrap();
    }

    /// While the user is asked the limit does not run; the answer decides.
    #[test]
    fn confirmed_quit_waits_for_the_user() {
        for confirmed in [false, true] {
            let dir = TempDir::new(if confirmed {
                "confirm-yes"
            } else {
                "confirm-no"
            });
            let primary = acquire(&dir.0).unwrap().unwrap();
            let (tx, rx) = mpsc::channel();
            serve(&primary, move |_, event| {
                if let ConnEvent::Opened(sender) = event {
                    tx.send(sender).unwrap();
                }
            })
            .unwrap();
            let core = std::thread::spawn(move || {
                let sender = rx.recv().unwrap();
                sender.send(&Message::QuitAsked).unwrap();
                std::thread::sleep(Duration::from_millis(400));
                if confirmed {
                    sender.send(&Message::Quit).unwrap();
                    drop(primary);
                } else {
                    sender.send(&Message::QuitCancelled).unwrap();
                    std::thread::sleep(Duration::from_millis(200));
                }
            });
            let expected = if confirmed {
                QuitOutcome::Stopped
            } else {
                QuitOutcome::Cancelled
            };
            assert_eq!(
                request_quit(&dir.0, Duration::from_millis(150), true).unwrap(),
                expected
            );
            core.join().unwrap();
        }
    }

    #[test]
    fn an_old_core_without_confirmation_gets_a_plain_shutdown() {
        // U-119: cores before 0.2.0 ignore ShutdownConfirm.
        let dir = TempDir::new("old-core");
        let primary = acquire(&dir.0).unwrap().unwrap();
        let (tx, rx) = mpsc::channel();
        serve(&primary, move |_, event| {
            if let ConnEvent::Message(message) = event {
                let _ = tx.send(message);
            }
        })
        .unwrap();
        let core = std::thread::spawn(move || {
            loop {
                if rx.recv().unwrap() == Message::Shutdown {
                    drop(primary);
                    return;
                }
            }
        });
        assert_eq!(
            request_quit(&dir.0, Duration::from_secs(10), true).unwrap(),
            QuitOutcome::Stopped
        );
        core.join().unwrap();
    }

    #[test]
    fn quit_request_reports_a_stuck_core() {
        let dir = TempDir::new("stuck");
        let _primary = acquire(&dir.0).unwrap().unwrap();
        assert!(request_quit(&dir.0, Duration::from_millis(150), false).is_err());
    }

    #[test]
    fn both_directions_work_while_reading_and_close_is_reported() {
        let dir = TempDir::new("duplex");
        let primary = acquire(&dir.0).unwrap().unwrap();
        let (tx, rx) = mpsc::channel();
        serve(&primary, move |_, event| tx.send(event).unwrap()).unwrap();
        let (client, mut receiver) = connect(&dir.0).unwrap();
        let wait = Duration::from_secs(5);
        let ConnEvent::Opened(core) = rx.recv_timeout(wait).unwrap() else {
            panic!("expected Opened");
        };
        // The core's reader thread is blocked in a read during this send.
        core.send(&Message::Update(UpdateStatus::default()))
            .unwrap();
        assert!(matches!(
            receiver.receive().unwrap(),
            Some(Message::Update(_))
        ));
        client.send(&Message::SettingsChanged).unwrap();
        assert!(matches!(
            rx.recv_timeout(wait).unwrap(),
            ConnEvent::Message(Message::SettingsChanged)
        ));
        drop((client, receiver));
        assert!(matches!(rx.recv_timeout(wait).unwrap(), ConnEvent::Closed));
    }
}
