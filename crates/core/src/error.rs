use dealphabet_plugin_api::{Capability, PluginError};

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("cannot use the data folder: {0}")]
    Io(#[from] std::io::Error),
    #[error("storage error: {0}")]
    Storage(#[from] rusqlite::Error),
    #[error("storage migration failed: {0}")]
    Migration(#[from] rusqlite_migration::Error),
    #[error("storage is in use by a crashed call")]
    StorageLock,
    #[error("two plugins use the id `{0}`")]
    DuplicatePlugin(String),
    /// A required install line was declined, so nothing was installed (APP-04).
    #[error("{0}")]
    RequiredLine(String),
    #[error("no permission line `{0}`")]
    UnknownLine(String),
    /// A backup, a restore, or a folder move the user can correct.
    #[error("{0}")]
    Refused(String),
    #[error(transparent)]
    Permission(#[from] PermissionError),
    #[error(transparent)]
    Plugin(#[from] PluginError),
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PermissionError {
    #[error("no plugin with the id `{0}`")]
    UnknownPlugin(String),
    #[error("plugin `{0}` is not installed")]
    NotInstalled(String),
    #[error("plugin `{0}` is turned off")]
    TurnedOff(String),
    #[error("plugin `{plugin}` did not declare {capability:?}")]
    NotDeclared {
        plugin: String,
        capability: Capability,
    },
}
