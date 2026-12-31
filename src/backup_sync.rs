//! Vrstvy a slučování zálohy nastavení (spec features/backup/settings.md
//! §Vrstvy a slučování, `backup/R7`). Pure logic: the shared settings are
//! items with `updated_at` and `updated_by`; two computers merge them item by
//! item against the last common version, the newer change of one item wins
//! and a deleted item stays as a tombstone for 90 days.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How long a tombstone is kept (`backup/R7`).
pub const TOMBSTONE_SECS: u64 = 90 * 24 * 3600;

/// One item of the shared settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub value: Value,
    pub updated_at: u64,
    /// `machine_id` of the computer that changed it.
    pub updated_by: String,
    /// A tombstone: the item was deleted.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
}

impl Item {
    /// The value, `None` for a tombstone.
    pub fn current(&self) -> Option<&Value> {
        (!self.deleted).then_some(&self.value)
    }
}

pub type Items = BTreeMap<String, Item>;

/// What the last synchronization agreed on, for one item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp {
    pub hash: String,
    pub updated_at: u64,
    pub updated_by: String,
}

/// The last common version (`settings_backup` commit of the last
/// synchronization) as this computer remembers it. Only hashes, never
/// values, so passwords are not kept in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Base {
    pub commit: String,
    /// The merged items of the last synchronization.
    pub merged: BTreeMap<String, Stamp>,
    /// Hash of the local value of each item right after it.
    pub seen: BTreeMap<String, String>,
    /// Scopes this computer had an opinion about then (§scope).
    pub scopes: BTreeSet<String>,
}

/// The part of the settings an item belongs to: `app`, `project:<id>` or
/// `secrets:<id>`. A computer has an opinion only about its scopes; the
/// rest it keeps as it came.
pub fn scope(key: &str) -> String {
    let mut parts = key.splitn(3, '/');
    match (parts.next(), parts.next()) {
        (Some("project"), Some(id)) => format!("project:{id}"),
        (Some("secret" | "password"), Some(id)) => format!("secrets:{id}"),
        // Links of templates (`templates/R10`), with the passwords.
        (Some("template-link"), Some(_)) => TEMPLATE_LINKS.to_owned(),
        _ => "app".to_owned(),
    }
}

/// Where an item's file lives in the repository, if it has one.
pub fn file_path(key: &str) -> Option<String> {
    if let Some(id) = key.strip_prefix("template/") {
        return Some(format!("shared/templates/{id}.zip"));
    }
    key.strip_prefix("profile/")
        .map(|id| format!("shared/profiles/{id}.tar.zst.age"))
}

/// Hash of a value of an item; `pepper` hides values of passwords.
pub fn hash(value: Option<&Value>, pepper: &str) -> String {
    let text = match value {
        Some(v) => format!("v{pepper}\0{v}"),
        None => "deleted".to_owned(),
    };
    let digest = ring::digest::digest(&ring::digest::SHA256, text.as_bytes());
    digest.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether the key holds a password or a secret value.
pub fn is_secret(key: &str) -> bool {
    key.starts_with("secret/") || key.starts_with("password/") || key.starts_with("template-link/")
}

/// The scope of the links of templates.
pub const TEMPLATE_LINKS: &str = "secrets:templates";

/// What this computer knows about its items now.
pub struct Local<'a> {
    pub values: &'a BTreeMap<String, Value>,
    pub scopes: &'a BTreeSet<String>,
    /// An item of an owned scope this computer leaves alone (an exception
    /// waiting for confirmation, a profile it does not keep).
    pub owns: &'a dyn Fn(&str) -> bool,
    /// Items only told about, never applied (name of the project folder).
    pub informational: &'a dyn Fn(&str) -> bool,
    /// Pepper for hashes of passwords.
    pub pepper: &'a str,
    pub machine_id: &'a str,
    pub now: u64,
}

/// A local value another computer's newer change replaced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overwritten {
    pub key: String,
    pub by: String,
    /// The local value that is gone, `None` when it was deleted here.
    pub value: Option<Value>,
}

