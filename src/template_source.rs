//! A template from a link (spec features/templates/templates.md §Zdroj
//! šablony, §Rozhraní zdroje, `templates/R10`, `templates/R14`). The link is
//! a secret: no error, record or answer of this module ever carries it, only
//! its host.

use std::time::Duration;

use serde::Deserialize;

use crate::templates::{Version, uuid};

/// The list of versions is at most this big.
const LIST_LIMIT: u64 = 1024 * 1024;
/// A zip of a version is at most this big (`templates/R2`).
const ZIP_LIMIT: u64 = 50 * 1024 * 1024;
/// Each answer of the source is waited for this long.
pub const ANSWER_WAIT: Duration = Duration::from_secs(30);

/// Why a source gave nothing (`templates/R14`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceError {
    /// 401, 403, 404 or 410: the link no longer holds.
    InvalidLink,
    /// The list has another `id`: the link of another template.
    OtherTemplate { name: String },
    /// No link is stored on this computer; nothing was downloaded.
    NoLink,
    /// Any other answer, invalid JSON, a timeout or no network.
    Unavailable,
    /// A version that does not match its record, refused with the reason.
    BadVersion { version: String, reason: String },
}

impl SourceError {
    /// For the user, in the language of the app.
    pub fn text(&self) -> String {
        match self {
            Self::InvalidLink => crate::i18n::tr("template-link-invalid"),
            Self::OtherTemplate { name } => {
                crate::i18n::tr_args("template-link-other", &[("name", name.as_str().into())])
            }
            Self::NoLink => crate::i18n::tr("templates-link-missing"),
            Self::Unavailable => crate::i18n::tr("template-source-unavailable"),
            Self::BadVersion { version, reason } => crate::i18n::tr_args(
                "template-version-bad",
                &[
                    ("version", version.as_str().into()),
                    ("reason", reason.trim().trim_end_matches('.').into()),
                ],
            ),
        }
    }

    /// For records and agents, without the link.
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidLink => "invalid_link",
            Self::OtherTemplate { .. } => "other_template",
            Self::NoLink => "no_link",
            Self::Unavailable => "unavailable",
            Self::BadVersion { .. } => "bad_version",
        }
    }
}

/// What a GET gave.
pub struct Fetched {
    pub content_type: Option<String>,
    pub body: Vec<u8>,
}

/// One GET of the source; tests give their own.
pub trait Fetch: Send + Sync {
    fn get(&self, url: &str, limit: u64) -> Result<Fetched, SourceError>;

    /// Plain HTTP to 127.0.0.1 is allowed (a test server).
    fn loopback_http(&self) -> bool {
        false
    }
}

/// HTTPS with checked certificates, outside Linux; redirects only to
/// `https://`. The domains allowed for projects do not apply (`network/R5`).
pub struct Https {
    agent: ureq::Agent,
    /// Plain HTTP to 127.0.0.1, for a test server only.
    loopback_http: bool,
}

impl Default for Https {
    fn default() -> Self {
        Self::new(false)
    }
}

impl Https {
    /// `loopback_http` lets tests use a local server without TLS.
    pub fn new(loopback_http: bool) -> Self {
        Self::with_wait(loopback_http, ANSWER_WAIT)
    }

    /// With another wait for each answer (tests).
    pub fn with_wait(loopback_http: bool, wait: Duration) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_connect(Some(wait))
            .timeout_send_request(Some(wait))
            .timeout_recv_response(Some(wait))
            .timeout_recv_body(Some(Duration::from_secs(300)))
            .https_only(!loopback_http)
            .http_status_as_error(false)
            .build()
            .into();
        Self {
            agent,
            loopback_http,
        }
    }
}

impl Fetch for Https {
    fn get(&self, url: &str, limit: u64) -> Result<Fetched, SourceError> {
        if check_link(url, self.loopback_http).is_err() {
            return Err(SourceError::Unavailable);
        }
        let agent = format!("{}/{}", crate::APP_NAME, crate::VERSION);
        // The error of ureq names the address, so only its kind is kept.
        let mut response = self
            .agent
            .get(url)
            .header("User-Agent", &agent)
            .call()
            .map_err(|_| SourceError::Unavailable)?;
        match response.status().as_u16() {
            200 => {}
            401 | 403 | 404 | 410 => return Err(SourceError::InvalidLink),
            _ => return Err(SourceError::Unavailable),
        }
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let body = response
            .body_mut()
            .with_config()
            .limit(limit)
            .read_to_vec()
            .map_err(|_| SourceError::Unavailable)?;
        Ok(Fetched { content_type, body })
    }

    fn loopback_http(&self) -> bool {
        self.loopback_http
    }
}

/// A link the user pasted: `https://` with a host (`templates/R10`).
pub fn check_link(link: &str, loopback_http: bool) -> Result<(), String> {
    let link = link.trim();
    let rest = match link.strip_prefix("https://") {
        Some(rest) => rest,
        None if loopback_http && link.starts_with("http://127.0.0.1:") => &link[7..],
        None => return Err(crate::i18n::tr("template-link-not-https")),
    };
    if host_part(rest).is_empty() || link.chars().any(char::is_whitespace) {
        return Err(crate::i18n::tr("template-link-not-https"));
    }
    Ok(())
}

fn host_part(rest: &str) -> &str {
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    authority.rsplit('@').next().unwrap_or_default()
}

/// The host of a link, the only part the window shows (`templates/R10`).
pub fn host(link: &str) -> String {
    let rest = link.split_once("://").map_or(link, |(_, r)| r);
    host_part(rest).to_owned()
}

