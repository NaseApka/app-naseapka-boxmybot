//! Linux of the app: when it starts and stops, projects and commands in it
//! (spec features/sandbox/linux.md, commands.md, runtime.md). The rest of the
//! core asks here and never touches the machine itself.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tokio::sync::OnceCell;

use crate::output::{BACKGROUND_LIMIT, BackgroundOutput, BackgroundRead, Masker};
use crate::project_fs::ProjectFs;
use crate::sftp;
use crate::vm_link::{Keys, Link, Stream};
use crate::vm_process::{self, LAST_PORT, MOUNT, Machine};

/// Linux turns itself off after this time without a call (`sandbox/R11`).
const IDLE: Duration = Duration::from_secs(30 * 60);
/// Then the emulator is ended by force.
const STOP: Duration = Duration::from_secs(20);
const WATCH: Duration = Duration::from_millis(500);
/// Port 1 belongs to the core (runtime.md §Spojení jádra s Linuxem).
const CONTROL_PORT: u8 = 1;
/// Preparing a project takes about a second.
const PROJECT_LIMIT: Duration = Duration::from_secs(60);
/// The output of an ended command arrives within this time.
const CONTROL_LIMIT: Duration = Duration::from_secs(10);
/// Kept of each stream of a finished command.
pub const STREAM_LIMIT: usize = 10_000_000;
/// After the program ends, its children may still hold the output open.
const LAST_WORDS: Duration = Duration::from_millis(300);
const FINISHED_KEPT: usize = 20;

const ENDED: &str = "Linux ended unexpectedly; call the tool again, it starts Linux";

pub struct Config {
    /// The emulator and the image, in the installation.
    pub image: PathBuf,
    /// Disks with homes of projects.
    pub data: PathBuf,
    /// Read before every start: the user may have changed it.
    pub memory_mb: Box<dyn Fn() -> Result<u32, String> + Send + Sync>,
    /// The way of projects to the internet; without it they have none.
    pub gate: Option<Arc<crate::gate::Gate>>,
}

/// Why Linux cannot be used right now.
#[derive(Debug, PartialEq, Eq)]
pub enum NotReady {
    /// Not an error: the agent asks again in a while (`sandbox/R10`).
    Starting,
    Failed(String),
}

enum Phase {
    Stopped,
    Starting(tokio::task::AbortHandle),
    Running(Arc<Running>),
    Stopping,
    /// The reason is told once, the next request starts Linux again.
    Failed(String),
}

struct Shared {
    config: Config,
    phase: Mutex<Phase>,
    last_use: Mutex<Instant>,
    calls: AtomicUsize,
    /// Told the result of every start (the window shows a blocked one).
    on_start: std::sync::OnceLock<StartListener>,
    /// Users the app has projects for, and what to do after removing one.
    users: std::sync::OnceLock<Users>,
}

struct Users {
    known: Box<dyn Fn() -> Result<std::collections::BTreeSet<String>, String> + Send + Sync>,
    removed: Box<dyn Fn(&str) + Send + Sync>,
}

/// How often sizes of homes are found out (`sandbox/R13`).
const MEASURE: Duration = Duration::from_secs(5 * 60);

pub use crate::linux_sizes::Sizes;

/// `du -sxk` lines: kilobytes and the home.
fn parse_du(listing: &str) -> std::collections::BTreeMap<String, u64> {
    listing
        .lines()
        .filter_map(|line| {
            let (kb, path) = line.split_once('\t')?;
            let user = path.strip_prefix("/home/")?.trim_end_matches('/');
            Some((user.to_owned(), kb.trim().parse::<u64>().ok()? * 1024))
        })
        .collect()
}

async fn measure(shared: &Arc<Shared>, running: &Arc<Running>) {
    let homes = match running.control("du -sxk /home/*/ 2>/dev/null; true").await {
        Ok(listing) => parse_du(&listing),
        Err(e) => {
            eprintln!("linux: sizes of homes: {e}");
            return;
        }
    };
    let data = &shared.config.data;
    let sizes = Sizes {
        at: crate::project_access::now(),
        homes,
        disk: std::fs::metadata(data.join("data.qcow2")).map_or(0, |m| m.len()),
    };
    let saved = serde_json::to_vec(&sizes)
        .map_err(|e| e.to_string())
        .and_then(|text| std::fs::write(Sizes::path(data), text).map_err(|e| e.to_string()));
    if let Err(e) = saved {
        eprintln!("linux: sizes: {e}");
    }
}

/// How often users in Linux are compared with the projects (`projects/R17`).
const RECONCILE: Duration = Duration::from_secs(60);

