//! Documentation for the training, `doc/boxmybot/` (spec
//! features/app/documentation.md). Tools are compared in `src/tools.rs`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const FILES: &[&str] = &[
    "README.md",
    "capabilities.md",
    "installation.md",
    "connecting-agents.md",
    "mcp-interface.md",
    "limitations.md",
];

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("doc/boxmybot")
}

fn read(name: &str) -> String {
    std::fs::read_to_string(folder().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Anchors of the headings, as GitHub makes them.
fn anchors(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|line| line.starts_with('#'))
        .map(|line| {
            line.trim_start_matches('#')
                .trim()
                .to_lowercase()
                .chars()
                .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
                .map(|c| if c == ' ' { '-' } else { c })
                .collect()
        })
        .collect()
}

#[test]
fn all_files_are_there_and_the_list_leads_to_them() {
    let list = read("README.md");
    for file in &FILES[1..] {
        read(file);
        assert!(list.contains(&format!("]({file})")), "{file}");
    }
}

#[test]
fn version_is_the_version_of_the_app() {
    let line = format!("Verze appky: {}", env!("CARGO_PKG_VERSION"));
    assert!(read("README.md").lines().any(|l| l == line), "{line}");
    let installer = read("installation.md");
    let name = format!("boxmybot-{}-x86_64", env!("CARGO_PKG_VERSION"));
    assert!(installer.contains(&name), "{name}");
}

#[test]
fn links_stay_in_the_folder_and_lead_somewhere() {
    for file in FILES {
        for link in read(file).split("](").skip(1) {
            let link = link.split(')').next().unwrap();
            let (target, anchor) = link.split_once('#').unwrap_or((link, ""));
            let target = if target.is_empty() { file } else { target };
            assert!(FILES.contains(&target), "{file}: {link}");
            assert!(
                anchor.is_empty() || anchors(&read(target)).contains(anchor),
                "{file}: {link}"
            );
        }
    }
}

/// The reader sees nothing else of the repository.
#[test]
fn nothing_refers_to_internal_documents() {
    let reference = regex::Regex::new(r"[a-z]/R\d|\bspec/|\breq/|\bsrc/").unwrap();
    for file in FILES {
        let text = read(file);
        let found = reference.find(&text).map(|m| m.as_str());
        assert_eq!(found, None, "{file}");
    }
}
