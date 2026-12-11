//! Files in a project the agent may only read, because programs on the
//! computer run commands by them (spec features/projects/files.md §Chráněné cesty).
//! The only place holding the list.

use unicode_normalization::UnicodeNormalization;

use crate::projects::{fold, fold_on_mac};

/// Protected at any depth, with everything inside.
const NAMES: &[&str] = &[
    ".claude",
    ".mcp.json",
    ".codex",
    ".agents",
    ".vscode",
    ".idea",
    ".devcontainer",
];

/// Protected inside every `.git` and in its `modules/**` and `worktrees/**`.
const GIT_NAMES: &[&str] = &["hooks", "config", "config.worktree", "commondir"];

/// A folder having all of these is a git folder, whatever its name.
const REPO_MARKS: &[&str] = &["HEAD", "objects", "refs"];

/// What git runs commands from in such a folder.
const REPO_DANGEROUS: &[&str] = &["config", "hooks"];

fn is(name: &str, other: &str) -> bool {
    if cfg!(target_os = "macos") {
        is_on_mac(name, other)
    } else {
        fold(name) == fold(other)
    }
}

/// Some Mac volumes leave invisible characters out of names.
fn is_on_mac(name: &str, other: &str) -> bool {
    let visible = |name: &str| -> String {
        let shown = name.nfd().filter(|c| !invisible(*c));
        fold_on_mac(&shown.collect::<String>())
    };
    visible(name) == visible(other)
}

/// Characters HFS+ ignores, the same list git protects `.git` with.
fn invisible(c: char) -> bool {
    matches!(c, '\u{200c}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{206a}'..='\u{206f}' | '\u{feff}')
}

fn any(names: &[&str], name: &str) -> bool {
    names.iter().any(|n| is(n, name))
}

/// Rules that follow from the path alone. `path` holds real names from the
/// project folder down, with links already resolved.
pub fn by_name(path: &[String]) -> bool {
    if path.iter().any(|c| any(NAMES, c)) {
        return true;
    }
    path.iter()
        .enumerate()
        .filter(|(_, c)| is(c, ".git"))
        .any(|(i, _)| match &path[i + 1..] {
            [] => false,
            [first, ..] if any(GIT_NAMES, first) => true,
            [first, rest @ ..] if any(&["modules", "worktrees"], first) => {
                rest.iter().any(|c| any(GIT_NAMES, c))
            }
            _ => false,
        })
}

/// Rules that need to know the content of folders. `listing(n)` returns the
/// names in the folder made of the first `n` components, or nothing when it
/// does not exist.
pub fn in_bare_repo(path: &[String], listing: &mut dyn FnMut(usize) -> Vec<String>) -> bool {
    path.iter().enumerate().any(|(i, c)| {
        any(REPO_DANGEROUS, c) && {
            let names = listing(i);
            REPO_MARKS.iter().all(|m| names.iter().any(|n| is(n, m)))
        }
    })
}

/// Creating the last component would turn a folder with an existing `config`
/// or `hooks` into a git folder.
pub fn completes_repo(path: &[String], listing: &mut dyn FnMut(usize) -> Vec<String>) -> bool {
    let Some(name) = path.last().filter(|c| any(REPO_MARKS, c)) else {
        return false;
    };
    let names = listing(path.len() - 1);
    let has = |wanted: &str| names.iter().any(|n| is(n, wanted));
    !has(name)
        && REPO_MARKS.iter().all(|m| is(m, name) || has(m))
        && REPO_DANGEROUS.iter().any(|d| has(d))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(s: &str) -> Vec<String> {
        s.split('/').map(str::to_owned).collect()
    }

    #[test]
    fn protected_by_name() {
        for p in [
            ".claude",
            "a/b/.Claude/settings.json",
            ".MCP.json",
            ".vscode/tasks.json",
            "x/.idea",
            ".git/config",
            ".GIT/Hooks/pre-commit",
            "sub/.git/config.worktree",
            ".git/commondir",
            ".git/modules/lib/config",
            ".git/modules/a/b/hooks/x",
            ".git/worktrees/w/commondir",
        ] {
            assert!(by_name(&path(p)), "{p}");
        }
    }

    #[test]
    fn names_a_mac_takes_for_the_same() {
        for name in [".GIT", ".g\u{200c}it", "\u{feff}.git", ".gi\u{206b}t"] {
            assert!(is_on_mac(name, ".git"), "{name:?}");
        }
        assert!(is_on_mac("\u{e9}", "E\u{301}"));
        assert!(!is_on_mac(".gitx", ".git"));
    }

    #[test]
    fn ordinary_paths_are_free() {
        for p in [
            "config",
            "hooks/a",
            ".gitignore",
            ".git",
            ".git/HEAD",
            ".git/index.lock",
            ".git/objects/ab/cd",
            ".git/refs/heads/hooks",
            "claude/settings.json",
            ".vscode2",
        ] {
            assert!(!by_name(&path(p)), "{p}");
        }
    }

    #[test]
    fn bare_repository_is_recognized_by_content() {
        let mut full = |_: usize| path("head/objects/refs/config");
        assert!(in_bare_repo(&path("repo/config"), &mut full));
        assert!(in_bare_repo(&path("repo/Hooks/post-update"), &mut full));
        assert!(!in_bare_repo(&path("repo/description"), &mut full));
        let mut partial = |_: usize| path("HEAD/objects/config");
        assert!(!in_bare_repo(&path("repo/config"), &mut partial));
        assert!(completes_repo(&path("repo/refs"), &mut partial));
        assert!(!completes_repo(&path("repo/HEAD"), &mut partial));
        let mut harmless = |_: usize| path("HEAD/objects");
        assert!(!completes_repo(&path("repo/refs"), &mut harmless));
    }
}
