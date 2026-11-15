//! The app's synthetic data, from docs/app/test-data/. Chunk 38g drew the
//! spec; 38i built the launch and plugin states, in `states`.
//!
//! `SPEC_UPDATED` is the `Updated:` line in the spec's README.
//! `GENERATOR_UPDATED` is the day this code was brought in line with it.
//! `SPEC_FINGERPRINT` is a hash of the spec folder without its rules or gaps.

pub mod folders;
pub mod guides;
pub mod models;
pub mod states;

pub const ID: &str = "app";
pub const SPEC_UPDATED: &str = "2026-11-16";
pub const GENERATOR_UPDATED: &str = "2026-11-16";
pub const SPEC_FINGERPRINT: &str = "2e81c3d7e7289bd2";