type StartListener = Box<dyn Fn(Result<(), &str>) + Send + Sync>;

#[derive(Clone)]
pub struct Linux(Arc<Shared>);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // Values are replaced whole, a panic elsewhere cannot leave them broken.
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl Linux {
    /// Calls `listener` after every start of Linux, with the error when it
    /// failed. Set once.
    pub fn set_start_listener(&self, listener: impl Fn(Result<(), &str>) + Send + Sync + 'static) {
        let _ = self.0.on_start.set(Box::new(listener));
    }

    /// Lets Linux remove users and homes of projects the app does not know
    /// (`projects/R17`): right after a start and then every minute. `known`
    /// are users of all projects with data; `removed` is told each removed
    /// one. Set once.
    pub fn set_users(
        &self,
        known: impl Fn() -> Result<std::collections::BTreeSet<String>, String> + Send + Sync + 'static,
        removed: impl Fn(&str) + Send + Sync + 'static,
    ) {
        let _ = self.0.users.set(Users {
            known: Box::new(known),
            removed: Box::new(removed),
        });
    }

    pub fn new(config: Config) -> Self {
        Self(Arc::new(Shared {
            config,
            phase: Mutex::new(Phase::Stopped),
            last_use: Mutex::new(Instant::now()),
            calls: AtomicUsize::new(0),
            on_start: std::sync::OnceLock::new(),
            users: std::sync::OnceLock::new(),
        }))
    }

    /// Linux for one call. Starts it when needed, never waits for it. Call
    /// it on the runtime of the core.
    pub fn ready(&self) -> Result<Call, NotReady> {
        *lock(&self.0.last_use) = Instant::now();
        let mut phase = lock(&self.0.phase);
        if let Phase::Running(running) = &*phase {
            if !running.machine.ended() {
                self.0.calls.fetch_add(1, Ordering::Relaxed);
                return Ok(Call {
                    running: running.clone(),
                    shared: self.0.clone(),
                    counted: true,
                });
            }
            *phase = Phase::Stopped;
        }
        if let Phase::Failed(reason) = &*phase {
            let reason = reason.clone();
            *phase = Phase::Stopped;
            return Err(NotReady::Failed(reason));
        }
        if matches!(*phase, Phase::Stopped) {
            // The task waits for `phase`, so it cannot finish before it is
            // written down as starting.
            let task = tokio::spawn(start(self.0.clone()));
            *phase = Phase::Starting(task.abort_handle());
        }
        Err(NotReady::Starting)
    }

    /// Linux only when it already runs; does not start it, does not keep it
    /// on and does not count as its use.
    pub fn current(&self) -> Option<Call> {
        let phase = lock(&self.0.phase);
        match &*phase {
            Phase::Running(running) if !running.machine.ended() => {
                self.0.calls.fetch_add(1, Ordering::Relaxed);
                Some(Call {
                    running: running.clone(),
                    shared: self.0.clone(),
                    counted: false,
                })
            }
            _ => None,
        }
    }

    /// Its image is missing, so every start fails.
    #[cfg(test)]
    pub fn without_image(dir: &Path) -> Self {
        Self::new(Config {
            image: dir.join("no-image"),
            data: dir.join("data"),
            memory_mb: Box::new(|| Ok(512)),
            gate: None,
        })
    }

    pub fn gate(&self) -> Option<Arc<crate::gate::Gate>> {
        self.0.config.gate.clone()
    }

    pub fn is_on(&self) -> bool {
        matches!(*lock(&self.0.phase), Phase::Starting(_) | Phase::Running(_))
    }

    /// Turns Linux off, also when it is only starting: properly, after
    /// `limit` by force.
    pub async fn stop(&self, limit: Duration) {
        let before = std::mem::replace(&mut *lock(&self.0.phase), Phase::Stopping);
        match before {
            // Dropping the task ends the emulator.
            Phase::Starting(task) => task.abort(),
            Phase::Running(running) => {
                running.stop(limit).await;
                compact(&self.0.config).await;
            }
            Phase::Stopped | Phase::Stopping | Phase::Failed(_) => {}
        }
        *lock(&self.0.phase) = Phase::Stopped;
    }
}

