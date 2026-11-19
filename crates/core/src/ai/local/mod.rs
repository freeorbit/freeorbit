//! The model the app downloads and runs on this machine: the vetted list,
//! the download, what the machine can hold, and the runner (MOD-207).

pub mod catalog;
mod fetch;
pub(crate) mod machine;
pub mod models;
pub(crate) mod runner;
