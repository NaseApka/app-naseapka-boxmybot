//! Passwords in the settings backup (spec features/backup/settings.md
//! §Šifrování, §Obnovovací kód, `backup/R2`, `backup/R3`). `secrets.age`
//! is encrypted for an age X25519 recipient whose identity is derived from
//! the recovery code: scrypt(code, salt; N = 2^18, r = 8, p = 1) gives the 32
//! bytes of `AGE-SECRET-KEY-1…`. The code itself is never kept.

use age::secrecy::ExposeSecret;

/// The plain text of the check value.
const CHECK_TEXT: &[u8] = b"BoxMyBot recovery code check";
/// log2 of N of scrypt.
const LOG_N: u8 = 18;

/// The code as 25 upper-case characters without separators.
pub fn normalized(code: &str) -> Result<String, String> {
    crate::recovery_code::parse(code)
        .map(|c| c.replace('-', ""))
        .map_err(|e| format!("{e:?}"))
}

/// The identity of the code and the salt of the repository.
pub fn identity(code: &str, salt: &[u8]) -> Result<age::x25519::Identity, String> {
    let code = normalized(code)?;
    let params = scrypt::Params::new(LOG_N, 8, 1, 32).map_err(|e| e.to_string())?;
    let mut key = [0u8; 32];
    scrypt::scrypt(code.as_bytes(), salt, &params, &mut key).map_err(|e| e.to_string())?;
    from_key(&key)
}

fn from_key(key: &[u8; 32]) -> Result<age::x25519::Identity, String> {
    let hrp = bech32::Hrp::parse("age-secret-key-").map_err(|e| e.to_string())?;
    let text = bech32::encode::<bech32::Bech32>(hrp, key).map_err(|e| e.to_string())?;
    text.to_uppercase()
        .parse::<age::x25519::Identity>()
        .map_err(|e| e.to_string())
}

/// The identity as kept in the credential store and as `age -i` reads it.
pub fn identity_text(identity: &age::x25519::Identity) -> String {
    identity.to_string().expose_secret().to_owned()
}

pub fn parse_identity(text: &str) -> Result<age::x25519::Identity, String> {
    text.trim()
        .parse::<age::x25519::Identity>()
        .map_err(|e| e.to_string())
}

/// 16 new random bytes of salt (`kdf_salt`).
pub fn new_salt() -> Result<[u8; 16], String> {
    let mut salt = [0u8; 16];
    ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut salt)
        .map_err(|_| "no random numbers".to_owned())?;
    Ok(salt)
}

pub fn encrypt(identity: &age::x25519::Identity, plain: &[u8]) -> Result<Vec<u8>, String> {
    age::encrypt(&identity.to_public(), plain).map_err(|e| e.to_string())
}

pub fn decrypt(identity: &age::x25519::Identity, data: &[u8]) -> Result<Vec<u8>, String> {
    age::decrypt(identity, data).map_err(|e| e.to_string())
}

/// The check value of `boxmybot-backup.json`.
pub fn check_value(identity: &age::x25519::Identity) -> Result<Vec<u8>, String> {
    encrypt(identity, CHECK_TEXT)
}

/// Whether the identity opens the check value: the code was right.
pub fn verifies(identity: &age::x25519::Identity, check: &[u8]) -> bool {
    decrypt(identity, check).is_ok_and(|t| t == CHECK_TEXT)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed code and salt (criterion 2).
    fn fixed() -> (String, [u8; 16]) {
        let mut data = [0u8; 20];
        for (i, b) in data.iter_mut().enumerate() {
            *b = (i * 7) as u8;
        }
        (crate::recovery_code::from_bytes(&data), [3u8; 16])
    }

    #[test]
    fn same_code_and_salt_give_the_same_identity() {
        let (code, salt) = fixed();
        let a = identity(&code, &salt).unwrap();
        let b = identity(&code.to_lowercase().replace('-', " "), &salt).unwrap();
        assert_eq!(identity_text(&a), identity_text(&b));
        assert!(identity_text(&a).starts_with("AGE-SECRET-KEY-1"));
        let other = identity(&code, &[4u8; 16]).unwrap();
        assert_ne!(identity_text(&a), identity_text(&other), "the salt matters");
    }

    #[test]
    fn secrets_open_with_the_identity_of_the_code_only() {
        let (code, salt) = fixed();
        let id = identity(&code, &salt).unwrap();
        let sealed = encrypt(&id, b"API_KEY=secret").unwrap();
        assert!(!sealed.windows(6).any(|w| w == b"secret"));
        // What `age -d -i` does with the identity file.
        let again = parse_identity(&identity_text(&id)).unwrap();
        assert_eq!(decrypt(&again, &sealed).unwrap(), b"API_KEY=secret");
        let other = identity(&crate::recovery_code::generate().unwrap(), &salt).unwrap();
        assert!(decrypt(&other, &sealed).is_err());
        let check = check_value(&id).unwrap();
        assert!(verifies(&id, &check));
        assert!(!verifies(&other, &check));
    }
}
