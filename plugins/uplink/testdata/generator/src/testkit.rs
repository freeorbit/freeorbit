//! This plugin's scenarios by name, through the base crate's `testkit`
//! (D-APP-075).

use freeorbit_core::{Core, CoreError};
use freeorbit_testdata_base::testkit as kit;
use tempfile::TempDir;

pub use freeorbit_testdata_base::{fresh, Scenario};

pub fn find(name: &str) -> Option<Scenario> {
    kit::find(crate::plugin, name)
}

pub fn today_for(name: &str) -> Option<&'static str> {
    kit::today_for(crate::plugin, name)
}

pub fn build(name: &str) -> (TempDir, Core) {
    kit::build(crate::plugin, name, find)
}

pub fn script() -> Result<freeorbit_testdata_base::stand_in::Script, String> {
    kit::script(crate::plugin)
}

pub fn open(data_dir: &std::path::Path) -> Result<Core, CoreError> {
    kit::open(crate::plugin, data_dir)
}
