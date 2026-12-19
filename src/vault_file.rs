//! The secrets of the Mac in one encrypted file (spec macos.md §Tajemství):
//! the Keychain holds only the key, so after an update of the app, which has
//! only a local signature, the system asks for the password of the account
//! at most once. `vault.bin`: version, random nonce, XChaCha20-Poly1305 of
//! the map "name → value". The map stays in memory, never on disk readable.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};

/// The first byte of the file; another one is a format this version does not know.
const VERSION: u8 = 1;
const NONCE: usize = 24;
pub const KEY: usize = 32;
pub const FILE_NAME: &str = "vault.bin";

/// Where the key lives: the Keychain in the app, memory in tests.
pub trait KeyStore: Send + Sync {
    fn get(&self) -> Result<Option<[u8; KEY]>, String>;
    fn set(&self, key: &[u8; KEY]) -> Result<(), String>;
    /// Removes the key and every other item of the app in the store.
    fn clear(&self) -> Result<(), String>;
}

pub struct FileVault<K> {
    keys: K,
    path: PathBuf,
    /// The key after the first read: the Keychain asks once per process.
    /// The map itself is read from the file every time, because the window
    /// and the core are two processes that both change it.
    key: Mutex<Option<[u8; KEY]>>,
}

impl<K: KeyStore> FileVault<K> {
    pub fn new(keys: K, dir: &Path) -> Self {
        Self {
            keys,
            path: dir.join(FILE_NAME),
            key: Mutex::new(None),
        }
    }

    /// The key, read once; `create`: a new one when there is none.
    fn key(&self, create: bool) -> Result<Option<[u8; KEY]>, String> {
        let mut known = self.key.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(key) = *known {
            return Ok(Some(key));
        }
        let key = match self.keys.get()? {
            Some(key) => key,
            None if create => {
                let mut key = [0u8; KEY];
                getrandom::fill(&mut key).map_err(|e| e.to_string())?;
                self.keys.set(&key)?;
                key
            }
            None => return Ok(None),
        };
        *known = Some(key);
        Ok(Some(key))
    }

    /// Holds the lock of the file for a read and a write by another process.
    fn lock(&self) -> Result<std::fs::File, String> {
        let path = self.path.with_extension("lock");
        let fail = |e: std::io::Error| format!("{}: {e}", path.display());
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(fail)?;
        }
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(fail)?;
        file.lock().map_err(fail)?;
        Ok(file)
    }

    fn read(&self) -> Result<BTreeMap<String, Vec<u8>>, String> {
        let bytes = match std::fs::read(&self.path) {
            Ok(bytes) => bytes,
            // A key without the file is an empty vault (spec macos.md §Tajemství).
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(e) => return Err(format!("{}: {e}", self.path.display())),
        };
        match self.key(false)? {
            Some(key) => decrypt(&key, &bytes),
            None => Err(crate::i18n::tr("vault-unreadable")),
        }
    }

    /// Reads, changes and writes under the lock; nothing is written when the
    /// file cannot be read.
    fn change<T>(
        &self,
        change: impl FnOnce(&mut BTreeMap<String, Vec<u8>>) -> T,
    ) -> Result<T, String> {
        let _lock = self.lock()?;
        let mut map = self.read()?;
        let result = change(&mut map);
        let key = self
            .key(true)?
            .ok_or_else(|| crate::i18n::tr("vault-unreadable"))?;
        write_private(&self.path, &encrypt(&key, &map)?)?;
        Ok(result)
    }
}

impl<K: KeyStore> crate::vault::Vault for FileVault<K> {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        Ok(self.read()?.remove(name))
    }

    fn set(&self, name: &str, value: &[u8]) -> Result<(), String> {
        self.change(|map| {
            map.insert(name.to_owned(), value.to_vec());
        })
    }

    fn delete(&self, name: &str) -> Result<(), String> {
        if !self.path.exists() {
            return Ok(());
        }
        self.change(|map| {
            map.remove(name);
        })
    }

    /// Removes the file and the key, also when the file cannot be read: this
    /// is how the user starts again with unreadable secrets.
    fn clear(&self) -> Result<(), String> {
        let mut known = self.key.lock().unwrap_or_else(|e| e.into_inner());
        let removed = match std::fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("{}: {e}", self.path.display())),
        };
        let _ = std::fs::remove_file(self.path.with_extension("lock"));
        let cleared = self.keys.clear();
        *known = None;
        removed.and(cleared)
    }
}

