//! The only place where the app reports failures and events of its operation
//! (SPEC.md §Hlášení událostí). Without a connected sink they go to the
//! standard error, which a release build on Windows does not have.

use std::borrow::Cow;
use std::cell::Cell;
use std::fmt::{self, Display};
use std::io::{self, ErrorKind, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
    Info,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warning => "warning",
            Level::Info => "info",
        }
    }
}

/// Codes are in English, never translated, and a released one keeps its
/// meaning. Everything except `detail` is safe to store.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "an event is reported by `send`"]
pub struct Event {
    pub level: Level,
    pub module: &'static str,
    pub code: &'static str,
    pub cause: Option<Cow<'static, str>>,
    /// Error number of the operating system.
    pub os_error: Option<i32>,
    /// More values without free text, checked by whoever adds them.
    pub fields: Vec<(&'static str, String)>,
    /// Free text: may contain paths, addresses or the text of a library.
    pub detail: Option<String>,
}

pub fn error(module: &'static str, code: &'static str) -> Event {
    Event::new(Level::Error, module, code)
}

pub fn warning(module: &'static str, code: &'static str) -> Event {
    Event::new(Level::Warning, module, code)
}

pub fn info(module: &'static str, code: &'static str) -> Event {
    Event::new(Level::Info, module, code)
}

impl Event {
    fn new(level: Level, module: &'static str, code: &'static str) -> Self {
        Self {
            level,
            module,
            code,
            cause: None,
            os_error: None,
            fields: vec![],
            detail: None,
        }
    }

    pub fn cause(mut self, cause: &'static str) -> Self {
        self.cause = Some(cause.into());
        self
    }

    pub fn detail(mut self, detail: impl Display) -> Self {
        self.detail = Some(detail.to_string());
        self
    }

    pub fn io(mut self, error: &io::Error) -> Self {
        self.os_error = error.raw_os_error();
        self.detail(error)
    }

    pub fn failure(mut self, failure: &Failure) -> Self {
        self.cause = Some(failure.cause.into());
        self.os_error = failure.os_error;
        self.detail(failure)
    }

    pub fn send(self) {
        dispatch(&self, SINK.get().map(|sink| &**sink), print);
    }

    /// For a failure whose message was already printed for the user: goes
    /// only to the connected sink.
    pub fn send_printed(self) {
        dispatch(&self, SINK.get().map(|sink| &**sink), |_| {});
    }
}

impl Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}/{}", self.level.as_str(), self.module, self.code)?;
        if let Some(cause) = &self.cause {
            write!(f, " cause={cause}")?;
        }
        if let Some(number) = self.os_error {
            write!(f, " os_error={number}")?;
        }
        for (name, value) in &self.fields {
            write!(f, " {name}={value}")?;
        }
        if let Some(detail) = &self.detail {
            write!(f, ": {detail}")?;
        }
        Ok(())
    }
}

/// An error that keeps the code of its cause next to the text for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub cause: &'static str,
    pub os_error: Option<i32>,
    pub message: String,
}

impl Failure {
    pub fn new(cause: &'static str, message: impl Into<String>) -> Self {
        Self {
            cause,
            os_error: None,
            message: message.into(),
        }
    }

    pub fn io(cause: &'static str, error: &io::Error, message: impl Into<String>) -> Self {
        Self {
            os_error: error.raw_os_error(),
            ..Self::new(cause, message)
        }
    }
}

impl Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

type Sink = dyn Fn(&Event) + Send + Sync;

static SINK: OnceLock<Box<Sink>> = OnceLock::new();

/// Connects the app's own log. Call it once, first in `main` of every process
/// of the app. The sink handles its own failures; it must not report them
/// here.
pub fn connect(sink: impl Fn(&Event) + Send + Sync + 'static) {
    assert!(
        SINK.set(Box::new(sink)).is_ok(),
        "events::connect was called twice"
    );
}

thread_local! {
    static REPORTING: Cell<bool> = const { Cell::new(false) };
}

/// A broken sink must neither stop the app nor cause another event.
fn dispatch(event: &Event, sink: Option<&Sink>, fallback: impl Fn(&Event)) {
    let Some(sink) = sink else {
        return fallback(event);
    };
    if REPORTING.replace(true) {
        return; // reported from inside the sink
    }
    let _ = catch_unwind(AssertUnwindSafe(|| sink(event)));
    REPORTING.set(false);
}

/// `eprintln!` would panic when nobody reads the standard error any more.
fn print(event: &Event) {
    let _ = writeln!(io::stderr(), "{event}");
}

/// Written by the install script or the Windows installer into the cache
/// directory (SPEC.md §Záznam o selhání instalace).
pub const INSTALL_FAILURE_FILE: &str = "install-failure.txt";
const MAX_INSTALL_FAILURE: usize = 1024;

/// Takes over the record of a failed installation: reports and deletes it.
/// The app calls it after its start, in one process only.
pub fn take_install_failure(cache: &Path) {
    for event in taken_install_failure(cache) {
        event.send();
    }
}

fn taken_install_failure(cache: &Path) -> Vec<Event> {
    let path = cache.join(INSTALL_FAILURE_FILE);
    let event = match std::fs::read(&path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return vec![],
        Err(e) => error("installation", "record-unreadable").io(&e),
        Ok(data) => parse_install_failure(&data)
            .unwrap_or_else(|| error("installation", "record-unreadable").cause("bad-format")),
    };
    let mut events = vec![event];
    if let Err(e) = std::fs::remove_file(&path) {
        events.push(warning("installation", "record-not-removed").io(&e));
    }
    events
}

