//! Projects whose commands cannot start (spec features/app/repair.md
//! §Tlačítko Opravit, oprava projektu, `repair/R3`): three commands in a row
//! ending with 126 or 127 show an error with Opravit in the detail of the
//! project; the first successful command takes it away.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Failed starts in a row that make the error.
const IN_A_ROW: u8 = 3;

static FAILED: Mutex<Option<HashMap<PathBuf, u8>>> = Mutex::new(None);

/// Counts the end of a command of `folder` with its exit code.
pub fn command_ended(folder: &Path, exit_code: Option<u32>) {
    let mut failed = FAILED.lock().unwrap_or_else(|e| e.into_inner());
    let failed = failed.get_or_insert_default();
    let before = broken_in(failed, folder);
    match exit_code {
        Some(0) => {
            failed.remove(folder);
        }
        Some(126 | 127) => {
            let count = failed.entry(folder.to_owned()).or_default();
            *count = count.saturating_add(1);
        }
        // Another failure breaks the row, but not a shown error.
        _ => {
            if let Some(count) = failed.get_mut(folder)
                && *count < IN_A_ROW
            {
                *count = 0;
            }
        }
    }
    if before != broken_in(failed, folder) {
        crate::pulse::changed();
    }
}

fn broken_in(failed: &HashMap<PathBuf, u8>, folder: &Path) -> bool {
    failed.get(folder).is_some_and(|c| *c >= IN_A_ROW)
}

/// Projects whose home has a broken `.venv`, found at the start of Linux:
/// they show the error at once (`repair/R3`).
pub fn homes_broken(folders: &[PathBuf]) {
    if folders.is_empty() {
        return;
    }
    let mut failed = FAILED.lock().unwrap_or_else(|e| e.into_inner());
    let failed = failed.get_or_insert_default();
    for folder in folders {
        failed.insert(folder.clone(), IN_A_ROW);
    }
    crate::pulse::changed();
}

/// Projects showing the error now.
pub fn broken() -> Vec<PathBuf> {
    let failed = FAILED.lock().unwrap_or_else(|e| e.into_inner());
    let mut out: Vec<PathBuf> = failed
        .iter()
        .flatten()
        .filter(|(_, c)| **c >= IN_A_ROW)
        .map(|(f, _)| f.clone())
        .collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_starts_in_a_row_make_the_error_and_a_success_takes_it_away() {
        let folder = Path::new("/projects/broken-in-a-row");
        command_ended(folder, Some(127));
        command_ended(folder, Some(126));
        assert!(!broken().contains(&folder.to_path_buf()));
        command_ended(folder, Some(127));
        assert!(broken().contains(&folder.to_path_buf()));
        command_ended(folder, Some(1));
        assert!(broken().contains(&folder.to_path_buf()));
        command_ended(folder, Some(0));
        assert!(!broken().contains(&folder.to_path_buf()));
    }

    #[test]
    fn another_failure_breaks_the_row() {
        let folder = Path::new("/projects/broken-row");
        command_ended(folder, Some(127));
        command_ended(folder, Some(127));
        command_ended(folder, Some(2));
        command_ended(folder, Some(127));
        assert!(!broken().contains(&folder.to_path_buf()));
    }
}
