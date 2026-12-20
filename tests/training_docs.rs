//! Documentation for the training, `doc/boxmybot/` (spec
//! features/app/documentation.md), one folder per language. Tools are
//! compared in `src/tools.rs`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const FILES: &[&str] = &[
    "README.md",
    "capabilities.md",
    "installation.md",
    "connecting-agents.md",
    "mcp-interface.md",
    "limitations.md",
    "separate-account.md",
    "project-templates.md",
    "features.md",
    "settings-backup.md",
];

/// Czech is the source, the others are its translation (`documentation/R14`).
const LANGUAGES: &[&str] = &["cs", "en", "de", "fr", "es", "pl", "it", "pt"];

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("doc/boxmybot")
}

fn read_in(language: &str, name: &str) -> String {
    std::fs::read_to_string(folder().join(language).join(name))
        .unwrap_or_else(|e| panic!("{language}/{name}: {e}"))
}

/// Anchors in their order.
fn anchor_list(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("<a id=\"")?.strip_suffix("\"></a>"))
        .map(str::to_owned)
        .collect()
}

/// Fenced code blocks as they are.
fn code_blocks(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let fence = line.trim_start().starts_with("```");
        match (&mut current, fence) {
            (None, true) => current = Some(format!("{line}\n")),
            (Some(block), true) => {
                block.push_str(line);
                out.push(current.take().unwrap());
            }
            (Some(block), false) => {
                block.push_str(line);
                block.push('\n');
            }
            (None, false) => {}
        }
    }
    out
}

/// Own anchors before the headings (spec features/app/website.md).
fn anchors(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("<a id=\"")?.strip_suffix("\"></a>"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn all_files_are_there_and_the_list_leads_to_them() {
    for language in LANGUAGES {
        let list = read_in(language, "README.md");
        for file in &FILES[1..] {
            read_in(language, file);
            assert!(list.contains(&format!("]({file})")), "{language}/{file}");
        }
        let mut present: Vec<String> = std::fs::read_dir(folder().join(language))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        present.sort();
        let mut wanted: Vec<String> = FILES.iter().map(|f| f.to_string()).collect();
        wanted.sort();
        assert_eq!(
            present, wanted,
            "{language}: nothing missing, nothing extra"
        );
    }
    let mut folders: Vec<String> = std::fs::read_dir(folder())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    folders.sort();
    let mut wanted: Vec<String> = LANGUAGES.iter().map(|l| l.to_string()).collect();
    wanted.sort();
    assert_eq!(folders, wanted);
}

/// Criterion 8: the same anchors in the same order and the same code blocks.
#[test]
fn translations_have_the_anchors_and_code_of_czech() {
    for file in FILES {
        let czech = read_in("cs", file);
        for language in &LANGUAGES[1..] {
            let text = read_in(language, file);
            assert_eq!(anchor_list(&text), anchor_list(&czech), "{language}/{file}");
            assert_eq!(code_blocks(&text), code_blocks(&czech), "{language}/{file}");
        }
    }
}

#[test]
fn version_is_the_version_of_the_app() {
    let version = format!(": {}", env!("CARGO_PKG_VERSION"));
    for language in LANGUAGES {
        let readme = read_in(language, "README.md");
        assert!(
            readme.lines().any(|l| l.ends_with(&version)),
            "{language}{version}"
        );
        let installer = read_in(language, "installation.md");
        let name = format!("boxmybot-{}-x86_64", env!("CARGO_PKG_VERSION"));
        assert!(installer.contains(&name), "{language}: {name}");
    }
}

#[test]
fn links_stay_in_the_folder_and_lead_somewhere() {
    for (language, file) in LANGUAGES
        .iter()
        .flat_map(|l| FILES.iter().map(move |f| (*l, *f)))
    {
        let read = |name: &str| read_in(language, name);
        for link in read(file).split("](").skip(1) {
            let link = link.split(')').next().unwrap();
            let (target, anchor) = link.split_once('#').unwrap_or((link, ""));
            let target = if target.is_empty() { file } else { target };
            assert!(FILES.contains(&target), "{language}/{file}: {link}");
            assert!(
                anchor.is_empty() || anchors(&read(target)).contains(anchor),
                "{language}/{file}: {link}"
            );
        }
    }
}

/// The reader sees nothing else of the repository.
#[test]
fn nothing_refers_to_internal_documents() {
    let reference = regex::Regex::new(r"[a-z]/R\d|\bspec/|\breq/|\bsrc/").unwrap();
    for (language, file) in LANGUAGES
        .iter()
        .flat_map(|l| FILES.iter().map(move |f| (*l, *f)))
    {
        let text = read_in(language, file);
        let found = reference.find(&text).map(|m| m.as_str());
        assert_eq!(found, None, "{language}/{file}");
    }
}