async fn start(shared: Arc<Shared>) {
    let result = boot(&shared.config).await;
    let mut phase = lock(&shared.phase);
    if !matches!(*phase, Phase::Starting(_)) {
        return; // turned off meanwhile
    }
    match result {
        Ok(running) => {
            let running = Arc::new(running);
            *lock(&shared.last_use) = Instant::now();
            *phase = Phase::Running(running.clone());
            tokio::spawn(watch(shared.clone(), running));
            if let Some(listener) = shared.on_start.get() {
                listener(Ok(()));
            }
        }
        Err(reason) => {
            eprintln!("linux: cannot start: {reason}");
            if let Some(listener) = shared.on_start.get() {
                listener(Err(&reason));
            }
            *phase = Phase::Failed(reason);
        }
    }
}

/// Removes users of Linux the app has no project for.
async fn reconcile(shared: &Arc<Shared>, running: &Arc<Running>) {
    let Some(users) = shared.users.get() else {
        return;
    };
    // Dropping a call counts it out.
    shared.calls.fetch_add(1, Ordering::Relaxed);
    let call = Call {
        running: running.clone(),
        shared: shared.clone(),
        counted: false,
    };
    let result = async {
        let known = (users.known)()?;
        for user in call.project_users().await? {
            if !known.contains(&user) {
                call.remove_user(&user).await?;
                eprintln!("linux: removed user {user} and its home, no project has it");
                (users.removed)(&user);
            }
        }
        Ok::<_, String>(())
    };
    if let Err(e) = result.await {
        eprintln!("linux: comparing users with projects: {e}");
    }
}

/// Turns an idle Linux off and notices one that has ended.
async fn watch(shared: Arc<Shared>, running: Arc<Running>) {
    let mut compared = Instant::now();
    reconcile(&shared, &running).await;
    let mut measured = Instant::now();
    measure(&shared, &running).await;
    loop {
        tokio::time::sleep(WATCH).await;
        if compared.elapsed() >= RECONCILE {
            compared = Instant::now();
            reconcile(&shared, &running).await;
        }
        if measured.elapsed() >= MEASURE {
            measured = Instant::now();
            measure(&shared, &running).await;
        }
        let current =
            |phase: &Phase| matches!(phase, Phase::Running(r) if Arc::ptr_eq(r, &running));
        {
            let mut phase = lock(&shared.phase);
            if !current(&phase) {
                return;
            }
            if running.machine.ended() {
                eprintln!("linux: ended unexpectedly: {}", running.machine.messages());
                *phase = Phase::Stopped;
                return;
            }
            let used = shared.calls.load(Ordering::Relaxed) > 0 || running.has_background();
            if used {
                *lock(&shared.last_use) = Instant::now();
            }
            if lock(&shared.last_use).elapsed() < IDLE {
                continue;
            }
            *phase = Phase::Stopping;
        }
        running.stop(STOP).await;
        compact(&shared.config).await;
        *lock(&shared.phase) = Phase::Stopped;
        return;
    }
}

/// Gives the space Linux freed back to the computer (spec sandbox/R13).
/// Meanwhile Linux is `Stopping`: agents hear that it starts.
async fn compact(config: &Config) {
    let (folder, data) = (config.image.clone(), config.data.clone());
    let done = tokio::task::spawn_blocking(move || vm_process::compact(&folder, &data)).await;
    match done {
        Ok(Ok(Some(saved))) => {
            eprintln!("linux: data disk smaller by {} MB", saved >> 20);
            if let Some(mut sizes) = Sizes::load(&config.data) {
                sizes.disk =
                    std::fs::metadata(config.data.join("data.qcow2")).map_or(0, |m| m.len());
                if let Ok(text) = serde_json::to_vec(&sizes) {
                    let _ = std::fs::write(Sizes::path(&config.data), text);
                }
            }
        }
        Ok(Ok(None)) => {}
        Ok(Err(e)) => eprintln!("linux: data disk not compacted: {e}"),
        Err(e) => eprintln!("linux: data disk not compacted: {e}"),
    }
}

async fn boot(config: &Config) -> Result<Running, String> {
    let memory = (config.memory_mb)()?;
    std::fs::create_dir_all(&config.data).map_err(|e| format!("{}: {e}", config.data.display()))?;
    let keys = Keys::generate()?;
    let machine = Machine::start(&config.image, &config.data, &keys, memory, None).await?;
    let connecting = machine.connect(CONTROL_PORT, &keys, "root", None);
    let failing = async {
        loop {
            tokio::time::sleep(WATCH).await;
            if let Some(reason) = machine.failure() {
                return reason;
            }
        }
    };
    let control = tokio::select! {
        control = connecting => control.map_err(|e| machine.failure().unwrap_or(e))?,
        reason = failing => return Err(reason),
    };
    // Linux has read them; nobody needs them on the disk any more.
    machine.forget_keys(&config.data);
    Ok(Running {
        machine,
        keys,
        control,
        projects: Mutex::default(),
        background: Mutex::default(),
        next_id: AtomicUsize::new(1),
    })
}

