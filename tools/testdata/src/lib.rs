//! Synthetic test data for Dealphabet. Nothing here is real personal data.
//! The process is in `docs/workflow/test-data-process.md`. Each plugin's spec is its
//! `docs/plugins/<plugin-id>/test-data.md`.
//!
//! The app never depends on this crate. Tests and the CLI do.

pub mod coverage;
pub mod degoogle_gmail;
pub mod greenmail;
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

/// One plugin's synthetic-data entry points. The command-line tool selects a
/// plugin before it asks for one of that plugin's profiles or fixtures.
pub struct TestDataPlugin {
    pub id: &'static str,
    pub profiles: &'static [&'static str],
    pub generate: fn(&str, &str, &Path, u64) -> Result<(), String>,
    pub write_fixtures: fn(&Path) -> Result<(), String>,
    pub shape_check: fn(&Path) -> Result<String, String>,
    /// Put an archive into an app data folder, as if the user chose it in
    /// the plugin, and read it when the flag is set. Returns what it did.
    pub choose_archive: fn(&Core, &Path, bool) -> Result<String, String>,
}

pub fn test_data_plugins() -> Vec<TestDataPlugin> {
    vec![degoogle_gmail::plugin()]
}

pub fn test_data_plugin(id: &str) -> Option<TestDataPlugin> {
    test_data_plugins()
        .into_iter()
        .find(|plugin| plugin.id == id)
}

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
