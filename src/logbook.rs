//! Records of what the app did (spec features/app/logging.md). A record has
//! only fields named here and every text in it is either fixed in the code or
//! cleaned by a type of this module: messages of libraries, commands, paths
//! and names of projects have no way in (`logging/R2`).

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender, TrySendError};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use jiff::{SignedDuration, Timestamp};
use serde_json::{Map, Value, json};

use crate::events;

/// In the local data of the app.
pub const FOLDER: &str = "logs";
/// Records waiting for the writing thread; more are dropped and counted.
const QUEUE: usize = 4096;
/// A repeated error is summed up this long after its last occurrence.
const QUIET: SignedDuration = SignedDuration::from_mins(10);
/// And at the latest after this.
const LONGEST: SignedDuration = SignedDuration::from_hours(1);
/// Different rejected attempts of one project written in an hour.
const REJECTED_PER_HOUR: usize = 100;
const TEXT_LIMIT: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Operational,
    Security,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Operational => "operational",
            Self::Security => "security",
        }
    }
    fn days(self) -> i64 {
        match self {
            Self::Operational => 14,
            Self::Security => 90,
        }
    }
    fn file_limit(self) -> u64 {
        match self {
            Self::Operational => 5_000_000,
            Self::Security => 500_000,
        }
    }
    fn total_limit(self) -> u64 {
        self.file_limit() * 10
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    fn name(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Component {
    App,
    Window,
    Install,
    Update,
    Linux,
    Mcp,
    Command,
    Files,
    Network,
    Browser,
    Addons,
    Github,
    SettingsBackup,
    Remote,
    Templates,
    Diagnostics,
}

impl Component {
    fn name(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Window => "window",
            Self::Install => "install",
            Self::Update => "update",
            Self::Linux => "linux",
            Self::Mcp => "mcp",
            Self::Command => "command",
            Self::Files => "files",
            Self::Network => "network",
            Self::Browser => "browser",
            Self::Addons => "addons",
            Self::Github => "github",
            Self::SettingsBackup => "settings_backup",
            Self::Remote => "remote",
            Self::Templates => "templates",
            Self::Diagnostics => "diagnostics",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    User,
    Agent,
    App,
}

impl Actor {
    fn name(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Agent => "agent",
            Self::App => "app",
        }
    }
}

tokio::task_local! {
    /// Number of the agent's request being carried out.
    static REQUEST: String;
}

/// Runs the work of one request of an agent under its own number.
pub async fn request<F: Future>(work: F) -> F::Output {
    let id = crate::store::random_u64().map_or_else(|_| "0".into(), |n| format!("{n:016x}"));
    REQUEST.scope(id, work).await
}

/// Goes on under a number taken by [`request_id`] before starting a task.
pub async fn within<F: Future>(id: Option<String>, work: F) -> F::Output {
    match id {
        Some(id) => REQUEST.scope(id, work).await,
        None => work.await,
    }
}

pub fn request_id() -> Option<String> {
    REQUEST.try_with(Clone::clone).ok()
}

/// Characters a name of an agent or a version may have.
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric() || " ._+-()".contains(*c))
        .take(TEXT_LIMIT)
        .collect()
}

/// Name of the program of a command, without its path and arguments.
pub fn program_of(command: &str) -> String {
    let found = words(command).and_then(|words| {
        let word = words.into_iter().find(|w| !is_assignment(w))?;
        let name = word.text.rsplit('/').next()?.to_owned();
        let fits = (1..=TEXT_LIMIT).contains(&name.len())
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b));
        fits.then_some(name)
    });
    found.unwrap_or_else(|| "unknown".to_owned())
}

struct Word {
    text: String,
    /// Position of the first `=` written without quotes.
    equals: Option<usize>,
}

fn is_assignment(word: &Word) -> bool {
    word.equals.is_some_and(|at| {
        let name = &word.text[..at];
        !name.is_empty()
            && !name.starts_with(|c: char| c.is_ascii_digit())
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    })
}

/// Words of the first simple command; `None` when quotes do not end or the
/// first words need the shell to be understood.
fn words(command: &str) -> Option<Vec<Word>> {
    let mut out = Vec::new();
    let mut word: Option<Word> = None;
    let mut chars = command.chars();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' | '\n' => {
                out.extend(word.take());
                if c == '\n' && !out.is_empty() {
                    break;
                }
                continue;
            }
            ';' | '|' | '&' | '<' | '>' | '(' | ')' => break,
            _ => {}
        }
        let word = word.get_or_insert(Word {
            text: String::new(),
            equals: None,
        });
        match c {
            '\'' => loop {
                match chars.next()? {
                    '\'' => break,
                    c => word.text.push(c),
                }
            },
            '"' => loop {
                match chars.next()? {
                    '"' => break,
                    '\\' => word.text.push(chars.next()?),
                    c => word.text.push(c),
                }
            },
            '\\' => word.text.push(chars.next()?),
            '=' if word.equals.is_none() => {
                word.equals = Some(word.text.len());
                word.text.push('=');
            }
            c => word.text.push(c),
        }
    }
    out.extend(word);
    Some(out)
}