/// A started Linux.
pub struct Running {
    machine: Machine,
    keys: Keys,
    control: Link,
    projects: Mutex<HashMap<PathBuf, Arc<Slot>>>,
    background: Mutex<HashMap<String, Arc<Background>>>,
    next_id: AtomicUsize,
}

/// A project with its port. The connection is made by the first call, others
/// wait for it.
struct Slot {
    port: u8,
    user: String,
    link: OnceCell<Link>,
    last_use: Mutex<Instant>,
    /// Set when `project-start` ran: whether it made the home now.
    home_made_now: Mutex<Option<bool>>,
}

/// Use of Linux by one call; Linux does not turn itself off meanwhile.
pub struct Call {
    running: Arc<Running>,
    shared: Arc<Shared>,
    /// Whether it is a use of Linux that postpones turning it off.
    counted: bool,
}

impl Drop for Call {
    fn drop(&mut self) {
        if self.counted {
            *lock(&self.shared.last_use) = Instant::now();
        }
        self.shared.calls.fetch_sub(1, Ordering::Relaxed);
    }
}

/// A project as the caller sees it on the disk and in the saved state.
#[derive(Clone)]
pub struct Project {
    pub folder: PathBuf,
    pub user: String,
    pub fs: Arc<ProjectFs>,
}

pub struct Command {
    pub text: String,
    /// Names and values; a value is never a part of the command line.
    pub secrets: Vec<(String, String)>,
}

/// One stream of a finished command.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Captured {
    /// At most [`STREAM_LIMIT`] bytes from the beginning.
    pub bytes: Vec<u8>,
    pub total: u64,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Finished {
    pub stdout: Captured,
    pub stderr: Captured,
    /// `None`: ended by a signal.
    pub exit_code: Option<u32>,
    pub timed_out: bool,
    pub took: Duration,
}

struct Background {
    folder: PathBuf,
    user: String,
    command: String,
    started: Instant,
    state: Mutex<BackgroundState>,
}

struct BackgroundState {
    output: BackgroundOutput,
    /// Set at the end: the exit code, if there is any.
    ended: Option<Option<u32>>,
}

/// A part of the output of a background command.
#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub part: BackgroundRead,
    pub running: bool,
    pub exit_code: Option<u32>,
}

/// A command on the list of a project.
#[derive(Debug, PartialEq, Eq)]
pub struct Listed {
    pub id: String,
    pub command: String,
    pub runs_for: Duration,
}

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

impl Call {
    async fn control(&self, command: &str) -> Result<String, String> {
        self.running.control(command).await
    }

    /// The slot of the project, with the port of the one unused for longest
    /// when none is free.
    async fn slot(&self, project: &Project) -> Result<Arc<Slot>, String> {
        let running = &self.running;
        let old = {
            let mut projects = lock(&running.projects);
            // A connection that has broken is made again.
            let broken = |slot: &Arc<Slot>| slot.link.get().is_some_and(Link::is_closed);
            if let Some(slot) = projects.get(&project.folder)
                && !broken(slot)
                && slot.user == project.user
            {
                *lock(&slot.last_use) = Instant::now();
                return Ok(slot.clone());
            }
            let old = projects.remove(&project.folder);
            let free = (CONTROL_PORT + 1..=LAST_PORT)
                .find(|port| projects.values().all(|slot| slot.port != *port));
            let (old, port) = match (old, free) {
                (Some(old), _) => {
                    let port = old.port;
                    (Some(old), port)
                }
                (None, Some(port)) => (None, port),
                (None, None) => {
                    let busy = |folder: &Path| {
                        let commands = lock(&running.background);
                        commands
                            .values()
                            .any(|c| c.folder == folder && c.is_running())
                    };
                    let idle = projects
                        .iter()
                        // More owners: a call is using it.
                        .filter(|(folder, slot)| Arc::strong_count(slot) == 1 && !busy(folder))
                        .min_by_key(|(_, slot)| *lock(&slot.last_use))
                        .map(|(folder, _)| folder.clone())
                        .ok_or("too many projects run commands at once; stop some of them")?;
                    let old = projects.remove(&idle).ok_or("no project to release")?;
                    let port = old.port;
                    (Some(old), port)
                }
            };
            let slot = Arc::new(Slot {
                port,
                user: project.user.clone(),
                link: OnceCell::new(),
                last_use: Mutex::new(Instant::now()),
                home_made_now: Mutex::new(None),
            });
            projects.insert(project.folder.clone(), slot.clone());
            (old, slot)
        };
        let (old, slot) = old;
        if let Some(old) = old {
            let stop = format!("/usr/lib/buddy/project-stop {} {}", old.port, old.user);
            self.control(&stop).await?;
        }
        Ok(slot)
    }

