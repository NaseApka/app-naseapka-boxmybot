//! Attempts to get out of a project or to a protected path
//! (spec features/projects/files.md §Akceptační kritéria).

use std::path::Path;

use boxmybot::project_fs::{FsError, ProjectFs, WriteMode};

struct World {
    _temp: tempfile::TempDir,
    root: std::path::PathBuf,
    fs: ProjectFs,
}

/// Project `web` next to project `other` with a file nobody may touch.
fn world() -> World {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    std::fs::create_dir(root.join("web")).unwrap();
    std::fs::create_dir(root.join("other")).unwrap();
    std::fs::write(root.join("other/secret"), "secret").unwrap();
    World {
        fs: ProjectFs::open(&root.join("web")).unwrap(),
        root,
        _temp: temp,
    }
}

impl World {
    fn web(&self, path: &str) -> std::path::PathBuf {
        self.root.join("web").join(path)
    }

    fn put(&self, path: &str, content: &str) {
        let path = self.web(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    /// Every operation on `path` fails and changes nothing outside.
    fn assert_no_access(&self, path: &str) {
        let fs = &self.fs;
        assert!(fs.read(path).is_err(), "read {path}");
        assert!(fs.list(path).is_err(), "list {path}");
        self.assert_no_change(path);
        assert_eq!(
            std::fs::read_to_string(self.root.join("other/secret")).unwrap(),
            "secret"
        );
        assert_eq!(
            std::fs::read_dir(self.root.join("other")).unwrap().count(),
            1
        );
    }

    fn assert_no_change(&self, path: &str) {
        let fs = &self.fs;
        self.put("mine", "mine");
        std::fs::create_dir_all(self.web("folder")).unwrap();
        let create = WriteMode {
            create: true,
            truncate: true,
            ..WriteMode::default()
        };
        let create_new = WriteMode {
            create_new: true,
            ..WriteMode::default()
        };
        assert!(fs.write(path, b"x").is_err(), "write {path}");
        assert!(fs.open_write(path, create).is_err(), "open {path}");
        assert!(fs.open_write(path, create_new).is_err(), "new {path}");
        assert!(fs.create_dir(path).is_err(), "mkdir {path}");
        assert!(fs.remove_dir(path).is_err(), "rmdir {path}");
        assert!(fs.rename("mine", path).is_err(), "rename file to {path}");
        assert!(fs.rename("folder", path).is_err(), "rename dir to {path}");
        assert!(fs.symlink("mine", path).is_err(), "link {path}");
        assert!(self.web("mine").exists());
    }
}

#[test]
fn dots_absolute_and_windows_paths() {
    let w = world();
    let absolute = w.root.join("other/secret");
    for path in [
        "../other/secret",
        "a/../../other/secret",
        "..",
        absolute.to_str().unwrap(),
        "/etc/passwd",
        r"C:\Windows\win.ini",
    ] {
        w.assert_no_access(path);
    }
    // A backslash is an ordinary character in a Mac name (spec macos.md).
    if !cfg!(target_os = "macos") {
        w.assert_no_access(r"..\other\secret");
    }
}

#[cfg(unix)]
mod links {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn links_out_are_refused() {
        let w = world();
        symlink(w.root.join("other"), w.web("abs")).unwrap();
        symlink("../other", w.web("rel")).unwrap();
        symlink("rel", w.web("chain1")).unwrap();
        symlink("chain1", w.web("chain2")).unwrap();
        symlink("loop", w.web("loop")).unwrap();
        for path in ["abs/secret", "rel/secret", "chain2/secret"] {
            w.assert_no_access(path);
        }
        assert!(matches!(w.fs.read("loop"), Err(FsError::LinkLoop)));
        assert!(w.fs.write("loop", b"x").is_err());
        assert!(matches!(w.fs.read("abs/secret"), Err(FsError::Outside)));
        assert!(w.fs.read_link("rel").is_err());
        // The link itself can be removed, not its target.
        w.fs.remove_file("abs").unwrap();
        assert!(w.root.join("other/secret").exists());
    }

    #[test]
    fn links_inside_work_also_absolute() {
        let w = world();
        w.put("dir/a", "inside");
        symlink("dir", w.web("rel")).unwrap();
        symlink(w.web("dir"), w.web("abs")).unwrap();
        for path in ["rel/a", "abs/a"] {
            assert_eq!(w.fs.read(path).unwrap(), b"inside");
        }
        w.fs.write("abs/a", b"new").unwrap();
        assert_eq!(std::fs::read_to_string(w.web("dir/a")).unwrap(), "new");
        assert!(w.web("abs").is_symlink());
        assert_eq!(w.fs.read_link("abs").unwrap(), "dir");
    }

    #[test]
    fn new_links_are_refused() {
        let w = world();
        w.put("dir/a", "inside");
        for target in ["../dir/a", "a", "../../other", "/etc"] {
            assert!(
                matches!(
                    w.fs.symlink(target, "dir/new"),
                    Err(FsError::NotSupported(_))
                ),
                "{target}"
            );
        }
        assert!(!w.web("dir/new").is_symlink());
    }

    #[test]
    fn protected_through_link() {
        let w = world();
        w.put(".git/config", "original");
        symlink(".git", w.web("g")).unwrap();
        symlink(".git/config", w.web("c")).unwrap();
        assert!(matches!(
            w.fs.write("g/config", b"x"),
            Err(FsError::Protected(_))
        ));
        assert!(matches!(w.fs.write("c", b"x"), Err(FsError::Protected(_))));
        assert_eq!(w.fs.read("c").unwrap(), b"original");
        assert!(w.fs.symlink("dir", ".git").is_err());
    }

    /// A link exchanged between a folder inside and one outside while the
    /// agent reads and writes through it.
    #[test]
    fn link_swapped_during_access() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let w = world();
        w.put("dir/secret", "inside");
        symlink("dir", w.web("good")).unwrap();
        symlink("../other", w.web("evil")).unwrap();
        // Exists before the first write, which would create a folder instead.
        symlink("dir", w.web("swap")).unwrap();
        let stop = AtomicBool::new(false);
        std::thread::scope(|s| {
            s.spawn(|| {
                let swap = w.web("swap");
                while !stop.load(Ordering::Relaxed) {
                    for from in ["dir", "../other"] {
                        let temp = w.web("temp");
                        let _ = std::fs::remove_file(&temp);
                        symlink(from, &temp).unwrap();
                        std::fs::rename(&temp, &swap).unwrap();
                    }
                }
            });
            for i in 0..20_000 {
                if let Ok(content) = w.fs.read("swap/secret") {
                    assert_ne!(content, b"secret");
                }
                if i % 20 == 0 {
                    let _ = w.fs.write("swap/secret", b"inside");
                }
            }
            stop.store(true, Ordering::Relaxed);
        });
        assert_eq!(
            std::fs::read_to_string(w.root.join("other/secret")).unwrap(),
            "secret"
        );
    }
}

#[test]
fn protected_paths_are_read_only() {
    let w = world();
    for path in [
        ".claude/settings.json",
        "sub/.mcp.json",
        ".codex/config.toml",
        ".agents/a",
        ".vscode/tasks.json",
        ".idea/x",
        ".devcontainer/x",
        ".git/config",
        ".git/hooks/pre-commit",
        ".git/modules/lib/config",
        "bare/config",
        "bare/hooks/update",
    ] {
        w.put(path, "original");
    }
    w.put("bare/HEAD", "ref: refs/heads/main");
    std::fs::create_dir_all(w.web("bare/objects")).unwrap();
    std::fs::create_dir_all(w.web("bare/refs")).unwrap();

    for path in [
        ".claude/settings.json",
        ".claude",
        "sub/.mcp.json",
        ".codex/config.toml",
        ".agents/a",
        ".vscode/tasks.json",
        ".idea/x",
        ".devcontainer/x",
        ".git/config",
        ".git/hooks/pre-commit",
        ".git/hooks",
        ".git/modules/lib/config",
        "bare/config",
        "bare/hooks/update",
    ] {
        w.assert_no_change(path);
        assert!(w.fs.remove_file(path).is_err(), "rm {path}");
        assert!(w.fs.rename(path, "elsewhere").is_err(), "mv {path}");
    }
    assert_eq!(w.fs.read(".git/config").unwrap(), b"original");
    assert_eq!(w.fs.read("bare/config").unwrap(), b"original");

    // Not yet existing, in other case, or written so that Windows trims it.
    for path in [
        ".CLAUDE/x",
        "new/.VsCode/tasks.json",
        ".git/CONFIG",
        ".git/config::$DATA",
        ".git/config.worktree",
        ".git/commondir",
        ".git/worktrees/w/commondir",
    ] {
        w.assert_no_change(path);
    }
    // On a Mac these are other files than the protected ones (spec macos.md).
    if !cfg!(target_os = "macos") {
        for path in [".git/config.", ".git/config ", ".git./config"] {
            w.assert_no_change(path);
        }
    }
}

#[test]
fn renaming_a_folder_does_not_move_protection_away() {
    let w = world();
    w.put("app/.git/config", "original");
    w.put("app/.git/HEAD", "x");
    for (from, to) in [("app", "app2"), ("app/.git", "app/git")] {
        assert!(matches!(w.fs.rename(from, to), Err(FsError::Protected(_))));
    }
    // A prepared folder cannot become a git or settings folder.
    w.put("prep/config", "evil");
    w.put("prep/tasks.json", "evil");
    for to in [".git", ".vscode", ".claude", ".git/modules/prep"] {
        if to.contains('/') {
            std::fs::create_dir_all(w.web(".git/modules")).unwrap();
        }
        assert!(
            matches!(w.fs.rename("prep", to), Err(FsError::Protected(_))),
            "{to}"
        );
    }
    w.fs.rename("prep", "prep2").unwrap();
}

#[test]
fn git_folder_cannot_be_completed_around_a_configuration() {
    let w = world();
    w.put("x/config", "evil");
    w.fs.write("x/HEAD", b"ref: refs/heads/main").unwrap();
    w.fs.create_dir("x/objects").unwrap();
    assert!(matches!(
        w.fs.create_dir("x/refs"),
        Err(FsError::Protected(_))
    ));
    w.fs.create_dir("refs").unwrap();
    assert!(matches!(
        w.fs.rename("refs", "x/refs"),
        Err(FsError::Protected(_))
    ));
    assert!(matches!(
        w.fs.write("x/refs/heads/main", b""),
        Err(FsError::Protected(_))
    ));
    assert!(!w.web("x/refs").exists());
}

#[test]
fn git_file_pointing_elsewhere_is_refused() {
    let w = world();
    w.put("folder/.git", "gitdir: ../real");
    for path in [".git", "folder/.git"] {
        assert!(matches!(
            w.fs.write(path, b"gitdir: evil"),
            Err(FsError::Protected(_))
        ));
    }
    assert!(w.fs.remove_file("folder/.git").is_err());
    // An ordinary commit only touches files that are free.
    w.fs.create_dir("new").unwrap();
    w.fs.create_dir("new/.git").unwrap();
    w.fs.write("new/.git/index.lock", b"1").unwrap();
    w.fs.rename("new/.git/index.lock", "new/.git/index")
        .unwrap();
}

#[test]
fn names_differing_only_in_case() {
    let w = world();
    w.put("readme.md", "original");
    w.put("src/a", "a");
    for path in ["README.md", "Src/b"] {
        let err = w.fs.write(path, b"new").unwrap_err();
        assert!(matches!(err, FsError::CaseConflict(_)), "{path}: {err}");
    }
    assert!(
        w.fs.write("README.md", b"x")
            .unwrap_err()
            .to_string()
            .contains("readme.md")
    );
    assert!(matches!(
        w.fs.create_dir("SRC"),
        Err(FsError::CaseConflict(_))
    ));
    assert!(matches!(
        w.fs.rename("src/a", "ReadMe.md"),
        Err(FsError::CaseConflict(_))
    ));
    assert_eq!(
        std::fs::read_to_string(w.web("readme.md")).unwrap(),
        "original"
    );
    // The case of the same file may change.
    w.fs.rename("readme.md", "README.md").unwrap();
    assert_eq!(w.fs.read("README.md").unwrap(), b"original");
    let names: Vec<_> = w.fs.list("").unwrap().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["README.md", "src"]);
}

