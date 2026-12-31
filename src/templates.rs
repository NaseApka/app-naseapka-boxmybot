//! Templates of projects (spec features/templates/templates.md,
//! templates/R1, R2, R4, R5, R8, R9): checking a zip with its description
//! `boxmybot-template.yaml`, the list of added templates with their stored
//! versions and making a project from one. Only the window adds a template
//! or a new version; an agent cannot.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::project_fs::ProjectFs;

const ZIP_LIMIT: u64 = 50 * 1024 * 1024;
const FILE_LIMIT: u64 = 100 * 1024 * 1024;
const TOTAL_LIMIT: u64 = 1024 * 1024 * 1024;
/// Items of the tree shown before adding; the rest is a count.
pub const TREE_LIMIT: usize = 500;
/// The description of the template in the root of the zip (`templates/R9`).
pub const MANIFEST: &str = "boxmybot-template.yaml";
/// Instructions for the agent from the previous version (`templates/R9`).
pub const MIGRATION: &str = "boxmybot-migration.md";
/// Longest name of a template.
const NAME_LIMIT: usize = 60;
/// The signature of a version (`templates/R15`, §Podpis verze).
pub const SIGNATURE: &str = "boxmybot-signature.sig";
/// The namespace of the SSH signature.
pub const SIGNATURE_NAMESPACE: &str = "boxmybot-template";
/// The first line of the content digest.
pub const DIGEST_HEADER: &str = "boxmybot-template-content-v1";
/// A signature file larger than this is not read (an SSHSIG of Ed25519 has
/// a few hundred bytes).
const SIGNATURE_LIMIT: u64 = 64 * 1024;

/// The signed content digest (§Podpis verze): the header, then for every
/// file of the zip but the signature `<sha256>  <path>`, by the UTF-8 bytes of
/// the paths, every line ended by `\n`. `files` are paths with `/`, in NFC,
/// and the SHA-256 of their content.
pub fn content_digest(files: &BTreeMap<String, [u8; 32]>) -> String {
    let mut out = format!("{DIGEST_HEADER}\n");
    // BTreeMap<String, _> is ordered by the bytes of the UTF-8 paths.
    for (path, hash) in files {
        let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        out.push_str(&format!("{hex}  {path}\n"));
    }
    out
}

/// `public_key` of `boxmybot-template.yaml`: an OpenSSH key of type
/// Ed25519, as `ssh-ed25519 AAAA…` without the comment.
pub fn ed25519_key(text: &str) -> Option<String> {
    let mut key = ssh_key::PublicKey::from_openssh(text.trim()).ok()?;
    if key.algorithm() != ssh_key::Algorithm::Ed25519 {
        return None;
    }
    key.set_comment("");
    key.to_openssh().ok().map(|k| k.trim().to_owned())
}

/// The result of checking the signature of a version against the
/// remembered key of the template (`templates/R15`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignatureCheck {
    /// Signed by the remembered key (also with a new `public_key`, a change
    /// of the key).
    Author,
    /// No signature, unreadable, or valid for neither key.
    Unsigned,
    /// Valid only for the version's own `public_key`.
    OtherKey,
}

impl SignatureCheck {
    /// Only a version signed by the author is accepted without the user.
    pub fn needs_user(self) -> bool {
        self != Self::Author
    }

    /// The red warning of the window, `None` for [`Self::Author`].
    pub fn warning(self) -> Option<String> {
        match self {
            Self::Author => None,
            Self::Unsigned => Some(crate::i18n::tr("template-signature-unsigned-warning")),
            Self::OtherKey => Some(crate::i18n::tr("template-signature-other-key-warning")),
        }
    }

    /// The result as the window lists it.
    pub fn text(self) -> String {
        match self {
            Self::Author => crate::i18n::tr("template-signature-author"),
            Self::Unsigned => crate::i18n::tr("template-signature-unsigned"),
            Self::OtherKey => crate::i18n::tr("template-signature-other-key"),
        }
    }

    /// The key remembered after this version is accepted: its own
    /// `public_key`, except for a version without a signature.
    pub fn next_key(self, remembered: &str, own: &str) -> String {
        match self {
            Self::Unsigned => remembered.to_owned(),
            Self::Author | Self::OtherKey => own.to_owned(),
        }
    }
}

/// Checks the signature of a version against the key remembered after the
/// previous accepted version (§Podpis verze).
pub fn check_signature(preview: &Preview, remembered: &str) -> SignatureCheck {
    let Some(signature) = preview
        .signature
        .as_deref()
        .and_then(|s| ssh_key::SshSig::from_pem(s).ok())
    else {
        return SignatureCheck::Unsigned;
    };
    let valid = |key: &str| {
        ssh_key::PublicKey::from_openssh(key.trim()).is_ok_and(|k| {
            k.algorithm() == ssh_key::Algorithm::Ed25519
                && signature.hash_alg() == ssh_key::HashAlg::Sha512
                && k.verify(SIGNATURE_NAMESPACE, preview.digest.as_bytes(), &signature)
                    .is_ok()
        })
    };
    if !remembered.is_empty() && valid(remembered) {
        SignatureCheck::Author
    } else if valid(&preview.public_key) {
        SignatureCheck::OtherKey
    } else {
        SignatureCheck::Unsigned
    }
}

/// Item of the credential store with the link of a template
/// (`templates/R10`, `mcp/R18`).
pub fn link_item(template_id: &str) -> String {
    format!("template/{template_id}/link")
}

/// A version of a template: 1 to 4 numbers, compared part by part, a missing
/// part is 0 (`2.3` = `2.3.0`).
#[derive(Debug, Clone)]
pub struct Version {
    parts: Vec<u64>,
    text: String,
}

impl Version {
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let parts: Vec<u64> = text
            .split('.')
            .map(|p| {
                (!p.is_empty() && p.len() <= 18 && p.bytes().all(|b| b.is_ascii_digit()))
                    .then(|| p.parse().ok())
                    .flatten()
            })
            .collect::<Option<_>>()?;
        if parts.is_empty() || parts.len() > 4 {
            return None;
        }
        Some(Self {
            parts,
            text: text.to_owned(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    fn padded(&self) -> [u64; 4] {
        let mut out = [0; 4];
        out[..self.parts.len()].copy_from_slice(&self.parts);
        out
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.padded() == other.padded()
    }
}

impl Eq for Version {}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.padded().cmp(&other.padded())
    }
}

impl Serialize for Version {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.text)
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        Version::parse(&text).ok_or_else(|| serde::de::Error::custom("invalid version"))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

/// An UUID `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, in lowercase.
pub fn uuid(text: &str) -> Option<String> {
    let text = text.trim();
    let groups: Vec<&str> = text.split('-').collect();
    let lengths = [8, 4, 4, 4, 12];
    let fits = groups.len() == 5
        && groups
            .iter()
            .zip(lengths)
            .all(|(g, n)| g.len() == n && g.bytes().all(|b| b.is_ascii_hexdigit()));
    fits.then(|| text.to_ascii_lowercase())
}

/// What `boxmybot-template.yaml` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: Version,
    /// `ssh-ed25519 AAAA…`, without the comment (`templates/R15`).
    pub public_key: String,
}

