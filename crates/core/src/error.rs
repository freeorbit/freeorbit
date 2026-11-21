use freeorbit_plugin_api::{Capability, PluginError};

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("The app could not use its data folder. Check the disk has room, then try again.")]
    Io(#[from] std::io::Error),
    #[error("The app could not read its saved data. Restart it and try again.")]
    Storage(#[from] rusqlite::Error),
    #[error("The app could not update its saved data. Restore a backup, or install the version you had.")]
    Migration(#[from] rusqlite_migration::Error),
    #[error("The app could not reach its saved data. Restart it and try again.")]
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
    #[error("This plugin is turned off. Turn it on in the Catalog, then try again.")]
    TurnedOff(String),
    #[error("plugin `{plugin}` did not declare {capability:?}")]
    NotDeclared {
        plugin: String,
        capability: Capability,
    },
    /// The sender or the receiver did not declare this kind, or they share no field (APP-37).
    #[error("`{from}` and `{to}` did not both declare a hand-over of `{kind}`")]
    HandoverNotDeclared {
        from: String,
        to: String,
        kind: String,
    },
}

/// A store's failure, as a plugin call reports it: storage stays storage,
/// and anything else is its sentence (MOD-264).
impl From<CoreError> for PluginError {
    fn from(error: CoreError) -> Self {
        match error {
            CoreError::Storage(error) => PluginError::Storage(error),
            CoreError::StorageLock => PluginError::StorageLock,
            CoreError::Io(error) => PluginError::Io(error),
            CoreError::Plugin(error) => error,
            other => PluginError::Other(other.to_string()),
        }
    }
}
