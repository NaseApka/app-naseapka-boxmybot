//! Linux of the app: when it starts and stops, projects and commands in it
//! (spec features/sandbox/linux.md, commands.md, runtime.md). The rest of the
//! core asks here and never touches the machine itself.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tokio::sync::OnceCell;

use crate::data_port::DataPorts;
use crate::folder_watch::{self, Known, Watching};
use crate::health::{self, Problem};
use crate::logbook::{self, Component};
use crate::output::{BACKGROUND_LIMIT, BackgroundOutput, BackgroundRead, Masker};
use crate::project_fs::ProjectFs;
use crate::pulse;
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
/// The port of the namespace `system` of apt; projects never get it.
const SYSTEM_PORT: u8 = LAST_PORT;
/// Preparing a project takes about a second.
const PROJECT_LIMIT: Duration = Duration::from_secs(60);
/// The output of an ended command arrives within this time.
const CONTROL_LIMIT: Duration = Duration::from_secs(10);
/// How long a call waits for the end of its command. Ending takes 5 s at
/// most, longer only when Linux is overloaded; agents give up after 240 s.
const END_LIMIT: Duration = Duration::from_secs(15);
/// Kept of each stream of a finished command.
pub const STREAM_LIMIT: usize = 10_000_000;
/// After the program ends, its children may still hold the output open.
const LAST_WORDS: Duration = Duration::from_millis(300);
const FINISHED_KEPT: usize = 20;

/// A session that does not release the folder in this time takes its data
/// port out of use (runtime.md §Datový port složky projektu, bod 4).
const RELEASE_LIMIT: Duration = Duration::from_secs(5);
/// Pairing on a data port; the script waits as long.
const PAIRING_LIMIT: Duration = Duration::from_secs(5);
/// Data the pairing may skip on the port: a remainder of an ended session.
const PAIRING_SKIP: usize = 1 << 20;

static FILES_OVER_SSH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The test option `--files-transport ssh`: project folders never use a data
/// port (spec runtime.md §Datový port složky projektu, Měření).
pub fn set_files_over_ssh(over_ssh: bool) {
    FILES_OVER_SSH.store(over_ssh, Ordering::Relaxed);
}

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
    /// How the last Linux ran (`sandbox/R15`), only in memory.
    acceleration: Mutex<Option<vm_process::Acceleration>>,
    /// Started on the runtime after every successful start (add-ons).
    on_ready: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>>,
    /// Users the app has projects for, and what to do after removing one.
    users: std::sync::OnceLock<Users>,
    /// The image `system.qcow2` was made for and what to do when it is
    /// replaced (`sandbox/R16`).
    system: std::sync::OnceLock<SystemImage>,
    system_check: std::sync::OnceLock<SystemCheck>,
    /// Git of a project: author and the backup (`github/R7`, `github/R8`).
    git: std::sync::OnceLock<GitSource>,
    work: crate::running_work::Work,
    /// When the home of each Linux user was last worked in, in memory
    /// (`sandbox/R13`).
    home_used: Mutex<std::collections::BTreeMap<String, u64>>,
}

type SystemMade = Box<dyn Fn(&vm_process::SystemDisk) -> Result<(), String> + Send + Sync>;

struct SystemImage {
    known: Box<dyn Fn() -> Option<String> + Send + Sync>,
    made: SystemMade,
    /// Told `true` before the disk is made again and `false` once it is
    /// (`pending_operations`, `repair/R1`).
    swapping: Box<dyn Fn(bool) + Send + Sync>,
}

/// The check of the system part before a start (`repair/R2`): `due` says
/// whether to run it, `checked` gets its result and tells whether the disk
/// is to be made again.
struct SystemCheck {
    due: Box<dyn Fn() -> bool + Send + Sync>,
    checked: Box<dyn Fn(&crate::repair::DiskCheck) -> bool + Send + Sync>,
    /// Linux found its system part damaged while starting; `true` when it
    /// is to be made again and the start tried once more (U-157).
    damaged: Box<dyn Fn(&str) -> bool + Send + Sync>,
}

/// What the start script reports when the file system of the system part
/// cannot be checked or mounted (package/vm/initramfs-init).
const SYSTEM_DISK_FAILED: &str = "BOXMYBOT-FAIL system disk";

type GitSource = Box<dyn Fn(&Path) -> GitSetup + Send + Sync>;

/// What `project-git` writes for one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitSetup {
    pub name: String,
    pub email: String,
    /// `<owner>/<name>` of the enabled backup.
    pub repository: Option<String>,
}

impl GitSetup {
    fn command(&self, user: &str) -> String {
        let mut command = format!(
            "/usr/lib/boxmybot/project-git {user} {} {}",
            quoted(&self.name),
            quoted(&self.email)
        );
        if let Some(repository) = &self.repository {
            command.push(' ');
            command.push_str(&quoted(repository));
        }
        command
    }
}

struct Users {
    known: Box<dyn Fn() -> Result<std::collections::BTreeSet<String>, String> + Send + Sync>,
    pending: Box<dyn Fn() -> Result<std::collections::BTreeSet<String>, String> + Send + Sync>,
    removed: Box<dyn Fn(&str) + Send + Sync>,
}

/// How often the clock of a used Linux is set again.
const CLOCK: Duration = Duration::from_secs(5 * 60);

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

/// A tool of the image for the agent, from `tools.yaml` written by the build
/// (`mcp/R16`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Tool {
    pub command: String,
    pub package: String,
    pub version: String,
    pub description: String,
}

/// Tools of the image in `image`; empty when the image has no list.
pub fn tools(image: &Path) -> Vec<Tool> {
    match crate::store::read_yaml::<Vec<Tool>>(&image.join("tools.yaml")) {
        Ok(list) => list,
        Err(e) => {
            crate::logbook::warning(
                crate::logbook::Component::Linux,
                "tools_not_read",
                "linux/tools_list",
            )
            .detail(&e)
            .log();
            Vec::new()
        }
    }
}

/// The sentence of `instructions` about the tools (`mcp/R16`).
pub fn tools_sentence(tools: &[Tool]) -> Option<String> {
    if tools.is_empty() {
        return None;
    }
    let list: Vec<String> = tools
        .iter()
        .map(|t| format!("{} ({})", t.command, t.description.trim_end_matches('.')))
        .collect();
    Some(format!(
        "Linux has these tools: {}. Ask for another Debian package with install_package.",
        list.join("; ")
    ))
}

/// Sets the clock of Linux to the computer's (features/sandbox/linux.md
/// §Životní cyklus: time after sleep).
async fn set_clock(running: &Running) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if let Err(e) = running.control(&clock_command(now)).await {
        crate::logbook::warning(
            crate::logbook::Component::Linux,
            "clock_not_set",
            "linux/clock",
        )
        .detail(&e)
        .log();
    }
}

