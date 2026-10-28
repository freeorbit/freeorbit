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
}

#[derive(Debug, thiserror::Error)]
pub enum PluginError {
    #[error("storage error: {0}")]
    Storage(#[from] rusqlite::Error),
    #[error("storage is in use by a crashed call")]
    StorageLock,
    #[error("could not read the file: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Secret(#[from] SecretError),
    #[error("{0}")]
    Other(String),
}
