//! Credentials live only in the OS keychain: Secret Service on Linux,
//! Credential Manager on Windows. Tests use [`MemorySecrets`].
//!
//! [`TrackedSecrets`] writes each key a plugin sets into the app database, so
//! uninstall and delete data can remove those entries without asking the
//! keychain to list them (APP-07, APP-08).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub use freeorbit_plugin_api::{SecretError, SecretStore};
use keyring::v1::{Entry, Error as KeyringError};
use rusqlite::{params, Connection};

/// Every key a plugin saved, as `(plugin_id, key)`, from the list
/// [`TrackedSecrets`] keeps in `db`. Never a value.
pub(crate) fn saved_keys(db: &Connection) -> rusqlite::Result<Vec<(String, String)>> {
    db.prepare("SELECT ifnull(plugin_id, 'app'), secret_name FROM keychain_entry ORDER BY 1, 2")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// The service [`freeorbit_plugin_api::PluginContext`] uses for one plugin.
pub fn service_name(plugin_id: &str) -> String {
    format!("freeorbit.{plugin_id}")
}

fn plugin_id_from_service(service: &str) -> &str {
    service.strip_prefix("freeorbit.").unwrap_or(service)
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

/// Secrets in one JSON file, for a test data folder only. A debug build uses
/// it when a scenario names the file, so a test sign-in is kept without the
/// keychain, and apps run side by side keep apart. A release build never
/// makes one.
pub struct FileSecrets {
    path: std::path::PathBuf,
    lock: Mutex<()>,
}

impl FileSecrets {
    /// A store in the JSON file at `path`, made only for a test data folder.
    pub fn new(path: std::path::PathBuf) -> Self {
        Self {
            path,
            lock: Mutex::new(()),
        }
    }

    fn read(&self) -> Result<std::collections::BTreeMap<String, String>, SecretError> {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => {
                serde_json::from_str(&text).map_err(|err| SecretError::Store(err.to_string()))
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Default::default()),
            Err(err) => Err(SecretError::Store(err.to_string())),
        }
    }

    fn change(
        &self,
        edit: impl FnOnce(&mut std::collections::BTreeMap<String, String>),
    ) -> Result<(), SecretError> {
        let _held = self
            .lock
            .lock()
            .map_err(|_| SecretError::Store("file store lock poisoned".into()))?;
        let mut values = self.read()?;
        edit(&mut values);
        let text = serde_json::to_string_pretty(&values)
            .map_err(|err| SecretError::Store(err.to_string()))?;
        // Written beside the file and renamed over it, so a read, which takes
        // no lock, sees the old file or the new one, never half of one (ERR-061).
        let fresh = self.path.with_extension("json.tmp");
        std::fs::write(&fresh, text)
            .and_then(|()| std::fs::rename(&fresh, &self.path))
            .map_err(|err| SecretError::Store(err.to_string()))
    }

    fn name(service: &str, key: &str) -> String {
        format!("{service}/{key}")
    }
}

impl SecretStore for FileSecrets {
    fn get(&self, service: &str, key: &str) -> Result<Option<String>, SecretError> {
        Ok(self.read()?.get(&Self::name(service, key)).cloned())
    }

    fn set(&self, service: &str, key: &str, value: &str) -> Result<(), SecretError> {
        self.change(|values| {
            values.insert(Self::name(service, key), value.to_owned());
        })
    }

    fn delete(&self, service: &str, key: &str) -> Result<(), SecretError> {
        self.change(|values| {
            values.remove(&Self::name(service, key));
        })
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

/// The keychain entry's plugin: None for the app's own, such as the cloud key.
fn entry_owner(service: &str) -> Option<String> {
    let plugin_id = plugin_id_from_service(service);
    (plugin_id != freeorbit_plugin_api::RESERVED_ID).then(|| plugin_id.to_owned())
}

impl SecretStore for TrackedSecrets {
    fn get(&self, service: &str, key: &str) -> Result<Option<String>, SecretError> {
        self.inner.get(service, key)
    }

    fn set(&self, service: &str, key: &str, value: &str) -> Result<(), SecretError> {
        self.inner.set(service, key, value)?;
        self.db()?
            .execute(
                "INSERT INTO keychain_entry (plugin_id, secret_name) VALUES (?1, ?2)
                 ON CONFLICT DO NOTHING",
                params![entry_owner(service), key],
            )
            .map_err(|err| SecretError::Store(err.to_string()))?;
        Ok(())
    }

    fn delete(&self, service: &str, key: &str) -> Result<(), SecretError> {
        self.inner.delete(service, key)?;
        self.db()?
            .execute(
                "DELETE FROM keychain_entry WHERE ifnull(plugin_id, '') = ?1 AND secret_name = ?2",
                params![entry_owner(service).unwrap_or_default(), key],
            )
            .map_err(|err| SecretError::Store(err.to_string()))?;
        Ok(())
    }
}

/// Keeps a test data folder's secrets apart from the real ones. Every service
/// name `freeorbit.<plugin>` becomes `freeorbit-test-<tag>.<plugin>`, where
/// the tag is a hash of the data folder. The app wraps the keychain with this
/// for any data folder that is not the user's real one.
pub struct TestFolderSecrets {
    inner: Arc<dyn SecretStore>,
    prefix: String,
}

impl TestFolderSecrets {
    /// Wrap `inner` so each test data folder gets its own entries: names are
    /// prefixed with a hash of `data_dir`.
    pub fn new(inner: Arc<dyn SecretStore>, data_dir: &std::path::Path) -> Self {
        let mut hash = 0xcbf29ce484222325u64;
        for byte in data_dir.to_string_lossy().as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        Self {
            inner,
            prefix: format!("freeorbit-test-{:08x}.", hash as u32),
        }
    }

    fn service(&self, service: &str) -> String {
        match service.strip_prefix("freeorbit.") {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_store_keeps_secrets_between_opens_and_forgets_a_deleted_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test-secrets.json");
        FileSecrets::new(path.clone())
            .set("freeorbit.uplink", "password", "dlph-1")
            .unwrap();
        let again = FileSecrets::new(path);
        assert_eq!(
            again
                .get("freeorbit.uplink", "password")
                .unwrap()
                .as_deref(),
            Some("dlph-1")
        );
        again.delete("freeorbit.uplink", "password").unwrap();
        assert_eq!(again.get("freeorbit.uplink", "password").unwrap(), None);
    }
}