/// One record; made by [`event`] and written by [`Record::log`].
#[derive(Debug, Clone)]
pub struct Record {
    kind: Kind,
    level: Level,
    component: Component,
    event: Cow<'static, str>,
    error_code: Option<Cow<'static, str>>,
    project_id: Option<String>,
    request_id: Option<String>,
    fields: Map<String, Value>,
    /// Makes records with the same error different, e.g. a blocked domain.
    target: String,
    rejected: bool,
    /// Never joined with others, e.g. calls of tools.
    single: bool,
    /// Free text for the developer, never stored.
    detail: Option<String>,
}

/// An operational record of the level `info`.
pub fn event(component: Component, event: &'static str) -> Record {
    Record {
        kind: Kind::Operational,
        level: Level::Info,
        component,
        event: event.into(),
        error_code: None,
        project_id: None,
        request_id: request_id(),
        fields: Map::new(),
        target: String::new(),
        rejected: false,
        single: false,
        detail: None,
    }
}

/// A failed step: `code` names the part and the step, e.g. `linux/boot`.
pub fn failure(component: Component, name: &'static str, code: &'static str) -> Record {
    let mut record = event(component, name);
    record.level = Level::Error;
    record.error_code = Some(code.into());
    record
}

/// Something smaller went wrong and the app goes on.
pub fn warning(component: Component, name: &'static str, code: &'static str) -> Record {
    failure(component, name, code).level(Level::Warn)
}

/// Part of the app a module of the template belongs to; a test checks that
/// every module the template reports is here.
fn component_of(module: &str) -> Option<Component> {
    Some(match module {
        "core" | "main" | "ipc" | "tray" | "notifications" => Component::App,
        "window" => Component::Window,
        "installation" => Component::Install,
        "update" => Component::Update,
        "mcp" => Component::Mcp,
        _ => return None,
    })
}

/// An event of the template without its `detail`; of `fields` only those
/// known for the event (spec §Události ze šablony).
fn from_template(reported: &events::Event) -> Record {
    let component = component_of(reported.module).unwrap_or(Component::App);
    let code = |text: &str| plain(&text.replace('-', "_"));
    let name = code(reported.code);
    let mut record = event(component, "");
    record.level = match reported.level {
        events::Level::Error => Level::Error,
        events::Level::Warning => Level::Warn,
        events::Level::Info => Level::Info,
    };
    if record.level > Level::Info {
        record.error_code = Some(format!("{}/{name}", component.name()).into());
    }
    record.event = name.into();
    if let Some(cause) = &reported.cause {
        record = record.field("cause", code(cause).into());
    }
    if let Some(number) = reported.os_error {
        record = record.field("os_error", number.into());
    }
    if (reported.module, reported.code) == ("installation", "install-failed") {
        for (name, value) in &reported.fields {
            record = match *name {
                "time" => match value.parse::<Timestamp>() {
                    Ok(time) => record.field("failed_at", time_text(time)),
                    Err(_) => record,
                },
                "version" => record.version("failed_version", value),
                "source" => record.id("source", value),
                "step" => record.id("step", value),
                _ => record,
            };
        }
    }
    record.detail.clone_from(&reported.detail);
    record
}

/// A decision about security, kept apart and longer (`logging/R4`).
pub fn security(component: Component, name: &'static str, actor: Actor) -> Record {
    let mut record = event(component, name);
    record.kind = Kind::Security;
    record.field("actor", actor.name().into())
}

/// An attempt to cross a boundary, refused by the app.
pub fn rejected(component: Component, what: &'static str, actor: Actor) -> Record {
    let mut record = security(component, "boundary_rejected", actor);
    record.level = Level::Warn;
    record.error_code = Some(what.into());
    record.rejected = true;
    record
}

impl Record {
    fn field(mut self, name: &'static str, value: Value) -> Self {
        self.fields.insert(name.to_owned(), value);
        self
    }

    pub fn level(mut self, level: Level) -> Self {
        self.level = level;
        self
    }

    /// Random id of the project, never its name.
    pub fn project(mut self, project_id: Option<&str>) -> Self {
        self.project_id = project_id.map(plain);
        self
    }

    /// Looks the id up in the state of the app.
    pub fn project_at(self, state: &Path, folder: &Path) -> Self {
        let state = crate::store::State::load(state).ok();
        let id = state.and_then(|s| Some(s.project(folder)?.project_id.clone()));
        self.project(id.as_deref())
    }

    pub fn request(mut self, id: Option<String>) -> Self {
        self.request_id = id;
        self
    }

    /// Requests whose commands ran when it happened.
    pub fn requests(mut self, ids: Vec<String>) -> Self {
        match ids.as_slice() {
            [] => self,
            [one] => {
                self.request_id = Some(one.clone());
                self
            }
            _ => self.field("request_ids", ids.into()),
        }
    }

    pub fn number(self, name: &'static str, value: u64) -> Self {
        self.field(name, value.into())
    }

    /// A value fixed in the code.
    pub fn tag(self, name: &'static str, value: &'static str) -> Self {
        self.field(name, value.into())
    }

    pub fn took(self, time: Duration) -> Self {
        let ms = u64::try_from(time.as_millis()).unwrap_or(u64::MAX);
        self.number("duration_ms", ms)
    }

    /// `ok`, or the code of the error.
    pub fn result(mut self, result: Result<(), &'static str>) -> Self {
        if let Err(code) = result {
            self.level = self.level.max(Level::Warn);
            self.error_code = Some(code.into());
        }
        self.field("result", result.err().unwrap_or("ok").into())
    }

    pub fn cause(self, code: &'static str) -> Self {
        self.field("cause", code.into())
    }

