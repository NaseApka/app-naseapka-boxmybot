//! Project secrets (spec entities.md §ProjectSecret).

use crate::i18n::tr;
use std::fmt;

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

/// 256 random bits in hexadecimal, for ids that cannot be guessed.
pub fn random_hex() -> std::io::Result<String> {
    (0..4).try_fold(String::with_capacity(64), |mut out, _| {
        out.push_str(&format!("{:016x}", random_u64()?));
        Ok(out)
    })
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
    fn random_values_are_long_and_distinct() {
        let a = random_hex().unwrap();
        assert_eq!(a.len(), 64);
        assert_ne!(a, random_hex().unwrap());
    }
}