/// `url` of a version against the link: absolute `https://`, or relative.
pub fn resolve(base: &str, url: &str) -> String {
    if url.contains("://") {
        return url.to_owned();
    }
    let (scheme, rest) = base.split_once("://").unwrap_or(("https", base));
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let origin = format!("{scheme}://{}", &rest[..end]);
    if url.starts_with('/') {
        return format!("{origin}{url}");
    }
    let path = &rest[end..];
    let path = &path[..path.find(['?', '#']).unwrap_or(path.len())];
    let folder = &path[..path.rfind('/').map_or(0, |i| i + 1)];
    let folder = if folder.is_empty() { "/" } else { folder };
    format!("{origin}{folder}{url}")
}

/// One downloadable version of the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub version: Version,
    /// Absolute; a secret like the link.
    pub url: String,
    pub sha256: String,
}

/// What the source says (§Rozhraní zdroje).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceList {
    pub id: String,
    /// Lowest first.
    pub versions: Vec<Entry>,
}

impl SourceList {
    pub fn newest(&self) -> Option<&Entry> {
        self.versions.last()
    }

    pub fn entry(&self, version: &Version) -> Option<&Entry> {
        self.versions.iter().find(|e| &e.version == version)
    }
}

#[derive(Deserialize)]
struct ListJson {
    boxmybot_template_source: u64,
    id: String,
    versions: Vec<EntryJson>,
}

#[derive(Deserialize)]
struct EntryJson {
    version: String,
    url: String,
    sha256: String,
}

/// Reads the list of versions of the link.
pub fn list(fetch: &dyn Fetch, link: &str) -> Result<SourceList, SourceError> {
    let link = link.trim();
    let got = fetch.get(link, LIST_LIMIT)?;
    let json = got.content_type.as_deref().is_some_and(|t| {
        t.trim()
            .to_ascii_lowercase()
            .starts_with("application/json")
    });
    if !json {
        return Err(SourceError::Unavailable);
    }
    let parsed: ListJson =
        serde_json::from_slice(&got.body).map_err(|_| SourceError::Unavailable)?;
    let id = uuid(&parsed.id).ok_or(SourceError::Unavailable)?;
    if parsed.boxmybot_template_source != 1 {
        return Err(SourceError::Unavailable);
    }
    let mut versions = Vec::new();
    for e in parsed.versions {
        let version = Version::parse(&e.version).ok_or(SourceError::Unavailable)?;
        let sha = e.sha256.trim().to_ascii_lowercase();
        if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(SourceError::Unavailable);
        }
        let url = resolve(link, e.url.trim());
        if !url.starts_with("https://") && !url.starts_with("http://127.0.0.1:") {
            return Err(SourceError::Unavailable);
        }
        versions.push(Entry {
            version,
            url,
            sha256: sha,
        });
    }
    versions.sort_by(|a, b| a.version.cmp(&b.version));
    versions.dedup_by(|a, b| a.version == b.version);
    Ok(SourceList { id, versions })
}

/// Hex SHA-256.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Downloads a version and checks it against its record: `sha256`, then
/// `id` and `version` of its description (§Rozhraní zdroje, bod 2). `work`
/// is a folder for the temporary file.
pub fn download(
    fetch: &dyn Fetch,
    entry: &Entry,
    id: &str,
    work: &std::path::Path,
) -> Result<(Vec<u8>, crate::templates::Preview), SourceError> {
    let bad = |reason: String| SourceError::BadVersion {
        version: entry.version.to_string(),
        reason,
    };
    let got = fetch.get(&entry.url, ZIP_LIMIT)?;
    if sha256_hex(&got.body) != entry.sha256 {
        return Err(bad(crate::i18n::tr("template-sha-mismatch")));
    }
    std::fs::create_dir_all(work).map_err(|_| SourceError::Unavailable)?;
    let part = work.join(format!(".download-{}.zip.part", std::process::id()));
    std::fs::write(&part, &got.body).map_err(|_| SourceError::Unavailable)?;
    let preview = crate::templates::inspect(&part);
    let _ = std::fs::remove_file(&part);
    let preview = preview.map_err(bad)?;
    if preview.template_id != id || preview.version != entry.version {
        return Err(bad(crate::i18n::tr("template-record-mismatch")));
    }
    Ok((got.body, preview))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_host_is_shown_and_urls_resolve_against_the_link() {
        assert_eq!(
            host("https://jan:heslo@kurz.example.cz:8443/sablony/web?token=tajne"),
            "kurz.example.cz:8443"
        );
        let link = "https://kurz.example.cz/sablony/web?token=tajne";
        assert_eq!(
            resolve(link, "1.0.zip"),
            "https://kurz.example.cz/sablony/1.0.zip"
        );
        assert_eq!(
            resolve("https://kurz.example.cz/sablony/web/", "1.0.zip?t=x"),
            "https://kurz.example.cz/sablony/web/1.0.zip?t=x"
        );
        assert_eq!(resolve(link, "/z/1.zip"), "https://kurz.example.cz/z/1.zip");
        assert_eq!(
            resolve(link, "https://cdn.cz/1.zip"),
            "https://cdn.cz/1.zip"
        );
        assert_eq!(resolve("https://a.cz", "1.zip"), "https://a.cz/1.zip");
    }

    #[test]
    fn a_link_must_be_https() {
        crate::i18n::apply(Some("cs"));
        assert!(check_link("https://kurz.example.cz/x?token=1", false).is_ok());
        for wrong in [
            "http://kurz.example.cz/x",
            "ftp://x",
            "https://",
            "kurz.cz",
            "https://a b",
        ] {
            assert!(
                check_link(wrong, false).unwrap_err().contains("https://"),
                "{wrong}"
            );
        }
        assert!(check_link("http://127.0.0.1:8080/x", false).is_err());
        assert!(check_link("http://127.0.0.1:8080/x", true).is_ok());
    }
}