/// The result of one merge.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Merged {
    pub items: Items,
    /// Items whose merged value differs from the local one: apply them here.
    pub apply: Vec<String>,
    /// Items changed here that won: their files go to the repository.
    pub upload: Vec<String>,
    pub overwritten: Vec<Overwritten>,
    /// Hashes of the local values after applying.
    pub seen: BTreeMap<String, String>,
}

fn pepper_for<'a>(key: &str, pepper: &'a str) -> &'a str {
    if is_secret(key) { pepper } else { "" }
}

fn stamp(key: &str, item: &Item, pepper: &str) -> Stamp {
    Stamp {
        hash: hash(item.current(), pepper_for(key, pepper)),
        updated_at: item.updated_at,
        updated_by: item.updated_by.clone(),
    }
}

/// Merges the shared items of the repository with this computer's
/// (`backup/R7`). Without a base (the first synchronization of this
/// computer, or a scope it has just got) the repository wins for items it
/// has and items only here are added.
pub fn merge(base: Option<&Base>, remote: &Items, local: &Local) -> Merged {
    let mut keys: BTreeSet<&String> = remote.keys().collect();
    keys.extend(local.values.keys());
    if let Some(b) = base {
        keys.extend(b.merged.keys());
    }
    let mut out = Merged::default();
    for key in keys {
        let sc = scope(key);
        let r = remote.get(key);
        if !local.scopes.contains(&sc) || !(local.owns)(key) {
            if let Some(r) = r {
                out.items.insert(key.clone(), r.clone());
            }
            continue;
        }
        let pepper = pepper_for(key, local.pepper);
        let lv = local.values.get(key);
        let lh = hash(lv, pepper);
        let joined = base.is_some_and(|b| b.scopes.contains(&sc));
        let local_changed = if joined {
            let seen = base.and_then(|b| b.seen.get(key));
            match seen {
                Some(seen) => *seen != lh,
                None => lv.is_some(),
            }
        } else {
            r.is_none() && lv.is_some()
        };
        let known = base.and_then(|b| b.merged.get(key));
        let remote_changed = match (r, known) {
            (Some(r), Some(k)) => stamp(key, r, local.pepper) != *k,
            (None, None) => false,
            _ => true,
        };
        let mine = Item {
            value: lv.cloned().unwrap_or(Value::Null),
            updated_at: local.now,
            updated_by: local.machine_id.to_owned(),
            deleted: lv.is_none(),
        };
        let winner = match (local_changed, remote_changed, r) {
            (false, _, r) => r.cloned(),
            (true, false, _) | (true, true, None) => Some(mine),
            (true, true, Some(r)) => {
                if mine.updated_at >= r.updated_at {
                    Some(mine)
                } else {
                    if hash(r.current(), pepper) != lh {
                        out.overwritten.push(Overwritten {
                            key: key.clone(),
                            by: r.updated_by.clone(),
                            value: lv.cloned(),
                        });
                    }
                    Some(r.clone())
                }
            }
        };
        let Some(winner) = winner else {
            if lv.is_some() && !(local.informational)(key) {
                // Gone from the repository without a tombstone.
                out.apply.push(key.clone());
            }
            continue;
        };
        let from_here = winner.updated_by == local.machine_id && winner.updated_at == local.now;
        if from_here && !winner.deleted && file_path(key).is_some() {
            out.upload.push(key.clone());
        }
        let mh = hash(winner.current(), pepper);
        if (local.informational)(key) {
            out.seen.insert(key.clone(), lh);
        } else {
            if mh != lh {
                out.apply.push(key.clone());
            }
            out.seen.insert(key.clone(), mh);
        }
        let expired =
            winner.deleted && local.now.saturating_sub(winner.updated_at) > TOMBSTONE_SECS;
        if !expired {
            out.items.insert(key.clone(), winner);
        }
    }
    out
}

impl Merged {
    /// The base for the next synchronization.
    pub fn base(&self, commit: &str, scopes: &BTreeSet<String>, pepper: &str) -> Base {
        Base {
            commit: commit.to_owned(),
            merged: self
                .items
                .iter()
                .map(|(k, i)| (k.clone(), stamp(k, i, pepper)))
                .collect(),
            seen: self.seen.clone(),
            scopes: scopes.clone(),
        }
    }
}

