//! Access of agents to projects (spec features/mcp/project-access.md). The
//! user allows a project in the window; the agent gets a token and sends it
//! with every call. Only the SHA-256 of a token is saved.

use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Every token starts with it, so that it is recognized when it leaks.
pub const TOKEN_PREFIX: &str = "bmb_";
/// A grant ends after this long without a call (`mcp/R22`).
pub const VALID_FOR_SECONDS: u64 = 7 * 24 * 3600;
/// `last_used_at` is saved at most this often; a week of validity does not
/// need a write of the state on every call.
pub const USE_PRECISION_SECONDS: u64 = 60;

/// The answer to every call with a token that does not work. It does not say
/// which project the token belonged to.
pub const ACCESS_REQUIRED: &str = "project_access_required: This project token is not valid \
(missing, expired or revoked). Call request_project again to ask the user for access.";

/// The answer to every call while the user has stopped the work (`ui/R14`).
pub const USER_STOPPED: &str = "user_stopped: The user stopped all work in BoxMyBot. Do not retry; wait until the user resumes.";

/// `state.yaml` `work_stopped`: the user pressed Zastavit práci.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkStopped {
    /// Unix seconds.
    pub at: u64,
    /// What was interrupted, for the window.
    #[serde(default)]
    pub interrupted: Vec<Interrupted>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interrupted {
    #[serde(default)]
    pub kind: InterruptedKind,
    pub project: String,
    /// Beginning of the command text, or the target of the transfer.
    pub command: String,
    pub ran_seconds: u64,
    /// What a transfer managed.
    #[serde(default)]
    pub files: u64,
    #[serde(default)]
    pub bytes: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InterruptedKind {
    #[default]
    Command,
    /// To or from a remote server.
    Transfer,
    /// To GitHub.
    Push,
}

impl Interrupted {
    pub fn command(folder: &Path, text: &str, ran: std::time::Duration) -> Self {
        Self {
            kind: InterruptedKind::Command,
            project: folder
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            command: text.chars().take(80).collect(),
            ran_seconds: ran.as_secs(),
            files: 0,
            bytes: 0,
        }
    }
}

/// `state.yaml` `project_grants` (entities.md §ProjectGrant).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectGrant {
    pub grant_id: String,
    pub project_id: String,
    /// Hex SHA-256 of the token; the token itself is nowhere.
    pub token_sha256: String,
    /// Name of the agent's client when the user allowed it.
    pub client_name: String,
    /// Unix seconds.
    pub granted_at: u64,
    pub last_used_at: u64,
}

impl ProjectGrant {
    pub fn expires_at(&self) -> u64 {
        self.last_used_at.saturating_add(VALID_FOR_SECONDS)
    }

    pub fn is_valid(&self, now: u64) -> bool {
        now < self.expires_at()
    }
}

/// One row of the window: the valid grants of one project and one agent.
/// Every conversation of an agent has its own grant and the window cannot
/// tell them apart, so it shows them together with the latest times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantRow {
    pub project_id: String,
    /// The name the window shows: the chat and the Code tab of Claude Desktop
    /// are one agent.
    pub agent: String,
    pub count: usize,
    pub granted_at: u64,
    pub last_used_at: u64,
}

impl GrantRow {
    pub fn expires_at(&self) -> u64 {
        self.last_used_at.saturating_add(VALID_FOR_SECONDS)
    }
}

/// Rows of the valid grants, in the order in which each was first allowed.
pub fn grant_rows(grants: &[ProjectGrant], now: u64) -> Vec<GrantRow> {
    let mut rows: Vec<GrantRow> = Vec::new();
    for grant in grants.iter().filter(|g| g.is_valid(now)) {
        let agent = crate::agents::display_name(&grant.client_name);
        let same = rows
            .iter_mut()
            .find(|r| r.project_id == grant.project_id && r.agent == agent);
        if let Some(row) = same {
            row.count += 1;
            row.granted_at = row.granted_at.max(grant.granted_at);
            row.last_used_at = row.last_used_at.max(grant.last_used_at);
        } else {
            rows.push(GrantRow {
                project_id: grant.project_id.clone(),
                agent: agent.to_owned(),
                count: 1,
                granted_at: grant.granted_at,
                last_used_at: grant.last_used_at,
            });
        }
    }
    rows
}

/// Unix seconds now.
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// How long ago, in words of the window.
pub fn ago(then: u64, now: u64) -> String {
    use crate::i18n::{tr, tr_args};
    let minutes = now.saturating_sub(then) / 60;
    match minutes {
        0 => tr("ago-now"),
        1..60 => tr_args("ago-minutes", &[("count", minutes.into())]),
        60..1_440 => tr_args("ago-hours", &[("count", (minutes / 60).into())]),
        _ => tr_args("ago-days", &[("count", (minutes / 1_440).into())]),
    }
}

/// A new token: 32 random bytes from the system, base64url without padding.
pub fn new_token() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| format!("no random numbers: {e}"))?;
    Ok(format!("{TOKEN_PREFIX}{}", base64url(&bytes)))
}

pub fn token_hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 2);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_random_prefixed_and_url_safe() {
        let a = new_token().unwrap();
        let b = new_token().unwrap();
        assert_ne!(a, b);
        assert!(a.starts_with(TOKEN_PREFIX));
        // 32 bytes are 43 characters without padding.
        assert_eq!(a.len(), TOKEN_PREFIX.len() + 43);
        assert!(
            a[4..]
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        );
    }

    #[test]
    fn base64url_matches_the_standard() {
        assert_eq!(base64url(b"f"), "Zg");
        assert_eq!(base64url(b"fo"), "Zm8");
        assert_eq!(base64url(b"foo"), "Zm9v");
        assert_eq!(base64url(&[0xfb, 0xff]), "-_8");
    }

    #[test]
    fn hash_is_hex_sha256() {
        assert_eq!(
            token_hash("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn grants_of_one_project_and_agent_are_one_row() {
        let grant = |project: &str, client: &str, granted_at, last_used_at| ProjectGrant {
            grant_id: format!("{project}{client}{granted_at}"),
            project_id: project.into(),
            token_sha256: String::new(),
            client_name: client.into(),
            granted_at,
            last_used_at,
        };
        let now = VALID_FOR_SECONDS + 100;
        let rows = grant_rows(
            &[
                grant("web", "claude-ai", 200, 900),
                grant("web", "codex", 250, 250),
                grant("web", "local-agent-mode-boxmybot", 300, 300),
                grant("api", "claude-ai", 350, 350),
                grant("web", "claude-ai", 400, 400),
                // Already expired: neither counted nor shown.
                grant("web", "claude-ai", 50, 50),
            ],
            now,
        );
        let short: Vec<_> = rows
            .iter()
            .map(|r| (&*r.project_id, &*r.agent, r.count))
            .collect();
        assert_eq!(
            short,
            [
                ("web", "Claude", 3),
                ("web", "codex", 1),
                ("api", "Claude", 1)
            ]
        );
        assert_eq!((rows[0].granted_at, rows[0].last_used_at), (400, 900));
        assert_eq!(rows[0].expires_at(), 900 + VALID_FOR_SECONDS);
    }

    #[test]
    fn grant_ends_a_week_after_the_last_use() {
        let grant = ProjectGrant {
            grant_id: "g".into(),
            project_id: "p".into(),
            token_sha256: String::new(),
            client_name: "claude".into(),
            granted_at: 0,
            last_used_at: 100,
        };
        assert!(grant.is_valid(100 + VALID_FOR_SECONDS - 1));
        assert!(!grant.is_valid(100 + VALID_FOR_SECONDS));
    }
}
