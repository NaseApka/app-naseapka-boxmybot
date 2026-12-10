//! Project secrets and tokens of connections (spec entities.md
//! §ProjectSecret, features/mcp/connection.md §Token).

use crate::i18n::tr;
use std::fmt;
use std::time::{Duration, Instant};

use crate::store::random_u64;

pub const VALUE_MIN_CHARS: usize = 4;
/// Limit of one item in the Windows credential store (bytes of UTF-8).
pub const VALUE_MAX_BYTES: usize = 2_560;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretError {
    InvalidName,
    ReservedName,
    TooShort,
    TooLong,
    /// NUL cannot be passed in an environment variable.
    InvalidValue,
}

impl fmt::Display for SecretError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&match self {
            Self::InvalidName => tr("secret-invalid-name"),
            Self::ReservedName => tr("secret-reserved-name"),
            Self::TooShort => tr("secret-too-short"),
            Self::TooLong => tr("secret-too-long"),
            Self::InvalidValue => tr("secret-invalid-value"),
        })
    }
}

impl std::error::Error for SecretError {}

pub fn check_name(name: &str) -> Result<(), SecretError> {
    let mut chars = name.chars();
    let first_ok = chars
        .next()
        .is_some_and(|c| c.is_ascii_uppercase() || c == '_');
    if !first_ok || !chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') {
        return Err(SecretError::InvalidName);
    }
    let reserved = ["PATH", "HOME", "USER", "SHELL"].contains(&name)
        || ["LD_", "GIT_", "UV_"].iter().any(|p| name.starts_with(p))
        || name.ends_with("_PROXY");
    if reserved {
        return Err(SecretError::ReservedName);
    }
    Ok(())
}

pub fn check_value(value: &str) -> Result<(), SecretError> {
    if value.contains('\0') {
        return Err(SecretError::InvalidValue);
    }
    if value.chars().count() < VALUE_MIN_CHARS {
        return Err(SecretError::TooShort);
    }
    if value.len() > VALUE_MAX_BYTES {
        return Err(SecretError::TooLong);
    }
    Ok(())
}

/// 256 random bits in hexadecimal: a token, pairing code or connection id.
pub fn random_hex() -> std::io::Result<String> {
    (0..4).try_fold(String::with_capacity(64), |mut out, _| {
        out.push_str(&format!("{:016x}", random_u64()?));
        Ok(out)
    })
}

/// Comparison whose duration does not depend on where the texts differ.
pub fn same_secret(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

/// How long a pairing code may wait for its first use.
pub const PAIRING_VALID: Duration = Duration::from_secs(60 * 60);
/// How long the same connection may present the used code again.
pub const PAIRING_REPEAT: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AgentKind {
    ClaudeDesktop,
    Codex,
}

struct Pairing {
    kind: AgentKind,
    connection_id: String,
    code: String,
    created: Instant,
    used: Option<(Instant, String)>,
}

/// What goes into the package or the settings text; never the token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub connection_id: String,
    pub pairing_code: String,
}

/// Result of a successful redemption.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redeemed {
    pub kind: AgentKind,
    pub token: String,
    /// The token is new and must be stored; `false` for a repeated call.
    pub first: bool,
}

/// Pairing codes, kept only in memory.
#[derive(Default)]
pub struct Pairings(Vec<Pairing>);

impl Pairings {
    /// New code for an agent; cancels its previous unused one.
    pub fn offer(&mut self, kind: AgentKind, now: Instant) -> std::io::Result<Offer> {
        self.0.retain(|p| p.kind != kind || p.used.is_some());
        let offer = Offer {
            connection_id: random_hex()?,
            pairing_code: random_hex()?,
        };
        self.0.push(Pairing {
            kind,
            connection_id: offer.connection_id.clone(),
            code: offer.pairing_code.clone(),
            created: now,
            used: None,
        });
        Ok(offer)
    }

