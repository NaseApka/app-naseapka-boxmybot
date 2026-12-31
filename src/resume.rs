//! An installation on Windows interrupted between the swap of the
//! directories and its mark finishes at the next start of the app (SPEC.md
//! §Přerušená výměna). The installer does the rest.

use std::path::Path;

/// What the app finds at its start on Windows (SPEC.md §Přerušená výměna).
#[derive(Debug, PartialEq, Eq)]
pub enum Resume {
    /// The installation is complete, or older than the mark.
    Nothing,
    /// Complete, but the installer that finished it left its copy.
    TidyPending,
    /// The swap was interrupted: run the installer copy again.
    Finish,
}

/// `dir` is the install directory, `pending` the installer copy in the cache.
pub fn resume(dir: &Path, pending: &Path) -> Resume {
    match (dir.join("install-complete").is_file(), pending.is_file()) {
        (true, true) => Resume::TidyPending,
        (false, true) => Resume::Finish,
        _ => Resume::Nothing,
    }
}

/// Windows: finishes an interrupted installation at the start of the
/// installed app. Returns `true` when the installer was started again and the
/// app has to quit. The copy is renamed before it runs, so a failing
/// installer is not started at every start of the app.
#[cfg(windows)]
pub fn resume_on_windows() -> bool {
    let Some(base) = directories::BaseDirs::new() else {
        return false;
    };
    let dir = base.data_local_dir().join("Programs").join(crate::APP_NAME);
    let installed = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p == dir))
        .unwrap_or(false);
    let Ok(cache) = crate::paths::dir(crate::paths::Kind::Cache) else {
        return false;
    };
    let pending = cache.join("pending-install.exe");
    if !installed {
        return false;
    }
    match resume(&dir, &pending) {
        Resume::Nothing => false,
        Resume::TidyPending => {
            let _ = std::fs::remove_file(&pending);
            false
        }
        Resume::Finish => {
            let started = cache.join("pending-install.started.exe");
            let run = std::fs::rename(&pending, &started).and_then(|()| {
                std::process::Command::new(&started)
                    .arg("/S")
                    .spawn()
                    .map(drop)
            });
            match run {
                Ok(()) => true,
                Err(e) => {
                    crate::events::warning("installation", "resume-failed")
                        .detail(e.to_string())
                        .send();
                    false
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const APP: &str = crate::APP_NAME;

    #[test]
    fn resume_finishes_only_an_interrupted_swap() {
        let root = std::env::temp_dir().join(format!("resume-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (dir, pending) = (root.join(APP), root.join("pending-install.exe"));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(resume(&dir, &pending), Resume::Nothing);
        std::fs::write(&pending, "").unwrap();
        assert_eq!(resume(&dir, &pending), Resume::Finish);
        std::fs::write(dir.join("install-complete"), "1.0.0").unwrap();
        assert_eq!(resume(&dir, &pending), Resume::TidyPending);
        std::fs::remove_file(&pending).unwrap();
        assert_eq!(resume(&dir, &pending), Resume::Nothing);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
