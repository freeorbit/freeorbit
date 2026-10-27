//! Credentials live only in the OS keychain: Secret Service on Linux,
//! Credential Manager on Windows. Tests use [`MemorySecrets`].

use std::collections::HashMap;
use std::sync::Mutex;

pub use dealphabet_plugin_api::{SecretError, SecretStore};
use keyring::v1::{Entry, Error as KeyringError};

#[derive(Debug, Default)]
pub struct KeyringSecrets;

impl KeyringSecrets {
    fn entry(service: &str, key: &str) -> Result<Entry, SecretError> {
        Entry::new(service, key).map_err(|err| match err {
            KeyringError::NoDefaultStore | KeyringError::NoStorageAccess(_) => {
                SecretError::Unavailable(err.to_string())
            }
            other => SecretError::Store(other.to_string()),
        })
    }
}

impl SecretStore for KeyringSecrets {
    fn get(&self, service: &str, key: &str) -> Result<Option<String>, SecretError> {
        match Self::entry(service, key)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(KeyringError::NoEntry) => Ok(None),
            Err(err) => Err(SecretError::Store(err.to_string())),
        }
    }

    fn set(&self, service: &str, key: &str, value: &str) -> Result<(), SecretError> {
        Self::entry(service, key)?
            .set_password(value)
            .map_err(|err| SecretError::Store(err.to_string()))
    }

    fn delete(&self, service: &str, key: &str) -> Result<(), SecretError> {
        match Self::entry(service, key)?.delete_credential() {
            Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
            Err(err) => Err(SecretError::Store(err.to_string())),
        }
    }
}

/// Keyed by (service, key).
type SecretMap = HashMap<(String, String), String>;

#[derive(Debug, Default)]
pub struct MemorySecrets {
    values: Mutex<SecretMap>,
}

impl MemorySecrets {
    fn values(&self) -> Result<std::sync::MutexGuard<'_, SecretMap>, SecretError> {
        self.values
            .lock()
            .map_err(|_| SecretError::Store("memory store lock poisoned".into()))
    }
}

impl SecretStore for MemorySecrets {
    fn get(&self, service: &str, key: &str) -> Result<Option<String>, SecretError> {
        Ok(self
            .values()?
            .get(&(service.to_owned(), key.to_owned()))
            .cloned())
    }

    fn set(&self, service: &str, key: &str, value: &str) -> Result<(), SecretError> {
        self.values()?
            .insert((service.to_owned(), key.to_owned()), value.to_owned());
        Ok(())
    }

    fn delete(&self, service: &str, key: &str) -> Result<(), SecretError> {
        self.values()?.remove(&(service.to_owned(), key.to_owned()));
        Ok(())
    }
}
