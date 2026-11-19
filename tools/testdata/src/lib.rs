//! Synthetic test data for Freeorbit. Nothing here is real personal data.
//! The process is in `docs/workflow/test-data-process.md`. Each plugin's spec is its
//! `docs/plugins/<plugin-id>/test-data/` folder, one file per flow area.
//!
//! The app never depends on this crate. Tests and the CLI do.

pub mod app;
pub mod areas;
pub mod coverage;
pub mod e2e_files;
pub mod journeys;
pub mod scenarios;
pub mod stamp;

pub use freeorbit_testdata_base::{
    greenmail, open, open_for_app, plugins, rng, stand_in, MailServerSeed, ProfileInfo, Rng,
    Scenario, Stamp, TestDataPlugin, DEFAULT_SEED, TEST_SECRETS_FILE,
};
pub use freeorbit_testdata_downlink as downlink;
pub use freeorbit_testdata_uplink as uplink;

/// Every plugin's test data, registered with the stand-ins as it is listed
/// (D-APP-075).
pub fn test_data_plugins() -> Vec<TestDataPlugin> {
    let all = vec![uplink::plugin(), downlink::plugin()];
    for plugin in &all {
        freeorbit_testdata_base::register(*plugin);
    }
    all
}

/// One plugin's test data, by its id.
pub fn test_data_plugin(id: &str) -> Option<TestDataPlugin> {
    test_data_plugins()
        .into_iter()
        .find(|plugin| plugin.id == id)
}