    async fn link<'a>(&self, slot: &'a Slot, project: &Project) -> Result<&'a Link, String> {
        let open = async {
            let start = format!("/usr/lib/buddy/project-start {} {}", slot.port, slot.user);
            let said = self.control(&start).await?;
            *lock(&slot.home_made_now) = Some(said.lines().any(|l| l == "created"));
            let machine = &self.running.machine;
            let (link, forwards) = machine
                .connect_forwarding(slot.port, &self.running.keys, &slot.user, PROJECT_LIMIT)
                .await?;
            let stream = link.stream(MOUNT).await?;
            tokio::spawn(sftp::serve(stream, project.fs.clone(), Arc::default()));
            if let Some(gate) = &self.shared.config.gate {
                start_gate(&link, gate.clone(), forwards, project.folder.clone()).await?;
            }
            let started = Instant::now();
            loop {
                let mounted = link.run("mountpoint -q ~/project").await?;
                if mounted.exit_code == Some(0) {
                    return Ok(link);
                }
                if started.elapsed() > PROJECT_LIMIT {
                    return Err("the project folder could not be connected to Linux".to_owned());
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        };
        let link = slot.link.get_or_try_init(|| open).await;
        if link.is_err() {
            // The next call starts over.
            let mut projects = lock(&self.running.projects);
            projects.retain(|_, s| !std::ptr::eq(&**s, slot));
        }
        link
    }

    /// Whether connecting the project in this or an earlier call made its
    /// home now; told once (`projects/R17`).
    pub fn take_home_made(&self, folder: &Path) -> Option<bool> {
        let projects = lock(&self.running.projects);
        let slot = projects.get(folder)?;
        lock(&slot.home_made_now).take()
    }

    /// Compares users of Linux with the projects now, as it is done every
    /// minute.
    pub async fn compare_users(&self) {
        reconcile(&self.shared, &self.running).await;
    }

    /// Users of projects in Linux (`projects/R17`).
    pub async fn project_users(&self) -> Result<Vec<String>, String> {
        let listed = self.control("/usr/lib/buddy/project-users").await?;
        Ok(listed
            .lines()
            .map(str::to_owned)
            .filter(|l| !l.is_empty())
            .collect())
    }

    /// Removes a user the app has no project for, with its home.
    pub async fn remove_user(&self, user: &str) -> Result<(), String> {
        if lock(&self.running.projects)
            .values()
            .any(|s| s.user == user)
        {
            return Err(format!("{user} is in use"));
        }
        self.control(&format!("/usr/lib/buddy/project-remove {user}"))
            .await
            .map(drop)
    }

    /// Background commands still running: folder, command and how long.
    pub fn running_commands(&self) -> Vec<(PathBuf, String, Duration)> {
        lock(&self.running.background)
            .values()
            .filter(|c| c.is_running())
            .map(|c| (c.folder.clone(), c.command.clone(), c.started.elapsed()))
            .collect()
    }

    /// Ends everything of the project in Linux and disconnects its folder;
    /// the home stays (`features/mcp/project-access.md` §Odebrání).
    pub async fn end_project(&self, folder: &Path) -> Result<(), String> {
        let slot = lock(&self.running.projects).remove(folder);
        lock(&self.running.background).retain(|_, c| c.folder != folder);
        if let Some(slot) = slot {
            let stop = format!("/usr/lib/buddy/project-stop {} {}", slot.port, slot.user);
            self.control(&stop).await?;
        }
        Ok(())
    }

    /// Identity of this run of Linux; a new start has another one.
    pub fn run_id(&self) -> usize {
        Arc::as_ptr(&self.running) as usize
    }

    /// A connection to a server listening on `port` in the project.
    pub async fn tunnel(
        &self,
        project: &Project,
        port: u16,
    ) -> Result<russh::ChannelStream<russh::client::Msg>, String> {
        let slot = self.slot(project).await?;
        let link = self.link(&slot, project).await?;
        link.tunnel(port).await.map_err(|e| self.broken(e))
    }

    /// Whether something listens on TCP `port` in the network of the project.
    pub async fn listening(&self, project: &Project, port: u16) -> Result<bool, String> {
        let slot = self.slot(project).await?;
        let link = self.link(&slot, project).await?;
        let output = link
            .run("cat /proc/net/tcp /proc/net/tcp6 2>/dev/null")
            .await
            .map_err(|e| self.broken(e))?;
        Ok(listens(&String::from_utf8_lossy(&output.stdout), port))
    }

    fn id(&self) -> String {
        let id = self.running.next_id.fetch_add(1, Ordering::Relaxed);
        format!("c{id}")
    }

    /// Runs a command to its end, `limit` or `cancelled`; then nothing of it
    /// keeps running.
    pub async fn run(
        &self,
        project: &Project,
        command: &Command,
        limit: Duration,
        cancelled: impl Future<Output = ()>,
    ) -> Result<Finished, String> {
        let slot = self.slot(project).await?;
        let link = self.link(&slot, project).await?;
        let id = self.id();
        let started = Instant::now();
        let mut stdout = Capture::new(&command.secrets);
        let mut stderr = Capture::new(&command.secrets);
        let mut on_output = |stream: Stream, piece: &[u8]| match stream {
            Stream::Out => stdout.push(piece),
            Stream::Err => stderr.push(piece),
        };
        let line = format!("/usr/lib/buddy/run {id} {}", quoted(&command.text));
        let mut timed_out = false;
        let exit_code = {
            let running = link.run_with(&line, &command.secrets, LAST_WORDS, &mut on_output);
            let mut running = std::pin::pin!(running);
            let ended = tokio::select! {
                ended = &mut running => Some(ended),
                () = tokio::time::sleep(limit) => None,
                () = cancelled => None,
            };
            match ended {
                Some(ended) => ended,
                None => {
                    timed_out = true;
                    self.end(&slot.user, &id).await?;
                    let rest = tokio::time::timeout(CONTROL_LIMIT, running);
                    rest.await.unwrap_or(Ok(None))
                }
            }
        };
        let exit_code = exit_code.map_err(|e| self.broken(e))?;
        Ok(Finished {
            stdout: stdout.finish(),
            stderr: stderr.finish(),
            exit_code,
            timed_out,
            took: started.elapsed(),
        })
    }

    fn broken(&self, reason: String) -> String {
        if self.running.machine.ended() {
            ENDED.to_owned()
        } else {
            reason
        }
    }

    /// Ends a command with everything it has started.
    async fn end(&self, user: &str, id: &str) -> Result<(), String> {
        let stop = format!("/usr/lib/buddy/stop {user} {id}");
        self.control(&stop)
            .await
            .map(|_| ())
            .map_err(|e| self.broken(e))
    }

    /// Saves a whole output where the agent can read it; returns the path.
    pub async fn save_output(
        &self,
        project: &Project,
        name: &str,
        bytes: &[u8],
    ) -> Result<String, String> {
        let slot = self.slot(project).await?;
        let link = self.link(&slot, project).await?;
        let path = format!("~/tmp/output/{name}");
        let command = format!("mkdir -p ~/tmp/output && cat > {path}");
        link.write(&command, bytes).await?;
        Ok(path)
    }

    /// Content of a file in the home outside of the project folder. `path`
    /// is relative to the home; at most `limit` bytes.
    pub async fn read_home(
        &self,
        project: &Project,
        path: &str,
        limit: usize,
    ) -> Result<Vec<u8>, String> {
        let slot = self.slot(project).await?;
        let link = self.link(&slot, project).await?;
        let output = link
            .run(&format!("head -c {limit} -- ~/{}", quoted(path)))
            .await
            .map_err(|e| self.broken(e))?;
        if output.exit_code == Some(0) {
            Ok(output.stdout)
        } else {
            Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
        }
    }

    /// Starts a command that runs without the caller; returns its id.
    pub async fn start(&self, project: &Project, command: Command) -> Result<String, String> {
        let slot = self.slot(project).await?;
        self.link(&slot, project).await?;
        let id = self.id();
        let background = Arc::new(Background {
            folder: project.folder.clone(),
            user: slot.user.clone(),
            command: command.text.clone(),
            started: Instant::now(),
            state: Mutex::new(BackgroundState {
                output: BackgroundOutput::new(BACKGROUND_LIMIT),
                ended: None,
            }),
        });
        {
            let mut all = lock(&self.running.background);
            forget_oldest(&mut all, &project.folder);
            all.insert(id.clone(), background.clone());
        }
        let line = format!("/usr/lib/buddy/run {id} {}", quoted(&command.text));
        tokio::spawn(async move {
            // The slot holds the port of the project while the command runs.
            let mut maskers = [masker(&command.secrets), masker(&command.secrets)];
            let on_output = |stream: Stream, piece: &[u8]| {
                let masked = maskers[stream as usize].push(piece);
                lock(&background.state).output.push(&masked);
            };
            let link = slot.link.get().expect("opened above");
            let code = link.run_with(&line, &command.secrets, LAST_WORDS, on_output);
            let code = code.await.unwrap_or(None);
            let mut state = lock(&background.state);
            for masker in maskers {
                state.output.push(&masker.finish());
            }
            state.ended = Some(code);
        });
        Ok(id)
    }

    fn background(&self, project: &Project, id: &str) -> Result<Arc<Background>, String> {
        let all = lock(&self.running.background);
        // A command of another project is as unknown as one that never was.
        all.get(id)
            .filter(|c| c.folder == project.folder)
            .cloned()
            .ok_or_else(|| {
                format!("unknown command_id \"{id}\"; commands are forgotten when Linux turns off")
            })
    }

    pub fn read(
        &self,
        project: &Project,
        id: &str,
        offset: u64,
        max_chars: usize,
    ) -> Result<Report, String> {
        let background = self.background(project, id)?;
        let state = lock(&background.state);
        Ok(Report {
            part: state.output.read(offset, max_chars),
            running: state.ended.is_none(),
            exit_code: state.ended.flatten(),
        })
    }

    /// Ends a background command; one that has ended stays as it is.
    pub async fn stop(&self, project: &Project, id: &str) -> Result<(), String> {
        let background = self.background(project, id)?;
        if background.is_running() {
            self.end(&background.user, id).await?;
        }
        Ok(())
    }

    pub fn list(&self, project: &Project) -> Vec<Listed> {
        let all = lock(&self.running.background);
        let mut listed: Vec<_> = all
            .iter()
            .filter(|(_, c)| c.folder == project.folder && c.is_running())
            .map(|(id, c)| Listed {
                id: id.clone(),
                command: c.command.clone(),
                runs_for: c.started.elapsed(),
            })
            .collect();
        listed.sort_by_key(|c| std::cmp::Reverse(c.runs_for));
        listed
    }
}

