//! Access of agents to projects (spec features/mcp/project-access.md). The
//! user allows a project in the window; the agent gets a token and sends it
//! with every call. Only the SHA-256 of a token is saved.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Every token starts with it, so that it is recognized when it leaks.
pub const TOKEN_PREFIX: &str = "mbp_";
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
pub const USER_STOPPED: &str = "user_stopped: The user stopped all work in MCP Buddy. Do not retry; wait until the user resumes.";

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
    pub project: String,
    /// Beginning of the command text.
    pub command: String,
    pub ran_seconds: u64,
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
