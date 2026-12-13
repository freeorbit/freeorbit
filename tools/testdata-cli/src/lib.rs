//! The `freeorbit-testdata` tool (D-APP-187): it reads the test-data specs,
//! checks their coverage and stamps, routes stories to journeys, and writes the
//! e2e files. The data itself is in `testdata/` and each plugin's `testdata/`;
//! `freeorbit-testdata-app` lists it all, and this crate re-exports that list.
//! Nothing here is real personal data.
//!
//! The app never depends on this crate. Tests and the CLI do.

pub mod areas;
pub mod coverage;
pub mod e2e_files;
pub mod journeys;
pub mod stamp;

pub use freeorbit_testdata_app::*;
