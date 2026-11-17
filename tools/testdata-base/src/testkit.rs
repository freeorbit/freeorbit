//! A plugin's scenarios by name, for its tests and for the tool, which lists
//! every plugin's (D-APP-075). Each plugin's `testkit.rs` names its plugin
//! and calls these. A scenario is built once a run and copied for each test
//! (37i).

use std::path::Path;

use freeorbit_core::{Core, CoreError};
use tempfile::TempDir;

use crate::{Scenario, TestDataPlugin};

/// The plugin's scenario named `name`.
pub fn find(plugin: fn() -> TestDataPlugin, name: &str) -> Option<Scenario> {
    crate::find_in((plugin().scenarios)(), name)
}

/// The day the plugin's scenario `name` is built around, if it names one.
pub fn today_for(plugin: fn() -> TestDataPlugin, name: &str) -> Option<&'static str> {
    find(plugin, name)?;
    (plugin().scenario_today)(name)
}

/// The plugin's scenario `name` in a new folder, from the run's cache, with
/// the plugin registered so the stand-ins serve it. `find` is the plugin's
/// own lookup.
pub fn build(
    plugin: fn() -> TestDataPlugin,
    name: &str,
    find: fn(&str) -> Option<Scenario>,
) -> (TempDir, Core) {
    crate::register(plugin());
    crate::scenario_cache::build(name, find)
}

/// Every registered plugin's model script, with the plugin registered first,
/// for a test that reads the script without building a scenario.
pub fn script(plugin: fn() -> TestDataPlugin) -> Result<crate::stand_in::Script, String> {
    crate::register(plugin());
    crate::stand_in::Script::all()
}

/// A data folder opened with the built-in plugins, secrets in memory, with
/// the plugin registered.
pub fn open(plugin: fn() -> TestDataPlugin, data_dir: &Path) -> Result<Core, CoreError> {
    crate::register(plugin());
    crate::open(data_dir)
}