fn clock_command(seconds: u64) -> String {
    format!("date -u -s @{seconds} >/dev/null")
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

    /// How the running or the last Linux runs; `None` before the first start.
    pub fn acceleration(&self) -> Option<vm_process::Acceleration> {
        *lock(&self.0.acceleration)
    }

    /// Called after every successful start, outside of any lock; it may use
    /// Linux. Set once.
    pub fn set_ready_listener(&self, listener: impl Fn() + Send + Sync + 'static) {
        let _ = self.0.on_ready.set(Box::new(listener));
    }

    /// Where the id of the image of `system.qcow2` is kept (`system_image_id`
    /// in state.yaml): `known` reads it, `made` is told the disk of every
    /// start, replaced or not, before Linux runs. Set once.
    pub fn set_system_image(
        &self,
        known: impl Fn() -> Option<String> + Send + Sync + 'static,
        made: impl Fn(&vm_process::SystemDisk) -> Result<(), String> + Send + Sync + 'static,
        swapping: impl Fn(bool) + Send + Sync + 'static,
    ) {
        let _ = self.0.system.set(SystemImage {
            known: Box::new(known),
            made: Box::new(made),
            swapping: Box::new(swapping),
        });
    }

    /// Checks `system.qcow2` before a start when `due` says so; `checked`
    /// returns `true` when the disk is to be made again (`repair/R2`).
    /// `damaged` is told a start that failed on the system part and returns
    /// `true` when the part is made again and the start repeated. Set once.
    pub fn set_system_check(
        &self,
        due: impl Fn() -> bool + Send + Sync + 'static,
        checked: impl Fn(&crate::repair::DiskCheck) -> bool + Send + Sync + 'static,
        damaged: impl Fn(&str) -> bool + Send + Sync + 'static,
    ) {
        let _ = self.0.system_check.set(SystemCheck {
            due: Box::new(due),
            checked: Box::new(checked),
            damaged: Box::new(damaged),
        });
    }

    /// Lets Linux remove users and homes of projects the app does not know
    /// (`projects/R17`): right after a start and then every minute. `known`
    /// are users of all projects with data, `pending` those still waiting for
    /// the removal; `removed` is told each one that is not there any more.
    /// Set once.
    pub fn set_users(
        &self,
        known: impl Fn() -> Result<std::collections::BTreeSet<String>, String> + Send + Sync + 'static,
        pending: impl Fn() -> Result<std::collections::BTreeSet<String>, String> + Send + Sync + 'static,
        removed: impl Fn(&str) + Send + Sync + 'static,
    ) {
        let _ = self.0.users.set(Users {
            known: Box::new(known),
            pending: Box::new(pending),
            removed: Box::new(removed),
        });
    }

    /// Where the git configuration of a project comes from; written when
    /// the project connects and by [`Linux::refresh_git`]. Set once.
    pub fn set_git(&self, source: impl Fn(&Path) -> GitSetup + Send + Sync + 'static) {
        let _ = self.0.git.set(Box::new(source));
    }

    /// Writes the git configuration of a connected project again, after
    /// the account or the backup changed. Nothing when it is not connected:
    /// connecting writes it.
    pub async fn refresh_git(&self, folder: &Path) -> Result<(), String> {
        let running = match &*lock(&self.0.phase) {
            Phase::Running(running) => running.clone(),
            _ => return Ok(()),
        };
        let slot = match lock(&running.projects).get(folder) {
            Some(slot) if slot.link.get().is_some() => slot.clone(),
            _ => return Ok(()),
        };
        let Some(source) = self.0.git.get() else {
            return Ok(());
        };
        let mut written = slot.git.lock().await;
        let wanted = source(folder);
        running.control(&wanted.command(&slot.user)).await?;
        *written = Some(wanted);
        Ok(())
    }

    /// The folder of the emulator and the image.
    pub fn image(&self) -> &Path {
        &self.0.config.image
    }

    pub fn new(config: Config) -> Self {
        // A swap left by a crash (`sandbox/R12`).
        vm_process::remove_swap(&config.data);
        // Pushes go through the gate.
        let work = config.gate.as_ref().map(|g| g.work().clone());
        Self(Arc::new(Shared {
            work: work.unwrap_or_default(),
            config,
            phase: Mutex::new(Phase::Stopped),
            last_use: Mutex::new(Instant::now()),
            calls: AtomicUsize::new(0),
            on_start: std::sync::OnceLock::new(),
            on_ready: std::sync::OnceLock::new(),
            acceleration: Mutex::new(None),
            users: std::sync::OnceLock::new(),
            system: std::sync::OnceLock::new(),
            system_check: std::sync::OnceLock::new(),
            git: std::sync::OnceLock::new(),
            home_used: Mutex::new(std::collections::BTreeMap::new()),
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
            let request = logbook::request_id();
            let task = tokio::spawn(logbook::within(request, start(self.0.clone())));
            *phase = Phase::Starting(task.abort_handle());
            pulse::changed();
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

    /// An operation in the home of `user` or a command ran (`sandbox/R13`).
    pub fn note_home_use(&self, user: &str) {
        lock(&self.0.home_used).insert(user.to_owned(), crate::project_access::now());
    }

    /// When the home of `user` was last used since the core started.
    pub fn home_used_at(&self, user: &str) -> Option<u64> {
        lock(&self.0.home_used).get(user).copied()
    }

    /// Bytes of the home of `user` by `du`, only in a running Linux: it is
    /// neither started nor kept on for this (`sandbox/R13`).
    pub async fn measure_home(&self, user: &str) -> Result<Option<u64>, String> {
        if !user
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(format!("invalid Linux user {user:?}"));
        }
        let Some(call) = self.current() else {
            return Ok(None);
        };
        let listing = call
            .running
            .control(&format!("du -sxk /home/{user}/ 2>/dev/null; true"))
            .await?;
        Ok(parse_du(&listing).get(user).copied())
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

    /// What agents do now and Zastavit práci interrupts (`ui/R14`).
    pub fn work(&self) -> &crate::running_work::Work {
        &self.0.work
    }

    /// For the window (`ui/R13`).
    pub fn state(&self) -> crate::activity::LinuxState {
        use crate::activity::LinuxState;
        match *lock(&self.0.phase) {
            Phase::Starting(_) => LinuxState::Starting,
            Phase::Running(_) => LinuxState::Running,
            _ => LinuxState::Stopped,
        }
    }

    pub fn is_on(&self) -> bool {
        matches!(*lock(&self.0.phase), Phase::Starting(_) | Phase::Running(_))
    }

    /// Turns Linux off, also when it is only starting: properly, after
    /// `limit` by force.
    pub async fn stop(&self, limit: Duration) {
        let before = std::mem::replace(&mut *lock(&self.0.phase), Phase::Stopping);
        pulse::changed();
        match before {
            // Dropping the task ends the emulator.
            Phase::Starting(task) => task.abort(),
            Phase::Running(running) => {
                running.stop(limit).await;
                logbook::event(Component::Linux, "stopped")
                    .tag("reason", "requested")
                    .log();
                health::clear(Problem::LinuxNotResponding);
                compact(&self.0.config).await;
            }
            Phase::Stopped | Phase::Stopping | Phase::Failed(_) => {}
        }
        *lock(&self.0.phase) = Phase::Stopped;
        pulse::changed();
    }
}

/// A start that failed after the emulator ran but before Linux answered
/// (U-157): the emulator ended or the control connection did not come.
fn ended_before_answer(code: &str) -> bool {
    matches!(
        code,
        "linux/boot_kernel_failed" | "linux/control_connection_failed"
    )
}

async fn start(shared: Arc<Shared>) {
    logbook::event(Component::Linux, "start_began").log();
    let began = Instant::now();
    if let Some(check) = shared.system_check.get()
        && (check.due)()
    {
        let (image, data) = (shared.config.image.clone(), shared.config.data.clone());
        let checked = tokio::task::spawn_blocking(move || vm_process::check_system(&image, &data))
            .await
            .ok()
            .flatten();
        if let Some(checked) = checked {
            (check.checked)(&checked);
        }
    }
    let mut result = boot(&shared.config, shared.system.get()).await;
    let mut remade = false;
    if let Err((_, reason)) = &result
        && reason.contains(SYSTEM_DISK_FAILED)
        && let Some(check) = shared.system_check.get()
        && (check.damaged)(reason)
    {
        // The known image id is gone, so this start makes the part again.
        remade = true;
        result = boot(&shared.config, shared.system.get()).await;
    }
    // Linux ended before it answered: a system part qemu cannot read is
    // damage too (spec features/app/repair.md §Poškozená systémová část, U-157).
    if let Err((code, _)) = &result
        && !remade
        && ended_before_answer(code)
        && let Some(check) = shared.system_check.get()
    {
        let (image, data) = (shared.config.image.clone(), shared.config.data.clone());
        let checked = tokio::task::spawn_blocking(move || vm_process::check_system(&image, &data))
            .await
            .ok()
            .flatten();
        if let Some(crate::repair::DiskCheck::Damaged(reason)) = checked
            && (check.damaged)(&reason)
        {
            result = boot(&shared.config, shared.system.get()).await;
        }
    }
    let mut phase = lock(&shared.phase);
    if !matches!(*phase, Phase::Starting(_)) {
        return; // turned off meanwhile
    }
    match result {
        Ok(running) => {
            let running = Arc::new(running);
            logbook::event(Component::Linux, "started")
                .took(began.elapsed())
                .log();
            let acceleration = running.machine.acceleration();
            *lock(&shared.acceleration) = Some(acceleration);
            logbook::event(Component::Linux, "acceleration")
                .tag("acceleration", acceleration.code())
                .log();
            health::clear(Problem::LinuxCrashed);
            health::clear(Problem::LinuxNotResponding);
            *lock(&shared.last_use) = Instant::now();
            *phase = Phase::Running(running.clone());
            pulse::changed();
            tokio::spawn(ask(shared.clone(), running.clone()));
            tokio::spawn(watch(shared.clone(), running));
            // A system part made again is told now that it started (U-161).
            crate::repair::started(true);
            if let Some(listener) = shared.on_start.get() {
                listener(Ok(()));
            }
            let ready = shared.clone();
            tokio::spawn(async move {
                if let Some(listener) = ready.on_ready.get() {
                    listener();
                }
            });
        }
        Err((code, reason)) => {
            logbook::failure(Component::Linux, "start_failed", code)
                .took(began.elapsed())
                .detail(&reason)
                .log();
            crate::repair::started(false);
            if let Some(listener) = shared.on_start.get() {
                listener(Err(&reason));
            }
            *phase = Phase::Failed(reason);
            pulse::changed();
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
        let pending = (users.pending)()?;
        let present = call.project_users().await?;
        // Gone in another way, e.g. with a disk that was created again.
        for user in pending.iter().filter(|u| !present.contains(u)) {
            (users.removed)(user);
        }
        for user in present {
            if !known.contains(&user) {
                call.remove_user(&user).await?;
                logbook::event(Component::Linux, "home_without_project_removed").log();
                (users.removed)(&user);
            }
        }
        Ok::<_, String>(())
    };
    if let Err(e) = result.await {
        crate::logbook::warning(
            crate::logbook::Component::Linux,
            "homes_not_compared",
            "linux/compare_homes",
        )
        .detail(&e)
        .log();
    }
}

/// Turns an idle Linux off and notices one that has ended.
async fn watch(shared: Arc<Shared>, running: Arc<Running>) {
    let mut ends = vm_process::OUTPUT_ENDS.subscribe();
    reconcile(&shared, &running).await;
    let mut clocked = Instant::now();
    set_clock(&running).await;
    loop {
        let clock = std::time::SystemTime::now();
        let ended = tokio::select! {
            () = tokio::time::sleep(RECONCILE) => false,
            _ = ends.changed() => true,
        };
        if ended {
            // The output ends a moment before the process.
            for _ in 0..20 {
                if running.machine.ended() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        } else {
            // After the computer slept the clock of Linux lags behind.
            let slept = clock.elapsed().is_ok_and(|t| t > RECONCILE + SLEPT);
            reconcile(&shared, &running).await;
            // Nothing in the homes changes without a use (`platform/R16`).
            let used = running.has_background()
                || shared.calls.load(Ordering::Relaxed) > 0
                || *lock(&shared.last_use) > clocked;
            if slept || (clocked.elapsed() >= CLOCK && used) {
                clocked = Instant::now();
                set_clock(&running).await;
            }
        }
        let current =
            |phase: &Phase| matches!(phase, Phase::Running(r) if Arc::ptr_eq(r, &running));
        {
            let mut phase = lock(&shared.phase);
            if !current(&phase) {
                return;
            }
            if running.machine.ended() {
                logbook::failure(
                    Component::Linux,
                    "ended_unexpectedly",
                    "linux/emulator_ended",
                )
                .detail(running.machine.messages())
                .log();
                health::report(Problem::LinuxCrashed);
                *phase = Phase::Stopped;
                pulse::changed();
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
            pulse::changed();
        }
        running.stop(STOP).await;
        logbook::event(Component::Linux, "stopped")
            .tag("reason", "idle")
            .log();
        compact(&shared.config).await;
        *lock(&shared.phase) = Phase::Stopped;
        pulse::changed();
        return;
    }
}

/// Watches whether Linux answers. Apart from [`watch`]: that one waits for
/// commands in Linux, which never end once Linux hangs (U-48).
async fn ask(shared: Arc<Shared>, running: Arc<Running>) {
    let mut answering = Answering::new();
    let mut ends = vm_process::OUTPUT_ENDS.subscribe();
    loop {
        // Sooner when the limit comes sooner.
        let silent_at = (*lock(&answering.answered) + SILENT).into();
        let next = tokio::time::Instant::now() + ASK;
        let next = if answering.told {
            next
        } else {
            next.min(silent_at)
        };
        answering.planned = next.into();
        tokio::select! {
            () = tokio::time::sleep_until(next) => {}
            _ = ends.changed() => {}
        }
        let runs = matches!(&*lock(&shared.phase), Phase::Running(r) if Arc::ptr_eq(r, &running));
        if !runs {
            return;
        }
        answering.check(&running);
    }
}

/// Asks Linux whether it lives (`logging/R5`); it is not a use of Linux.
struct Answering {
    /// Updated by the answers.
    answered: Arc<Mutex<Instant>>,
    asked: Instant,
    /// When to look next.
    planned: Instant,
    told: bool,
}

const ASK: Duration = Duration::from_secs(30);
const SILENT: Duration = Duration::from_secs(120);
/// Waking up this much later than planned: the computer slept.
const SLEPT: Duration = Duration::from_secs(10);

impl Answering {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            answered: Arc::new(Mutex::new(now)),
            asked: now,
            planned: now,
            told: false,
        }
    }

    fn check(&mut self, running: &Arc<Running>) {
        let now = Instant::now();
        if self.is_time_to_ask(now) {
            let (running, answered) = (running.clone(), self.answered.clone());
            tokio::spawn(async move {
                let asking = running.control.run("true");
                if matches!(tokio::time::timeout(SILENT, asking).await, Ok(Ok(_))) {
                    *lock(&answered) = Instant::now();
                }
            });
        }
        match (self.is_silent(now), self.told) {
            (true, false) => {
                logbook::failure(Component::Linux, "not_responding", "linux/no_answer").log();
                health::report(Problem::LinuxNotResponding);
            }
            (false, true) => {
                logbook::event(Component::Linux, "responds_again").log();
                health::clear(Problem::LinuxNotResponding);
            }
            _ => {}
        }
        self.told = self.is_silent(now);
    }

    fn is_time_to_ask(&mut self, now: Instant) -> bool {
        if now.saturating_duration_since(self.planned) > SLEPT {
            *lock(&self.answered) = now;
        }
        let time = now.duration_since(self.asked) >= ASK;
        if time {
            self.asked = now;
        }
        time
    }

    fn is_silent(&self, now: Instant) -> bool {
        now.saturating_duration_since(*lock(&self.answered)) >= SILENT
    }
}

/// Gives the space Linux freed back to the computer (spec sandbox/R13).
/// Meanwhile Linux is `Stopping`: agents hear that it starts.
async fn compact(config: &Config) {
    // Linux has ended: its swap goes (`sandbox/R12`).
    vm_process::remove_swap(&config.data);
    let (folder, data) = (config.image.clone(), config.data.clone());
    let done = tokio::task::spawn_blocking(move || vm_process::compact(&folder, &data)).await;
    match done {
        Ok(Ok(Some(saved))) => {
            logbook::event(Component::Linux, "disk_compacted")
                .number("saved_mb", saved >> 20)
                .log();
        }
        Ok(Ok(None)) => {}
        Ok(Err(e)) => crate::logbook::warning(
            crate::logbook::Component::Linux,
            "disk_not_compacted",
            "linux/compact",
        )
        .detail(&e)
        .log(),
        Err(e) => crate::logbook::warning(
            crate::logbook::Component::Linux,
            "disk_not_compacted",
            "linux/compact_task",
        )
        .detail(&e)
        .log(),
    }
}

/// A failure has the code of its step for the records. A start with WHPX
/// that fails before Linux is up is tried once more in TCG (spec linux.md
/// §Rychlá virtualizace ve Windows).
async fn boot(
    config: &Config,
    system: Option<&SystemImage>,
) -> Result<Running, (&'static str, String)> {
    let tuning = vm_process::Tuning::default();
    match boot_with(config, system, tuning).await {
        Err((_, reason)) if tuning.whpx => {
            crate::logbook::warning(
                crate::logbook::Component::Linux,
                "acceleration_fallback",
                "linux/whpx_start_failed",
            )
            .cause("whpx_start_failed")
            .detail(&reason)
            .log();
            let tcg = vm_process::Tuning {
                whpx: false,
                ..tuning
            };
            boot_with(config, system, tcg).await
        }
        other => other,
    }
}

async fn boot_with(
    config: &Config,
    system: Option<&SystemImage>,
    tuning: vm_process::Tuning,
) -> Result<Running, (&'static str, String)> {
    let at = |code: &'static str| move |reason: String| (code, reason);
    let memory = (config.memory_mb)().map_err(at("linux/settings_unreadable"))?;
    std::fs::create_dir_all(&config.data)
        .map_err(|e| format!("{}: {e}", config.data.display()))
        .map_err(at("linux/data_folder_failed"))?;
    let keys = Keys::generate().map_err(at("linux/keys_failed"))?;
    let known = system.and_then(|s| (s.known)());
    let swapping = vm_process::replaces_system(&config.image, &config.data, known.as_deref());
    if swapping && let Some(system) = system {
        (system.swapping)(true);
    }
    let disk = vm_process::prepare_system(&config.image, &config.data, known.as_deref())
        .map_err(at("linux/system_disk_failed"))?;
    if let Some(disk) = disk {
        if disk.replaced {
            crate::logbook::event(crate::logbook::Component::Linux, "system_replaced").log();
        }
        if let Some(system) = system {
            (system.made)(&disk).map_err(at("linux/system_disk_failed"))?;
        }
    }
    if swapping && let Some(system) = system {
        (system.swapping)(false);
    }
    let machine = Machine::start_with(&config.image, &config.data, &keys, memory, None, tuning)
        .await
        .map_err(at("linux/emulator_start_failed"))?;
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
        control = connecting => control
            .map_err(|e| machine.failure().unwrap_or(e))
            .map_err(at("linux/control_connection_failed"))?,
        reason = failing => return Err(("linux/boot_kernel_failed", reason)),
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
        apt: tokio::sync::Mutex::new(()),
        system: OnceCell::new(),
        data_ports: Arc::new(Mutex::new(DataPorts::new(CONTROL_PORT + 1..SYSTEM_PORT))),
        memory_mb: memory,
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
    /// One apt at a time (`install_package`, add-ons).
    apt: tokio::sync::Mutex<()>,
    /// The connection whose gate serves the namespace `system`.
    system: OnceCell<Link>,
    data_ports: Arc<Mutex<DataPorts>>,
    /// Memory this run of Linux started with, in MB.
    memory_mb: u32,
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
    /// Kills for lack of memory in the project seen so far.
    oom_kills: Mutex<u64>,
    /// The git configuration written last; written again when it changes,
    /// e.g. after connecting GitHub (`github/R8`).
    /// Held while it is being written: calls at once write it one after
    /// another, the script in Linux uses one temporary file (U-50).
    git: tokio::sync::Mutex<Option<GitSetup>>,
    /// Dropping it disconnects the folder, which is then not held open.
    folder: Mutex<Option<Connected>>,
}

/// The folder of a project in Linux; dropping it lets the folder go.
struct Connected {
    _end: tokio::sync::oneshot::Sender<()>,
    _watching: Option<Watching>,
    /// The data port of the session, given back once the folder is released.
    _data_port: Option<DataSession>,
}

/// The script `project-mount` waiting for `go`.
struct Paired {
    input: tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
    _session: crate::vm_link::Session,
}

struct DataSession {
    port: u8,
    released: Option<tokio::sync::oneshot::Receiver<()>>,
    ports: Arc<Mutex<DataPorts>>,
}

impl Drop for DataSession {
    fn drop(&mut self) {
        let (port, ports) = (self.port, self.ports.clone());
        let Some(released) = self.released.take() else {
            return;
        };
        let fallback = ports.clone();
        let wait = async move {
            let done = tokio::time::timeout(RELEASE_LIMIT, released).await;
            let mut ports = lock(&ports);
            if matches!(done, Ok(Ok(()))) {
                ports.released(port);
            } else {
                ports.retire(port);
                logbook::warning(Component::Files, "data_port_retired", "sandbox/R18")
                    .detail(format!("port {port}: the folder was not released in time"))
                    .log();
            }
        };
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => drop(runtime.spawn(wait)),
            // Without a runtime nothing can serve the port any more.
            Err(_) => lock(&fallback).retire(port),
        }
    }
}

/// Use of Linux by one call; Linux does not turn itself off meanwhile.
pub struct Call {
    running: Arc<Running>,
    shared: Arc<Shared>,
    /// Whether it is a use of Linux that postpones turning it off.
    counted: bool,
}

impl Call {
    /// This Linux still runs: it was not turned off or started again since
    /// the call began.
    pub fn is_current(&self) -> bool {
        !self.running.machine.ended()
            && matches!(&*lock(&self.shared.phase), Phase::Running(r) if Arc::ptr_eq(r, &self.running))
    }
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

impl Project {
    /// The same project for another task.
    pub fn clone_handle(&self) -> Self {
        Self {
            folder: self.folder.clone(),
            user: self.user.clone(),
            fs: self.fs.clone(),
        }
    }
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

/// What `run` says when ~/project is not connected; then it ran nothing.
const FOLDER_LOST_MARK: &str = "boxmybot: project_folder_lost";

/// The answer when the folder could not be connected again.
const FOLDER_LOST: &str = "project_folder_lost: the project folder ~/project could not be connected in Linux again; nothing was run. Call close_project and then the same tool again";

fn folder_lost(done: &Finished) -> bool {
    done.exit_code == Some(125)
        && String::from_utf8_lossy(&done.stderr.bytes).trim_end() == FOLDER_LOST_MARK
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Finished {
    pub stdout: Captured,
    pub stderr: Captured,
    /// `None`: ended by a signal.
    pub exit_code: Option<u32>,
    pub timed_out: bool,
    pub took: Duration,
    /// Linux killed it for lack of memory (`sandbox/R12`).
    pub out_of_memory: bool,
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

/// `[a-z0-9][a-z0-9+_.-]*`: a Debian package, no option or address.
pub fn check_package(name: &str) -> Result<(), String> {
    let mut chars = name.chars();
    let first = chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    let rest = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "+_.-".contains(c));
    if first && rest && name.len() <= 100 {
        Ok(())
    } else {
        Err(format!(
            "\"{name}\" is not a name of a Debian package: only a-z, 0-9 and + _ . -, starting with a letter or digit; no options or addresses"
        ))
    }
}

/// One word for the shell.
pub fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// What the agent gets when `install_package` fails: a code, advice and
/// only the last lines of the technical output, without the internal marker.
pub fn package_failure(output: &str) -> String {
    use crate::addons::Reason;
    let reason = Reason::of_apt(output);
    let advice = match reason {
        Reason::NoInternet => {
            "The computer is not connected to the internet. Tell the user; call install_package again once it is online."
        }
        Reason::DiskFull => {
            "There is not enough free space on the disk. Tell the user to free some space, then call install_package again."
        }
        _ => {
            "The Debian repository did not provide the package. Check the name of the package; if it is right, try again later."
        }
    };
    let lines: Vec<&str> = output
        .lines()
        .filter(|l| !l.starts_with("BOXMYBOT-APT ") && !l.trim().is_empty())
        .collect();
    let tail = lines[lines.len().saturating_sub(5)..].join("\n");
    format!(
        "package_install_failed ({}): {advice}\n{tail}",
        reason.code()
    )
}

impl Call {
    /// The same use of Linux once more; it postpones turning Linux off as
    /// long as the original would.
    pub fn clone_handle(&self) -> Self {
        self.shared.calls.fetch_add(1, Ordering::Relaxed);
        Call {
            running: self.running.clone(),
            shared: self.shared.clone(),
            counted: self.counted,
        }
    }

    async fn control(&self, command: &str) -> Result<String, String> {
        self.running.control(command).await
    }

    /// Installs a Debian package for all projects into the system part
    /// (`sandbox/R5`); the name is checked, never an option or an address.
    pub async fn install_package(&self, name: &str) -> Result<String, String> {
        check_package(name)?;
        self.system_apt("install", &[name])
            .await
            .map_err(|e| package_failure(&e))
    }

    /// `system-apt` in the namespace `system`, whose gate the core runs and
    /// allows only the default list (spec linux.md §Systémové balíčky). One
    /// at a time: apt keeps a lock.
    pub async fn system_apt(&self, command: &str, packages: &[&str]) -> Result<String, String> {
        let _one = self.running.apt.lock().await;
        self.running.system_gate(&self.shared.config.gate).await?;
        let mut line = format!("/usr/lib/boxmybot/system-apt {command}");
        for package in packages {
            check_package(package)?;
            line.push(' ');
            line.push_str(package);
        }
        self.control(&line).await
    }

    /// Writes of the system part without flushing (`true`) or back to the
    /// default (spec features/app/addons.md §Instalace).
    pub async fn set_system_no_flush(&self, no_flush: bool) -> Result<(), String> {
        let running = self.running.clone();
        let data = self.shared.config.data.clone();
        tokio::task::spawn_blocking(move || running.machine.set_system_no_flush(&data, no_flush))
            .await
            .map_err(|e| e.to_string())?
    }

    /// The disk nodes that write without flushing now (for checks).
    pub async fn nodes_without_flush(&self) -> Result<Vec<String>, String> {
        let running = self.running.clone();
        let data = self.shared.config.data.clone();
        tokio::task::spawn_blocking(move || running.machine.nodes_without_flush(&data))
            .await
            .map_err(|e| e.to_string())?
    }

    /// `sync` in Linux, then the system part back to flushing.
    pub async fn flush_system(&self) -> Result<(), String> {
        self.control("sync").await?;
        self.set_system_no_flush(false).await
    }

    /// Finishes or undoes an interrupted change of packages: `dpkg
    /// --configure -a`, `apt-get -f install`, `dpkg --audit` (spec
    /// features/app/repair.md §Rozpracované operace).
    pub async fn repair_packages(&self) -> Result<(), String> {
        self.system_apt("repair", &[]).await.map(|_| ())
    }

    /// Installs the packages of `addon` and runs its check; one that does
    /// not pass is removed again (spec features/app/addons.md §Instalace).
    pub async fn install_addon(
        &self,
        addon: &crate::addons::Addon,
        asked: &std::collections::BTreeSet<String>,
    ) -> Result<(Vec<crate::addons::Package>, u64), crate::addons::Reason> {
        use crate::addons::Reason;
        let output = self
            .system_apt("install-addon", addon.packages)
            .await
            .map_err(|e| {
                crate::logbook::warning(
                    crate::logbook::Component::Addons,
                    "addon_packages_not_installed",
                    "addons/apt_failed",
                )
                .detail(&e)
                .log();
                Reason::of_apt(&e)
            })?;
        let (packages, size) = crate::addons::added(&output, asked);
        if let Err(e) = self.control(addon.check).await {
            crate::logbook::warning(
                crate::logbook::Component::Linux,
                "addon_check_failed",
                "addons/check_failed",
            )
            .detail(&e)
            .log();
            let _ = self.system_apt("purge", addon.packages).await;
            return Err(Reason::CheckFailed);
        }
        Ok((packages, size))
    }

    /// Removes the packages of `addon` and what only they needed, then gives
    /// the space back (spec features/app/addons.md §Doplňky v Nastavení).
    pub async fn uninstall_addon(&self, packages: &[&str]) -> Result<(), String> {
        self.system_apt("purge", packages).await?;
        self.control("fstrim /mnt/system 2>/dev/null; true").await?;
        Ok(())
    }

    /// Runs the check of `addon` (diagnostics, `addons/R4`).
    pub async fn check_addon(&self, addon: &crate::addons::Addon) -> Result<(), String> {
        self.control(addon.check).await.map(|_| ())
    }

    /// Whether every package of `addon` is in the system part now; after a
    /// replaced system part they are not (`sandbox/R16`).
    pub async fn addon_present(&self, addon: &crate::addons::Addon) -> Result<bool, String> {
        let mut line = "dpkg-query -W -f '${db:Status-Abbrev}\\n'".to_owned();
        for package in addon.packages {
            check_package(package)?;
            line.push(' ');
            line.push_str(package);
        }
        let listed = self.running.control.run(&line).await?;
        let text = String::from_utf8_lossy(&listed.stdout);
        Ok(listed.exit_code == Some(0)
            && text.lines().count() == addon.packages.len()
            && text.lines().all(|l| l.starts_with("ii")))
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
            let data = lock(&running.data_ports);
            let free = (CONTROL_PORT + 1..SYSTEM_PORT).find(|port| {
                !data.reserved(*port) && projects.values().all(|slot| slot.port != *port)
            });
            drop(data);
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
                oom_kills: Mutex::new(0),
                git: tokio::sync::Mutex::new(None),
                folder: Mutex::new(None),
            });
            projects.insert(project.folder.clone(), slot.clone());
            (old, slot)
        };
        let (old, slot) = old;
        if let Some(old) = old {
            let stop = format!("/usr/lib/boxmybot/project-stop {} {}", old.port, old.user);
            self.control(&stop).await?;
        }
        Ok(slot)
    }

    /// Writes the git configuration of the project when it differs from
    /// what was written.
    async fn sync_git(&self, slot: &Slot, project: &Project) -> Result<(), String> {
        let Some(source) = self.shared.git.get() else {
            return Ok(());
        };
        let mut written = slot.git.lock().await;
        let wanted = source(&project.folder);
        if written.as_ref() == Some(&wanted) {
            return Ok(());
        }
        self.control(&wanted.command(&slot.user)).await?;
        *written = Some(wanted);
        Ok(())
    }

    async fn link<'a>(&self, slot: &'a Arc<Slot>, project: &Project) -> Result<&'a Link, String> {
        let open = async {
            let start = format!(
                "/usr/lib/boxmybot/project-start {} {}",
                slot.port, slot.user
            );
            let said = self.control(&start).await?;
            *lock(&slot.home_made_now) = Some(said.lines().any(|l| l == "created"));
            let machine = &self.running.machine;
            let (link, forwards) = machine
                .connect_forwarding(slot.port, &self.running.keys, &slot.user, PROJECT_LIMIT)
                .await?;
            let (end, ended) = tokio::sync::oneshot::channel();
            let fs = project.fs.clone();
            let project_id = self.project_id(project);
            let known = Known::new(fs.root()).of_project(project_id.clone());
            let known = Arc::new(known);
            // Without the gate (tests) the folder stands for the project.
            let owner = project_id
                .as_ref()
                .cloned()
                .unwrap_or_else(|| project.folder.display().to_string());
            let data_port = if FILES_OVER_SSH.load(Ordering::Relaxed) {
                None
            } else {
                let ports = lock(&self.running.projects);
                let used = |port: u8| ports.values().any(|s| s.port == port);
                let taken = lock(&self.running.data_ports).take(&owner, &project.folder, used);
                drop(ports);
                taken
            };
            let mut ended = Some(ended);
            let mut data_session = None;
            if let Some(port) = data_port {
                let paired = self.pair(port, slot.port, &slot.user).await;
                match paired {
                    Ok(paired) => {
                        let stream = self.running.machine.port(port)?;
                        let end = ended.take();
                        let released = sftp::serve_until(
                            stream,
                            fs.clone(),
                            Arc::default(),
                            end,
                            known.clone(),
                        )
                        .await;
                        paired
                            .input
                            .send(b"go\n".to_vec())
                            .map_err(|e| e.to_string())?;
                        // The script hands the port to sshfs and ends; its
                        // session may go once it has read `go`.
                        tokio::spawn(async move {
                            tokio::time::sleep(PAIRING_LIMIT).await;
                            drop(paired);
                        });
                        data_session = Some(DataSession {
                            port,
                            released: Some(released),
                            ports: self.running.data_ports.clone(),
                        });
                    }
                    Err(e) => {
                        lock(&self.running.data_ports).retire(port);
                        logbook::warning(Component::Files, "data_port_not_paired", "sandbox/R18")
                            .detail(format!("port {port}: {e}"))
                            .log();
                    }
                }
            }
            if let Some(ended) = ended {
                let stream = link.stream(MOUNT).await?;
                sftp::serve_until(stream, fs, Arc::default(), Some(ended), known.clone()).await;
            }
            let touched = Arc::downgrade(slot);
            let watching = folder_watch::watch(known, move |command| {
                let slot = touched.upgrade();
                async move {
                    let Some(slot) = slot else {
                        return false;
                    };
                    match slot.link.get() {
                        Some(link) => link.run(&command).await.is_ok(),
                        // The folder is only being connected.
                        None => true,
                    }
                }
            })
            .inspect_err(|e| {
                crate::logbook::warning(
                    crate::logbook::Component::Files,
                    "changes_not_watched",
                    "files/watch",
                )
                .detail(e)
                .log();
            });
            *lock(&slot.folder) = Some(Connected {
                _end: end,
                _watching: watching.ok(),
                _data_port: data_session,
            });
            if let Some(gate) = &self.shared.config.gate {
                start_gate(&link, gate.clone(), forwards, project.folder.clone(), None).await?;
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
        let connected = slot.link.initialized();
        let link = slot.link.get_or_try_init(|| open).await;
        if !connected {
            pulse::changed();
        }
        if link.is_err() {
            // The next call starts over.
            let mut projects = lock(&self.running.projects);
            projects.retain(|_, s| !Arc::ptr_eq(s, slot));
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

    /// A command as root in Linux, for integration tests only.
    #[cfg(feature = "test-hooks")]
    pub async fn as_root_for_tests(&self, command: &str) -> Result<String, String> {
        self.control(command).await
    }

    /// Users whose home has a broken `.venv`: its interpreter link points
    /// nowhere (spec features/app/repair.md §Oprava projektu, `repair/R3`).
    pub async fn broken_venvs(&self) -> Result<Vec<String>, String> {
        let listed = self
            .control(
                "for d in /home/*/; do p=\"${d}.venv/bin/python\"; \
                 if [ -L \"$p\" ] && [ ! -e \"$p\" ]; then basename \"$d\"; fi; done; true",
            )
            .await?;
        Ok(parse_users(&listed))
    }

    /// Users of projects in Linux (`projects/R17`).
    pub async fn project_users(&self) -> Result<Vec<String>, String> {
        let listed = self.control("/usr/lib/boxmybot/project-users").await?;
        Ok(parse_users(&listed))
    }

    /// Removes a user the app has no project for, with its home.
    pub async fn remove_user(&self, user: &str) -> Result<(), String> {
        if lock(&self.running.projects)
            .values()
            .any(|s| s.user == user)
        {
            return Err(format!("{user} is in use"));
        }
        self.control(&format!("/usr/lib/boxmybot/project-remove {user}"))
            .await
            .map(drop)
    }

    /// Folders whose user is logged in now.
    pub fn logged_in(&self) -> Vec<PathBuf> {
        lock(&self.running.projects)
            .iter()
            .filter(|(_, slot)| slot.link.get().is_some_and(|l| !l.is_closed()))
            .map(|(folder, _)| folder.clone())
            .collect()
    }

    /// The data port the folder of the project is connected on now; `None`
    /// when it goes over SSH or is not connected.
    pub fn data_port(&self, folder: &Path) -> Option<u8> {
        let projects = lock(&self.running.projects);
        let slot = projects.get(folder)?;
        let connected = lock(&slot.folder);
        connected.as_ref()?._data_port.as_ref().map(|d| d.port)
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
            let stop = format!("/usr/lib/boxmybot/project-stop {} {}", slot.port, slot.user);
            let stopped = self.control(&stop).await;
            // Only now: files being written by the commands are complete.
            // A call still running may hold the slot itself.
            drop(lock(&slot.folder).take());
            stopped?;
        }
        Ok(())
    }

    /// Memory this run of Linux has, in MB.
    pub fn memory_mb(&self) -> u32 {
        self.running.memory_mb
    }

    /// Identity of this run of Linux; a new start has another one.
    pub fn run_id(&self) -> usize {
        Arc::as_ptr(&self.running) as usize
    }

    /// Starts Chromium of the add-on `browser` in the network of the project
    /// (spec features/browser/page.md §Spuštění a izolace, control.md):
    /// without a profile under `bmb-browser`, with one under its own user.
    /// `window`: the window of the user; otherwise its pipe of DevTools is
    /// stdin and stdout of the result.
    pub async fn spawn_browser(
        &self,
        project: &Project,
        profile: Option<&crate::browser_profiles::BrowserProfile>,
        window: bool,
        switches: &[String],
    ) -> Result<crate::vm_link::Spawned, String> {
        // The project and its gate run: its network is the browser's.
        let slot = self.slot(project).await?;
        self.link(&slot, project).await?;
        let (user, id) = match profile {
            Some(p) => {
                self.profile_user(p).await?;
                (quoted(&p.linux_user), quoted(&p.profile_id))
            }
            None => ("-".to_owned(), "-".to_owned()),
        };
        let mode = if window { "window" } else { "pipe" };
        let mut command = format!(
            "/usr/lib/boxmybot/browser-run {} {user} {id} {mode}",
            quoted(&slot.user)
        );
        for switch in switches {
            command.push(' ');
            command.push_str(&quoted(switch));
        }
        self.running
            .control
            .spawn(&command)
            .await
            .map_err(|e| self.broken(e))
    }

    /// The user and the directory of a profile (control.md §Profil
    /// prohlížeče); again after a new system part with the same number.
    pub async fn profile_user(
        &self,
        profile: &crate::browser_profiles::BrowserProfile,
    ) -> Result<(), String> {
        check_profile_id(&profile.profile_id)?;
        self.control(&format!(
            "/usr/lib/boxmybot/profile-user {} {} {}",
            quoted(&profile.linux_user),
            profile.linux_uid,
            quoted(&profile.profile_id)
        ))
        .await
        .map(|_| ())
    }

    /// The data of a profile as tar without caches (control.md §Záloha
    /// profilu, bod 1).
    pub async fn export_profile(
        &self,
        profile: &crate::browser_profiles::BrowserProfile,
    ) -> Result<Vec<u8>, String> {
        check_profile_id(&profile.profile_id)?;
        let mut command = format!(
            "/usr/lib/boxmybot/profile-export {}",
            quoted(&profile.profile_id)
        );
        for excluded in crate::browser_profiles::EXCLUDED {
            command.push(' ');
            command.push_str(&quoted(excluded));
        }
        let output = self
            .running
            .control
            .run(&command)
            .await
            .map_err(|e| self.broken(e))?;
        if output.exit_code != Some(0) {
            return Err(format!(
                "the profile was not exported: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        Ok(output.stdout)
    }

    /// Unpacks a restored profile (control.md §Záloha profilu, Obnova).
    pub async fn import_profile(
        &self,
        profile: &crate::browser_profiles::BrowserProfile,
        tar: &[u8],
    ) -> Result<(), String> {
        self.profile_user(profile).await?;
        self.running
            .control
            .write(
                &format!(
                    "/usr/lib/boxmybot/profile-import {} {}",
                    quoted(&profile.linux_user),
                    quoted(&profile.profile_id)
                ),
                tar,
            )
            .await
            .map_err(|e| self.broken(e))
    }

    /// Deletes the data and the user of a profile.
    pub async fn remove_profile(&self, linux_user: &str, profile_id: &str) -> Result<(), String> {
        check_profile_id(profile_id)?;
        self.control(&format!(
            "/usr/lib/boxmybot/profile-remove {} {}",
            quoted(linux_user),
            quoted(profile_id)
        ))
        .await
        .map(|_| ())
    }

    /// Moves a download of the browser into `~/tmp/downloads` of the
    /// project, written as its user; returns the path and the size.
    pub async fn fetch_download(
        &self,
        project: &Project,
        browser_user: &str,
        guid: &str,
        name: &str,
    ) -> Result<(String, u64), String> {
        let slot = self.slot(project).await?;
        let output = self
            .running
            .control
            .run(&format!(
                "/usr/lib/boxmybot/browser-fetch {} {} {} {}",
                quoted(browser_user),
                quoted(&slot.user),
                quoted(guid),
                quoted(name)
            ))
            .await
            .map_err(|e| self.broken(e))?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        if let Some(size) = stderr.trim().strip_prefix("no_space ") {
            return Err(format!(
                "browser/no_space: the download of {size} bytes does not fit into ~/tmp; delete files there and try again"
            ));
        }
        if output.exit_code != Some(0) {
            return Err(format!("the download was not moved: {}", stderr.trim()));
        }
        let line = String::from_utf8_lossy(&output.stdout);
        let (path, size) = line
            .trim()
            .rsplit_once(' ')
            .ok_or("browser-fetch said nothing")?;
        let home = format!("/home/{}/", slot.user);
        let path = path
            .strip_prefix(&home)
            .map_or(path.to_owned(), |p| format!("~/{p}"));
        Ok((path, size.parse().unwrap_or(0)))
    }

    /// A connection to a server listening on `port` in the project.
    pub async fn tunnel(
        &self,
        project: &Project,
        port: u16,
    ) -> Result<russh::ChannelStream<russh::client::Msg>, String> {
        let slot = self.slot(project).await?;
        let link = self.link(&slot, project).await?;
        self.sync_git(&slot, project).await?;
        link.tunnel(port).await.map_err(|e| self.broken(e))
    }

    /// Whether something listens on TCP `port` in the network of the project.
    pub async fn listening(&self, project: &Project, port: u16) -> Result<bool, String> {
        let slot = self.slot(project).await?;
        let link = self.link(&slot, project).await?;
        self.sync_git(&slot, project).await?;
        let output = link
            .run("cat /proc/net/tcp /proc/net/tcp6 2>/dev/null")
            .await
            .map_err(|e| self.broken(e))?;
        Ok(listens(&String::from_utf8_lossy(&output.stdout), port))
    }

    /// Id of the project for the records.
    /// Pairs the data port with the script `project-mount` (runtime.md
    /// §Datový port složky projektu, bod 2). On success the script waits
    /// for `go` to hand the port to `sshfs` of `user`.
    async fn pair(&self, port: u8, ssh_port: u8, user: &str) -> Result<Paired, String> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let random = || crate::store::random_u64().map_err(|e| e.to_string());
        let token =
            || -> Result<String, String> { Ok(format!("{:016x}{:016x}", random()?, random()?)) };
        let (first, second) = (token()?, token()?);
        let command = format!(
            "/usr/lib/boxmybot/project-mount {port} {ssh_port} {} {first} {second}",
            quoted(user)
        );
        let spawned = self
            .running
            .control
            .spawn(&command)
            .await
            .map_err(|e| self.broken(e))?;
        let crate::vm_link::Spawned {
            input,
            stdout,
            stderr,
            status,
            session,
        } = spawned;
        let stderr = Mutex::new(stderr);
        // Locked only between awaits: the receiver is not shared otherwise.
        let stdout = Mutex::new(stdout);
        let said = |word: &'static str| {
            let (stdout, stderr) = (&stdout, &stderr);
            let status = status.clone();
            async move {
                let started = Instant::now();
                let mut text = Vec::new();
                loop {
                    text.extend(lock(stdout).try_iter().flatten());
                    if String::from_utf8_lossy(&text).lines().any(|l| l == word) {
                        return Ok(());
                    }
                    if lock(&status).is_some() {
                        let said: Vec<u8> = lock(stderr).try_iter().flatten().collect();
                        let said = String::from_utf8_lossy(&said);
                        return Err(format!(
                            "project-mount ended before {word}: {}",
                            said.trim()
                        ));
                    }
                    if started.elapsed() > PAIRING_LIMIT {
                        return Err(format!("project-mount did not say {word}"));
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            }
        };
        said("ready").await?;
        let mut stream = self.running.machine.port(port)?;
        stream
            .write_all(format!("\n{first}\n").as_bytes())
            .await
            .map_err(|e| e.to_string())?;
        let wanted = format!("\n{second}\n");
        let found = tokio::time::timeout(PAIRING_LIMIT, async {
            let mut seen: Vec<u8> = Vec::new();
            let mut buffer = [0u8; 4096];
            while seen.len() < PAIRING_SKIP + wanted.len() {
                let n = stream.read(&mut buffer).await.map_err(|e| e.to_string())?;
                if n == 0 {
                    return Err("the data port closed".to_owned());
                }
                seen.extend_from_slice(&buffer[..n]);
                if let Some(at) = find(&seen, wanted.as_bytes()) {
                    if at + wanted.len() != seen.len() {
                        return Err("data after the token on the data port".to_owned());
                    }
                    return Ok(());
                }
            }
            Err("no token on the data port".to_owned())
        })
        .await
        .map_err(|_| "no answer on the data port".to_owned())?;
        found?;
        said("paired").await?;
        Ok(Paired {
            input,
            _session: session,
        })
    }

    fn project_id(&self, project: &Project) -> Option<String> {
        let gate = self.shared.config.gate.as_ref()?;
        gate.project_id(&project.folder)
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
        let mut cancelled = std::pin::pin!(cancelled);
        let done = self
            .run_once(project, command, limit, cancelled.as_mut())
            .await?;
        if !folder_lost(&done) {
            return Ok(done);
        }
        // The connection of ~/project ended (sshfs of the user stopped,
        // U-97); nothing of the command ran. The project is connected anew.
        logbook::warning(
            Component::Files,
            "project_folder_reconnected",
            "sandbox/R18",
        )
        .log();
        self.end_project(&project.folder).await?;
        let done = self.run_once(project, command, limit, cancelled).await?;
        if folder_lost(&done) {
            return Err(FOLDER_LOST.to_owned());
        }
        Ok(done)
    }

    async fn run_once(
        &self,
        project: &Project,
        command: &Command,
        limit: Duration,
        cancelled: impl Future<Output = ()>,
    ) -> Result<Finished, String> {
        let slot = self.slot(project).await?;
        let link = self.link(&slot, project).await?;
        self.sync_git(&slot, project).await?;
        let id = self.id();
        let started = Instant::now();
        let mut stdout = Capture::new(&command.secrets);
        let mut stderr = Capture::new(&command.secrets);
        let mut on_output = |stream: Stream, piece: &[u8]| match stream {
            Stream::Out => stdout.push(piece),
            Stream::Err => stderr.push(piece),
        };
        let line = format!("/usr/lib/boxmybot/run {id} {}", quoted(&command.text));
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
        // Killed by a signal: was it for lack of memory?
        let out_of_memory =
            !timed_out && matches!(exit_code, None | Some(137)) && self.new_oom_kills(&slot).await;
        Ok(Finished {
            stdout: stdout.finish(),
            stderr: stderr.finish(),
            exit_code,
            timed_out,
            took: started.elapsed(),
            out_of_memory,
        })
    }

    /// Whether the kernel killed something for lack of memory since the last
    /// look of this project; the command ended by a signal meanwhile.
    async fn new_oom_kills(&self, slot: &Slot) -> bool {
        // The whole of Linux: the memory controller is not delegated to
        // projects, so their groups do not count kills.
        let read = "awk '/^oom_kill /{print $2}' /proc/vmstat".to_owned();
        let Ok(text) = self.control(&read).await else {
            return false;
        };
        let now = text.trim().parse::<u64>().unwrap_or(0);
        let mut seen = lock(&slot.oom_kills);
        let new = now > *seen;
        *seen = now;
        new
    }

    fn broken(&self, reason: String) -> String {
        if self.running.machine.ended() {
            ENDED.to_owned()
        } else {
            reason
        }
    }

    /// Ends a command with everything it has started.
    ///
    /// An overloaded Linux may need long for it: the call does not wait then
    /// and the ending goes on by itself.
    async fn end(&self, user: &str, id: &str) -> Result<(), String> {
        let stop = format!("/usr/lib/boxmybot/stop {user} {id}");
        let running = self.running.clone();
        let ending = tokio::spawn(async move { running.control(&stop).await });
        match tokio::time::timeout(END_LIMIT, ending).await {
            Ok(Ok(ended)) => ended.map(drop).map_err(|e| self.broken(e)),
            Ok(Err(e)) => Err(e.to_string()),
            Err(_) => {
                logbook::warning(Component::Linux, "command_still_ending", "linux/overloaded")
                    .log();
                Ok(())
            }
        }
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
        self.sync_git(&slot, project).await?;
        let path = format!("~/tmp/output/{name}");
        let command = format!("mkdir -p ~/tmp/output && cat > {path}");
        link.write(&command, bytes).await?;
        Ok(path)
    }

    /// Writes `bytes` to `~/<folder>/<name>` of the project and returns the
    /// path, e.g. a screenshot (`browser/R2`).
    pub async fn save_home(
        &self,
        project: &Project,
        folder: &str,
        name: &str,
        bytes: &[u8],
    ) -> Result<String, String> {
        let slot = self.slot(project).await?;
        let link = self.link(&slot, project).await?;
        self.sync_git(&slot, project).await?;
        let path = format!("~/{folder}/{name}");
        let command = format!("mkdir -p ~/{folder} && cat > {path}");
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
        self.sync_git(&slot, project).await?;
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
        let mut slot = self.slot(project).await?;
        let mut link = self.link(&slot, project).await?;
        let mounted = link.run("mountpoint -q ~/project").await;
        if mounted.map_err(|e| self.broken(e))?.exit_code != Some(0) {
            // As in [`Call::run`] (U-97).
            logbook::warning(
                Component::Files,
                "project_folder_reconnected",
                "sandbox/R18",
            )
            .log();
            self.end_project(&project.folder).await?;
            slot = self.slot(project).await?;
            link = self.link(&slot, project).await?;
            let again = link.run("mountpoint -q ~/project").await;
            if again.map_err(|e| self.broken(e))?.exit_code != Some(0) {
                return Err(FOLDER_LOST.to_owned());
            }
        }
        let _ = link;
        self.sync_git(&slot, project).await?;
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
            pulse::changed();
        }
        let line = format!("/usr/lib/boxmybot/run {id} {}", quoted(&command.text));
        let work = &self.shared.work;
        let attributed = work.attribute(&project.folder, logbook::request_id());
        let record = logbook::event(Component::Command, "background_command_ended")
            .project(self.project_id(project).as_deref())
            .program(&command.text)
            .single();
        tokio::spawn(async move {
            let _attributed = attributed;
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
            pulse::changed();
            record
                .exit_code(code)
                .number("output_bytes", state.output.end())
                .took(background.started.elapsed())
                .log();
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
    /// The namespace `system` with its gate, once per start of Linux: the
    /// gate allows only the default list (spec linux.md §Systémové balíčky).
    async fn system_gate(&self, gate: &Option<Arc<crate::gate::Gate>>) -> Result<(), String> {
        self.system
            .get_or_try_init(|| async {
                self.control(&format!(
                    "/usr/lib/boxmybot/system-net && (setsid /usr/lib/boxmybot/serve-port {SYSTEM_PORT} root >/dev/null 2>&1 </dev/null &)"
                ))
                .await?;
                let (link, forwards) = self
                    .machine
                    .connect_forwarding(SYSTEM_PORT, &self.keys, "root", PROJECT_LIMIT)
                    .await?;
                if let Some(gate) = gate {
                    start_gate(
                        &link,
                        gate.clone(),
                        forwards,
                        PathBuf::from(crate::gate::SYSTEM),
                        Some("system"),
                    )
                    .await?;
                }
                Ok::<_, String>(link)
            })
            .await
            .map(|_| ())
    }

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
            crate::logbook::warning(
                crate::logbook::Component::Linux,
                "ended_by_force",
                "linux/stop_timeout",
            )
            .detail(&e)
            .log();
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
    namespace: Option<&str>,
) -> Result<(), String> {
    use tokio::io::AsyncBufReadExt;
    link.forward_remote(crate::gate::TUNNEL_PORT).await?;
    tokio::spawn(async move {
        while let Some(channel) = forwards.recv().await {
            tokio::spawn(gate.clone().handle(folder.clone(), channel.into_stream()));
        }
    });
    let command = match namespace {
        Some(namespace) => format!("exec /usr/lib/boxmybot/netgate {namespace} 2>&1"),
        None => "exec /usr/lib/boxmybot/netgate 2>&1".to_owned(),
    };
    let stream = link.stream(&command).await?;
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
            crate::logbook::warning(
                crate::logbook::Component::Network,
                "gate_message",
                "network/gate_in_linux",
            )
            .detail(line)
            .log();
        }
    });
    Ok(())
}

/// Where `needle` starts in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Whether a listing of `/proc/net/tcp` (or `tcp6`) has a listening socket
/// on `port`, on any address.
/// Ids of profiles are made by the core: hex only.
pub fn check_profile_id(id: &str) -> Result<(), String> {
    if !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(format!("not an id of a profile: {id}"))
    }
}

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

/// Names one per line, empty lines left out.
fn parse_users(listed: &str) -> Vec<String> {
    listed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {

    /// U-157: a start that ended before Linux answered is checked for a
    /// damaged system part; other failures are not.
    #[test]
    fn only_a_start_ended_before_the_answer_checks_the_system_part() {
        assert!(super::ended_before_answer("linux/boot_kernel_failed"));
        assert!(super::ended_before_answer(
            "linux/control_connection_failed"
        ));
        assert!(!super::ended_before_answer("linux/emulator_start_failed"));
        assert!(!super::ended_before_answer("linux/system_disk_failed"));
    }

    #[test]
    fn listed_users_leave_out_empty_lines() {
        assert_eq!(parse_users("a\n\n b \n"), ["a", "b"]);
        assert!(parse_users("").is_empty());
    }
    use super::*;

    #[test]
    fn a_failed_package_gives_a_code_and_a_short_output() {
        let mut output = String::from("Linux refused `system-apt install jq`:\n");
        for i in 0..40 {
            output.push_str(&format!("Ign:{i} https://deb.debian.org trixie\n"));
        }
        output.push_str("BOXMYBOT-APT no_internet\n");
        let got = package_failure(&output);
        assert!(
            got.starts_with("package_install_failed (no_internet): The computer is not connected")
        );
        assert!(!got.contains("BOXMYBOT-APT"));
        assert!(!got.contains("Ign:34 "));
        assert!(got.contains("Ign:39 "));
        assert_eq!(got.lines().count(), 6);
    }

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

    #[test]
    fn package_names_without_options_or_addresses() {
        // sandbox/R5, linux.md criterion 4.
        for ok in ["imagemagick", "py3-pip", "g++", "lib.x_1"] {
            assert_eq!(check_package(ok), Ok(()), "{ok}");
        }
        for bad in [
            "",
            "-X",
            "--allow-untrusted",
            "http://evil/x.apk",
            "a b",
            "A",
            "x;rm",
            "/tmp/x",
        ] {
            assert!(check_package(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn linux_is_silent_after_two_minutes_but_not_after_sleep() {
        let mut answering = Answering::new();
        let start = answering.planned;
        let after = |seconds| start + Duration::from_secs(seconds);
        for second in 1..120 {
            answering.planned = after(second);
            let asks = answering.is_time_to_ask(after(second));
            assert_eq!(asks, second % 30 == 0, "{second}");
            assert!(!answering.is_silent(after(second)));
        }
        answering.is_time_to_ask(after(120));
        assert!(answering.is_silent(after(120)));
        // The computer slept for an hour: the time starts again.
        answering.is_time_to_ask(after(3720));
        assert!(!answering.is_silent(after(3720)));
    }
}