/// Spouštěče uložení profilu do 30 s po sobě dají jedno uložení
/// (`browser/R12`): a save is due 30 s after the last trigger.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProfileSaves {
    waiting: BTreeMap<String, u64>,
}

pub const PROFILE_MERGE_SECS: u64 = 30;

impl ProfileSaves {
    pub const fn new() -> Self {
        Self {
            waiting: BTreeMap::new(),
        }
    }

    /// Takes a waiting save out of the queue to do it now (closing the
    /// project waits for no one).
    pub fn take(&mut self, profile_id: &str) -> bool {
        self.waiting.remove(profile_id).is_some()
    }

    /// The end of a browser, detaching or closing the project.
    pub fn trigger(&mut self, profile_id: &str, now: u64) {
        self.waiting.insert(profile_id.to_owned(), now);
    }

    /// Profiles to save now; each leaves the queue.
    pub fn due(&mut self, now: u64) -> Vec<String> {
        let due: Vec<String> = self
            .waiting
            .iter()
            .filter(|(_, at)| now >= *at + PROFILE_MERGE_SECS)
            .map(|(id, _)| id.clone())
            .collect();
        for id in &due {
            self.waiting.remove(id);
        }
        due
    }

    pub fn is_waiting(&self, profile_id: &str) -> bool {
        self.waiting.contains_key(profile_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn item(value: Value, at: u64, by: &str) -> Item {
        Item {
            value,
            updated_at: at,
            updated_by: by.into(),
            deleted: false,
        }
    }

    struct Computer {
        id: &'static str,
        values: BTreeMap<String, Value>,
        base: Option<Base>,
    }

    impl Computer {
        fn new(id: &'static str) -> Self {
            Self {
                id,
                values: BTreeMap::new(),
                base: None,
            }
        }

        /// One synchronization against `repo`, applying the result.
        fn sync(&mut self, repo: &mut Items, now: u64) -> Merged {
            let scopes: BTreeSet<String> = ["app".to_owned()].into();
            let merged = merge(
                self.base.as_ref(),
                repo,
                &Local {
                    values: &self.values,
                    scopes: &scopes,
                    owns: &|_| true,
                    informational: &|_| false,
                    pepper: "",
                    machine_id: self.id,
                    now,
                },
            );
            for key in &merged.apply {
                match merged.items.get(key).and_then(Item::current) {
                    Some(v) => self.values.insert(key.clone(), v.clone()),
                    None => self.values.remove(key),
                };
            }
            *repo = merged.items.clone();
            self.base = Some(merged.base("c", &scopes, ""));
            merged
        }
    }

    #[test]
    fn different_items_of_two_computers_are_both_kept() {
        let mut repo = Items::new();
        let (mut a, mut b) = (Computer::new("a"), Computer::new("b"));
        a.sync(&mut repo, 1);
        b.sync(&mut repo, 2);
        a.values.insert("setting/theme".into(), json!("dark"));
        b.values.insert("template/x".into(), json!({"name": "x"}));
        a.sync(&mut repo, 10);
        b.sync(&mut repo, 11);
        a.sync(&mut repo, 12);
        assert_eq!(a.values, b.values);
        assert_eq!(a.values.len(), 2);
    }

    #[test]
    fn the_newer_change_of_one_item_wins_and_is_reported() {
        let mut repo = Items::new();
        let (mut a, mut b) = (Computer::new("a"), Computer::new("b"));
        a.values.insert("setting/theme".into(), json!("light"));
        a.sync(&mut repo, 1);
        b.sync(&mut repo, 2);
        a.values.insert("setting/theme".into(), json!("dark"));
        b.values.insert("setting/theme".into(), json!("system"));
        a.sync(&mut repo, 10);
        let got = b.sync(&mut repo, 5);
        // b's change (at 5) is older than a's (at 10).
        assert_eq!(b.values["setting/theme"], json!("dark"));
        assert_eq!(
            got.overwritten,
            vec![Overwritten {
                key: "setting/theme".into(),
                by: "a".into(),
                value: Some(json!("system")),
            }]
        );
        assert!(a.sync(&mut repo, 20).overwritten.is_empty());
    }

    #[test]
    fn a_deleted_item_does_not_come_back_from_an_older_state() {
        let mut repo = Items::new();
        let (mut a, mut b) = (Computer::new("a"), Computer::new("b"));
        a.values.insert("template/x".into(), json!({"name": "x"}));
        a.sync(&mut repo, 1);
        b.sync(&mut repo, 2);
        assert!(b.values.contains_key("template/x"));
        a.values.remove("template/x");
        a.sync(&mut repo, 10);
        assert!(repo["template/x"].deleted, "a tombstone");
        // b has not changed anything since: the deletion reaches it.
        b.sync(&mut repo, 11);
        assert!(!b.values.contains_key("template/x"));
        a.sync(&mut repo, 12);
        assert!(!a.values.contains_key("template/x"));
        // After 90 days the tombstone goes.
        a.sync(&mut repo, 10 + TOMBSTONE_SECS + 1);
        assert!(!repo.contains_key("template/x"));
    }

    #[test]
    fn a_new_computer_takes_the_repository_for_items_it_has() {
        let mut repo = Items::new();
        repo.insert("setting/theme".into(), item(json!("dark"), 1, "a"));
        let mut b = Computer::new("b");
        b.values.insert("setting/theme".into(), json!("light"));
        b.values.insert("setting/language".into(), json!("cs"));
        let got = b.sync(&mut repo, 100);
        assert_eq!(b.values["setting/theme"], json!("dark"));
        assert_eq!(repo["setting/language"].updated_by, "b");
        assert!(got.overwritten.is_empty());
    }

    #[test]
    fn items_outside_own_scopes_pass_unchanged() {
        let mut repo = Items::new();
        repo.insert(
            "project/p1/domain/x".into(),
            item(json!({"domain": "x"}), 1, "a"),
        );
        let scopes: BTreeSet<String> = ["app".to_owned()].into();
        let values = BTreeMap::new();
        let got = merge(
            None,
            &repo,
            &Local {
                values: &values,
                scopes: &scopes,
                owns: &|_| true,
                informational: &|_| false,
                pepper: "",
                machine_id: "b",
                now: 9,
            },
        );
        assert_eq!(got.items, repo);
        assert!(got.apply.is_empty());
    }

    #[test]
    fn informational_items_are_never_applied_and_do_not_bounce() {
        let mut repo = Items::new();
        repo.insert("project/p/name".into(), item(json!("web"), 1, "a"));
        let scopes: BTreeSet<String> = ["project:p".to_owned()].into();
        let values: BTreeMap<String, Value> = [("project/p/name".into(), json!("site"))].into();
        let local = |base: Option<&Base>, repo: &Items, now| {
            merge(
                base,
                repo,
                &Local {
                    values: &values,
                    scopes: &scopes,
                    owns: &|_| true,
                    informational: &|k| k.ends_with("/name"),
                    pepper: "",
                    machine_id: "b",
                    now,
                },
            )
        };
        let first = local(None, &repo, 5);
        assert!(first.apply.is_empty());
        let base = first.base("c", &scopes, "");
        let second = local(Some(&base), &first.items, 6);
        assert_eq!(
            second.items, first.items,
            "no change while the folder stays"
        );
    }

    #[test]
    fn hashes_of_passwords_depend_on_the_pepper() {
        let v = json!("secret");
        assert_ne!(hash(Some(&v), "p1"), hash(Some(&v), "p2"));
        assert_eq!(scope("secret/p1/API"), "secrets:p1");
        assert_eq!(scope("project/p1/name"), "project:p1");
        assert_eq!(scope("profile/x"), "app");
        assert_eq!(
            file_path("profile/x").unwrap(),
            "shared/profiles/x.tar.zst.age"
        );
    }

    #[test]
    fn profile_saves_within_30_s_are_one() {
        let mut saves = ProfileSaves::default();
        saves.trigger("p", 100);
        saves.trigger("p", 120);
        assert!(saves.due(140).is_empty());
        assert_eq!(saves.due(150), vec!["p".to_owned()]);
        assert!(saves.due(500).is_empty());
    }
}
