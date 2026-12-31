//! What the window shows while the core starts (spec ui.md §Spouštění,
//! `ui/R17`).
//!
//! The core opens the window before its slow start and writes the step it
//! is in to a small file in the cache folder; the window reads it until the
//! core accepts its connection. A file keeps the window independent of the
//! connection, which the core opens only at the end of its start.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

const FILE: &str = "starting.json";

/// After this long the window adds the note about the antivirus.
pub const ANTIVIRUS_NOTE_AFTER: Duration = Duration::from_secs(30);

/// Steps of the start the core reports, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// Settings and data of the app.
    CheckData,
    /// Leftovers of an interrupted run (features/app/repair.md).
    CleanUp,
    /// Linux, the agent connection and the other services.
    Services,
}

impl Step {
    const ALL: [Step; 3] = [Step::CheckData, Step::CleanUp, Step::Services];

    fn text(self) -> String {
        use crate::i18n::tr;
        match self {
            Step::CheckData => tr("starting-step-check-data"),
            Step::CleanUp => tr("starting-step-clean-up"),
            Step::Services => tr("starting-step-services"),
        }
    }
}

/// What the core wrote.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    pub step: Option<Step>,
    /// The start failed with this message (spec ui.md §Chyby).
    pub failed: Option<String>,
}

fn path(dir: &Path) -> PathBuf {
    dir.join(FILE)
}

/// The core reports `step`. A failed write only loses the progress shown.
pub fn set_step(dir: &Path, step: Step) {
    write(
        dir,
        &Status {
            step: Some(step),
            failed: None,
        },
    );
}

/// The core could not start.
pub fn fail(dir: &Path, message: &str) {
    let step = read(dir).step;
    write(
        dir,
        &Status {
            step,
            failed: Some(message.to_owned()),
        },
    );
}

/// The core is ready, or begins a new start: nothing left from before.
pub fn clear(dir: &Path) {
    match std::fs::remove_file(path(dir)) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => crate::events::warning("core", "status-not-removed")
            .io(&e)
            .send(),
    }
}

fn write(dir: &Path, status: &Status) {
    let written = serde_json::to_vec(status)
        .map_err(std::io::Error::other)
        .and_then(|bytes| crate::store::write_atomic(&path(dir), &bytes));
    if let Err(e) = written {
        crate::events::warning("core", "status-not-written")
            .io(&e)
            .send();
    }
}

/// What the core reported; nothing when it reported nothing (yet).
pub fn read(dir: &Path) -> Status {
    std::fs::read(path(dir))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// The starting screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// Done part of the start, 0..1; `None` is an indeterminate indicator.
    pub progress: Option<f32>,
    /// Text of the current step, if reported.
    pub step: Option<String>,
    pub antivirus_note: bool,
    /// The start failed: shown instead of the progress.
    pub error: Option<String>,
}

/// What the window shows `elapsed` after it opened.
pub fn shown(status: &Status, elapsed: Duration) -> Shown {
    if let Some(message) = &status.failed {
        return Shown {
            progress: None,
            step: None,
            antivirus_note: false,
            error: Some(message.clone()),
        };
    }
    let progress = status.step.map(|step| {
        let index = Step::ALL.iter().position(|s| *s == step).unwrap_or(0);
        index as f32 / Step::ALL.len() as f32
    });
    Shown {
        progress,
        step: status.step.map(Step::text),
        antivirus_note: elapsed >= ANTIVIRUS_NOTE_AFTER,
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dir(PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn dir(name: &str) -> Dir {
        let d =
            std::env::temp_dir().join(format!("boxmybot-starting-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }

    /// ui/R17: without a reported step the indicator is indeterminate.
    #[test]
    fn nothing_reported_is_indeterminate() {
        let d = dir("nothing");
        let s = shown(&read(&d.0), Duration::ZERO);
        assert_eq!(s.progress, None);
        assert_eq!(s.step, None);
        assert!(s.error.is_none());
    }

    /// ui/R17: the indicator follows the steps the core reports.
    #[test]
    fn reported_steps_move_the_indicator() {
        let d = dir("steps");
        set_step(&d.0, Step::CheckData);
        let first = shown(&read(&d.0), Duration::ZERO).progress.unwrap();
        set_step(&d.0, Step::Services);
        let s = shown(&read(&d.0), Duration::ZERO);
        assert!(s.progress.unwrap() > first);
        assert!(s.step.is_some());
    }

    /// ui/R17: the antivirus note appears after 30 s, not before.
    #[test]
    fn antivirus_note_after_30_seconds() {
        let status = Status::default();
        assert!(!shown(&status, Duration::from_secs(29)).antivirus_note);
        assert!(shown(&status, Duration::from_secs(30)).antivirus_note);
    }

    /// ui/R17: a failed start shows the error instead of the progress.
    #[test]
    fn failed_start_shows_the_error() {
        let d = dir("failed");
        set_step(&d.0, Step::CleanUp);
        fail(&d.0, "broken");
        let s = shown(&read(&d.0), Duration::from_secs(40));
        assert_eq!(s.error.as_deref(), Some("broken"));
        assert_eq!(s.progress, None);
        assert!(!s.antivirus_note);
    }

    /// A new start does not show what the previous one left.
    #[test]
    fn clear_forgets_the_previous_start() {
        let d = dir("clear");
        fail(&d.0, "old");
        clear(&d.0);
        assert_eq!(read(&d.0), Status::default());
        clear(&d.0);
    }
}
