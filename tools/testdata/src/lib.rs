//! Synthetic test data for Dealphabet. Nothing here is real personal data.
//! The process is in `docs/process/test-data.md`. Each plugin's spec is its
//! `docs/plugins/<plugin-id>/test-data.md`.
//!
//! The app never depends on this crate. Tests and the CLI do.

pub mod degoogle_gmail;
pub mod rng;
pub mod scenarios;
pub mod stamp;

use std::path::Path;
use std::sync::Arc;

use dealphabet_core::{Core, CoreError, MemorySecrets};
use dealphabet_plugin_api::Plugin;

pub use rng::Rng;
pub use scenarios::Scenario;

/// The seed a generator uses when the caller gives none.
pub const DEFAULT_SEED: u64 = 20_261_028;

/// The built-in plugins, as the shell registers them in
/// `apps/desktop/src-tauri/src/lib.rs`.
pub fn plugins() -> Vec<Arc<dyn Plugin>> {
    vec![Arc::new(dealphabet_degoogle_gmail::DegoogleGmail::new())]
}

/// Open a data folder with the built-in plugins. Secrets stay in memory, so
/// test data never touches the OS keychain.
pub fn open(data_dir: &Path) -> Result<Core, CoreError> {
    Core::open(data_dir, plugins(), Arc::new(MemorySecrets::default()))
}
