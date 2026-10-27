#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("the system keychain is not available: {0}")]
    Unavailable(String),
    #[error("keychain error: {0}")]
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