impl Background {
    fn is_running(&self) -> bool {
        lock(&self.state).ended.is_none()
    }
}

/// Keeps room for one more command of the project among the finished ones.
fn forget_oldest(all: &mut HashMap<String, Arc<Background>>, folder: &Path) {
    let mut finished: Vec<_> = all
        .iter()
        .filter(|(_, c)| c.folder == folder && !c.is_running())
        .map(|(id, c)| (c.started, id.clone()))
        .collect();
    finished.sort();
    let excess = (finished.len() + 1).saturating_sub(FINISHED_KEPT);
    for (_, id) in finished.drain(..excess) {
        all.remove(&id);
    }
}

impl Running {
    /// Runs one of the scripts of the image as root.
    async fn control(&self, command: &str) -> Result<String, String> {
        let output = self.control.run(command).await.map_err(|e| {
            if self.machine.ended() {
                ENDED.to_owned()
            } else {
                e
            }
        })?;
        if output.exit_code == Some(0) {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(format!("Linux refused `{command}`: {}", stderr.trim()))
        }
    }

    fn has_background(&self) -> bool {
        lock(&self.background).values().any(|c| c.is_running())
    }

    async fn stop(&self, limit: Duration) {
        let started = Instant::now();
        // The answer may be lost with the connection.
        let off = self.control.run("kill -TERM 1");
        let _ = tokio::time::timeout(limit, off).await;
        let left = limit.saturating_sub(started.elapsed());
        if let Err(e) = self.machine.wait(left).await {
            eprintln!("linux: {e}, ending it by force");
        }
        self.machine.kill();
    }
}