fn encrypt(key: &[u8; KEY], map: &BTreeMap<String, Vec<u8>>) -> Result<Vec<u8>, String> {
    let mut plain = Vec::new();
    plain.extend_from_slice(&(map.len() as u32).to_le_bytes());
    for (name, value) in map {
        for part in [name.as_bytes(), value.as_slice()] {
            plain.extend_from_slice(&(part.len() as u32).to_le_bytes());
            plain.extend_from_slice(part);
        }
    }
    let mut nonce = [0u8; NONCE];
    getrandom::fill(&mut nonce).map_err(|e| e.to_string())?;
    let cipher = XChaCha20Poly1305::new(key.into());
    let sealed = cipher
        .encrypt(XNonce::from_slice(&nonce), plain.as_slice())
        .map_err(|_| "vault: encryption failed".to_owned())?;
    let mut out = Vec::with_capacity(1 + NONCE + sealed.len());
    out.push(VERSION);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    Ok(out)
}

fn decrypt(key: &[u8; KEY], bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let unreadable = || crate::i18n::tr("vault-unreadable");
    if bytes.len() < 1 + NONCE || bytes[0] != VERSION {
        return Err(unreadable());
    }
    let cipher = XChaCha20Poly1305::new(key.into());
    let plain = cipher
        .decrypt(
            XNonce::from_slice(&bytes[1..1 + NONCE]),
            &bytes[1 + NONCE..],
        )
        .map_err(|_| unreadable())?;
    parse(&plain).ok_or_else(unreadable)
}

fn parse(mut plain: &[u8]) -> Option<BTreeMap<String, Vec<u8>>> {
    fn take<'a>(rest: &mut &'a [u8], len: usize) -> Option<&'a [u8]> {
        if rest.len() < len {
            return None;
        }
        let (head, tail) = rest.split_at(len);
        *rest = tail;
        Some(head)
    }
    fn length(rest: &mut &[u8]) -> Option<usize> {
        let bytes: [u8; 4] = take(rest, 4)?.try_into().ok()?;
        Some(u32::from_le_bytes(bytes) as usize)
    }
    let count = length(&mut plain)?;
    let mut map = BTreeMap::new();
    for _ in 0..count {
        let len = length(&mut plain)?;
        let name = String::from_utf8(take(&mut plain, len)?.to_vec()).ok()?;
        let len = length(&mut plain)?;
        map.insert(name, take(&mut plain, len)?.to_vec());
    }
    plain.is_empty().then_some(map)
}

