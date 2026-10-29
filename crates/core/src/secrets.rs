//! Credentials live only in the OS keychain: Secret Service on Linux,
//! Credential Manager on Windows. Tests use [`MemorySecrets`].
//!
//! [`TrackedSecrets`] writes each key a plugin sets into the app database, so
//! uninstall and delete data can remove those entries without asking the
//! keychain to list them (APP-07, APP-08).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub use dealphabet_plugin_api::{SecretError, SecretStore};
use keyring::v1::{Entry, Error as KeyringError};
use rusqlite::{params, Connection};

/// The service [`dealphabet_plugin_api::PluginContext`] uses for one plugin.
pub fn service_name(plugin_id: &str) -> String {
    format!("dealphabet.{plugin_id}")
}

fn plugin_id_from_service(service: &str) -> &str {
    service.strip_prefix("dealphabet.").unwrap_or(service)
}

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

/// Records `(plugin id, key)` in the app database around another store.
pub struct TrackedSecrets {
    inner: Arc<dyn SecretStore>,
    db: Arc<Mutex<Connection>>,
}

impl TrackedSecrets {
    pub fn new(inner: Arc<dyn SecretStore>, db: Arc<Mutex<Connection>>) -> Self {
        Self { inner, db }
    }

    fn db(&self) -> Result<std::sync::MutexGuard<'_, Connection>, SecretError> {
        self.db
            .lock()
            .map_err(|_| SecretError::Store("app database lock poisoned".into()))
    }
}

impl SecretStore for TrackedSecrets {
    fn get(&self, service: &str, key: &str) -> Result<Option<String>, SecretError> {
        self.inner.get(service, key)
    }

    fn set(&self, service: &str, key: &str, value: &str) -> Result<(), SecretError> {
        self.inner.set(service, key, value)?;
        self.db()?
            .execute(
                "INSERT INTO plugin_secret (plugin_id, key) VALUES (?1, ?2)
                 ON CONFLICT DO NOTHING",
                params![plugin_id_from_service(service), key],
            )
            .map_err(|err| SecretError::Store(err.to_string()))?;
        Ok(())
    }

    fn delete(&self, service: &str, key: &str) -> Result<(), SecretError> {
        self.inner.delete(service, key)?;
        self.db()?
            .execute(
                "DELETE FROM plugin_secret WHERE plugin_id = ?1 AND key = ?2",
                params![plugin_id_from_service(service), key],
            )
            .map_err(|err| SecretError::Store(err.to_string()))?;
        Ok(())
    }
}

/// Keeps a test data folder's secrets apart from the real ones. Every service
/// name `dealphabet.<plugin>` becomes `dealphabet-test-<tag>.<plugin>`, where
/// the tag is a hash of the data folder. The app wraps the keychain with this
/// for any data folder that is not the user's real one.
pub struct TestFolderSecrets {
    inner: Arc<dyn SecretStore>,
    prefix: String,
}

impl TestFolderSecrets {
    pub fn new(inner: Arc<dyn SecretStore>, data_dir: &std::path::Path) -> Self {
        let mut hash = 0xcbf29ce484222325u64;
        for byte in data_dir.to_string_lossy().as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        Self {
            inner,
            prefix: format!("dealphabet-test-{:08x}.", hash as u32),
        }
    }

    fn service(&self, service: &str) -> String {
        match service.strip_prefix("dealphabet.") {
            Some(rest) => format!("{}{rest}", self.prefix),
            None => format!("{}{service}", self.prefix),
        }
    }
}

impl SecretStore for TestFolderSecrets {
    fn get(&self, service: &str, key: &str) -> Result<Option<String>, SecretError> {
        self.inner.get(&self.service(service), key)
    }

    fn set(&self, service: &str, key: &str, value: &str) -> Result<(), SecretError> {
        self.inner.set(&self.service(service), key, value)
    }

    fn delete(&self, service: &str, key: &str) -> Result<(), SecretError> {
        self.inner.delete(&self.service(service), key)
    }
}
