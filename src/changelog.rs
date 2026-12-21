//! User changelog `CHANGELOG.yaml` (architecture §Changelog pro uživatele,
//! SPEC.md §Changelog a verze). The file is embedded into the binary at
//! build time, so the released executable needs nothing next to it.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::i18n::{self, tr};

/// `CHANGELOG.yaml` from the repo root, embedded at build time.
pub const EMBEDDED: &str = include_str!("../CHANGELOG.yaml");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Kind {
    #[serde(rename = "novinka")]
    New,
    #[serde(rename = "vylepšení")]
    Improvement,
    #[serde(rename = "změna")]
    Change,
    #[serde(rename = "oprava")]
    Fix,
}

impl Kind {
    /// Prefix shown before the entry title in the About window.
    pub fn label(self) -> String {
        match self {
            Kind::New => tr("change-new"),
            Kind::Improvement => tr("change-improvement"),
            Kind::Change => tr("change-change"),
            Kind::Fix => tr("change-fix"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    #[serde(rename = "type")]
    pub kind: Kind,
    pub title: Text,
    pub text: Text,
    #[serde(default, deserialize_with = "strict_string")]
    pub item: Option<String>,
}

/// `title` or `text`: a plain string in a single-language app, a map
/// language -> text with exactly the app's languages in a multilingual one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Text {
    Plain(String),
    ByLanguage(BTreeMap<String, String>),
}

impl Text {
    /// The text in `language`, else in the first language of the map.
    pub fn get(&self, language: &str) -> &str {
        match self {
            Text::Plain(text) => text,
            Text::ByLanguage(texts) => texts
                .get(language)
                .or_else(|| texts.values().next())
                .map_or("", String::as_str),
        }
    }

    /// What is wrong with the text for an app with `languages`.
    fn problem(&self, languages: &[&str]) -> Option<String> {
        match self {
            Text::Plain(_) if languages.len() > 1 => Some(format!(
                "a multilingual app needs a map with languages {languages:?}"
            )),
            Text::Plain(text) => text.trim().is_empty().then(|| "empty".to_owned()),
            Text::ByLanguage(texts) => {
                for code in texts.keys() {
                    if !languages.contains(&code.as_str()) {
                        return Some(format!("unknown language {code}"));
                    }
                }
                for code in languages {
                    match texts.get(*code) {
                        None => return Some(format!("missing language {code}")),
                        Some(text) if text.trim().is_empty() => {
                            return Some(format!("empty in language {code}"));
                        }
                        Some(_) => {}
                    }
                }
                None
            }
        }
    }
}

/// Only a YAML string is a valid `item` — a bare number (`item: 12`) would
/// otherwise silently become "12".
fn strict_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match serde_yaml_ng::Value::deserialize(deserializer)? {
        serde_yaml_ng::Value::String(s) if !s.trim().is_empty() => Ok(Some(s)),
        _ => Err(serde::de::Error::custom(
            "`item` must be a non-empty string",
        )),
    }
}

/// Parses and validates the changelog for an app with `languages` (the
/// fallback first); the error says what is wrong.
pub fn parse(source: &str, languages: &[&str]) -> Result<Vec<Entry>, String> {
    let entries: Vec<Entry> =
        serde_yaml_ng::from_str(source).map_err(|e| format!("invalid changelog: {e}"))?;
    for (i, entry) in entries.iter().enumerate() {
        for (field, text) in [("title", &entry.title), ("text", &entry.text)] {
            if let Some(problem) = text.problem(languages) {
                return Err(format!("entry {}: {field}: {problem}", i + 1));
            }
        }
    }
    Ok(entries)
}

/// Entries for the About window; a missing or invalid changelog shows as
/// empty, the window always opens. Texts are picked at render time
/// ([`Text::get`] with [`i18n::current`]), so a language switch shows at once.
pub fn entries() -> Vec<Entry> {
    let languages: Vec<&str> = i18n::languages().collect();
    parse(EMBEDDED, &languages).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str =
        "- type: novinka\n  title: Export\n  text: Přibylo tlačítko.\n  item: B-12\n";

    const ONE: &[&str] = &["cs"];
    const TWO: &[&str] = &["cs", "en"];
    const MAP: &str = "- type: novinka\n  title:\n    cs: Export\n    en: Export EN\n  text:\n    cs: Přibylo tlačítko.\n    en: A new button.\n";

    #[test]
    fn empty_list_is_valid() {
        assert_eq!(parse("[]", ONE), Ok(vec![]));
        assert_eq!(parse("[]", TWO), Ok(vec![]));
    }

    #[test]
    fn valid_entry() {
        let entries = parse(VALID, ONE).expect("valid");
        assert_eq!(entries[0].kind, Kind::New);
        assert_eq!(entries[0].item.as_deref(), Some("B-12"));
        assert_eq!(entries[0].title.get("cs"), "Export");
    }

    #[test]
    fn map_picks_the_language() {
        let entries = parse(MAP, TWO).expect("valid");
        assert_eq!(entries[0].title.get("cs"), "Export");
        assert_eq!(entries[0].title.get("en"), "Export EN");
        assert_eq!(entries[0].text.get("en"), "A new button.");
        // A single-language app may also write a map with its language.
        assert!(parse("- type: oprava\n  title: {cs: x}\n  text: {cs: y}\n", ONE).is_ok());
    }

    #[test]
    fn multilingual_app_needs_all_languages() {
        for bad in [
            // A plain string in a multilingual app.
            VALID,
            // Missing language.
            "- type: oprava\n  title: {cs: x}\n  text: {cs: y, en: z}\n",
            // Unknown language.
            "- type: oprava\n  title: {cs: x, en: x, de: x}\n  text: {cs: y, en: z}\n",
            // Empty in one language.
            "- type: oprava\n  title: {cs: x, en: ''}\n  text: {cs: y, en: z}\n",
        ] {
            assert!(parse(bad, TWO).is_err(), "should be rejected: {bad:?}");
        }
        assert!(parse(MAP, ONE).is_err(), "en is unknown in a cs-only app");
    }

    #[test]
    fn invalid_entries() {
        for bad in [
            "{}",
            "- type: feature\n  title: x\n  text: y\n",
            "- type: oprava\n  title: ''\n  text: y\n",
            "- type: oprava\n  title: x\n",
            "- type: oprava\n  title: x\n  text: y\n  extra: z\n",
            "- type: oprava\n  title: x\n  text: y\n  item: 12\n",
            "- text\n",
        ] {
            assert!(parse(bad, ONE).is_err(), "should be rejected: {bad:?}");
        }
    }

    /// The repo's CHANGELOG.yaml is valid for the app's languages
    /// (`i18n::SOURCES`) — this is the changelog check of `make check` and CI.
    #[test]
    fn repo_changelog_is_valid() {
        let languages: Vec<&str> = i18n::languages().collect();
        parse(EMBEDDED, &languages).expect("CHANGELOG.yaml");
    }
}
