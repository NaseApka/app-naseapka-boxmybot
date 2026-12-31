//! Parts of the app that failed, for the user (spec features/app/logging.md
//! §Pád a nefunkční části, `logging/R5`). Each is told once and goes away
//! when the part works again or the user closes it.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::i18n::tr;
use crate::logbook::{self, Component, Level};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    /// The previous run of the core ended unexpectedly.
    CoreCrashed,
    WindowCrashed,
    LinuxCrashed,
    LinuxNotResponding,
    BrowserCrashed,
    /// Linux ended the browser for lack of memory (U-112).
    BrowserOutOfMemory,
    /// The same error of the app three times in ten minutes.
    Repeated,
    /// What the app put right by itself; told, not an error (`repair/R1`).
    Repaired(crate::repair::Repaired),
    /// The system part made again does not work either (`repair/R2`).
    SystemRepairFailed,
}

impl Problem {
    pub fn text(self) -> String {
        match self {
            Self::CoreCrashed => tr("problem-core-crashed"),
            Self::WindowCrashed => tr("problem-window-crashed"),
            Self::LinuxCrashed => tr("problem-linux-crashed"),
            Self::LinuxNotResponding => tr("problem-linux-not-responding"),
            Self::BrowserCrashed => tr("problem-browser-crashed"),
            Self::BrowserOutOfMemory => tr("problem-browser-out-of-memory"),
            Self::Repeated => tr("problem-repeated"),
            Self::Repaired(repaired) => repaired.text(),
            Self::SystemRepairFailed => tr("problem-system-repair-failed"),
        }
    }

    /// A message of what was done, not of a failure.
    pub fn is_info(self) -> bool {
        matches!(self, Self::Repaired(_))
    }
}

const REPEATED: usize = 3;
const REPEATED_WITHIN: Duration = Duration::from_secs(600);

#[derive(Default)]
struct State {
    problems: BTreeSet<Problem>,
    errors: HashMap<(Component, String), Vec<Instant>>,
    repeated: BTreeSet<String>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// The window hears of changed problems at once.
fn with<T>(work: impl FnOnce(&mut State) -> T) -> T {
    let mut state: MutexGuard<'_, Option<State>> = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let state = state.get_or_insert_default();
    let before = state.problems.clone();
    let done = work(state);
    if state.problems != before {
        crate::pulse::changed();
    }
    done
}

pub fn report(problem: Problem) {
    with(|s| s.problems.insert(problem));
}

pub fn clear(problem: Problem) {
    with(|s| s.problems.remove(&problem));
}

pub fn problems() -> BTreeSet<Problem> {
    with(|s| s.problems.clone())
}

/// Closed by the user.
pub fn dismiss(problem: Problem) {
    with(|s| {
        s.problems.remove(&problem);
        if problem == Problem::Repeated {
            s.errors.clear();
            s.repeated.clear();
        }
    });
}

impl State {
    fn failed(&mut self, component: Component, code: &str, now: Instant) {
        let times = self.errors.entry((component, code.to_owned())).or_default();
        times.retain(|t| now.duration_since(*t) < REPEATED_WITHIN);
        times.push(now);
        if times.len() >= REPEATED {
            self.repeated.insert(code.to_owned());
            self.problems.insert(Problem::Repeated);
        }
    }