/// Reads `boxmybot-template.yaml`; the reason says which field is wrong.
pub fn manifest(bytes: &[u8]) -> Result<Manifest, String> {
    use unicode_normalization::UnicodeNormalization;
    let bad = || crate::i18n::tr("template-manifest-bad");
    let text = std::str::from_utf8(bytes).map_err(|_| bad())?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let value: serde_yaml_ng::Value = serde_yaml_ng::from_str(text).map_err(|_| bad())?;
    let field = |name: &str| value.get(name);
    let id = field("id")
        .and_then(serde_yaml_ng::Value::as_str)
        .and_then(uuid)
        .ok_or_else(|| crate::i18n::tr("template-manifest-id"))?;
    let name = field("name")
        .and_then(serde_yaml_ng::Value::as_str)
        .map(|n| n.nfc().collect::<String>().trim().to_owned())
        .filter(|n| !n.is_empty() && n.chars().count() <= NAME_LIMIT)
        .ok_or_else(|| crate::i18n::tr("template-manifest-name"))?;
    let version = match field("version") {
        Some(serde_yaml_ng::Value::String(s)) => Version::parse(s),
        Some(serde_yaml_ng::Value::Number(n)) if n.is_u64() => Version::parse(&n.to_string()),
        _ => None,
    }
    .ok_or_else(|| crate::i18n::tr("template-manifest-version"))?;
    let public_key = field("public_key")
        .and_then(serde_yaml_ng::Value::as_str)
        .and_then(ed25519_key)
        .ok_or_else(|| crate::i18n::tr("template-manifest-key"))?;
    Ok(Manifest {
        id,
        name,
        version,
        public_key,
    })
}

/// One file or folder of the zip, as the window lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeItem {
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
}

/// What the window shows before adding (`templates/R2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preview {
    pub name: String,
    pub template_id: String,
    pub version: Version,
    /// `boxmybot-migration.md`, if the zip has one.
    pub migration: Option<String>,
    /// The first [`TREE_LIMIT`] items, without the description files.
    pub tree: Vec<TreeItem>,
    /// Items beyond the limit.
    pub more: usize,
    /// Files protected by `projects/R16`; made only when the user confirms.
    pub protected: Vec<String>,
    pub files: usize,
    pub bytes: u64,
    /// `public_key` of the version (`templates/R15`).
    pub public_key: String,
    /// The content digest the signature is over (§Podpis verze).
    pub digest: String,
    /// `boxmybot-signature.sig`, if the zip has one.
    pub signature: Option<String>,
}

/// A path inside the zip as parts; `..`, absolute paths and odd parts are
/// refused.
fn parts(name: &str) -> Result<Vec<String>, String> {
    if name.starts_with('/') || name.starts_with('\\') || name.contains(':') {
        return Err(crate::i18n::tr_args(
            "template-outside",
            &[("name", name.to_owned().into())],
        ));
    }
    let mut out = Vec::new();
    for part in name.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                return Err(crate::i18n::tr_args(
                    "template-outside",
                    &[("name", name.to_owned().into())],
                ));
            }
            p => out.push(p.to_owned()),
        }
    }
    Ok(out)
}

/// The files the app reads and never copies to the project.
fn is_description(parts: &[String]) -> bool {
    parts.len() == 1 && (parts[0] == MANIFEST || parts[0] == MIGRATION || parts[0] == SIGNATURE)
}

fn open_zip(path: &Path) -> Result<zip::ZipArchive<std::fs::File>, String> {
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > ZIP_LIMIT {
        return Err(crate::i18n::tr("template-too-big"));
    }
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    zip::ZipArchive::new(file).map_err(|_| crate::i18n::tr("template-bad-zip"))
}

/// Checks a zip and reads what the window shows (`templates/R2`, `templates/R9`).
pub fn inspect(path: &Path) -> Result<Preview, String> {
    let mut zip = open_zip(path)?;
    let mut protected = Vec::new();
    let mut items = Vec::new();
    let (mut files, mut total) = (0usize, 0u64);
    let (mut described, mut migration, mut signature) = (None, None, None);
    let mut hashes = BTreeMap::new();
    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|_| crate::i18n::tr("template-bad-zip"))?;
        let name = entry
            .name()
            .map_err(|_| crate::i18n::tr("template-bad-zip"))?
            .to_string();
        let p = parts(&name)?;
        if entry.is_symlink() {
            return Err(crate::i18n::tr_args(
                "template-link",
                &[("name", name.clone().into())],
            ));
        }
        if entry.size() > FILE_LIMIT {
            return Err(crate::i18n::tr_args(
                "template-file-too-big",
                &[("name", name.clone().into())],
            ));
        }
        total += entry.size();
        if total > TOTAL_LIMIT {
            return Err(crate::i18n::tr("template-unpacked-too-big"));
        }
        if p.iter().any(|c| c.eq_ignore_ascii_case(".git")) {
            return Err(crate::i18n::tr("template-git"));
        }
        if p.is_empty() {
            continue;
        }
        if entry.is_file() && p.len() == 1 && p[0] == SIGNATURE {
            if entry.size() <= SIGNATURE_LIMIT {
                let mut bytes = Vec::new();
                entry
                    .read_to_end(&mut bytes)
                    .map_err(|_| crate::i18n::tr("template-bad-zip"))?;
                signature = Some(String::from_utf8_lossy(&bytes).into_owned());
            }
            continue;
        }
        if entry.is_file() {
            use sha2::Digest;
            use unicode_normalization::UnicodeNormalization;
            let mut bytes = Vec::new();
            entry
                .read_to_end(&mut bytes)
                .map_err(|_| crate::i18n::tr("template-bad-zip"))?;
            let path: String = p.join("/").nfc().collect();
            hashes.insert(path, sha2::Sha256::digest(&bytes).into());
            if is_description(&p) {
                if p[0] == MANIFEST {
                    described = Some(bytes);
                } else {
                    migration = Some(String::from_utf8_lossy(&bytes).into_owned());
                }
                continue;
            }
        }
        if entry.is_file() {
            files += 1;
            if crate::protected::by_name(&p) {
                protected.push(p.join("/"));
            }
        }
        items.push(TreeItem {
            path: p.join("/"),
            is_dir: !entry.is_file(),
            size: entry.size(),
        });
    }
    let described = manifest(&described.ok_or_else(|| crate::i18n::tr("template-no-manifest"))?)?;
    if files == 0 {
        return Err(crate::i18n::tr("template-empty"));
    }
    items.sort_by(|a, b| a.path.cmp(&b.path));
    let more = items.len().saturating_sub(TREE_LIMIT);
    items.truncate(TREE_LIMIT);
    Ok(Preview {
        template_id: described.id,
        name: described.name,
        version: described.version,
        migration,
        tree: items,
        more,
        protected,
        files,
        bytes: total,
        public_key: described.public_key,
        digest: content_digest(&hashes),
        signature,
    })
}