    pub fn os_error(self, e: &std::io::Error) -> Self {
        match e.raw_os_error() {
            Some(code) => self.field("os_error", code.into()),
            None => self,
        }
    }

    pub fn exit_code(self, code: Option<u32>) -> Self {
        self.field("exit_code", code.into())
    }

    pub fn program(self, command: &str) -> Self {
        self.field("program", program_of(command).into())
    }

    /// Where a connection goes; only the host, never the rest of an address.
    pub fn address(mut self, host: &str, protocol: Option<&'static str>, port: u16) -> Self {
        let host: String = host
            .chars()
            .filter(|c| c.is_alphanumeric() || ".-:*_".contains(*c))
            .take(253)
            .collect();
        self.target = format!("{host} {protocol:?} {port}");
        self.field("domain", host.into())
            .field("protocol", protocol.into())
            .number("port", port.into())
    }

    /// Name and version of an agent as it introduced itself.
    pub fn client(self, name: &str, version: &str) -> Self {
        self.field("client", plain(name).into())
            .field("client_version", plain(version).into())
    }

    /// Version of the app, the system or a processor.
    pub fn version(self, name: &'static str, version: &str) -> Self {
        self.field(name, plain(version).into())
    }

    /// Random id given by the app, e.g. of a remote server.
    pub fn id(self, name: &'static str, id: &str) -> Self {
        self.field(name, plain(id).into())
    }

    /// Addresses in the program of the app, hexadecimal numbers.
    pub fn offsets(self, text: &str) -> Self {
        let numbers: Vec<Value> = text
            .split_whitespace()
            .filter(|w| w.contains("0x") && w.len() <= 24)
            .map(|w| plain(&w.replace(':', "-")).into())
            .collect();
        self.field("offsets", numbers.into())
    }

    /// Place in the source code of the app.
    pub fn place(self, file: &str, line: u32) -> Self {
        let file: String = file
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || "._-/\\".contains(*c))
            .collect();
        // Only from `src` on: the rest is the computer the app was built on.
        let from = file.rfind("src").unwrap_or(0);
        self.field("file", file[from..].into())
            .number("line", line.into())
    }

    pub fn single(mut self) -> Self {
        self.single = true;
        self
    }

    /// Text of an error for the developer: only a debug build writes it, to
    /// the standard error, and it is never stored (`logging/R2`).
    pub fn detail(mut self, detail: impl std::fmt::Display) -> Self {
        self.detail = Some(detail.to_string());
        self
    }

    pub fn log(mut self) {
        if let Some(detail) = self.detail.take()
            && cfg!(debug_assertions)
        {
            let part = self.component.name();
            let _ = writeln!(std::io::stderr(), "{part} {}: {detail}", self.event);
        }
        #[cfg(test)]
        caught::push(&self);
        if let Some(book) = BOOK.get() {
            book.send(self);
        }
    }

    fn key(&self) -> Option<String> {
        let code = self.error_code.as_deref()?;
        (!self.single).then(|| {
            format!(
                "{} {} {code} {:?} {:?} {}",
                self.component.name(),
                self.event,
                self.fields.get("cause"),
                self.project_id,
                self.target
            )
        })
    }

    fn line(&self, time: Timestamp, run: &str) -> Map<String, Value> {
        let mut line = Map::new();
        let mut put = |name: &str, value: Value| line.insert(name.to_owned(), value);
        put("time", format!("{time:.3}").into());
        put("level", self.level.name().into());
        put("component", self.component.name().into());
        put("event", self.event.as_ref().into());
        put("version", crate::VERSION.into());
        put("process_run", run.into());
        for (name, value) in [
            ("project_id", self.project_id.clone()),
            ("request_id", self.request_id.clone()),
            ("error_code", self.error_code.as_deref().map(str::to_owned)),
        ] {
            if let Some(value) = value {
                put(name, value.into());
            }
        }
        line.extend(self.fields.clone());
        line
    }
}

/// Values that must not appear even by mistake.
static SECRETS: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Everything read from or written to the store of passwords passes here.
pub fn secret(value: &str) {
    if !value.trim().is_empty() {
        let mut secrets = SECRETS.lock().unwrap_or_else(|e| e.into_inner());
        secrets.insert(value.to_owned());
    }
}

/// `text` with every known secret value replaced by `***`.
pub fn masked(text: &str) -> String {
    let mut value = Value::String(text.to_owned());
    mask(
        &mut value,
        &SECRETS.lock().unwrap_or_else(|e| e.into_inner()),
    );
    match value {
        Value::String(text) => text,
        _ => String::new(),
    }
}

fn mask(value: &mut Value, secrets: &BTreeSet<String>) {
    match value {
        Value::String(text) => {
            let mut masker = crate::output::Masker::new(secrets.iter().map(String::as_str));
            let mut out = masker.push(text.as_bytes());
            out.extend(masker.finish());
            *text = String::from_utf8_lossy(&out).into_owned();
        }
        Value::Array(all) => all.iter_mut().for_each(|v| mask(v, secrets)),
        _ => {}
    }
}

static BOOK: OnceLock<Sending> = OnceLock::new();

/// Records of unit tests, which have no book: event names with the error
/// code and tags, for checks that an event was recorded.
#[cfg(test)]
pub mod caught {
    use std::sync::Mutex;