/// Lines `key=value`. Anyone can write the file, so only known keys with
/// short values without free text pass.
fn parse_install_failure(data: &[u8]) -> Option<Event> {
    const KEYS: [&str; 6] = ["time", "version", "source", "step", "code", "error"];
    if data.len() > MAX_INSTALL_FAILURE {
        return None;
    }
    let mut fields: Vec<(&'static str, String)> = vec![];
    for line in std::str::from_utf8(data).ok()?.lines() {
        let (key, value) = line.split_once('=')?;
        let key = KEYS.into_iter().find(|known| *known == key)?;
        let valid = !value.is_empty()
            && value.len() <= 64
            && value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || ".:+-".contains(c));
        if !valid || fields.iter().any(|(known, _)| *known == key) {
            return None;
        }
        fields.push((key, value.to_owned()));
    }
    let has = |key| fields.iter().any(|(known, _)| *known == key);
    if !["time", "source", "step"].into_iter().all(has) {
        return None;
    }
    let code = fields.iter().position(|(key, _)| *key == "code")?;
    let (_, code) = fields.remove(code);
    let mut event = error("installation", "install-failed");
    event.cause = Some(code.into());
    event.fields = fields;
    Some(event)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Mutex;

    use super::*;

    const RECORD: &str = "time=2026-12-17T11:44:33Z\nversion=1.3.0\nsource=script\n\
                          step=download-package\ncode=download-failed\nerror=22\n";

    fn cache(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("events-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn free_text_is_only_in_detail() {
        let e = io::Error::from_raw_os_error(2);
        let event = error("update", "check-failed").cause("network").io(&e);
        assert_eq!(event.os_error, Some(2));
        assert_eq!(event.detail.as_deref(), Some(&*e.to_string()));
        assert_eq!(
            event.to_string(),
            format!("error update/check-failed cause=network os_error=2: {e}")
        );
    }

    #[test]
    fn failure_keeps_its_cause() {
        let failure = Failure::new("bad-signature", "text");
        let event = error("update", "check-failed").failure(&failure);
        assert_eq!(event.cause.as_deref(), Some("bad-signature"));
        assert_eq!(event.detail.as_deref(), Some("text"));
    }

    #[test]
    fn connected_sink_gets_the_event_instead_of_stderr() {
        static SEEN: Mutex<Vec<&str>> = Mutex::new(vec![]);
        dispatch(
            &info("a", "b"),
            Some(&|event: &Event| SEEN.lock().unwrap().push(event.code)),
            |_| panic!("printed"),
        );
        assert_eq!(*SEEN.lock().unwrap(), ["b"]);
    }

    #[test]
    fn without_a_sink_the_event_is_printed() {
        let printed = Cell::new(0);
        dispatch(&info("a", "b"), None, |_| printed.set(printed.get() + 1));
        assert_eq!(printed.get(), 1);
    }

    #[test]
    fn broken_or_reporting_sink_does_no_harm() {
        static CALLS: Mutex<u32> = Mutex::new(0);
        fn reporting(event: &Event) {
            *CALLS.lock().unwrap() += 1;
            dispatch(event, Some(&reporting), |_| panic!("printed"));
        }
        dispatch(&info("a", "b"), Some(&reporting), |_| panic!("printed"));
        assert_eq!(*CALLS.lock().unwrap(), 1);
        for _ in 0..2 {
            dispatch(
                &info("a", "b"),
                Some(&|_: &Event| panic!("expected in the test")),
                |_| {},
            );
        }
        dispatch(&info("a", "b"), Some(&reporting), |_| {});
        assert_eq!(*CALLS.lock().unwrap(), 2);
    }

    #[test]
    fn install_failure_is_reported_once() {
        let dir = cache("taken");
        assert!(taken_install_failure(&dir).is_empty());
        // The Windows installer ends lines with CR LF.
        for record in [RECORD.to_owned(), RECORD.replace('\n', "\r\n")] {
            std::fs::write(dir.join(INSTALL_FAILURE_FILE), record).unwrap();
            let events = taken_install_failure(&dir);
            assert_eq!(events.len(), 1);
            assert_eq!(events[0].code, "install-failed");
            assert_eq!(events[0].cause.as_deref(), Some("download-failed"));
            assert!(
                events[0]
                    .fields
                    .contains(&("step", "download-package".into()))
            );
            assert_eq!(events[0].detail, None);
            assert!(taken_install_failure(&dir).is_empty());
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn broken_install_failure_is_reported_and_deleted() {
        let dir = cache("broken");
        for record in [
            String::new(),
            "step=a\ncode=b\n".into(),
            RECORD.replace("22", "free text"),
            format!("{RECORD}step=again\n"),
            format!("{RECORD}path=x\n"),
            RECORD.replace("22", &"2".repeat(2000)),
        ] {
            std::fs::write(dir.join(INSTALL_FAILURE_FILE), &record).unwrap();
            let events = taken_install_failure(&dir);
            assert_eq!(events.len(), 1, "{record}");
            assert_eq!(events[0].code, "record-unreadable", "{record}");
            assert!(!dir.join(INSTALL_FAILURE_FILE).exists());
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