/// The files of a zip for the project (without the description files), by
/// path.
pub fn contents(path: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut zip = open_zip(path)?;
    let mut out = BTreeMap::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let p = parts(&entry.name().map_err(|e| e.to_string())?)?;
        if p.is_empty() || !entry.is_file() || is_description(&p) || entry.is_symlink() {
            continue;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        out.insert(p.join("/"), bytes);
    }
    Ok(out)
}

/// Where a template comes from (`templates/R10`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    #[default]
    File,
    Url,
}

impl Source {
    pub fn id(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Url => "url",
        }
    }
}

/// The result of the last check of a link (`templates/R14`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceState {
    #[default]
    Ok,
    InvalidLink,
    /// The list of the link has another `id` than the template.
    OtherTemplate,
    /// No link is stored (restored without the backup of passwords); no
    /// check runs until the user pastes it.
    NoLink,
    /// A version of the source did not match its record or was no zip;
    /// `bad_version` and `bad_reason` tell which and why.
    BadVersion,
    Unavailable,
}

fn is_ok(state: &SourceState) -> bool {
    *state == SourceState::Ok
}

/// `ProjectTemplate` in `templates.yaml` (spec entities.md). Never the link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectTemplate {
    pub template_id: String,
    pub name: String,
    /// The last accepted version; empty for a template added by an older
    /// app without `boxmybot-template.yaml`.
    #[serde(default)]
    pub version: String,
    /// The remembered key of the author (`templates/R15`): the `public_key`
    /// of the version the template was added with, changed by a version
    /// signed with it or accepted with another key.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub public_key: String,
    #[serde(default)]
    pub source: Source,
    pub size: u64,
    /// Unix seconds.
    pub added_at: u64,
    #[serde(default)]
    pub protected_paths_confirmed: Vec<String>,
    #[serde(default, skip_serializing_if = "is_ok")]
    pub source_state: SourceState,
    /// [`SourceState::BadVersion`]: the version and the reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bad_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bad_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<u64>,
    /// The host of the link, the only part of it the window shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
}

impl ProjectTemplate {
    /// What the detail of a project and the list say about the source of
    /// a template from a link (`templates/R14`); `None` when it is fine.
    pub fn source_problem(&self) -> Option<String> {
        use crate::i18n::{tr, tr_args};
        if self.source != Source::Url {
            return None;
        }
        Some(match self.source_state {
            SourceState::Ok => return None,
            SourceState::InvalidLink => tr("template-link-invalid"),
            SourceState::OtherTemplate => tr_args(
                "template-link-other",
                &[("name", self.name.as_str().into())],
            ),
            SourceState::NoLink => tr("templates-link-missing"),
            SourceState::BadVersion => crate::template_source::SourceError::BadVersion {
                version: self.bad_version.clone().unwrap_or_default(),
                reason: self.bad_reason.clone().unwrap_or_default(),
            }
            .text(),
            SourceState::Unavailable => tr("template-source-unavailable"),
        })
    }

    /// The window offers Vložit nový odkaz.
    pub fn wants_link(&self) -> bool {
        matches!(
            self.source_state,
            SourceState::InvalidLink | SourceState::OtherTemplate | SourceState::NoLink
        )
    }

    pub fn latest(&self) -> Option<Version> {
        Version::parse(&self.version)
    }

    /// The item of the shared settings (`templates/R4`, `backup/R7`):
    /// everything but the link and the state of this computer's checks.
    pub fn backup_value(&self, sha256: &str) -> serde_json::Value {
        serde_json::json!({
            "name": self.name,
            "version": self.version,
            "public_key": self.public_key,
            "source": self.source,
            "host": self.host,
            "size": self.size,
            "added_at": self.added_at,
            "protected_paths_confirmed": self.protected_paths_confirmed,
            "sha256": sha256,
        })
    }

