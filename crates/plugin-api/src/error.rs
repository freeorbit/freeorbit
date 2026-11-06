use crate::secrets::SecretError;

#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
    #[error("manifest is not valid TOML: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("plugin id `{0}` must be lowercase letters, digits, and hyphens")]
    BadId(String),
    #[error("story prefix `{0}` must be uppercase letters")]
    BadStoryPrefix(String),
    #[error("`{0}` is declared twice")]
    Duplicate(String),
    #[error("hand-over `{0}` needs a lowercase kind and distinct lowercase fields")]
    BadHandover(String),
}

#[derive(Debug, thiserror::Error)]
pub enum PluginError {
    #[error("The app could not read its saved data. Restart it and try again.")]
    Storage(#[from] rusqlite::Error),
    #[error("The app could not reach its saved data. Restart it and try again.")]
    StorageLock,
    #[error("The app could not read or write that file. Check it is still there and the disk has room, then try again.")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Secret(#[from] SecretError),
    #[error("{0}")]
    Other(String),
}

/// A sentence for the user, from code that has no other kind of failure.
impl From<String> for PluginError {
    fn from(text: String) -> Self {
        PluginError::Other(text)
    }
}
