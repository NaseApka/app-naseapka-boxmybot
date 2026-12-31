//! Credential store of the system (spec entities.md): Credential Manager in
//! Windows, the keyring of the desktop on Linux (spec ubuntu.md §Náhrady),
//! the Keychain on a Mac (spec macos.md §Náhrady).
//! The only place for tokens and secrets. Every item has a common prefix, so uninstalling finds
//! all of them without the app's own files.

use std::sync::Arc;

pub trait Vault: Send + Sync {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, String>;
    fn set(&self, name: &str, value: &[u8]) -> Result<(), String>;
    /// A missing item is not an error.
    fn delete(&self, name: &str) -> Result<(), String>;
    /// Removes every item of the app.
    fn clear(&self) -> Result<(), String>;
}

pub fn open() -> Result<Arc<dyn Vault>, String> {
    #[cfg(target_os = "macos")]
    return mac::open();
    #[cfg(any(windows, target_os = "linux"))]
    return Ok(Arc::new(Noted(system::Credentials::open()?)));
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    Err("no credential store for this system yet".to_owned())
}

/// Tells every value that passes to the records, which then mask it.
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
struct Noted<V>(V);

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn note(value: &[u8]) {
    #[cfg(feature = "vm")]
    if let Ok(text) = std::str::from_utf8(value) {
        crate::logbook::secret(text);
    }
    #[cfg(not(feature = "vm"))]
    let _ = value;
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
impl<V: Vault> Vault for Noted<V> {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        let value = self.0.get(name)?;
        if let Some(value) = &value {
            note(value);
        }
        Ok(value)
    }

    fn set(&self, name: &str, value: &[u8]) -> Result<(), String> {
        note(value);
        self.0.set(name, value)
    }

    fn delete(&self, name: &str) -> Result<(), String> {
        self.0.delete(name)
    }

    fn clear(&self) -> Result<(), String> {
        self.0.clear()
    }
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
mod system {
    use std::collections::HashMap;

    #[cfg(target_os = "macos")]
    use apple_native_keyring_store::keychain::Store;
    use keyring_core::{Entry, Error, api::CredentialStoreApi};
    #[cfg(windows)]
    use windows_native_keyring_store::Store;
    #[cfg(target_os = "linux")]
    use zbus_secret_service_keyring_store::Store;

    const PREFIX: &str = "boxmybot/";

    /// What the store says, in words of the user where he can help.
    fn explain(e: Error) -> String {
        #[cfg(target_os = "linux")]
        if matches!(e, Error::PlatformFailure(_) | Error::NoStorageAccess(_)) {
            // The technical detail only to the log (U-122).
            crate::events::warning("core", "keyring-unavailable")
                .detail(e.to_string())
                .send();
            return crate::i18n::tr("vault-keyring");
        }
        e.to_string()
    }

    /// Runs the call with the store. The library for the keyring blocks on
    /// its own runtime, which panics on a thread of another one, also when
    /// the store is dropped there: the store lives only on its own thread.
    fn with_store<T: Send>(
        call: impl FnOnce(&Store) -> Result<T, Error> + Send,
    ) -> Result<T, Error> {
        let run = || call(&*Store::new()?);
        #[cfg(target_os = "linux")]
        return std::thread::scope(|scope| {
            scope
                .spawn(run)
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        });
        #[cfg(not(target_os = "linux"))]
        run()
    }

    pub struct Credentials;

    impl Credentials {
        pub fn open() -> Result<Self, String> {
            with_store(|_| Ok(Self)).map_err(explain)
        }

        fn entry(store: &Store, name: &str) -> Result<Entry, Error> {
            let target = format!("{PREFIX}{name}");
            // Local: the items belong to this computer, not to a roaming profile.
            #[cfg(windows)]
            let (service, modifiers) = (
                "BoxMyBot",
                HashMap::from([("target", target.as_str()), ("persistence", "Local")]),
            );
            #[cfg(target_os = "linux")]
            let (service, modifiers) = (PREFIX, HashMap::from([("label", target.as_str())]));
            // The login Keychain; service is the common prefix.
            #[cfg(target_os = "macos")]
            let (service, modifiers) = {
                let _ = &target;
                (PREFIX, HashMap::new())
            };
            store.build(service, name, Some(&modifiers))
        }

        fn all(store: &Store) -> Result<Vec<Entry>, Error> {
            #[cfg(windows)]
            let pattern = format!("^{PREFIX}");
            #[cfg(windows)]
            let search = HashMap::from([("pattern", pattern.as_str())]);
            #[cfg(not(windows))]
            let search = HashMap::from([("service", PREFIX)]);
            store.search(&search)
        }
    }

    impl super::Vault for Credentials {
        fn get(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
            match with_store(|s| Self::entry(s, name)?.get_secret()) {
                Ok(value) => Ok(Some(value)),
                Err(Error::NoEntry) => Ok(None),
                Err(e) => Err(explain(e)),
            }
        }

        fn set(&self, name: &str, value: &[u8]) -> Result<(), String> {
            with_store(|s| Self::entry(s, name)?.set_secret(value)).map_err(explain)
        }

        fn delete(&self, name: &str) -> Result<(), String> {
            match with_store(|s| Self::entry(s, name)?.delete_credential()) {
                Ok(()) | Err(Error::NoEntry) => Ok(()),
                Err(e) => Err(explain(e)),
            }
        }

        fn clear(&self) -> Result<(), String> {
            with_store(|s| {
                for entry in Self::all(s)? {
                    match entry.delete_credential() {
                        Ok(()) | Err(Error::NoEntry) => {}
                        Err(e) => return Err(e),
                    }
                }
                Ok(())
            })
            .map_err(explain)
        }
    }
}

/// On a Mac one key in the Keychain and the secrets in `vault.bin` (spec
/// macos.md §Tajemství); one vault per process, so the key is read once.
#[cfg(target_os = "macos")]
mod mac {
    use std::sync::{Arc, Mutex};

    use super::{Noted, Vault, system::Credentials};
    use crate::vault_file::{FileVault, KEY, KeyStore};

    const KEY_ITEM: &str = "vault-key";

    struct Keychain(Credentials);

    impl KeyStore for Keychain {
        fn get(&self) -> Result<Option<[u8; KEY]>, String> {
            match self.0.get(KEY_ITEM)? {
                None => Ok(None),
                Some(bytes) => bytes
                    .try_into()
                    .map(Some)
                    .map_err(|_| crate::i18n::tr("vault-unreadable")),
            }
        }
        fn set(&self, key: &[u8; KEY]) -> Result<(), String> {
            self.0.set(KEY_ITEM, key)
        }
        fn clear(&self) -> Result<(), String> {
            self.0.clear()
        }
    }

    static OPEN: Mutex<Option<Arc<dyn Vault>>> = Mutex::new(None);

    pub fn open() -> Result<Arc<dyn Vault>, String> {
        let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(vault) = &*open {
            return Ok(vault.clone());
        }
        let dir = crate::paths::dir(crate::paths::Kind::LocalData).map_err(|e| e.to_string())?;
        let vault: Arc<dyn Vault> =
            Arc::new(Noted(FileVault::new(Keychain(Credentials::open()?), &dir)));
        *open = Some(vault.clone());
        Ok(vault)
    }
}

/// In memory, for tests.
#[cfg(test)]
#[derive(Default)]
pub struct Memory(std::sync::Mutex<std::collections::BTreeMap<String, Vec<u8>>>);

#[cfg(test)]
impl Vault for Memory {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        Ok(self.0.lock().unwrap().get(name).cloned())
    }

    fn set(&self, name: &str, value: &[u8]) -> Result<(), String> {
        self.0.lock().unwrap().insert(name.into(), value.into());
        Ok(())
    }

    fn delete(&self, name: &str) -> Result<(), String> {
        self.0.lock().unwrap().remove(name);
        Ok(())
    }

    fn clear(&self) -> Result<(), String> {
        self.0.lock().unwrap().clear();
        Ok(())
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests {
    use super::*;

    /// Needs a running keyring, which the test container does not have:
    /// `BOXMYBOT_KEYRING=1 dbus-run-session …` (doc/development.md). On a Mac
    /// `BOXMYBOT_KEYRING=1` alone; it clears the items of the app.
    #[tokio::test]
    async fn keyring_keeps_replaces_and_clears() {
        if std::env::var_os("BOXMYBOT_KEYRING").is_none() {
            return;
        }
        let vault = open().unwrap();
        vault.clear().unwrap();
        assert_eq!(vault.get("a").unwrap(), None);
        vault.set("a", b"one").unwrap();
        vault.set("a", &[0, 255, 10]).unwrap();
        vault.set("b", b"two").unwrap();
        assert_eq!(vault.get("a").unwrap(), Some(vec![0, 255, 10]));
        vault.delete("a").unwrap();
        vault.delete("a").unwrap();
        assert_eq!(vault.get("a").unwrap(), None);
        assert_eq!(open().unwrap().get("b").unwrap(), Some(b"two".to_vec()));
        vault.clear().unwrap();
        assert_eq!(vault.get("b").unwrap(), None);
    }
}
