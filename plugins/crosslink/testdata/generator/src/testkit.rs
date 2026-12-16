//! This plugin's scenarios by name, through the base crate's `testkit`
//! (D-APP-075).

use freeorbit_core::Core;
use freeorbit_testdata_base::testkit as kit;
use tempfile::TempDir;

pub use freeorbit_testdata_base::{fresh, Scenario};

pub fn find(name: &str) -> Option<Scenario> {
    kit::find(crate::plugin, name)
}

pub fn build(name: &str) -> (TempDir, Core) {
    kit::build(crate::plugin, name, find)
}