/// A temporary file readable only by the user, then a rename.
fn write_private(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{}: {e}", path.display());
    let dir = path
        .parent()
        .ok_or_else(|| format!("{}: no folder", path.display()))?;
    std::fs::create_dir_all(dir).map_err(fail)?;
    let mut file = tempfile::Builder::new()
        .prefix(".vault-")
        .tempfile_in(dir)
        .map_err(fail)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.as_file()
            .set_permissions(std::fs::Permissions::from_mode(0o600))
            .map_err(fail)?;
    }
    file.write_all(bytes).map_err(fail)?;
    file.as_file().sync_all().map_err(fail)?;
    file.persist(path).map_err(|e| fail(e.error))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::Vault;

    /// The key in memory; `refuse`: the user said no in the dialog.
    #[derive(Default)]
    struct Keys {
        key: Mutex<Option<[u8; KEY]>>,
        refuse: std::sync::atomic::AtomicBool,
        reads: std::sync::atomic::AtomicUsize,
    }

    impl KeyStore for &Keys {
        fn get(&self) -> Result<Option<[u8; KEY]>, String> {
            self.reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if self.refuse.load(std::sync::atomic::Ordering::SeqCst) {
                return Err("refused".into());
            }
            Ok(*self.key.lock().unwrap())
        }
        fn set(&self, key: &[u8; KEY]) -> Result<(), String> {
            *self.key.lock().unwrap() = Some(*key);
            Ok(())
        }
        fn clear(&self) -> Result<(), String> {
            *self.key.lock().unwrap() = None;
            Ok(())
        }
    }

    // macos.md criterion 7: neither names nor values readable in the file,
    // one key only.
    #[test]
    fn file_holds_nothing_readable_and_keeps_the_values() {
        let dir = tempfile::tempdir().unwrap();
        let keys = Keys::default();
        let vault = FileVault::new(&keys, dir.path());
        assert_eq!(vault.get("a").unwrap(), None);
        vault
            .set("project/p1/API_TOKEN", b"secret-value-1")
            .unwrap();
        vault.set("github/token", b"ghp_secretvalue2").unwrap();
        vault.set("bin", &[0, 255, 10]).unwrap();
        vault.delete("bin").unwrap();
        vault.delete("bin").unwrap();
        let bytes = std::fs::read(dir.path().join(FILE_NAME)).unwrap();
        for text in ["API_TOKEN", "secret-value-1", "github", "ghp_secretvalue2"] {
            assert!(
                !bytes.windows(text.len()).any(|w| w == text.as_bytes()),
                "{text}"
            );
        }
        // A new process reads the file with the same key.
        let again = FileVault::new(&keys, dir.path());
        assert_eq!(
            again.get("github/token").unwrap(),
            Some(b"ghp_secretvalue2".to_vec())
        );
        assert_eq!(again.get("bin").unwrap(), None);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.path().join(FILE_NAME))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    // The window and the core are two processes with their own vault.
    #[test]
    fn two_processes_see_each_others_changes() {
        let dir = tempfile::tempdir().unwrap();
        let keys = Keys::default();
        let (window, core) = (
            FileVault::new(&keys, dir.path()),
            FileVault::new(&keys, dir.path()),
        );
        assert_eq!(core.get("a").unwrap(), None);
        window.set("a", b"1").unwrap();
        assert_eq!(core.get("a").unwrap(), Some(b"1".to_vec()));
        core.set("b", b"2").unwrap();
        window.delete("a").unwrap();
        assert_eq!(core.get("a").unwrap(), None);
        assert_eq!(window.get("b").unwrap(), Some(b"2".to_vec()));
    }

    #[test]
    fn the_key_is_read_once_per_process() {
        let dir = tempfile::tempdir().unwrap();
        let keys = Keys::default();
        FileVault::new(&keys, dir.path()).set("a", b"1").unwrap();
        let vault = FileVault::new(&keys, dir.path());
        let before = keys.reads.load(std::sync::atomic::Ordering::SeqCst);
        for _ in 0..5 {
            vault.get("a").unwrap();
        }
        assert_eq!(
            keys.reads.load(std::sync::atomic::Ordering::SeqCst) - before,
            1
        );
    }

    // Criterion 7: a damaged file or a missing key changes nothing.
    #[test]
    fn damaged_file_or_missing_key_overwrite_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE_NAME);
        let keys = Keys::default();
        FileVault::new(&keys, dir.path()).set("a", b"1").unwrap();
        let mut bytes = std::fs::read(&path).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        std::fs::write(&path, &bytes).unwrap();
        let vault = FileVault::new(&keys, dir.path());
        assert!(vault.get("a").is_err());
        assert!(vault.set("b", b"2").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);

        let missing = Keys::default();
        let vault = FileVault::new(&missing, dir.path());
        assert!(vault.get("a").is_err());
        assert!(vault.set("b", b"2").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert!(missing.key.lock().unwrap().is_none());

        // Unknown version.
        let mut other = bytes.clone();
        other[0] = 9;
        std::fs::write(&path, &other).unwrap();
        assert!(FileVault::new(&keys, dir.path()).get("a").is_err());

        // Clearing starts again.
        vault.clear().unwrap();
        assert!(!path.exists());
        vault.set("c", b"3").unwrap();
        assert_eq!(
            FileVault::new(&missing, dir.path()).get("c").unwrap(),
            Some(b"3".to_vec())
        );
    }

    #[test]
    fn refused_keychain_changes_nothing_and_asks_again() {
        let dir = tempfile::tempdir().unwrap();
        let keys = Keys::default();
        FileVault::new(&keys, dir.path()).set("a", b"1").unwrap();
        let before = std::fs::read(dir.path().join(FILE_NAME)).unwrap();
        keys.refuse.store(true, std::sync::atomic::Ordering::SeqCst);
        let vault = FileVault::new(&keys, dir.path());
        assert!(vault.set("b", b"2").is_err());
        assert_eq!(std::fs::read(dir.path().join(FILE_NAME)).unwrap(), before);
        keys.refuse
            .store(false, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(vault.get("a").unwrap(), Some(b"1".to_vec()));
    }

    #[test]
    fn a_key_without_the_file_is_an_empty_vault() {
        let dir = tempfile::tempdir().unwrap();
        let keys = Keys::default();
        (&keys).set(&[7; KEY]).unwrap();
        let vault = FileVault::new(&keys, dir.path());
        assert_eq!(vault.get("a").unwrap(), None);
        vault.set("a", b"1").unwrap();
        assert_eq!(*keys.key.lock().unwrap(), Some([7; KEY]));
    }
}