    /// The entry back from the item of the shared settings.
    pub fn from_backup(template_id: &str, value: &serde_json::Value, size: u64) -> Self {
        Self {
            template_id: template_id.to_owned(),
            name: value["name"].as_str().unwrap_or(template_id).to_owned(),
            version: value["version"].as_str().unwrap_or_default().to_owned(),
            public_key: value["public_key"].as_str().unwrap_or_default().to_owned(),
            source: serde_json::from_value(value["source"].clone()).unwrap_or_default(),
            size: value["size"].as_u64().unwrap_or(size),
            added_at: value["added_at"].as_u64().unwrap_or_default(),
            protected_paths_confirmed: serde_json::from_value(
                value["protected_paths_confirmed"].clone(),
            )
            .unwrap_or_default(),
            source_state: SourceState::Ok,
            bad_version: None,
            bad_reason: None,
            checked_at: None,
            host: value["host"].as_str().map(str::to_owned),
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TemplatesFile {
    #[serde(default)]
    templates: Vec<ProjectTemplate>,
}

/// What a chosen zip is to the list (`templates/R2`, `templates/R5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Incoming {
    New,
    /// A higher version of a template from a file.
    NewVersion(Box<ProjectTemplate>),
    /// The same template, refused with the reason.
    Refused(String),
}

/// Templates in the data of the app.
pub struct Templates {
    pub dir: PathBuf,
}

impl Templates {
    fn list_path(&self) -> PathBuf {
        self.dir.join("templates.yaml")
    }

    /// Versions of one template (`templates/<template_id>/`).
    pub fn versions_dir(&self, template_id: &str) -> PathBuf {
        self.dir.join("templates").join(template_id)
    }

    /// `templates/<template_id>/<version>.zip` (§Uložené verze).
    pub fn zip_path(&self, template_id: &str, version: &str) -> PathBuf {
        self.versions_dir(template_id)
            .join(format!("{version}.zip"))
    }

    /// The stored zip of a version, `2.3` also as `2.3.0`.
    pub fn version_zip(&self, template_id: &str, version: &Version) -> Option<PathBuf> {
        let exact = self.zip_path(template_id, version.as_str());
        if exact.is_file() {
            return Some(exact);
        }
        self.stored(template_id)
            .into_iter()
            .find(|(v, _)| v == version)
            .map(|(_, p)| p)
    }

    fn stored(&self, template_id: &str) -> Vec<(Version, PathBuf)> {
        let Ok(entries) = std::fs::read_dir(self.versions_dir(template_id)) else {
            return Vec::new();
        };
        let mut out: Vec<(Version, PathBuf)> = entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let version = Version::parse(name.strip_suffix(".zip")?)?;
                Some((version, e.path()))
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Versions stored on this computer, lowest first.
    pub fn stored_versions(&self, template_id: &str) -> Vec<Version> {
        self.stored(template_id)
            .into_iter()
            .map(|(v, _)| v)
            .collect()
    }

    /// The zip of the last accepted version.
    pub fn latest_zip(&self, template: &ProjectTemplate) -> Option<PathBuf> {
        self.version_zip(&template.template_id, &template.latest()?)
    }

    pub fn list(&self) -> Result<Vec<ProjectTemplate>, String> {
        if !self.list_path().exists() {
            return Ok(Vec::new());
        }
        let file: TemplatesFile = crate::store::read_yaml(&self.list_path())?;
        // An entry without a valid id or version (a test build's data) is
        // left out.
        Ok(file
            .templates
            .into_iter()
            .filter(|t| t.latest().is_some() && uuid(&t.template_id).is_some())
            .collect())
    }

    pub fn get(&self, template_id: &str) -> Option<ProjectTemplate> {
        self.list()
            .ok()?
            .into_iter()
            .find(|t| t.template_id == template_id)
    }

    fn save(&self, mut templates: Vec<ProjectTemplate>) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        templates.sort_by(|a, b| {
            (a.name.to_lowercase(), &a.template_id).cmp(&(b.name.to_lowercase(), &b.template_id))
        });
        crate::store::write_yaml(&self.list_path(), &TemplatesFile { templates })
    }

    /// Changes one entry of the list.
    pub fn update(
        &self,
        template_id: &str,
        change: impl FnOnce(&mut ProjectTemplate),
    ) -> Result<(), String> {
        let mut list = self.list()?;
        if let Some(t) = list.iter_mut().find(|t| t.template_id == template_id) {
            change(t);
            self.save(list)?;
        }
        Ok(())
    }

    /// By `template_id` or by the name, case aside; a name of more templates
    /// is an error with their ids (`templates/R1`).
    pub fn find(&self, key: &str) -> Result<ProjectTemplate, String> {
        let key = key.trim();
        let list = self.list()?;
        let lower = key.to_ascii_lowercase();
        if let Some(t) = list.iter().find(|t| t.template_id == lower) {
            return Ok(t.clone());
        }
        let named: Vec<&ProjectTemplate> = list
            .iter()
            .filter(|t| t.name.to_lowercase() == key.to_lowercase())
            .collect();
        match named.as_slice() {
            [one] => Ok((*one).clone()),
            [] => Err(format!(
                "unknown template \"{key}\"; list_templates lists them"
            )),
            more => Err(format!(
                "more templates are named \"{key}\"; pass one template_id: {}",
                more.iter()
                    .map(|t| t.template_id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        }
    }

    /// What adding this zip would do.
    pub fn incoming(&self, preview: &Preview) -> Incoming {
        let Some(old) = self.get(&preview.template_id) else {
            return Incoming::New;
        };
        match self.check_new_version(&old, preview) {
            Ok(()) => Incoming::NewVersion(Box::new(old)),
            Err(reason) => Incoming::Refused(reason),
        }
    }

    fn check_new_version(&self, old: &ProjectTemplate, preview: &Preview) -> Result<(), String> {
        if old.template_id != preview.template_id {
            return Err(crate::i18n::tr("template-other"));
        }
        if old.source == Source::Url {
            return Err(crate::i18n::tr_args(
                "template-already-added",
                &[("name", old.name.as_str().into())],
            ));
        }
        if let Some(latest) = old.latest()
            && preview.version <= latest
        {
            return Err(crate::i18n::tr_args(
                "template-not-newer",
                &[
                    ("new", preview.version.to_string().into()),
                    ("old", latest.to_string().into()),
                ],
            ));
        }
        Ok(())
    }

    /// Stores the zip of a version through a temporary file, so that a broken
    /// copy never replaces one.
    pub fn store_version(
        &self,
        template_id: &str,
        version: &Version,
        bytes: &[u8],
    ) -> Result<PathBuf, String> {
        let target = self.zip_path(template_id, version.as_str());
        std::fs::create_dir_all(self.versions_dir(template_id)).map_err(|e| e.to_string())?;
        let part = target.with_extension("zip.part");
        std::fs::write(&part, bytes).map_err(|e| e.to_string())?;
        std::fs::rename(&part, &target).map_err(|e| e.to_string())?;
        Ok(target)
    }

    /// A zip from a file, after the user's decision in the window: a new
    /// template, or a new version of one with the same `id` (`templates/R2`,
    /// `templates/R5`). Anything else leaves the list as it was.
    /// A new version is checked against the remembered key; one without
    /// the author's signature only with `accept_anyway`, Přesto přijmout
    /// after the warning (`templates/R15`).
    pub fn accept_file(
        &self,
        zip: &Path,
        confirmed_protected: Vec<String>,
        accept_anyway: bool,
        now: u64,
    ) -> Result<ProjectTemplate, String> {
        let preview = inspect(zip)?;
        let old = self.get(&preview.template_id);
        let public_key = match &old {
            // The first version is not checked; its key is remembered.
            None => preview.public_key.clone(),
            Some(old) => {
                self.check_new_version(old, &preview)?;
                let check = check_signature(&preview, &old.public_key);
                if check.needs_user() && !accept_anyway {
                    return Err(check.warning().unwrap_or_default());
                }
                check.next_key(&old.public_key, &preview.public_key)
            }
        };
        let bytes = std::fs::read(zip).map_err(|e| e.to_string())?;
        self.store_version(&preview.template_id, &preview.version, &bytes)?;
        let entry = ProjectTemplate {
            template_id: preview.template_id.clone(),
            name: preview.name.clone(),
            version: preview.version.to_string(),
            public_key,
            source: Source::File,
            size: bytes.len() as u64,
            added_at: old.as_ref().map_or(now, |o| o.added_at),
            protected_paths_confirmed: confirmed_protected
                .into_iter()
                .filter(|p| preview.protected.contains(p))
                .collect(),
            source_state: SourceState::Ok,
            bad_version: None,
            bad_reason: None,
            checked_at: None,
            host: None,
        };
        self.put(entry.clone())?;
        Ok(entry)
    }

    /// A new version of a given template from a file (Nahrát novou verzi):
    /// another `id` is refused (`templates/R5`).
    pub fn new_version(
        &self,
        template_id: &str,
        zip: &Path,
        confirmed_protected: Vec<String>,
        accept_anyway: bool,
        now: u64,
    ) -> Result<ProjectTemplate, String> {
        let preview = inspect(zip)?;
        if preview.template_id != template_id {
            return Err(crate::i18n::tr("template-other"));
        }
        self.accept_file(zip, confirmed_protected, accept_anyway, now)
    }

    /// Writes an entry, replacing the one with its id.
    pub fn put(&self, entry: ProjectTemplate) -> Result<(), String> {
        let mut list = self.list()?;
        list.retain(|t| t.template_id != entry.template_id);
        list.push(entry);
        self.save(list)
    }

    /// A template from the settings backup (`templates/R4`): the zip of its
    /// last version.
    pub fn restore(&self, template: ProjectTemplate, zip: &[u8]) -> Result<(), String> {
        let v = template
            .latest()
            .ok_or("the template has no valid version")?;
        self.store_version(&template.template_id, &v, zip)?;
        self.put(template)
    }

    /// Removes from the list with all its zips; projects stay
    /// (`templates/R8`). The link goes from the credential store too.
    pub fn remove(
        &self,
        template_id: &str,
        vault: Option<&dyn crate::vault::Vault>,
    ) -> Result<(), String> {
        let mut list = self.list()?;
        list.retain(|t| t.template_id != template_id);
        self.save(list)?;
        if !template_id.is_empty() && !template_id.contains(['/', '\\', '.']) {
            let _ = std::fs::remove_dir_all(self.versions_dir(template_id));
        }
        if let Some(vault) = vault {
            vault.delete(&link_item(template_id))?;
        }
        Ok(())
    }

    /// Deletes zips no project needs (§Uložené verze): kept is the last
    /// accepted version and, for each template, the versions in `needed`.
    pub fn clean(&self, needed: &BTreeMap<String, BTreeSet<String>>) -> Result<usize, String> {
        let mut removed = 0;
        let list = self.list()?;
        for t in &list {
            let latest = t.latest();
            let wanted: Vec<Version> = needed
                .get(&t.template_id)
                .into_iter()
                .flatten()
                .filter_map(|v| Version::parse(v))
                .chain(latest)
                .collect();
            for (version, path) in self.stored(&t.template_id) {
                if !wanted.contains(&version) && std::fs::remove_file(&path).is_ok() {
                    removed += 1;
                }
            }
        }
        // Folders of templates no longer in the list.
        if let Ok(entries) = std::fs::read_dir(self.dir.join("templates")) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if entry.path().is_dir()
                    && uuid(&name).is_some()
                    && !list.iter().any(|t| t.template_id == name)
                    && std::fs::remove_dir_all(entry.path()).is_ok()
                {
                    removed += 1;
                }
            }
        }
        Ok(removed)
    }

    /// Unpacks the last version into an empty new project folder, the same
    /// structure, without the description files. Protected files only when
    /// the user confirmed them (`templates/R1`, `templates/R2`).
    pub fn unpack(&self, key: &str, project: &ProjectFs) -> Result<ProjectTemplate, String> {
        let t = self.find(key)?;
        let path = self
            .latest_zip(&t)
            .ok_or_else(|| format!("the zip of template {} is missing", t.template_id))?;
        inspect(&path)?;
        let file = std::fs::File::open(&path).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
            let p = parts(&entry.name().map_err(|e| e.to_string())?)?;
            if p.is_empty() || is_description(&p) {
                continue;
            }
            let inner = p.join("/");
            if !entry.is_file() {
                if !crate::protected::by_name(&p) {
                    make_dirs(project, &inner)?;
                }
                continue;
            }
            let protected = crate::protected::by_name(&p);
            if protected && !t.protected_paths_confirmed.contains(&inner) {
                continue;
            }
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            if protected {
                write_protected(project.root(), &inner, &bytes)?;
            } else {
                write_with_dirs(project, &inner, &bytes)?;
            }
        }
        Ok(t)
    }
}

/// Writes a protected file the user confirmed; the layer of files refuses
/// them to agents (`projects/R16`).
pub fn write_protected(folder: &Path, path: &str, bytes: &[u8]) -> Result<(), String> {
    let p = parts(path)?;
    if p.is_empty() || p.iter().any(|c| c.eq_ignore_ascii_case(".git")) {
        return Err(format!("{path} is not a path inside the project"));
    }
    let target = p.iter().fold(folder.to_owned(), |f, c| f.join(c));
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&target, bytes).map_err(|e| e.to_string())
}

fn make_dirs(project: &ProjectFs, path: &str) -> Result<(), String> {
    let mut built = String::new();
    for folder in path.split('/') {
        if !built.is_empty() {
            built.push('/');
        }
        built.push_str(folder);
        if project.metadata(&built, false).is_err() {
            project.create_dir(&built).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn write_with_dirs(project: &ProjectFs, path: &str, bytes: &[u8]) -> Result<(), String> {
    if let Some((folders, _)) = path.rsplit_once('/') {
        make_dirs(project, folders)?;
    }
    project.write(path, bytes).map_err(|e| e.to_string())
}

/// Zips for tests: `files` with a description of `id`, `name`, `version`.
#[cfg(test)]
pub mod testing {
    use std::io::Write;
    use std::path::{Path, PathBuf};

    pub const ID: &str = "b5c29f0e-a192-4e75-a416-8d7685c06619";

    pub fn raw_zip(path: &Path, files: &[(&str, &str)]) -> PathBuf {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        for (name, text) in files {
            zip.start_file(*name, options).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        path.to_owned()
    }

    /// The key of the author in the tests; other seeds are other keys.
    pub const AUTHOR: u8 = 1;

    /// An Ed25519 key made from `seed`.
    pub fn key(seed: u8) -> ssh_key::PrivateKey {
        ssh_key::PrivateKey::from(ssh_key::private::Ed25519Keypair::from_seed(&[seed; 32]))
    }

    /// `ssh-ed25519 AAAA…` of the key made from `seed`.
    pub fn public(seed: u8) -> String {
        key(seed).public_key().to_openssh().unwrap()
    }

    /// `boxmybot-signature.sig` of `files` (with the description) by the key
    /// of `seed` (§Podpis verze).
    pub fn signature(files: &[(&str, &str)], seed: u8) -> String {
        use sha2::Digest;
        let hashes = files
            .iter()
            .map(|(p, t)| ((*p).to_owned(), sha2::Sha256::digest(t.as_bytes()).into()))
            .collect();
        let digest = super::content_digest(&hashes);
        ssh_key::SshSig::sign(
            &key(seed),
            super::SIGNATURE_NAMESPACE,
            ssh_key::HashAlg::Sha512,
            digest.as_bytes(),
        )
        .unwrap()
        .to_pem(ssh_key::LineEnding::LF)
        .unwrap()
    }

    pub fn described(id: &str, name: &str, version: &str) -> String {
        described_with(id, name, version, &public(AUTHOR))
    }

    pub fn described_with(id: &str, name: &str, version: &str, public_key: &str) -> String {
        format!(
            "id: {id}\nname: {name}\nversion: \"{version}\"\npublic_key: {public_key} autor@example.cz\n"
        )
    }

    /// A version with the author's key, signed by it.
    pub fn template_zip(dir: &Path, id: &str, version: &str, files: &[(&str, &str)]) -> PathBuf {
        template_zip_with(dir, id, version, files, AUTHOR, Some(AUTHOR))
    }

    /// A version with `public_key` of the key `own`, signed by the key
    /// `signer`, or without a signature.
    pub fn template_zip_with(
        dir: &Path,
        id: &str,
        version: &str,
        files: &[(&str, &str)],
        own: u8,
        signer: Option<u8>,
    ) -> PathBuf {
        let manifest = described_with(id, "Web", version, &public(own));
        let mut all = vec![(super::MANIFEST, manifest.as_str())];
        all.extend_from_slice(files);
        let signed = signer.map(|seed| signature(&all, seed));
        if let Some(sig) = &signed {
            all.push((super::SIGNATURE, sig.as_str()));
        }
        let name = format!("{id}-{version}-{own}-{signer:?}.zip");
        raw_zip(&dir.join(name), &all)
    }
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;

    fn make_zip(dir: &Path, name: &str, files: &[(&str, &str)]) -> PathBuf {
        let manifest = described(ID, "Web", "1.0");
        let mut all = vec![(MANIFEST, manifest.as_str())];
        all.extend_from_slice(files);
        raw_zip(&dir.join(name), &all)
    }

    #[test]
    fn versions_compare_by_number_and_missing_part_is_zero() {
        let v = |s| Version::parse(s).unwrap();
        assert_eq!(v("2.3"), v("2.3.0"));
        assert!(v("2.10") > v("2.9"));
        assert!(v("3") > v("2.99.99.99"));
        for wrong in ["", "1.", ".1", "1.2.3.4.5", "v1", "1.-2", "1,2", "1 .2"] {
            assert!(Version::parse(wrong).is_none(), "{wrong}");
        }
        assert_eq!(v(" 1.2 ").to_string(), "1.2");
    }

    #[test]
    fn manifest_needs_an_uuid_a_name_and_a_version() {
        // Criterion 2 (templates/R9).
        crate::i18n::apply(Some("cs"));
        let m = manifest(described(&ID.to_uppercase(), " Web ", "1.0").as_bytes()).unwrap();
        assert_eq!((m.id.as_str(), m.name.as_str()), (ID, "Web"));
        // The comment of the key is left out.
        assert_eq!(m.public_key, public(AUTHOR));
        assert!(!m.public_key.contains("autor@"));
        let key = public(AUTHOR);
        let m = manifest(format!("id: {ID}\nname: X\nversion: 2\npublic_key: {key}\n").as_bytes())
            .unwrap();
        assert_eq!(m.version.to_string(), "2");
        // Criterion 17 (templates/R15): without public_key, with a broken
        // one or a key of another type the zip is refused with the reason.
        let rsa = "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAAAgQC7vbqajDhA1o8wSbq0e6EmHXbs7yP3/GXDu4yvsYgSh9mzL+0LQNkXNdSMEi2kYHBMNx3wbN7DB2HZt2V5d0EivJCJo0bTcFsbRb5tmk0nT7wRwgj3CDaiJuO8XjWX0iSLbcBsYTWjIhUnlXWoZ9QTGpyDsm2nOWaDP9prkb9a3w==";
        for text in [
            format!("id: {ID}\nname: Web\nversion: \"1\"\n"),
            described_with(ID, "Web", "1", "ssh-ed25519 nesmysl"),
            described_with(ID, "Web", "1", ""),
            described_with(ID, "Web", "1", rsa),
        ] {
            let e = manifest(text.as_bytes()).unwrap_err();
            assert!(e.contains("public_key"), "{text}: {e}");
        }
        for (text, says) in [
            (described("abc", "Web", "1"), "id"),
            (described(ID, "", "1"), "name"),
            (described(ID, &"x".repeat(61), "1"), "name"),
            (described(ID, "Web", "1.x"), "version"),
            (
                format!("id: {ID}\nname: Web\npublic_key: {key}\n"),
                "version",
            ),
            // A version with a dot without quotes is a decimal number in
            // YAML: refused with the advice to quote it.
            (
                format!("id: {ID}\nname: Web\nversion: 1.10\npublic_key: {key}\n"),
                "uvozovkách",
            ),
            ("- nesmysl".to_owned(), "id"),
        ] {
            let e = manifest(text.as_bytes()).unwrap_err();
            assert!(e.contains(says), "{text}: {e}");
        }
        assert!(manifest(b"id: [").unwrap_err().contains("YAML"));
    }

    /// The example of the user documentation can be added as it is
    /// (`documentation/R10`).
    #[test]
    fn example_in_the_documentation_is_a_valid_template() {
        let doc = include_str!("../doc/boxmybot/cs/project-templates.md");
        let block = |heading: &str| {
            let start = doc.find(heading).unwrap() + heading.len();
            let body = &doc[start..];
            let body = &body[body.find("```").unwrap()..];
            let body = &body[body.find('\n').unwrap() + 1..];
            body[..body.find("```").unwrap()].to_owned()
        };
        let files = [
            // The example shortens the key; a real one is put in its place.
            (
                MANIFEST,
                block("`boxmybot-template.yaml`:\n")
                    .lines()
                    .map(|l| {
                        if l.starts_with("public_key:") {
                            format!("public_key: {}", public(AUTHOR))
                        } else {
                            l.to_owned()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            ("AGENTS.md", block("`AGENTS.md`:\n")),
            ("app.py", block("`app.py`:\n")),
            ("requirements.txt", block("`requirements.txt`:\n")),
        ];
        let dir = tempfile::tempdir().unwrap();
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let zip = raw_zip(&dir.path().join("x.zip"), &files);
        let preview = inspect(&zip).unwrap();
        assert_eq!(preview.name, "Web v Pythonu");
        assert_eq!(preview.version.to_string(), "1.0");
        assert_eq!(preview.template_id, ID);
        assert_eq!(preview.files, 3);
    }

    /// The zips for manual testing (scripts/make_template_fixtures.py) are
    /// up to date and the app sees them as their names say.
    #[test]
    fn fixture_zips_are_valid_or_refused_as_named() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/templates");
        let fresh = tempfile::tempdir().unwrap();
        let made = std::process::Command::new("python3")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/make_template_fixtures.py"))
            .arg(fresh.path())
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&fixtures).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            assert_eq!(
                std::fs::read(&path).unwrap(),
                std::fs::read(fresh.path().join(&name)).unwrap(),
                "{name} is out of date: make template-fixtures"
            );
            let result = inspect(&path);
            if name.starts_with("valid-") {
                assert!(result.is_ok(), "{name}: {result:?}");
            } else {
                assert!(result.is_err(), "{name}");
            }
            names.push(name);
        }
        assert_eq!(names.len(), 13, "{names:?}");
    }

    /// The script of the documentation (in scripts/make_template_fixtures.py
    /// with ssh-keygen) makes the same content digest as the app: its
    /// signatures are valid; changes after signing and other keys are told
    /// apart (criteria 15, 16, templates/R15).
    #[test]
    fn signatures_of_the_documented_script_are_checked() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/templates");
        let at = |name: &str| inspect(&fixtures.join(name)).unwrap();
        let first = at("valid-web-v-pythonu.zip");
        let key = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/template-fixture-keys/author.pub"),
        )
        .unwrap();
        assert_eq!(first.public_key, ed25519_key(&key).unwrap());
        assert!(first.signature.is_some());
        let remembered = &first.public_key;
        for (name, expected) in [
            ("valid-web-v-pythonu.zip", SignatureCheck::Author),
            ("valid-web-v-pythonu-1.1.zip", SignatureCheck::Author),
            (
                "valid-web-v-pythonu-1.1-new-key.zip",
                SignatureCheck::Author,
            ),
            (
                "valid-web-v-pythonu-1.1-unsigned.zip",
                SignatureCheck::Unsigned,
            ),
            (
                "valid-web-v-pythonu-1.1-changed-after-signing.zip",
                SignatureCheck::Unsigned,
            ),
            (
                "valid-web-v-pythonu-1.1-other-key.zip",
                SignatureCheck::OtherKey,
            ),
        ] {
            assert_eq!(check_signature(&at(name), remembered), expected, "{name}");
        }
        // The signature is not part of the tree nor of the project.
        let p = at("valid-web-v-pythonu-1.1.zip");
        assert!(p.tree.iter().all(|i| i.path != SIGNATURE));
        assert!(
            !contents(&fixtures.join("valid-web-v-pythonu-1.1.zip"))
                .unwrap()
                .contains_key(SIGNATURE)
        );
        crate::i18n::apply(Some("cs"));
        assert!(
            inspect(&fixtures.join("invalid-no-public-key.zip"))
                .unwrap_err()
                .contains("public_key")
        );
    }

    /// The digest: sorted by bytes, NFC paths, the signature left out, every
    /// line ended by a line feed (§Podpis verze).
    #[test]
    fn content_digest_is_as_the_spec_says() {
        use unicode_normalization::UnicodeNormalization;
        let dir = tempfile::tempdir().unwrap();
        let decomposed: String = "složka/č.txt".nfd().collect();
        let manifest = described(ID, "Web", "1.0");
        let zip = raw_zip(
            &dir.path().join("d.zip"),
            &[
                (MANIFEST, manifest.as_str()),
                ("b.txt", "b"),
                (decomposed.as_str(), "c"),
                ("B.txt", "B"),
                (SIGNATURE, "nesmysl"),
            ],
        );
        let p = inspect(&zip).unwrap();
        let sha = |t: &str| {
            use sha2::Digest;
            sha2::Sha256::digest(t.as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        };
        let expected = format!(
            "boxmybot-template-content-v1\n{}  B.txt\n{}  b.txt\n{}  boxmybot-template.yaml\n{}  složka/č.txt\n",
            sha("B"),
            sha("b"),
            sha(&manifest),
            sha("c")
        );
        assert_eq!(p.digest, expected);
        // An unreadable signature is no signature.
        assert_eq!(
            check_signature(&p, &public(AUTHOR)),
            SignatureCheck::Unsigned
        );
    }

    /// Criteria 15, 16 and 17 for a version from a file (`templates/R5`,
    /// `templates/R15`).
    #[test]
    fn a_new_version_from_a_file_is_checked_against_the_remembered_key() {
        crate::i18n::apply(Some("cs"));
        let dir = tempfile::tempdir().unwrap();
        let t = Templates {
            dir: dir.path().join("data"),
        };
        let files = [("a.txt", "a")];
        let zip = |v: &str, own: u8, signer: Option<u8>| {
            template_zip_with(dir.path(), ID, v, &files, own, signer)
        };
        // The first version is not checked: unsigned with any key.
        let first = t
            .accept_file(&zip("1.0", 7, None), vec![], false, 1)
            .unwrap();
        assert_eq!(first.public_key, public(7));
        t.remove(ID, None).unwrap();
        t.accept_file(&zip("1.0", AUTHOR, Some(AUTHOR)), vec![], false, 1)
            .unwrap();
        // 15: signed by the remembered key, no warning.
        t.new_version(ID, &zip("1.1", AUTHOR, Some(AUTHOR)), vec![], false, 2)
            .unwrap();
        // 15: a new public_key signed by the remembered key changes the key.
        t.new_version(ID, &zip("1.2", 2, Some(AUTHOR)), vec![], false, 3)
            .unwrap();
        assert_eq!(t.get(ID).unwrap().public_key, public(2));
        // ... and the next version is checked with the new key.
        let old_key = zip("1.3", AUTHOR, Some(AUTHOR));
        assert_eq!(
            check_signature(&inspect(&old_key).unwrap(), &t.get(ID).unwrap().public_key),
            SignatureCheck::OtherKey
        );
        t.new_version(ID, &zip("1.3", 2, Some(2)), vec![], false, 4)
            .unwrap();
        // 16: without a signature, changed after signing, another key: not
        // accepted without Přesto přijmout, with the told apart warning.
        let unsigned = zip("1.4", 2, None);
        let e = t.new_version(ID, &unsigned, vec![], false, 5).unwrap_err();
        assert_eq!(
            e,
            "POZOR: verze nemá podpis autora. Nemusí pocházet od autora šablony."
        );
        let changed = dir.path().join("changed.zip");
        {
            let manifest = described_with(ID, "Web", "1.4", &public(2));
            let all = [(MANIFEST, manifest.as_str()), ("a.txt", "a")];
            let sig = signature(&all, 2);
            raw_zip(
                &changed,
                &[
                    (MANIFEST, manifest.as_str()),
                    ("a.txt", "a, changed after signing"),
                    (SIGNATURE, sig.as_str()),
                ],
            );
        }
        assert_eq!(
            check_signature(&inspect(&changed).unwrap(), &public(2)),
            SignatureCheck::Unsigned
        );
        assert!(t.new_version(ID, &changed, vec![], false, 5).is_err());
        let other = zip("1.4", 9, Some(9));
        let e = t.new_version(ID, &other, vec![], false, 5).unwrap_err();
        assert_eq!(
            e,
            "POZOR: verze je podepsaná jiným klíčem, než dosud. Nemusí pocházet od autora šablony."
        );
        assert_eq!(t.get(ID).unwrap().version, "1.3");
        assert_eq!(t.stored_versions(ID).len(), 4);
        // Přesto přijmout of a version without a signature: the key stays.
        t.new_version(ID, &unsigned, vec![], true, 5).unwrap();
        assert_eq!(
            (
                t.get(ID).unwrap().version.as_str(),
                t.get(ID).unwrap().public_key
            ),
            ("1.4", public(2))
        );
        // Přesto přijmout of another key: it is remembered and checks the next.
        t.new_version(ID, &zip("1.5", 9, Some(9)), vec![], true, 6)
            .unwrap();
        assert_eq!(t.get(ID).unwrap().public_key, public(9));
        t.new_version(ID, &zip("1.6", 9, Some(9)), vec![], false, 7)
            .unwrap();
        assert!(
            t.new_version(ID, &zip("1.7", 2, Some(2)), vec![], false, 8)
                .is_err()
        );
        // The remembered key goes with the template to the backup.
        let entry = t.get(ID).unwrap();
        let back = ProjectTemplate::from_backup(ID, &entry.backup_value("x"), 1);
        assert_eq!(back.public_key, public(9));
    }

    #[test]
    fn bad_zips_are_refused_with_a_reason() {
        // Criterion 2, in Czech with advice (U-66).
        crate::i18n::apply(Some("cs"));
        let dir = tempfile::tempdir().unwrap();
        let outside = make_zip(dir.path(), "a.zip", &[("../evil", "x")]);
        assert!(inspect(&outside).unwrap_err().contains("mimo svou složku"));
        let empty = make_zip(dir.path(), "c.zip", &[]);
        assert!(inspect(&empty).unwrap_err().contains("prázdná"));
        let git = make_zip(dir.path(), "d.zip", &[("sub/.git/HEAD", "x")]);
        assert!(inspect(&git).unwrap_err().contains(".git"));
        std::fs::write(dir.path().join("e.zip"), b"not a zip").unwrap();
        assert!(
            inspect(&dir.path().join("e.zip"))
                .unwrap_err()
                .contains("Stáhněte ho znovu")
        );
        let big = dir.path().join("f.zip");
        let file = std::fs::File::create(&big).unwrap();
        file.set_len(ZIP_LIMIT + 1).unwrap();
        assert!(inspect(&big).unwrap_err().contains("50 MB"));
        let bare = raw_zip(&dir.path().join("g.zip"), &[("index.html", "<h1>")]);
        assert!(
            inspect(&bare)
                .unwrap_err()
                .contains("boxmybot-template.yaml")
        );
        let bad = raw_zip(
            &dir.path().join("h.zip"),
            &[(MANIFEST, "id: x\nname: W\nversion: \"1\"\n"), ("a", "b")],
        );
        assert!(inspect(&bad).unwrap_err().contains("id"));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_refused() {
        crate::i18n::apply(Some("cs"));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("l.zip");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        zip.add_symlink("link", "/etc/passwd", options).unwrap();
        zip.start_file("a.txt", options).unwrap();
        zip.finish().unwrap();
        assert!(inspect(&path).unwrap_err().contains("odkaz"));
    }

    #[test]
    fn preview_shows_the_tree_with_sizes_without_the_description() {
        // Criterion 3.
        let dir = tempfile::tempdir().unwrap();
        let zip = make_zip(
            dir.path(),
            "Web.zip",
            &[
                ("css/site.css", "body{}"),
                ("index.html", "<h1>"),
                (MIGRATION, "Do it."),
            ],
        );
        let p = inspect(&zip).unwrap();
        assert_eq!((p.name.as_str(), p.version.as_str()), ("Web", "1.0"));
        assert_eq!(p.migration.as_deref(), Some("Do it."));
        let tree: Vec<_> = p.tree.iter().map(|i| (i.path.as_str(), i.size)).collect();
        assert_eq!(tree, [("css/site.css", 6), ("index.html", 4)]);
        assert_eq!((p.more, p.files), (0, 2));
    }

    #[test]
    fn a_new_version_needs_the_same_id_and_a_higher_version() {
        // Criterion 5 (templates/R5).
        crate::i18n::apply(Some("cs"));
        let dir = tempfile::tempdir().unwrap();
        let t = Templates {
            dir: dir.path().join("data"),
        };
        let v1 = template_zip(dir.path(), ID, "1.0", &[("a.txt", "1")]);
        t.accept_file(&v1, vec![], false, 1).unwrap();
        let before = std::fs::read(t.list_path()).unwrap();
        let other_id = "00000000-0000-4000-8000-000000000000";
        let other = template_zip(dir.path(), other_id, "2.0", &[("a.txt", "2")]);
        assert_eq!(
            t.new_version(ID, &other, vec![], false, 2).unwrap_err(),
            "Soubor je jiná šablona."
        );
        for same_or_lower in ["1.0.0", "0.9"] {
            let zip = template_zip(dir.path(), ID, same_or_lower, &[("a.txt", "x")]);
            let e = t.new_version(ID, &zip, vec![], false, 2).unwrap_err();
            assert_eq!(
                e,
                format!("Verze {same_or_lower} není novější než 1.0."),
                "{e}"
            );
            assert!(matches!(
                t.incoming(&inspect(&zip).unwrap()),
                Incoming::Refused(_)
            ));
        }
        assert_eq!(std::fs::read(t.list_path()).unwrap(), before);
        assert_eq!(t.stored_versions(ID).len(), 1);
        let v2 = template_zip(dir.path(), ID, "1.1", &[("a.txt", "2")]);
        assert!(matches!(
            t.incoming(&inspect(&v2).unwrap()),
            Incoming::NewVersion(_)
        ));
        t.new_version(ID, &v2, vec![], false, 3).unwrap();
        let list = t.list().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].version.as_str(), list[0].added_at), ("1.1", 1));
        // The older version stays to compare with (§Uložené verze).
        assert_eq!(t.stored_versions(ID).len(), 2);
        // The same name with another id is another template.
        t.accept_file(&other, vec![], false, 4).unwrap();
        assert_eq!(t.list().unwrap().len(), 2);
        assert!(t.find("web").unwrap_err().contains(other_id));
        assert_eq!(t.find(&ID.to_uppercase()).unwrap().template_id, ID);
    }

    #[test]
    fn unused_versions_go_and_needed_stay() {
        let dir = tempfile::tempdir().unwrap();
        let t = Templates {
            dir: dir.path().join("data"),
        };
        for v in ["1", "2", "3"] {
            let zip = template_zip(dir.path(), ID, v, &[("a.txt", v)]);
            t.accept_file(&zip, vec![], false, 1).unwrap();
        }
        std::fs::create_dir_all(t.versions_dir("11111111-1111-1111-1111-111111111111")).unwrap();
        let needed = [(ID.to_owned(), ["1".to_owned()].into())].into();
        assert_eq!(t.clean(&needed).unwrap(), 2);
        let kept: Vec<String> = t
            .stored_versions(ID)
            .iter()
            .map(|v| v.to_string())
            .collect();
        assert_eq!(kept, ["1", "3"]);
    }

    #[test]
    fn an_entry_without_a_valid_id_or_version_is_not_listed() {
        let dir = tempfile::tempdir().unwrap();
        let t = Templates {
            dir: dir.path().join("data"),
        };
        std::fs::create_dir_all(dir.path().join("data")).unwrap();
        std::fs::write(
            dir.path().join("data/templates.yaml"),
            "templates:\n- template_id: 0123456789abcdef\n  name: Web\n  size: 3\n  added_at: 1\n",
        )
        .unwrap();
        assert!(t.list().unwrap().is_empty());
        assert!(t.find("Web").is_err());
    }

    #[test]
    fn unpack_makes_the_zip_and_skips_unconfirmed_protected() {
        // Criterion 4 (the content of the zip) and templates/R2.
        let dir = tempfile::tempdir().unwrap();
        let t = Templates {
            dir: dir.path().join("data"),
        };
        let zip = make_zip(
            dir.path(),
            "Web.zip",
            &[
                ("index.html", "<h1>Hi</h1>"),
                ("css/site.css", "body{}"),
                (".vscode/tasks.json", "{}"),
                (MIGRATION, "x"),
            ],
        );
        let preview = inspect(&zip).unwrap();
        assert_eq!(preview.protected, [".vscode/tasks.json"]);
        let added = t.accept_file(&zip, vec![], false, 1).unwrap();
        for (name, confirmed) in [("project", false), ("project2", true)] {
            if confirmed {
                t.update(ID, |t| {
                    t.protected_paths_confirmed = vec![".vscode/tasks.json".into()]
                })
                .unwrap();
            }
            let folder = dir.path().join(name);
            std::fs::create_dir_all(&folder).unwrap();
            let fs = ProjectFs::open(&folder).unwrap();
            t.unpack(&added.template_id, &fs).unwrap();
            assert_eq!(
                std::fs::read_to_string(folder.join("index.html")).unwrap(),
                "<h1>Hi</h1>"
            );
            assert!(folder.join("css/site.css").exists());
            assert_eq!(folder.join(".vscode/tasks.json").exists(), confirmed);
            assert!(!folder.join(MANIFEST).exists() && !folder.join(MIGRATION).exists());
        }
        // Removing the template leaves the project as it is (templates/R8).
        t.remove(&added.template_id, None).unwrap();
        assert!(t.find("Web").is_err());
        assert!(!t.versions_dir(ID).exists());
        assert!(dir.path().join("project/index.html").exists());
    }
}
