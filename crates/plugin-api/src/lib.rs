//! The contract between Dealphabet core and a plugin.
//!
//! A built-in plugin implements [`Plugin`] and ships a `manifest.toml`. Core gives
//! it a [`PluginContext`] scoped to that plugin. A plugin depends on this crate
//! only, never on core, the shell, or another plugin.

mod context;
mod error;
mod jobs;
mod manifest;
mod secrets;

pub use context::PluginContext;
pub use error::{ManifestError, PluginError};
pub use jobs::{Checkpoint, JobId, JobState};
pub use manifest::{AccountAccess, AccountRequest, AiTool, Capability, HostRequest, Manifest};
pub use rusqlite;
pub use secrets::{SecretError, SecretStore};

/// A migration is one SQL batch. Migrations run in order and are never edited
/// once released; a change is a new migration at the end.
pub type Migration = &'static str;

/// A built-in plugin.
pub trait Plugin: Send + Sync {
    /// The parsed `manifest.toml`. This is what the permission prompt shows.
    fn manifest(&self) -> &Manifest;

    /// Schema migrations for this plugin's own SQLite file.
    fn migrations(&self) -> &'static [Migration] {
        &[]
    }
}
