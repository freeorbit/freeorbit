//! Credentials live only in the OS keychain: Secret Service on Linux,
//! Credential Manager on Windows, the login Keychain on macOS. Tests use
//! [`MemorySecrets`].
//!
//! [`TrackedSecrets`] writes each key a plugin sets into the app database, so
//! uninstall and delete data can remove those entries without asking the
//! keychain to list them (APP-07, APP-08).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub use freeorbit_plugin_api::{SecretError, SecretStore};
use keyring::v1::{Entry, Error as KeyringError};
use rusqlite::Connection;

/// Every key a plugin saved, as `(plugin_id, key)`, from the list
/// [`TrackedSecrets`] keeps in `db`. Never a value.
pub(crate) fn saved_keys(db: &Connection) -> Result<Vec<(String, String)>, crate::CoreError> {
    crate::storage::plugins::keychain_entries(db)
}

/// The service [`freeorbit_plugin_api::PluginContext`] uses for one plugin.
pub fn service_name(plugin_id: &str) -> String {
    format!("freeorbit.{plugin_id}")
}

fn plugin_id_from_service(service: &str) -> &str {
    service.strip_prefix("freeorbit.").unwrap_or(service)
}

/// The OS keychain. After it refuses (off, locked, or the unlock was
/// cancelled), it is not asked again for [`REFUSAL_HOLD`], so one page that
/// reads several keys brings the desktop's unlock prompt up once, not once
/// per read (CH-73).
#[derive(Debug, Default)]
pub struct KeyringSecrets {
    refused: Mutex<Option<(Instant, String)>>,
}

/// How long a refusal answers for the keychain without asking it again.
const REFUSAL_HOLD: Duration = Duration::from_secs(10);

impl KeyringSecrets {
    /// Run `call` unless the keychain refused within the hold, and remember
    /// a refusal it gives.
    fn gate<T>(
        &self,
        now: Instant,
        call: impl FnOnce() -> Result<T, SecretError>,
    ) -> Result<T, SecretError> {
        if let Ok(slot) = self.refused.lock() {
            if let Some((at, text)) = slot.as_ref() {
                if now.duration_since(*at) < REFUSAL_HOLD {
                    return Err(SecretError::Unavailable(text.clone()));
                }
            }
        }
        let result = call();
        if let Ok(mut slot) = self.refused.lock() {
            *slot = match &result {
                Err(SecretError::Unavailable(text)) => Some((now, text.clone())),
                _ => None,
            };
        }
        result
    }
}

/// A keychain failure as the refusal the user sees: the store's own sentence,
/// which says what to do (MOD-391).
pub(crate) fn keychain_refused(err: SecretError) -> crate::CoreError {
    crate::CoreError::Refused(err.to_string())
}

/// A keychain that is off, locked, or has no default keyring is Unavailable,
/// with a sentence that says what to do; the Secret Service reports a
/// missing keyring as no access, as it does a locked one (Q-159).
fn keychain_error(err: KeyringError) -> SecretError {
    match err {
        KeyringError::NoDefaultStore | KeyringError::NoStorageAccess(_) => {
            SecretError::Unavailable(err.to_string())
        }
        other => SecretError::Store(other.to_string()),
    }
}

impl KeyringSecrets {
    fn entry(service: &str, key: &str) -> Result<Entry, SecretError> {
        Entry::new(service, key).map_err(keychain_error)
    }
}

impl SecretStore for KeyringSecrets {
    fn get(&self, service: &str, key: &str) -> Result<Option<String>, SecretError> {
        self.gate(Instant::now(), || {
            match Self::entry(service, key)?.get_password() {
                Ok(value) => Ok(Some(value)),
                Err(KeyringError::NoEntry) => Ok(None),
                Err(err) => Err(keychain_error(err)),
            }
        })
    }

    fn set(&self, service: &str, key: &str, value: &str) -> Result<(), SecretError> {
        self.gate(Instant::now(), || {
            Self::entry(service, key)?
                .set_password(value)
                .map_err(keychain_error)
        })
    }

    fn delete(&self, service: &str, key: &str) -> Result<(), SecretError> {
        self.gate(Instant::now(), || {
            match Self::entry(service, key)?.delete_credential() {
                Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
                Err(err) => Err(keychain_error(err)),
            }
        })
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
fn entry_owner(service: &str) -> Option<&str> {
    crate::storage::owner_of(plugin_id_from_service(service))
}

impl SecretStore for TrackedSecrets {
    fn get(&self, service: &str, key: &str) -> Result<Option<String>, SecretError> {
        self.inner.get(service, key)
    }

    fn set(&self, service: &str, key: &str, value: &str) -> Result<(), SecretError> {
        self.inner.set(service, key, value)?;
        crate::storage::plugins::add_keychain_entry(&*self.db()?, entry_owner(service), key)
            .map_err(|err| SecretError::Store(err.to_string()))?;
        Ok(())
    }

    fn delete(&self, service: &str, key: &str) -> Result<(), SecretError> {
        self.inner.delete(service, key)?;
        crate::storage::plugins::remove_keychain_entry(&*self.db()?, entry_owner(service), key)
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
    fn after_a_refusal_the_keychain_is_not_asked_again_until_the_hold_ends() {
        let store = KeyringSecrets::default();
        let start = Instant::now();
        let refused =
            || -> Result<(), SecretError> { Err(SecretError::Unavailable("locked".into())) };
        assert!(store.gate(start, refused).is_err());

        let mut asked = false;
        let held = store.gate(start + Duration::from_secs(2), || {
            asked = true;
            Ok(())
        });
        assert!(!asked, "a second read in the hold does not prompt again");
        assert!(matches!(held, Err(SecretError::Unavailable(text)) if text == "locked"));

        let later = store.gate(start + REFUSAL_HOLD + Duration::from_secs(1), || Ok(()));
        assert!(later.is_ok(), "after the hold the keychain is asked again");
        assert!(store
            .gate(start + REFUSAL_HOLD + Duration::from_secs(2), || Ok(()))
            .is_ok());
    }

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
