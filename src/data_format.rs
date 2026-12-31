//! Version of the format of the app's data (spec features/app/distribution.md
//! §Aktualizace, `platform/R5`). Formats are never converted between
//! versions: data in an older or unknown format are moved aside by Začít
//! znovu and the app starts clean. Project folders are never touched.

use std::path::{Path, PathBuf};

use serde::{Serialize, de::DeserializeOwned};

/// The format these builds read and write.
pub const FORMAT: u64 = 1;

/// The key every versioned YAML file carries at the top.
pub const KEY: &str = "format";

/// Next to the data disk of Linux; the disk itself has no place for it.
pub const DISK_MARKER: &str = "data-format";

/// A file or disk whose format this version does not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outdated {
    pub path: PathBuf,
    /// `None`: no version at all, i.e. from a build before versioning.
    pub found: Option<u64>,
}

/// Format of a versioned YAML text; `Ok(None)` for an empty text.
fn format_of(text: &str) -> Result<Option<Option<u64>>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let value: serde_yaml_ng::Value = serde_yaml_ng::from_str(text).map_err(|e| e.to_string())?;
    Ok(Some(value.get(KEY).and_then(serde_yaml_ng::Value::as_u64)))
}

fn read_text(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        // Notepad may save UTF-8 with a byte order mark.
        Ok(t) => Ok(Some(
            t.strip_prefix('\u{feff}').map(str::to_owned).unwrap_or(t),
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Checks one YAML file. A missing or empty file is fine (a clean start); a
/// file that is not YAML at all is left to its own loader to report.
pub fn check_yaml(path: &Path) -> Result<(), Outdated> {
    let Ok(Some(text)) = read_text(path) else {
        return Ok(());
    };
    match format_of(&text) {
        Ok(Some(Some(FORMAT))) | Ok(None) | Err(_) => Ok(()),
        Ok(Some(found)) => Err(Outdated {
            path: path.to_owned(),
            found,
        }),
    }
}

/// Checks the data disk in `folder`: a disk without the marker is older.
pub fn check_disk(folder: &Path, disk: &str) -> Result<(), Outdated> {
    if !folder.join(disk).exists() {
        return Ok(());
    }
    let marker = folder.join(DISK_MARKER);
    let found = std::fs::read_to_string(&marker)
        .ok()
        .and_then(|t| t.trim().parse::<u64>().ok());
    if found == Some(FORMAT) {
        Ok(())
    } else {
        Err(Outdated {
            path: folder.join(disk),
            found,
        })
    }
}

/// Marks a newly made data disk with the current format.
pub fn mark_disk(folder: &Path) -> std::io::Result<()> {
    crate::store::write_atomic(&folder.join(DISK_MARKER), format!("{FORMAT}\n").as_bytes())
}

/// Parses a versioned YAML text into `T`. The top-level `format` line is
/// blanked out, not removed, so errors keep their line numbers.
pub fn parse<T: DeserializeOwned + Default>(text: &str) -> Result<T, String> {
    let body: String = text
        .lines()
        .map(|line| {
            let top = line
                .strip_prefix(KEY)
                .is_some_and(|r| r.trim_start().starts_with(':'));
            if top { "" } else { line }
        })
        .collect::<Vec<_>>()
        .join("\n");
    if body.trim().is_empty() {
        return Ok(T::default());
    }
    serde_yaml_ng::from_str(&body).map_err(|e| e.to_string())
}

/// `value` as YAML with `format` as the first key.
pub fn render<T: Serialize>(value: &T) -> Result<String, String> {
    let body = serde_yaml_ng::to_value(value).map_err(|e| e.to_string())?;
    let mut map = serde_yaml_ng::Mapping::new();
    map.insert(KEY.into(), FORMAT.into());
    match body {
        serde_yaml_ng::Value::Mapping(m) => map.extend(m),
        serde_yaml_ng::Value::Null => {}
        other => return Err(format!("not a mapping: {other:?}")),
    }
    serde_yaml_ng::to_string(&map).map_err(|e| e.to_string())
}

/// The first file or disk of the app in a format this version does not read.
pub fn check_all() -> Option<Outdated> {
    let files = [
        crate::settings::file_path(),
        crate::store::projects_path(),
        crate::store::state_path(),
    ];
    for path in files.into_iter().flatten() {
        if let Err(outdated) = check_yaml(&path) {
            return Some(outdated);
        }
    }
    #[cfg(feature = "vm")]
    if let Ok(dir) = crate::paths::dir(crate::paths::Kind::LocalData)
        && let Err(outdated) = check_disk(&dir.join("linux"), crate::vm_process::DATA_DISK)
    {
        return Some(outdated);
    }
    None
}

/// Name of the folder the data move to: `backup-2026-12-25T09-30-00Z`.
pub fn backup_name(now: std::time::SystemTime) -> String {
    format!(
        "backup-{}",
        crate::file_tools::timestamp(now).replace(':', "-")
    )
}

/// Moves everything in `dir` into `dir/<name>` except earlier backups and
/// `keep` (the open log). Nothing is deleted. Returns the backup folder, or
/// `None` when there was nothing to move.
pub fn move_aside(dir: &Path, name: &str, keep: &[&str]) -> Result<Option<PathBuf>, String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    let target = dir.join(name);
    let mut moved = false;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let file = entry.file_name();
        let text = file.to_string_lossy();
        if text.starts_with("backup-") || keep.iter().any(|k| *k == text) {
            continue;
        }
        if !moved {
            std::fs::create_dir(&target).map_err(|e| format!("{}: {e}", target.display()))?;
            moved = true;
        }
        let to = target.join(&file);
        std::fs::rename(entry.path(), &to)
            .map_err(|e| format!("{} → {}: {e}", entry.path().display(), to.display()))?;
    }
    Ok(moved.then_some(target))
}

/// Začít znovu: moves the data of the app aside in each of its folders.
pub fn start_over(now: std::time::SystemTime) -> Result<Vec<PathBuf>, String> {
    use crate::paths::Kind;
    let name = backup_name(now);
    let mut dirs: Vec<PathBuf> = Vec::new();
    for kind in [Kind::Config, Kind::Data, Kind::LocalData] {
        let dir = crate::paths::dir(kind).map_err(|e| e.to_string())?;
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    let keep = [
        #[cfg(feature = "vm")]
        crate::logbook::FOLDER,
    ];
    let mut done = Vec::new();
    for dir in dirs {
        done.extend(move_aside(&dir, &name, &keep)?);
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_missing_and_empty_files_pass() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.yaml");
        assert_eq!(check_yaml(&path), Ok(()));
        std::fs::write(&path, "").unwrap();
        assert_eq!(check_yaml(&path), Ok(()));
        std::fs::write(&path, "format: 1\nprojects: []\n").unwrap();
        assert_eq!(check_yaml(&path), Ok(()));
    }

    #[test]
    fn older_and_unknown_formats_are_refused() {
        // Criterion 4: an older format is not used.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.yaml");
        std::fs::write(&path, "ui_mode: advanced\n").unwrap();
        assert_eq!(
            check_yaml(&path),
            Err(Outdated {
                path: path.clone(),
                found: None
            })
        );
        std::fs::write(&path, "format: 7\n").unwrap();
        assert_eq!(check_yaml(&path).unwrap_err().found, Some(7));
    }

    #[test]
    fn disk_without_marker_is_older() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(check_disk(dir.path(), "data.qcow2"), Ok(()));
        std::fs::write(dir.path().join("data.qcow2"), b"homes").unwrap();
        assert!(check_disk(dir.path(), "data.qcow2").is_err());
        mark_disk(dir.path()).unwrap();
        assert_eq!(check_disk(dir.path(), "data.qcow2"), Ok(()));
    }

    #[test]
    fn render_and_parse_round_trip() {
        #[derive(Debug, Default, PartialEq, Serialize, serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct S {
            a: u32,
        }
        let text = render(&S { a: 3 }).unwrap();
        assert!(text.starts_with("format: 1\n"), "{text}");
        assert_eq!(parse::<S>(&text).unwrap(), S { a: 3 });
        assert_eq!(parse::<S>("format: 1\n").unwrap(), S::default());
        let map: std::collections::BTreeMap<String, u32> = parse("format: 1\nx: 2\n").unwrap();
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn start_over_moves_everything_aside_and_deletes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("settings.yaml"), "ui_mode: x\n").unwrap();
        std::fs::create_dir(dir.path().join("linux")).unwrap();
        std::fs::write(dir.path().join("linux/data.qcow2"), b"homes").unwrap();
        std::fs::create_dir(dir.path().join("logs")).unwrap();
        std::fs::create_dir(dir.path().join("backup-old")).unwrap();
        let name = backup_name(std::time::UNIX_EPOCH);
        assert_eq!(name, "backup-1970-01-01T00-00-00Z");
        let target = move_aside(dir.path(), &name, &["logs"]).unwrap().unwrap();
        assert_eq!(
            std::fs::read(target.join("linux/data.qcow2")).unwrap(),
            b"homes"
        );
        assert!(target.join("settings.yaml").exists());
        assert!(!dir.path().join("settings.yaml").exists());
        assert!(dir.path().join("logs").exists());
        assert!(dir.path().join("backup-old").exists());
        // Nothing left to move the second time.
        assert_eq!(move_aside(dir.path(), "backup-2", &["logs"]).unwrap(), None);
    }
}
