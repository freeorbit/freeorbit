//! The shared parts of Freeorbit's synthetic test data (D-APP-075): the
//! stand-ins, GreenMail, the seeded random source, the scenario and plugin
//! types, and the scenario cache. Each plugin's test data is its own crate,
//! at `plugins/<id>/tools/testdata`, and the `freeorbit-testdata` tool lists
//! them all. Nothing here is real personal data.
//!
//! The app never depends on this crate. Tests and the tool do.

pub mod greenmail;
pub mod rng;
pub mod scenario_cache;
pub mod stand_in;
pub mod stub_model;
pub mod testkit;

use std::path::Path;
use std::sync::{Arc, Mutex};

use freeorbit_core::{Core, CoreError, MemorySecrets};
use freeorbit_plugin_api::Plugin;

pub use rng::Rng;

/// The seed a generator uses when the caller gives none.
pub const DEFAULT_SEED: u64 = 20_261_028;

/// A JSON value as a fixture file holds it: pretty, with a final newline.
pub fn pretty_json(value: &serde_json::Value) -> String {
    let mut text = serde_json::to_string_pretty(value).unwrap_or_default();
    text.push('\n');
    text
}

/// A SHA-256 digest in lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// One seeded app state, built into an empty data folder.
#[derive(Clone, Copy)]
pub struct Scenario {
    pub name: &'static str,
    pub about: &'static str,
    /// The journey states from the plugin's test-data spec that this
    /// scenario holds, so `journeys` can say which journey starts here.
    pub states: &'static [&'static str],
    pub build: fn(&Core) -> Result<(), CoreError>,
}

/// The scenario named `name` in `list`.
pub fn find_in(list: Vec<Scenario>, name: &str) -> Option<Scenario> {
    list.into_iter().find(|s| s.name == name)
}

/// First run finished: the privacy promise accepted and the setup done
/// (APP-46), where a plugin's states start.
pub fn fresh(core: &Core) -> Result<(), CoreError> {
    core.accept_privacy()?;
    core.set_setup_step(freeorbit_core::SetupStep::Done)?;
    Ok(())
}

/// One size profile and what `pnpm try` says about it.
#[derive(Clone, Copy)]
pub struct ProfileInfo {
    pub name: &'static str,
    pub about: &'static str,
    /// Too slow to write for every E2E run. `e2e-files --slow` writes it too.
    pub slow: bool,
}

/// What a plugin puts on the shared GreenMail.
#[derive(Clone, Copy)]
pub struct MailServerSeed {
    /// Mailbox users GreenMail makes for this plugin, each with its password.
    pub users: &'static [(&'static str, &'static str)],
    /// Fill those mailboxes over this IMAP port. Returns what to tell the person.
    pub fill: fn(u16) -> Result<String, String>,
}

/// The dates and hash that say a generator still matches its area's
/// test-data spec, checked in `freeorbit-testdata`'s `stamp.rs`.
#[derive(Clone, Copy)]
pub struct Stamp {
    /// The `Updated:` line in the spec's README.
    pub spec_updated: &'static str,
    /// The day the generator was brought in line with the spec.
    pub generator_updated: &'static str,
    /// A hash of the spec folder without its rules or gaps.
    pub spec_fingerprint: &'static str,
}

/// Report an outside file's shape, with no value from it.
pub type ShapeCheck = fn(&Path) -> Result<String, String>;

/// Put an archive into an app data folder, as if the user chose it in the
/// plugin, and read it when the flag is set. Returns what it did.
pub type ChooseArchive = fn(&Core, &Path, bool) -> Result<String, String>;

/// One plugin's synthetic-data entry points. The command-line tool selects a
/// plugin before it asks for one of that plugin's profiles or fixtures.
#[derive(Clone, Copy)]
pub struct TestDataPlugin {
    pub id: &'static str,
    /// The name `pnpm try` shows.
    pub name: &'static str,
    /// Where this plugin's generator stands against its spec.
    pub stamp: Stamp,
    pub profiles: &'static [ProfileInfo],
    pub generate: fn(&str, &str, &Path, u64) -> Result<(), String>,
    /// The archive formats `generate` writes, such as `zip`. Empty with no profiles.
    pub formats: &'static [&'static str],
    pub write_fixtures: fn(&Path) -> Result<(), String>,
    /// None when this plugin reads no outside file.
    pub shape_check: Option<ShapeCheck>,
    /// None when this plugin reads no archive.
    pub choose_archive: Option<ChooseArchive>,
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

fn registry() -> &'static Mutex<Vec<TestDataPlugin>> {
    static PLUGINS: Mutex<Vec<TestDataPlugin>> = Mutex::new(Vec::new());
    &PLUGINS
}

/// Add a plugin to this process's list, once, so the stand-in model and
/// GreenMail serve it. The tool registers every plugin; a plugin's own tests
/// register only theirs (D-APP-075).
pub fn register(plugin: TestDataPlugin) {
    let mut list = registry().lock().unwrap_or_else(|p| p.into_inner());
    if !list.iter().any(|p| p.id == plugin.id) {
        list.push(plugin);
    }
}

/// The plugins registered in this process, in the order they came.
pub fn test_data_plugins() -> Vec<TestDataPlugin> {
    registry().lock().unwrap_or_else(|p| p.into_inner()).clone()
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
