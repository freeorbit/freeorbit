#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error(
        "The system keychain is off, locked, or has no keyring to save into. Open your desktop's passwords app to unlock it or make one, then try again."
    )]
    Unavailable(String),
    #[error("The system keychain refused the request. Unlock it, then try again.")]
    Store(String),
}

/// Where credentials live. Core passes the OS keychain in the app and an
/// in-memory store in tests. Keys are scoped per plugin by [`crate::PluginContext`].
pub trait SecretStore: Send + Sync {
    fn get(&self, service: &str, key: &str) -> Result<Option<String>, SecretError>;
    fn set(&self, service: &str, key: &str, value: &str) -> Result<(), SecretError>;
    /// Deleting a key that is not there is not an error.
    fn delete(&self, service: &str, key: &str) -> Result<(), SecretError>;
}
