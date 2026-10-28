//! Synthetic data for De-Google Gmail. Takeout profiles, the enumerated scan
//! mailbox, and the Gmail journey scenarios live here.
//!
//! `SPEC_UPDATED` is the `Updated:` line in
//! `docs/plugins/degoogle-gmail/test-data.md`. `GENERATOR_UPDATED` is the day
//! this code was brought in line with that spec. `SPEC_FINGERPRINT` is a hash
//! of every byte of the spec, so a later edit on the same day still fails
//! the check in `stamp.rs`.

pub const SPEC_UPDATED: &str = "2026-10-28";
pub const GENERATOR_UPDATED: &str = "2026-10-29";
pub const SPEC_FINGERPRINT: &str = "062bc853572f2c86";

pub mod d17;
pub mod scenarios;
pub mod takeout;

#[cfg(test)]
mod scan;