    /// Exchanges the code for a token; `None` = refused.
    pub fn redeem(
        &mut self,
        connection_id: &str,
        code: &str,
        now: Instant,
    ) -> std::io::Result<Option<Redeemed>> {
        self.0.retain(|p| match &p.used {
            Some((at, _)) => now.duration_since(*at) <= PAIRING_REPEAT,
            None => now.duration_since(p.created) <= PAIRING_VALID,
        });
        let Some(p) = self
            .0
            .iter_mut()
            .find(|p| p.connection_id == connection_id && same_secret(&p.code, code))
        else {
            return Ok(None);
        };
        let first = p.used.is_none();
        let token = match &p.used {
            Some((_, token)) => token.clone(),
            None => {
                let token = random_hex()?;
                p.used = Some((now, token.clone()));
                token
            }
        };
        Ok(Some(Redeemed {
            kind: p.kind,
            token,
            first,
        }))
    }

    /// The user cancelled the connection.
    pub fn cancel(&mut self, connection_id: &str) {
        self.0.retain(|p| p.connection_id != connection_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        for ok in ["API_KEY", "_X", "A1", "PATHS", "PROXY_URL"] {
            assert_eq!(check_name(ok), Ok(()), "{ok}");
        }
        for bad in ["", "1A", "api", "A-B", "Č", "A B"] {
            assert_eq!(check_name(bad), Err(SecretError::InvalidName), "{bad}");
        }
        for reserved in [
            "PATH",
            "HOME",
            "LD_PRELOAD",
            "GIT_DIR",
            "HTTPS_PROXY",
            "UV_CACHE",
        ] {
            assert_eq!(check_name(reserved), Err(SecretError::ReservedName));
        }
    }

    #[test]
    fn values() {
        assert_eq!(check_value("abc"), Err(SecretError::TooShort));
        assert_eq!(check_value("čšřž"), Ok(()));
        assert_eq!(check_value(&"č".repeat(1280)), Ok(()));
        let long = "č".repeat(1280) + "a";
        assert_eq!(check_value(&long), Err(SecretError::TooLong));
        assert_eq!(check_value("ab\0cd"), Err(SecretError::InvalidValue));
    }

    #[test]
    fn code_works_once_with_short_repeat_window() {
        let t0 = Instant::now();
        let mut pairings = Pairings::default();
        let offer = pairings.offer(AgentKind::Codex, t0).unwrap();
        let mut redeem = |secs: u64| {
            pairings
                .redeem(
                    &offer.connection_id,
                    &offer.pairing_code,
                    t0 + Duration::from_secs(secs),
                )
                .unwrap()
        };
        let first = redeem(10).unwrap();
        assert!(first.first);
        let again = redeem(70).unwrap();
        assert!(!again.first);
        assert_eq!(again.token, first.token);
        assert_eq!(redeem(71), None);
        assert_ne!(first.token, offer.pairing_code);
    }

    #[test]
    fn expired_replaced_foreign_and_cancelled_codes_are_refused() {
        let t0 = Instant::now();
        let mut pairings = Pairings::default();
        let old = pairings.offer(AgentKind::Codex, t0).unwrap();
        let claude = pairings.offer(AgentKind::ClaudeDesktop, t0).unwrap();
        let new = pairings.offer(AgentKind::Codex, t0).unwrap();
        let mut redeem = |id: &str, code: &str, at: Instant| pairings.redeem(id, code, at).unwrap();
        assert_eq!(redeem(&old.connection_id, &old.pairing_code, t0), None);
        assert_eq!(redeem(&new.connection_id, &claude.pairing_code, t0), None);
        assert_eq!(redeem(&new.connection_id, "", t0), None);
        assert!(redeem(&claude.connection_id, &claude.pairing_code, t0).is_some());
        let late = t0 + PAIRING_VALID + Duration::from_secs(1);
        assert_eq!(redeem(&new.connection_id, &new.pairing_code, late), None);

        let offer = pairings.offer(AgentKind::Codex, late).unwrap();
        pairings.cancel(&offer.connection_id);
        let got = pairings.redeem(&offer.connection_id, &offer.pairing_code, late);
        assert_eq!(got.unwrap(), None);
    }

    #[test]
    fn random_values_are_long_and_distinct() {
        let a = random_hex().unwrap();
        assert_eq!(a.len(), 64);
        assert_ne!(a, random_hex().unwrap());
        assert!(same_secret(&a, &a.clone()));
        assert!(!same_secret(&a, &a[1..]));
    }
}
