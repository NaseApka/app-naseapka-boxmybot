//! Linux of the app: when it starts and stops, projects and commands in it
//! (spec features/sandbox/linux.md, commands.md, runtime.md). The rest of the
//! core asks here and never touches the machine itself.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tokio::sync::OnceCell;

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
    /// Packages the agent installed (`sandbox/R5`), installed again after
    /// every start: a new image of Linux does not have them.
    packages: std::sync::OnceLock<Packages>,
    /// Git of a project: author and the backup (`github/R7`, `github/R8`).
    git: std::sync::OnceLock<GitSource>,
    work: crate::running_work::Work,
}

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

type Packages = Box<dyn Fn() -> Result<std::collections::BTreeSet<String>, String> + Send + Sync>;

struct Users {
    known: Box<dyn Fn() -> Result<std::collections::BTreeSet<String>, String> + Send + Sync>,
    pending: Box<dyn Fn() -> Result<std::collections::BTreeSet<String>, String> + Send + Sync>,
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
            crate::logbook::warning(
                crate::logbook::Component::Linux,
                "sizes_not_measured",
                "linux/measure",
            )
            .detail(&e)
            .log();
            return;
        }
    };
    let data = &shared.config.data;
    let sizes = Sizes {
        at: crate::project_access::now(),
        homes,
        disk: vm_process::disk_usage(&data.join(vm_process::DATA_DISK)),
    };
    let saved = serde_json::to_vec(&sizes)
        .map_err(|e| e.to_string())
        .and_then(|text| std::fs::write(Sizes::path(data), text).map_err(|e| e.to_string()));
    if let Err(e) = saved {
        crate::logbook::warning(
            crate::logbook::Component::Linux,
            "sizes_not_saved",
            "linux/sizes_write",
        )
        .detail(&e)
        .log();
    }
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
        "Linux has these tools: {}. Ask for another Alpine package with install_package.",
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

    /// Packages to install after each start (`sandbox/R5`). Set once.
    pub fn set_packages(
        &self,
        installed: impl Fn() -> Result<std::collections::BTreeSet<String>, String>
        + Send
        + Sync
        + 'static,
    ) {
        let _ = self.0.packages.set(Box::new(installed));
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
            users: std::sync::OnceLock::new(),
            packages: std::sync::OnceLock::new(),
            git: std::sync::OnceLock::new(),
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

async fn start(shared: Arc<Shared>) {
    logbook::event(Component::Linux, "start_began").log();
    let began = Instant::now();
    let result = boot(&shared.config).await;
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
            health::clear(Problem::LinuxCrashed);
            health::clear(Problem::LinuxNotResponding);
            *lock(&shared.last_use) = Instant::now();
            *phase = Phase::Running(running.clone());
            pulse::changed();
            tokio::spawn(ask(shared.clone(), running.clone()));
            tokio::spawn(watch(shared.clone(), running));
            if let Some(listener) = shared.on_start.get() {
                listener(Ok(()));
            }
        }
        Err((code, reason)) => {
            logbook::failure(Component::Linux, "start_failed", code)
                .took(began.elapsed())
                .detail(&reason)
                .log();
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

/// Installs packages of the agent again; one that fails is tried at the
/// next start (spec linux.md §Systémové balíčky).
async fn reinstall(shared: &Arc<Shared>, running: &Arc<Running>) {
    let Some(installed) = shared.packages.get() else {
        return;
    };
    let names = match installed() {
        Ok(names) => names,
        Err(e) => {
            return crate::logbook::warning(
                crate::logbook::Component::Linux,
                "packages_not_installed_again",
                "linux/packages_list",
            )
            .detail(&e)
            .log();
        }
    };
    for name in names {
        if check_package(&name).is_err() {
            continue;
        }
        if let Err(e) = running
            .control(&format!("apk add --no-cache -- {name}"))
            .await
        {
            crate::logbook::warning(
                crate::logbook::Component::Linux,
                "packages_not_installed_again",
                "linux/package_install",
            )
            .detail(format!("{name}: {e}"))
            .log();
        }
    }
}

/// Turns an idle Linux off and notices one that has ended.
async fn watch(shared: Arc<Shared>, running: Arc<Running>) {
    let mut ends = vm_process::OUTPUT_ENDS.subscribe();
    reconcile(&shared, &running).await;
    let mut measured = Instant::now();
    measure(&shared, &running).await;
    reinstall(&shared, &running).await;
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
                || *lock(&shared.last_use) > measured;
            let time = measured.elapsed() >= MEASURE && used;
            if slept || time {
                set_clock(&running).await;
            }
            if time {
                measured = Instant::now();
                measure(&shared, &running).await;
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
            if let Some(mut sizes) = Sizes::load(&config.data) {
                sizes.disk = vm_process::disk_usage(&config.data.join(vm_process::DATA_DISK));
                if let Ok(text) = serde_json::to_vec(&sizes) {
                    let _ = std::fs::write(Sizes::path(&config.data), text);
                }
            }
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

/// A failure has the code of its step for the records.
async fn boot(config: &Config) -> Result<Running, (&'static str, String)> {
    let at = |code: &'static str| move |reason: String| (code, reason);
    let memory = (config.memory_mb)().map_err(at("linux/settings_unreadable"))?;
    std::fs::create_dir_all(&config.data)
        .map_err(|e| format!("{}: {e}", config.data.display()))
        .map_err(at("linux/data_folder_failed"))?;
    let keys = Keys::generate().map_err(at("linux/keys_failed"))?;
    let machine = Machine::start(&config.image, &config.data, &keys, memory, None)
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

/// `[a-z0-9][a-z0-9+_.-]*`: an Alpine package, no option or address.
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
            "\"{name}\" is not a name of an Alpine package: only a-z, 0-9 and + _ . -, starting with a letter or digit; no options or addresses"
        ))
    }
}

/// One word for the shell.
pub fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

impl Call {
    async fn control(&self, command: &str) -> Result<String, String> {
        self.running.control(command).await
    }

    /// Installs an Alpine package for all projects (`sandbox/R5`); the name
    /// is checked, never an option or an address.
    pub async fn install_package(&self, name: &str) -> Result<String, String> {
        check_package(name)?;
        self.control(&format!("apk add --no-cache -- {name}")).await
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
            let stream = link.stream(MOUNT).await?;
            let (end, ended) = tokio::sync::oneshot::channel();
            let fs = project.fs.clone();
            let known = Known::new(fs.root()).of_project(self.project_id(project));
            let known = Arc::new(known);
            sftp::serve_until(stream, fs, Arc::default(), Some(ended), known.clone()).await;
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
            });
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

    /// Users of projects in Linux (`projects/R17`).
    pub async fn project_users(&self) -> Result<Vec<String>, String> {
        let listed = self.control("/usr/lib/boxmybot/project-users").await?;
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
        let slot = self.slot(project).await?;
        self.link(&slot, project).await?;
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
) -> Result<(), String> {
    use tokio::io::AsyncBufReadExt;
    link.forward_remote(crate::gate::TUNNEL_PORT).await?;
    tokio::spawn(async move {
        while let Some(channel) = forwards.recv().await {
            tokio::spawn(gate.clone().handle(folder.clone(), channel.into_stream()));
        }
    });
    let stream = link.stream("exec /usr/lib/boxmybot/netgate 2>&1").await?;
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
