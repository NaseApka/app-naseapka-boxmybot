//! User changelog `CHANGELOG.yaml` (architecture §Changelog pro uživatele,
//! SPEC.md §Changelog a verze). The file is embedded into the binary at
//! build time, so the released executable needs nothing next to it.

use serde::Deserialize;

use crate::i18n::tr;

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
    pub title: String,
    pub text: String,
    #[serde(default, deserialize_with = "strict_string")]
    pub item: Option<String>,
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

/// Parses and validates the changelog; the error says what is wrong.
pub fn parse(source: &str) -> Result<Vec<Entry>, String> {
    let entries: Vec<Entry> =
        serde_yaml_ng::from_str(source).map_err(|e| format!("invalid changelog: {e}"))?;
    for (i, entry) in entries.iter().enumerate() {
        if entry.title.trim().is_empty() || entry.text.trim().is_empty() {
            return Err(format!("entry {}: empty title or text", i + 1));
        }
    }
    Ok(entries)
}

/// Entries for the About window; a missing or invalid changelog shows as
/// empty, the window always opens.
pub fn entries() -> Vec<Entry> {
    parse(EMBEDDED).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str =
        "- type: novinka\n  title: Export\n  text: Přibylo tlačítko.\n  item: B-12\n";

    #[test]
    fn empty_list_is_valid() {
        assert_eq!(parse("[]"), Ok(vec![]));
    }

    #[test]
    fn valid_entry() {
        let entries = parse(VALID).expect("valid");
        assert_eq!(entries[0].kind, Kind::New);
        assert_eq!(entries[0].item.as_deref(), Some("B-12"));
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
            assert!(parse(bad).is_err(), "should be rejected: {bad:?}");
        }
    }

    /// The repo's CHANGELOG.yaml is valid — this is the changelog check of
    /// `make check` and CI.
    #[test]
    fn repo_changelog_is_valid() {
        parse(EMBEDDED).expect("CHANGELOG.yaml");
    }
}