    fn works(&mut self, component: Component) {
        let codes: Vec<String> = self
            .errors
            .keys()
            .filter(|(c, _)| *c == component)
            .map(|(_, code)| code.clone())
            .collect();
        self.errors.retain(|(c, _), _| *c != component);
        for code in codes {
            self.repeated.remove(&code);
        }
        if self.repeated.is_empty() {
            self.problems.remove(&Problem::Repeated);
        }
    }
}

/// An error of the app itself, not of a command or of the agent's input.
pub fn failed(component: Component, code: &str) {
    with(|s| s.failed(component, code, Instant::now()));
}

pub fn works(component: Component) {
    with(|s| s.works(component));
}

/// Exists while the core runs.
const RUNNING: &str = "running";

fn seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Whether the previous run ended unexpectedly; `None` when it ended well
/// or with the computer. `boot` is when the computer started, `now` when this
/// process did: what it has written since says nothing about the previous one.
fn crashed(folder: &Path, boot: Option<u64>, now: SystemTime) -> Option<u64> {
    let marker = std::fs::metadata(folder.join(RUNNING)).ok()?;
    // Records are written all the time, the marker only once.
    let files = std::fs::read_dir(folder).ok()?.flatten();
    let last = files
        .filter_map(|f| f.metadata().ok()?.modified().ok())
        .filter(|modified| *modified < now)
        .chain(marker.modified().ok())
        .map(seconds)
        .max()?;
    (boot.is_none_or(|boot| last >= boot)).then_some(last)
}

/// When the previous run of the core wrote its last record, if it ended
/// unexpectedly.
pub fn previous_crash(folder: &Path) -> Option<u64> {
    crashed(folder, crate::computer::started_at(), logbook::started())
}

/// Whether this process is the core, which the marker belongs to.
static CORE: AtomicBool = AtomicBool::new(false);

pub fn core_starts(folder: &Path, previous_crash: Option<u64>) {
    if let Some(last) = previous_crash {
        logbook::failure(Component::App, "core_crashed", "app/core_ended")
            .number("last_record_at", last)
            .log();
        report(Problem::CoreCrashed);
    }
    CORE.store(true, Ordering::Relaxed);
    let _ = std::fs::create_dir_all(folder);
    let _ = std::fs::write(folder.join(RUNNING), "");
}

/// The core ends as it should, also when the user signs out or it could not
/// start. Does nothing in another process.
pub fn core_ends() {
    if CORE.load(Ordering::Relaxed)
        && let Ok(folder) = logbook::folder()
    {
        let _ = std::fs::remove_file(folder.join(RUNNING));
    }
}

/// Counts the levels that say something about the health of the app.
pub fn noticed(component: Component, level: Level, code: Option<&str>) {
    match (level, code) {
        (Level::Error, Some(code)) => failed(component, code),
        (Level::Info, None) => works(component),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_browser_out_of_memory_tells_about_memory() {
        let text = Problem::BrowserOutOfMemory.text();
        assert!(text.contains("1024"), "{text}");
        assert_ne!(text, Problem::BrowserCrashed.text());
    }

    #[test]
    fn third_error_in_ten_minutes_is_a_problem_until_the_part_works() {
        let mut state = State::default();
        let start = Instant::now();
        let after = |minutes: u64| start + Duration::from_secs(60 * minutes);
        state.failed(Component::Github, "github/push", after(0));
        state.failed(Component::Github, "github/push", after(1));
        state.failed(Component::Github, "github/other", after(1));
        state.failed(Component::Github, "github/push", after(11));
        assert!(state.problems.is_empty());
        state.failed(Component::Github, "github/push", after(12));
        state.failed(Component::Github, "github/push", after(13));
        assert!(state.problems.contains(&Problem::Repeated));
        state.works(Component::Linux);
        assert!(state.problems.contains(&Problem::Repeated));
        state.works(Component::Github);
        assert!(state.problems.is_empty());
    }

    #[test]
    fn crash_is_told_from_a_proper_end_and_from_turning_the_computer_off() {
        let dir = tempfile::tempdir().unwrap();
        let now = seconds(SystemTime::now());
        let later = SystemTime::now() + Duration::from_secs(60);
        assert_eq!(crashed(dir.path(), Some(now - 100), later), None);
        std::fs::write(dir.path().join(RUNNING), "").unwrap();
        assert!(crashed(dir.path(), Some(now - 100), later).is_some());
        assert!(crashed(dir.path(), None, later).is_some());
        // The computer started after the last record.
        assert_eq!(crashed(dir.path(), Some(now + 100), later), None);
        // A record of this process does not hide that the computer went off.
        let marker = std::fs::File::open(dir.path().join(RUNNING)).unwrap();
        let before = SystemTime::now() - Duration::from_secs(1000);
        marker.set_modified(before).unwrap();
        std::fs::write(dir.path().join("operational-x.jsonl"), "").unwrap();
        let this = SystemTime::now() - Duration::from_secs(10);
        assert_eq!(crashed(dir.path(), Some(now - 100), this), None);
        assert!(crashed(dir.path(), Some(now - 2000), this).is_some());
    }
}
