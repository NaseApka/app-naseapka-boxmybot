//! The former name of the app is nowhere in the app, its installation or
//! documentation (spec features/app/distribution.md, criterion 13). The
//! names of files in the package come from the same folders.

use std::path::Path;

/// Other people's lists, with names of their own.
const FOREIGN: [&str; 1] = ["chromium-components.json"];

fn search(path: &Path, old: &[String], found: &mut Vec<String>) {
    let name = path.file_name().unwrap().to_string_lossy().to_lowercase();
    if FOREIGN.contains(&name.as_str()) || name == "__pycache__" || name == "todo.md" {
        return;
    }
    let has = |text: &str| old.iter().any(|o| text.contains(o));
    if has(&name) {
        found.push(format!("{} (name)", path.display()));
    }
    if path.is_dir() {
        for entry in std::fs::read_dir(path).unwrap() {
            search(&entry.unwrap().path(), old, found);
        }
    } else if let Ok(bytes) = std::fs::read(path)
        && has(&String::from_utf8_lossy(&bytes).to_lowercase())
    {
        found.push(path.display().to_string());
    }
}

#[test]
fn former_name_is_nowhere() {
    // Put together here, so this file does not contain it.
    let word = ["bud", "dy"].concat();
    let old = [word, ["mb", "p_"].concat()];
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for part in [
        ".cargo",
        "CHANGELOG.yaml",
        "Cargo.lock",
        "Cargo.toml",
        "Makefile",
        "README.md",
        "assets",
        "doc",
        "installer",
        "locales",
        "package",
        "scripts",
        "src",
        "template.yaml",
        "tests",
    ] {
        search(&root.join(part), &old, &mut found);
    }
    assert!(found.is_empty(), "{found:#?}");
}
