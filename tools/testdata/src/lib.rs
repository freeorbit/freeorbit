//! Synthetic test data for Freeorbit. Nothing here is real personal data.
//! The process is in `docs/workflow/test-data-process.md`. Each plugin's spec is its
//! `docs/plugins/<plugin-id>/test-data/` folder, one file per flow area.
//!
//! The app never depends on this crate. Tests and the CLI do.

pub mod app;
pub mod areas;
pub mod coverage;
pub mod downlink;
pub mod e2e_files;
pub mod greenmail;
pub mod journeys;
pub mod rng;
#[cfg(test)]
mod scenario_cache;
pub mod scenarios;
pub mod stamp;
pub mod stand_in;
#[cfg(test)]
mod stub_model;
pub mod uplink;

use std::path::Path;
use std::sync::Arc;

use freeorbit_core::{Core, CoreError, MemorySecrets};
use freeorbit_plugin_api::Plugin;

pub use rng::Rng;
pub use scenarios::Scenario;

/// The seed a generator uses when the caller gives none.
pub const DEFAULT_SEED: u64 = 20_261_028;

/// One size profile and what `pnpm try` says about it.
pub struct ProfileInfo {
    pub name: &'static str,
    pub about: &'static str,
    /// Too slow to write for every E2E run. `e2e-files --slow` writes it too.
    pub slow: bool,
}

/// What a plugin puts on the shared GreenMail.
pub struct MailServerSeed {
    /// Mailbox users GreenMail makes for this plugin, each with its password.
    pub users: &'static [(&'static str, &'static str)],
    /// Fill those mailboxes over this IMAP port. Returns what to tell the person.
    pub fill: fn(u16) -> Result<String, String>,
}

/// One plugin's synthetic-data entry points. The command-line tool selects a
/// plugin before it asks for one of that plugin's profiles or fixtures.
pub struct TestDataPlugin {
    pub id: &'static str,
    /// The name `pnpm try` shows.
    pub name: &'static str,
    pub profiles: &'static [ProfileInfo],
    pub generate: fn(&str, &str, &Path, u64) -> Result<(), String>,
    /// The archive formats `generate` writes, such as `zip`. Empty with no profiles.
    pub formats: &'static [&'static str],
    pub write_fixtures: fn(&Path) -> Result<(), String>,
    pub shape_check: fn(&Path) -> Result<String, String>,
    /// Put an archive into an app data folder, as if the user chose it in
    /// the plugin, and read it when the flag is set. Returns what it did.
    pub choose_archive: fn(&Core, &Path, bool) -> Result<String, String>,
    /// This plugin's journey points.
    pub scenarios: fn() -> Vec<Scenario>,
    /// What to type where, for a scenario that needs the mail server.
    /// `{port}` is GreenMail's IMAP port.
    pub scenario_hint: fn(&str) -> Option<&'static str>,
    /// The day, `YYYY-MM-DD`, that a scenario of this plugin is built
    /// around, by scenario name. app-testing opens the app on that day, so
    /// due dates read as the spec means them. None means the real day.
    pub scenario_today: fn(&str) -> Option<&'static str>,
    /// True for a scenario of this plugin that turns the assistant on, so the
    /// AI-off check in scenarios.rs names no plugin (ARCH-011).
    pub scenario_ai_on: fn(&str) -> bool,
    /// None when this plugin puts nothing on the mail server.
    pub mail_server_seed: Option<MailServerSeed>,
    /// What the stand-in model answers for this plugin's screens, as TOML
    /// (`stand_in::Script`). None when no screen of it needs an answer.
    pub model_script: Option<&'static str>,
}

pub fn test_data_plugins() -> Vec<TestDataPlugin> {
    vec![uplink::plugin(), downlink::plugin()]
}

pub fn test_data_plugin(id: &str) -> Option<TestDataPlugin> {
    test_data_plugins()
        .into_iter()
        .find(|plugin| plugin.id == id)
}

/// The built-in plugins, as the shell registers them in
/// `apps/desktop/src-tauri/src/lib.rs`.
pub fn plugins() -> Vec<Arc<dyn Plugin>> {
    vec![
        Arc::new(freeorbit_uplink::Uplink::new()),
        Arc::new(freeorbit_downlink::Downlink::new()),
    ]
}

/// Open a data folder with the built-in plugins. Secrets stay in memory, so
/// test data never touches the OS keychain.
pub fn open(data_dir: &Path) -> Result<Core, CoreError> {
    Core::open(data_dir, plugins(), Arc::new(MemorySecrets::default()))
}

/// The file a scenario keeps its test sign-ins in, inside its data folder.
pub const TEST_SECRETS_FILE: &str = "test-secrets.json";

/// Open a data folder for a scenario the app will start from: secrets go to
/// `TEST_SECRETS_FILE` in the folder, which a debug app reads in place of the
/// keychain, so a test sign-in a scenario makes is still there.
pub fn open_for_app(data_dir: &Path) -> Result<Core, CoreError> {
    let secrets = freeorbit_core::FileSecrets::new(data_dir.join(TEST_SECRETS_FILE));
    Core::open(data_dir, plugins(), Arc::new(secrets))
}
