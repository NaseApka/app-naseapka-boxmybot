//! Credential store of Windows (spec entities.md): the only place for
//! tokens and secrets. Every item has a common prefix, so uninstalling finds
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
    #[cfg(windows)]
    return Ok(Arc::new(system::CredentialManager::open()?));
    #[cfg(not(windows))]
    Err("the credential store is available only on Windows".to_owned())
}

#[cfg(windows)]
mod system {
    use std::collections::HashMap;

    use keyring_core::{Entry, Error, api::CredentialStoreApi};
    use windows_native_keyring_store::Store;

    const PREFIX: &str = "naseapka-mcp-buddy/";

    pub struct CredentialManager(std::sync::Arc<Store>);

    impl CredentialManager {
        pub fn open() -> Result<Self, String> {
            Store::new().map(Self).map_err(|e| e.to_string())
        }

        fn entry(&self, name: &str) -> Result<Entry, String> {
            let target = format!("{PREFIX}{name}");
            // Local: the items belong to this computer, not to a roaming profile.
            let modifiers = HashMap::from([("target", target.as_str()), ("persistence", "Local")]);
            self.0
                .build("MCP Buddy", name, Some(&modifiers))
                .map_err(|e| e.to_string())
        }
    }

    impl super::Vault for CredentialManager {
        fn get(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
            match self.entry(name)?.get_secret() {
                Ok(value) => Ok(Some(value)),
                Err(Error::NoEntry) => Ok(None),
                Err(e) => Err(e.to_string()),
            }
        }

        fn set(&self, name: &str, value: &[u8]) -> Result<(), String> {
            self.entry(name)?
                .set_secret(value)
                .map_err(|e| e.to_string())
        }

        fn delete(&self, name: &str) -> Result<(), String> {
            match self.entry(name)?.delete_credential() {
                Ok(()) | Err(Error::NoEntry) => Ok(()),
                Err(e) => Err(e.to_string()),
            }
        }

        fn clear(&self) -> Result<(), String> {
            let pattern = format!("^{PREFIX}");
            let found = self
                .0
                .search(&HashMap::from([("pattern", pattern.as_str())]));
            for entry in found.map_err(|e| e.to_string())? {
                match entry.delete_credential() {
                    Ok(()) | Err(Error::NoEntry) => {}
                    Err(e) => return Err(e.to_string()),
                }
            }
            Ok(())
        }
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