/// Starts `netgate` in the project and passes its connections to the gate
/// of the core, which knows the project from this connection only.
async fn start_gate(
    link: &Link,
    gate: Arc<crate::gate::Gate>,
    mut forwards: crate::vm_link::Forwards,
    folder: PathBuf,
) -> Result<(), String> {
    use tokio::io::AsyncBufReadExt;
    link.forward_remote(crate::gate::TUNNEL_PORT).await?;
    tokio::spawn(async move {
        while let Some(channel) = forwards.recv().await {
            tokio::spawn(gate.clone().handle(folder.clone(), channel.into_stream()));
        }
    });
    let stream = link.stream("exec /usr/lib/buddy/netgate 2>&1").await?;
    let mut lines = tokio::io::BufReader::new(stream).lines();
    let ready = tokio::time::timeout(PROJECT_LIMIT, lines.next_line()).await;
    match ready {
        Ok(Ok(Some(line))) if line == "NETGATE-READY" => {}
        other => {
            return Err(format!(
                "the network of the project did not start: {other:?}"
            ));
        }
    }
    // Keeps the gate running with the connection; its messages go to the log.
    tokio::spawn(async move {
        while let Ok(Some(line)) = lines.next_line().await {
            eprintln!("netgate: {line}");
        }
    });
    Ok(())
}