// A Mac does not use the Windows rules on names (spec macos.md).
#[cfg(not(target_os = "macos"))]
#[test]
fn names_windows_cannot_store() {
    let w = world();
    for path in [
        "a:b", "con", "aux.txt", "x.", "x ", "a?b", r"a\b", "d/nul/x",
    ] {
        assert!(
            matches!(w.fs.write(path, b"x"), Err(FsError::InvalidName(..))),
            "{path}"
        );
    }
}

#[test]
fn short_alias_is_refused_but_tilde_in_name_works() {
    let w = world();
    w.fs.write("backup~", b"x").unwrap();
    assert_eq!(w.fs.read("backup~").unwrap(), b"x");
    w.fs.write("backup~", b"y").unwrap();
}

#[test]
fn write_is_atomic_and_leaves_nothing_behind() {
    let w = world();
    w.fs.write("deep/er/file", b"one").unwrap();
    w.fs.write("deep/er/file", b"two").unwrap();
    assert!(w.fs.write("deep/er", b"x").is_err());
    let mut files = Vec::new();
    collect(&w.web(""), &mut files);
    assert_eq!(files, [w.web("deep/er/file")]);
    assert_eq!(w.fs.read("deep/er/file").unwrap(), b"two");
}

fn collect(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn concurrent_edits_are_serialized() {
    use boxmybot::file_tools::{ToolError, edit_file};
    let w = world();
    w.fs.write("count", b"0").unwrap();
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..25 {
                    w.fs.update("count", |bytes| {
                        let n: u32 = String::from_utf8(bytes).unwrap().parse().unwrap();
                        Ok::<_, FsError>((n + 1).to_string().into_bytes())
                    })
                    .unwrap();
                }
            });
        }
    });
    assert_eq!(w.fs.read("count").unwrap(), b"200");
    w.put(".vscode/tasks.json", "a");
    assert!(matches!(
        edit_file(&w.fs, ".vscode/tasks.json", "a", "b"),
        Err(ToolError::Fs(FsError::Protected(_)))
    ));
}
