//! Freeorbit's test data as a whole (D-APP-187): the app's own seeded states
//! in `app`, the shell scenarios in `scenarios`, and every plugin's test data,
//! listed once in `test_data_plugins()`. Nothing here is real personal data.
//! The process is in `docs/workflow/test-data-process.md`, and the app's spec
//! is `docs/app/test-data/`.
//!
//! The app never depends on this crate (D-APP-186). The `freeorbit-testdata`
//! tool in `tools/testdata-cli` and tests do.

pub mod app;
pub mod scenarios;

pub use freeorbit_testdata_base::{
    greenmail, open, open_for_app, plugins, rng, stand_in, MailServerSeed, ProfileInfo, Rng,
    Scenario, Stamp, TestDataPlugin, DEFAULT_SEED, TEST_SECRETS_FILE,
};
pub use freeorbit_testdata_crosslink as crosslink;
pub use freeorbit_testdata_downlink as downlink;
pub use freeorbit_testdata_uplink as uplink;

/// Every plugin's test data, registered with the stand-ins as it is listed
/// (D-APP-075).
pub fn test_data_plugins() -> Vec<TestDataPlugin> {
    let all = vec![uplink::plugin(), downlink::plugin(), crosslink::plugin()];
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