/// Whether a listing of `/proc/net/tcp` (or `tcp6`) has a listening socket
/// on `port`, on any address.
pub fn listens(listing: &str, port: u16) -> bool {
    const LISTEN: &str = "0A";
    listing.lines().any(|line| {
        let mut fields = line.split_whitespace();
        let (Some(_), Some(local), Some(_), Some(state)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return false;
        };
        let local_port = local
            .rsplit(':')
            .next()
            .and_then(|p| u16::from_str_radix(p, 16).ok());
        state == LISTEN && local_port == Some(port)
    })
}

fn masker(secrets: &[(String, String)]) -> Masker {
    Masker::new(secrets.iter().map(|(_, value)| value.as_str()))
}

struct Capture {
    masker: Masker,
    captured: Captured,
}

impl Capture {
    fn new(secrets: &[(String, String)]) -> Self {
        Self {
            masker: masker(secrets),
            captured: Captured::default(),
        }
    }

    fn push(&mut self, piece: &[u8]) {
        let masked = self.masker.push(piece);
        self.captured.add(&masked);
    }

    fn finish(self) -> Captured {
        let mut captured = self.captured;
        captured.add(&self.masker.finish());
        captured
    }
}

impl Captured {
    fn add(&mut self, piece: &[u8]) {
        self.total += piece.len() as u64;
        let room = STREAM_LIMIT - self.bytes.len();
        self.bytes
            .extend_from_slice(&piece[..piece.len().min(room)]);
    }
}

#[cfg(test)]
mod size_tests {
    #[test]
    fn du_listing_gives_bytes_by_user() {
        let sizes = super::parse_du("12\t/home/web/\n3\t/home/api\nbad line\n");
        assert_eq!(sizes.get("web"), Some(&12_288));
        assert_eq!(sizes.get("api"), Some(&3_072));
        assert_eq!(sizes.len(), 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listening_sockets_are_found() {
        let tcp = "  sl  local_address rem_address   st tx_queue
   0: 0100007F:1F40 00000000:0000 0A 00000000:00000000
   1: 0100007F:1F41 0100007F:9C40 01 00000000:00000000
";
        assert!(listens(tcp, 8000));
        assert!(
            !listens(tcp, 8001),
            "an established connection is no server"
        );
        let tcp6 = "   0: 00000000000000000000000000000000:0BB8 00000000000000000000000000000000:0000 0A 0";
        assert!(listens(tcp6, 3000));
        assert!(!listens("", 3000));
    }

    #[test]
    fn command_is_one_argument() {
        assert_eq!(quoted("echo 'a b'; $X"), r"'echo '\''a b'\''; $X'");
    }

    #[test]
    fn output_over_the_limit_is_counted_not_kept() {
        let secrets = [("KEY".to_owned(), "hunter2".to_owned())];
        let mut capture = Capture::new(&secrets);
        capture.push(b"hunt");
        capture.push(b"er2");
        capture.push(&vec![b'x'; STREAM_LIMIT]);
        let captured = capture.finish();
        assert_eq!(captured.total, STREAM_LIMIT as u64 + 3);
        assert_eq!(captured.bytes.len(), STREAM_LIMIT);
        assert!(captured.bytes.starts_with(b"***x"));
    }

    #[test]
    fn finished_commands_are_forgotten_from_the_oldest() {
        let folder = PathBuf::from("/p");
        let started = Instant::now();
        let command = |n: u64, ended| {
            Arc::new(Background {
                folder: folder.clone(),
                user: "p".to_owned(),
                command: String::new(),
                started: started + Duration::from_secs(n),
                state: Mutex::new(BackgroundState {
                    output: BackgroundOutput::new(1),
                    ended,
                }),
            })
        };
        let mut all: HashMap<_, _> = (0..25)
            .map(|n| (format!("c{n}"), command(n, Some(Some(0)))))
            .collect();
        all.insert("running".to_owned(), command(0, None));
        forget_oldest(&mut all, &folder);
        assert_eq!(all.len(), FINISHED_KEPT);
        assert!(all.contains_key("running") && all.contains_key("c24"));
        assert!(!all.contains_key("c5"));
    }
}