    static CAUGHT: Mutex<Vec<String>> = Mutex::new(Vec::new());

    pub(super) fn push(record: &super::Record) {
        let mut line = format!(
            "{} {}",
            record.event,
            record.error_code.as_deref().unwrap_or("-")
        );
        for (k, v) in &record.fields {
            line.push_str(&format!(" {k}={v}"));
        }
        CAUGHT.lock().unwrap_or_else(|e| e.into_inner()).push(line);
    }

    /// Caught lines containing every one of `parts`.
    pub fn any(parts: &[&str]) -> bool {
        CAUGHT
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .any(|l| parts.iter().all(|p| l.contains(p)))
    }
}

enum Order {
    Write(Box<(Timestamp, Map<String, Value>, Record)>),
    Finish(mpsc::Sender<()>),
}

struct Sending {
    sender: SyncSender<Order>,
    dropped: std::sync::Arc<AtomicU64>,
    run: String,
}

impl Sending {
    fn send(&self, record: Record) {
        if record.level < Level::Info && !cfg!(debug_assertions) {
            return;
        }
        if record.kind == Kind::Operational {
            crate::health::noticed(record.component, record.level, record.error_code.as_deref());
        }
        let time = Timestamp::now();
        let mut line = record.line(time, &self.run);
        {
            // Masked here: the queue already has nothing secret.
            let secrets = SECRETS.lock().unwrap_or_else(|e| e.into_inner());
            for (_, value) in line.iter_mut() {
                mask(value, &secrets);
            }
        }
        let order = Order::Write(Box::new((time, line, record)));
        if let Err(TrySendError::Full(_)) = self.sender.try_send(order) {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Which process writes; each has files of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Process {
    Core,
    Window,
}

impl Process {
    fn name(self) -> &'static str {
        match self {
            Self::Core => "core",
            Self::Window => "window",
        }
    }
}

pub fn folder() -> Result<PathBuf, String> {
    crate::paths::dir(crate::paths::Kind::LocalData)
        .map(|dir| dir.join(FOLDER))
        .map_err(|e| e.to_string())
}

/// The first start after installing and after a change of the version.
pub fn note_version(folder: &Path) {
    let path = folder.join("version");
    let before = std::fs::read_to_string(&path).ok();
    if before.as_deref() == Some(crate::VERSION) {
        return;
    }
    let record = event(Component::Install, "first_start_of_version");
    let record = match &before {
        Some(version) => record.version("previous_version", version),
        None => record,
    };
    record.version("new_version", crate::VERSION).log();
    let _ = std::fs::write(path, crate::VERSION);
}

static STARTED: OnceLock<SystemTime> = OnceLock::new();

/// When this process began to keep records.
pub fn started() -> SystemTime {
    *STARTED.get_or_init(SystemTime::now)
}

/// Starts writing, also what the modules of the template report. Called once,
/// first in `main` of a process that is to be the core or the window.
pub fn connect(process: Process) {
    started();
    start(process);
    events::connect(|event| from_template(event).log());
}

/// Starts writing. Nothing here may stop the app: a failure only means that
/// records are dropped until the folder can be written.
pub fn start(process: Process) {
    let Ok(folder) = folder() else {
        return;
    };
    let (sender, orders) = mpsc::sync_channel(QUEUE);
    let dropped = std::sync::Arc::<AtomicU64>::default();
    let run = crate::store::random_u64().map_or_else(|_| "0".into(), |n| format!("{n:016x}"));
    let sending = Sending {
        sender,
        dropped: dropped.clone(),
        run: run.clone(),
    };
    if BOOK.set(sending).is_err() {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("logbook".into())
        .spawn(move || {
            let mut book = Book::new(&folder, process, run);
            book.clean(Timestamp::now());
            let mut missed = 0;
            loop {
                let order = orders.recv_timeout(Duration::from_secs(30));
                let now = Timestamp::now();
                book.tick(now);
                missed += dropped.swap(0, Ordering::Relaxed);
                if missed > 0 && book.dropped(now, missed) {
                    missed = 0;
                }
                match order {
                    Ok(Order::Write(order)) => {
                        let (time, line, record) = *order;
                        if !book.add(time, line, &record) {
                            missed += 1;
                        }
                    }
                    Ok(Order::Finish(done)) => {
                        book.finish(now);
                        let _ = done.send(());
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        });
    // Without the thread the queue fills up and the records are dropped.
    drop(spawned);
}

/// Writes what is waiting; at the end of the process.
pub fn finish() {
    let Some(book) = BOOK.get() else {
        return;
    };
    let (done, finished) = mpsc::channel();
    if book.sender.try_send(Order::Finish(done)).is_ok() {
        let _ = finished.recv_timeout(Duration::from_secs(1));
    }
}

/// An error that repeats.
struct Series {
    kind: Kind,
    /// As it was written first.
    line: Map<String, Value>,
    first: Timestamp,
    last: Timestamp,
    count: u64,
}

struct Open {
    path: PathBuf,
    file: std::fs::File,
    day: String,
    size: u64,
}

/// The files; only the writing thread and tests touch it.
struct Book {
    folder: PathBuf,
    process: Process,
    run: String,
    open: HashMap<Kind, Open>,
    series: HashMap<String, Series>,
    rejected: HashMap<Option<String>, VecDeque<Timestamp>>,
    cleaned: String,
}

fn day(time: Timestamp) -> String {
    time.strftime("%Y-%m-%d").to_string()
}

impl Book {
    fn new(folder: &Path, process: Process, run: String) -> Self {
        Self {
            folder: folder.to_owned(),
            process,
            run,
            open: HashMap::new(),
            series: HashMap::new(),
            rejected: HashMap::new(),
            cleaned: String::new(),
        }
    }

    /// Returns whether the record is safe: written, or counted in a series.
    fn add(&mut self, now: Timestamp, line: Map<String, Value>, record: &Record) -> bool {
        let Some(mut key) = record.key() else {
            return self.write(record.kind, &line, now);
        };
        let mut line = line;
        if record.rejected && !self.series.contains_key(&key) && self.too_many(record, now) {
            // Only counted, so an agent cannot push older records out.
            key = format!("more rejected {:?}", record.project_id);
            for name in ["domain", "protocol", "port", "request_id", "request_ids"] {
                line.remove(name);
            }
            line.insert("error_code".into(), "more_rejected".into());
        }
        if let Some(series) = self.series.get_mut(&key) {
            series.count += 1;
            series.last = now;
            return true;
        }
        let written = self.write(record.kind, &line, now);
        let series = Series {
            kind: record.kind,
            line,
            first: now,
            last: now,
            count: 1,
        };
        self.series.insert(key, series);
        written
    }

    fn too_many(&mut self, record: &Record, now: Timestamp) -> bool {
        let times = self.rejected.entry(record.project_id.clone()).or_default();
        while times
            .front()
            .is_some_and(|t| now.duration_since(*t) >= LONGEST)
        {
            times.pop_front();
        }
        if times.len() >= REJECTED_PER_HOUR {
            return true;
        }
        times.push_back(now);
        false
    }

    /// Ends series that have gone quiet and cleans once a day.
    fn tick(&mut self, now: Timestamp) {
        self.end_series(now, |s| {
            now.duration_since(s.last) >= QUIET || now.duration_since(s.first) >= LONGEST
        });
        if self.cleaned != day(now) {
            self.clean(now);
        }
    }

    fn end_series(&mut self, now: Timestamp, ended: impl Fn(&Series) -> bool) {
        let keys: Vec<String> = self
            .series
            .iter()
            .filter(|(_, s)| ended(s))
            .map(|(k, _)| k.clone())
            .collect();
        for key in keys {
            let Some(mut series) = self.series.remove(&key) else {
                continue;
            };
            if series.count > 1 {
                let first = series.line.insert("time".into(), time_text(series.last));
                series
                    .line
                    .insert("first_time".into(), first.unwrap_or_default());
                series
                    .line
                    .insert("repeat_count".into(), series.count.into());
                self.write(series.kind, &series.line, now);
            }
        }
    }

    fn finish(&mut self, now: Timestamp) {
        self.end_series(now, |_| true);
    }

    /// Says that records were lost; `false` while writing still fails.
    fn dropped(&mut self, now: Timestamp, count: u64) -> bool {
        let record = event(Component::App, "records_dropped")
            .level(Level::Warn)
            .number("count", count);
        let line = record.line(now, &self.run);
        self.write(Kind::Operational, &line, now)
    }

    fn write(&mut self, kind: Kind, line: &Map<String, Value>, now: Timestamp) -> bool {
        // Only the core keeps records about security.
        if kind == Kind::Security && self.process != Process::Core {
            return true;
        }
        let text = format!("{}\n", shown(line));
        let written = self.file(kind, now, text.len() as u64).and_then(|open| {
            open.file.write_all(text.as_bytes())?;
            open.size += text.len() as u64;
            Ok(())
        });
        if written.is_err() {
            self.open.remove(&kind);
        }
        written.is_ok()
    }

    fn file(&mut self, kind: Kind, now: Timestamp, more: u64) -> std::io::Result<&mut Open> {
        let today = day(now);
        let fits = self
            .open
            .get(&kind)
            .is_some_and(|o| o.day == today && o.size + more <= kind.file_limit());
        // Deleted under the app, e.g. by the user.
        if !fits || !self.open.get(&kind).is_some_and(|o| o.path.exists()) {
            self.open.remove(&kind);
            make_private(&self.folder)?;
            let open = self.create(kind, &today)?;
            self.open.insert(kind, open);
            self.clean(now);
        }
        self.open
            .get_mut(&kind)
            .ok_or_else(|| std::io::Error::other("no file"))
    }

    fn create(&self, kind: Kind, today: &str) -> std::io::Result<Open> {
        let process = match kind {
            Kind::Operational => format!("-{}", self.process.name()),
            Kind::Security => String::new(),
        };
        let mut number = 1;
        loop {
            let name = format!("{}-{today}{process}-{number}.jsonl", kind.name());
            let path = self.folder.join(name);
            let mut options = std::fs::OpenOptions::new();
            options.append(true).create_new(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            match options.open(&path) {
                Ok(file) => {
                    return Ok(Open {
                        path,
                        file,
                        day: today.to_owned(),
                        size: 0,
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => number += 1,
                Err(e) => return Err(e),
            }
        }
    }

    /// Deletes files older than their time, then the oldest over the limit.
    fn clean(&mut self, now: Timestamp) {
        self.cleaned = day(now);
        if self.process != Process::Core {
            return;
        }
        for kind in [Kind::Operational, Kind::Security] {
            let oldest = day(now - SignedDuration::from_hours(24 * kind.days()));
            let mut files = files(&self.folder, kind);
            // Room for the file being written up to its full size.
            let current = self.open.get(&kind).map(|o| o.path.clone());
            let mut total: u64 = files
                .iter()
                .map(|f| {
                    if Some(&f.path) == current.as_ref() {
                        kind.file_limit()
                    } else {
                        f.size
                    }
                })
                .sum();
            files.retain(|f| Some(&f.path) != current.as_ref());
            for file in files {
                if (file.day < oldest || total > kind.total_limit())
                    && std::fs::remove_file(&file.path).is_ok()
                {
                    total -= file.size;
                }
            }
        }
    }
}

/// One line of JSON with what a person looks for first at the beginning.
fn shown(record: &Map<String, Value>) -> String {
    const FIRST: [&str; 6] = [
        "time",
        "level",
        "component",
        "event",
        "error_code",
        "project_id",
    ];
    let first = FIRST.iter().filter_map(|name| record.get_key_value(*name));
    let rest = record
        .iter()
        .filter(|(name, _)| !FIRST.contains(&name.as_str()));
    let fields: Vec<String> = first
        .chain(rest)
        .map(|(name, value)| format!("{}:{value}", Value::from(name.as_str())))
        .collect();
    format!("{{{}}}", fields.join(","))
}

fn time_text(time: Timestamp) -> Value {
    format!("{time:.3}").into()
}

fn make_private(folder: &Path) -> std::io::Result<()> {
    // On Windows the local data belong to the user alone already.
    std::fs::create_dir_all(folder)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

struct Found {
    path: PathBuf,
    day: String,
    size: u64,
}

/// Files of the kind, the oldest first.
fn files(folder: &Path, kind: Kind) -> Vec<Found> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let prefix = format!("{}-", kind.name());
    let mut found: Vec<(std::time::SystemTime, Found)> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let day = name.strip_prefix(&prefix)?.get(..10)?.to_owned();
            let meta = e.metadata().ok()?;
            let modified = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
            Some((
                modified,
                Found {
                    path: e.path(),
                    day,
                    size: meta.len(),
                },
            ))
        })
        .collect();
    found.sort_by(|a, b| (&a.1.day, a.0).cmp(&(&b.1.day, b.0)));
    found.into_iter().map(|(_, f)| f).collect()
}

/// What Uložit do souboru saves and the preview shows: the computer on the
/// first line, then all records by time. A first occurrence and the summary
/// of its series are one record with the count (`logging/R3`, `logging/R6`).
pub fn export(folder: &Path) -> Result<String, String> {
    let mut records: Vec<Map<String, Value>> = Vec::new();
    if folder.exists() {
        std::fs::read_dir(folder).map_err(|e| e.to_string())?;
    }
    for kind in [Kind::Operational, Kind::Security] {
        for file in files(folder, kind) {
            let bytes = std::fs::read(&file.path).map_err(|e| e.to_string())?;
            for line in bytes.split(|b| *b == b'\n') {
                // A line broken by a crash is skipped.
                if let Ok(Value::Object(record)) = serde_json::from_slice(line) {
                    records.push(record);
                }
            }
        }
    }
    let same = |r: &Map<String, Value>, time: &str| {
        let parts = ["process_run", "component", "event", "error_code", "domain"];
        let rest = parts.iter().map(|p| r.get(*p).map(Value::to_string));
        format!("{:?} {:?}", r.get(time), rest.collect::<Vec<_>>())
    };
    let summed: BTreeSet<String> = records
        .iter()
        .filter(|r| r.contains_key("repeat_count"))
        .map(|r| same(r, "first_time"))
        .collect();
    records.retain(|r| r.contains_key("repeat_count") || !summed.contains(&same(r, "time")));
    records.sort_by(|a, b| {
        let time = |r: &Map<String, Value>| r.get("time").map(Value::to_string);
        time(a).cmp(&time(b))
    });
    let computer = json!({
        "app": crate::APP_NAME,
        "version": crate::VERSION,
        "system": std::env::consts::OS,
        "processor": std::env::consts::ARCH,
        "memory_mb": crate::computer::memory_mb(),
    });
    let mut out = format!("{computer}\n");
    for record in records {
        out.push_str(&shown(&record));
        out.push('\n');
    }
    Ok(out)
}

/// Name offered for the saved file.
pub fn export_name() -> String {
    format!("{}-logs-{}.jsonl", crate::APP_NAME, day(Timestamp::now()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book(dir: &Path) -> Book {
        Book::new(&dir.join(FOLDER), Process::Core, "run".into())
    }

    fn add(book: &mut Book, now: Timestamp, record: Record) -> bool {
        let line = record.line(now, "run");
        book.add(now, line, &record)
    }

    fn at(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    fn lines(dir: &Path) -> Vec<Value> {
        export(&dir.join(FOLDER))
            .unwrap()
            .lines()
            .skip(1)
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    #[test]
    fn program_is_only_the_name() {
        for (command, program) in [
            ("git status", "git"),
            ("/usr/bin/python3 tajne.py --heslo=x", "python3"),
            ("X=\"a b\" program arg", "program"),
            ("A=1 B='2 3' ./run.sh", "run.sh"),
            ("npm run build && echo hotovo", "npm"),
            ("ls|wc", "ls"),
            ("\"my prog\" x", "unknown"),
            ("echo 'neukončeno", "unknown"),
            ("$(cat heslo)", "unknown"),
            ("žluť", "unknown"),
            ("X=tajne", "unknown"),
            ("", "unknown"),
        ] {
            assert_eq!(program_of(command), program, "{command}");
        }
    }

    #[test]
    fn repeated_error_is_one_record_with_the_count() {
        // Criterion 4.
        let dir = tempfile::tempdir().unwrap();
        let mut book = book(dir.path());
        let start = at("2026-12-17T10:00:00Z");
        for i in 0..1000 {
            let now = start + SignedDuration::from_millis(i * 100);
            add(
                &mut book,
                now,
                failure(Component::Linux, "start_failed", "linux/boot"),
            );
        }
        // Calls of tools are never joined.
        for _ in 0..2 {
            let call = event(Component::Mcp, "tool_called")
                .result(Err("mcp/refused"))
                .single();
            add(&mut book, start, call);
        }
        assert_eq!(lines(dir.path()).len(), 3, "the first one is there at once");
        book.tick(start + SignedDuration::from_mins(5));
        assert_eq!(book.series.len(), 1);
        book.tick(start + SignedDuration::from_mins(13));
        assert!(book.series.is_empty());
        let lines = lines(dir.path());
        let errors: Vec<_> = lines.iter().filter(|l| l["component"] == "linux").collect();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0]["repeat_count"], 1000);
        assert_eq!(errors[0]["first_time"], "2026-12-17T10:00:00.000Z");
    }

    #[test]
    fn long_series_is_summed_up_after_an_hour_and_at_the_end() {
        let dir = tempfile::tempdir().unwrap();
        let mut book = book(dir.path());
        let start = at("2026-12-17T10:00:00Z");
        let error = || failure(Component::Github, "push", "github/unreachable");
        for minute in 0..70 {
            let now = start + SignedDuration::from_mins(minute);
            book.tick(now);
            add(&mut book, now, error());
        }
        book.finish(start + SignedDuration::from_mins(70));
        let counts: Vec<_> = lines(dir.path())
            .iter()
            .map(|l| l["repeat_count"].as_u64().unwrap())
            .collect();
        assert_eq!(counts, [60, 10]);
    }

    #[test]
    fn old_records_go_by_age_and_size() {
        // Criterion 3.
        let dir = tempfile::tempdir().unwrap();
        let mut book = book(dir.path());
        let start = at("2026-12-01T10:00:00Z");
        add(&mut book, start, event(Component::App, "core_started"));
        add(
            &mut book,
            start,
            security(Component::Github, "connected", Actor::User),
        );
        let after = |days: i64| start + SignedDuration::from_hours(24 * days);
        let events = |dir: &Path| -> Vec<String> {
            let name = |l: &Value| l["event"].as_str().unwrap().to_owned();
            lines(dir).iter().map(name).collect()
        };
        book.open.clear();
        book.clean(after(14));
        assert_eq!(events(dir.path()).len(), 2);
        book.clean(after(15));
        assert_eq!(events(dir.path()), ["connected"]);
        book.clean(after(91));
        assert!(events(dir.path()).is_empty());
        // Full: the oldest go and the limit holds with the file being written.
        let logs = dir.path().join(FOLDER);
        for n in 0..12 {
            let name = format!("operational-2026-12-{:02}-core-1.jsonl", n + 1);
            std::fs::write(logs.join(name), vec![b'x'; 4_900_000]).unwrap();
        }
        let now = at("2026-12-13T10:00:00Z");
        add(&mut book, now, event(Component::App, "core_started"));
        let left = files(&logs, Kind::Operational);
        let total: u64 = left.iter().map(|f| f.size).sum();
        assert!(total + 5_000_000 <= 50_000_000, "{total}");
        assert_eq!(left[0].day, "2026-12-04");
        assert_eq!(left.last().unwrap().day, "2026-12-13");
    }

    #[test]
    fn file_is_divided_by_size_and_day() {
        let dir = tempfile::tempdir().unwrap();
        let mut book = book(dir.path());
        let now = at("2026-12-17T23:59:00Z");
        let decision = || security(Component::Network, "domain_allowed", Actor::User);
        for _ in 0..4000 {
            add(&mut book, now, decision());
        }
        add(&mut book, at("2026-12-18T00:01:00Z"), decision());
        let found = files(&dir.path().join(FOLDER), Kind::Security);
        assert!(found.len() >= 3);
        assert!(found.iter().all(|f| f.size <= 500_000));
        assert_eq!(found.last().unwrap().day, "2026-12-18");
    }

    #[test]
    fn rejected_attempts_do_not_push_older_records_out() {
        // Criterion 6.
        let dir = tempfile::tempdir().unwrap();
        let mut book = book(dir.path());
        let now = at("2026-12-17T10:00:00Z");
        add(
            &mut book,
            now,
            security(Component::Github, "connected", Actor::User),
        );
        for i in 0..1000 {
            let attempt = rejected(Component::Network, "domain", Actor::Agent)
                .project(Some("p1"))
                .address(&format!("d{i}.example"), Some("https"), 443);
            add(&mut book, now, attempt);
        }
        book.finish(now);
        let lines = lines(dir.path());
        assert_eq!(lines.len(), 1 + 100 + 1);
        assert!(lines.iter().any(|l| l["event"] == "connected"));
        let rest = lines
            .iter()
            .find(|l| l["error_code"] == "more_rejected")
            .unwrap();
        assert_eq!(rest["repeat_count"], 900);
    }

    #[cfg(unix)]
    #[test]
    fn folder_that_cannot_be_written_only_loses_records() {
        // Criterion 5.
        let dir = tempfile::tempdir().unwrap();
        let mut book = book(dir.path());
        // A file in place of the folder fails also for an administrator.
        std::fs::write(dir.path().join(FOLDER), "").unwrap();
        let now = at("2026-12-17T10:00:00Z");
        assert!(!add(&mut book, now, event(Component::App, "core_started")));
        assert!(!book.dropped(now, 1));
        std::fs::remove_file(dir.path().join(FOLDER)).unwrap();
        assert!(book.dropped(now, 2));
        assert_eq!(lines(dir.path())[0]["count"], 2);
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(dir.path().join(FOLDER)).unwrap();
        assert_eq!(mode.permissions().mode() & 0o777, 0o700);
    }

    #[test]
    fn broken_line_is_skipped_and_secrets_are_masked() {
        let dir = tempfile::tempdir().unwrap();
        let mut book = book(dir.path());
        let now = at("2026-12-17T10:00:00Z");
        add(&mut book, now, event(Component::App, "core_started"));
        let path = book.open[&Kind::Operational].path.clone();
        let mut text = std::fs::read_to_string(&path).unwrap();
        text.push_str("{\"time\": \"2026");
        std::fs::write(&path, text).unwrap();
        assert_eq!(lines(dir.path()).len(), 1);
        let mut value = json!(["x-hunter2-y"]);
        mask(&mut value, &BTreeSet::from(["hunter2".to_owned()]));
        assert_eq!(value, json!(["x-***-y"]));
    }

    #[test]
    fn event_of_the_template_keeps_codes_and_loses_the_detail() {
        // Criterion 11.
        let e = std::io::Error::from_raw_os_error(2);
        let reported = events::error("update", "check-failed")
            .cause("bad-signature")
            .io(&e)
            .detail("/home/jarek/tajne https://example.com/a");
        let record = from_template(&reported);
        let line = Value::from(record.line(at("2026-12-17T10:00:00Z"), "run"));
        assert_eq!(line["level"], "error");
        assert_eq!(line["component"], "update");
        assert_eq!(line["event"], "check_failed");
        assert_eq!(line["error_code"], "update/check_failed");
        assert_eq!(line["cause"], "bad_signature");
        assert_eq!(line["os_error"], 2);
        let text = line.to_string();
        assert!(!text.contains("jarek") && !text.contains("example"));
        // A field not named for the event stays out, a warning is `warn`.
        let mut other = events::warning("unknown-module", "something-odd");
        other.fields.push(("step", "tajne".into()));
        let line = Value::from(from_template(&other).line(at("2026-12-17T10:00:00Z"), "run"));
        assert_eq!(
            (&line["level"], &line["component"]),
            (&json!("warn"), &json!("app"))
        );
        assert!(line.get("step").is_none());
        let info = from_template(&events::info("core", "some-news"));
        assert!(info.error_code.is_none());
    }

    #[test]
    fn failed_installation_has_its_own_time_and_version() {
        let mut reported = events::error("installation", "install-failed");
        reported.cause = Some("bad-checksum".into());
        for (name, value) in [
            ("time", "2026-12-16T08:00:00Z"),
            ("version", "1.2.3"),
            ("source", "script"),
            ("step", "verify-package"),
            ("error", "22"),
        ] {
            reported.fields.push((name, value.into()));
        }
        let line = Value::from(from_template(&reported).line(at("2026-12-17T10:00:00Z"), "run"));
        assert_eq!(line["component"], "install");
        assert_eq!(line["event"], "install_failed");
        assert_eq!(line["cause"], "bad_checksum");
        assert_eq!(line["failed_at"], "2026-12-16T08:00:00.000Z");
        assert_eq!(line["failed_version"], "1.2.3");
        assert_eq!(line["source"], "script");
        assert_eq!(line["step"], "verify-package");
        assert_eq!(line["version"], crate::VERSION);
        assert_eq!(line["time"], "2026-12-17T10:00:00.000Z");
    }

    #[test]
    fn every_module_that_reports_has_its_part() {
        let call =
            regex::Regex::new(r#"events::(?:error|warning|info)\(\s*"([^"]+)"\s*,\s*"([^"]+)""#)
                .unwrap();
        let mut seen = BTreeSet::new();
        for file in std::fs::read_dir("src").unwrap().flatten() {
            let path = file.path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            // The connector keeps no records; here the names are made up.
            if ["connect.rs", "logbook.rs"].contains(&name.as_str()) || path.is_dir() {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            for found in call.captures_iter(&text) {
                assert!(component_of(&found[1]).is_some(), "{name}: {}", &found[1]);
                seen.insert(found[1].to_owned());
            }
        }
        assert!(seen.len() >= 6, "{seen:?}");
    }

    #[tokio::test]
    async fn one_request_has_one_number() {
        assert_eq!(request_id(), None);
        let (first, inner) = request(async {
            let id = request_id();
            let inner = tokio::spawn(within(id.clone(), async { request_id() }));
            (id, inner.await.unwrap())
        })
        .await;
        assert!(first.is_some());
        assert_eq!(first, inner);
        assert_ne!(request(async { request_id() }).await, first);
    }
}
