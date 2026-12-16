//! Crosslink's synthetic data, from docs/plugins/crosslink/test-data/. CH-97
//! builds the personas' Prepare states; the exports, their size profiles, and
//! the fixtures come with CH-98, which first reads a file.
//!
//! `SPEC_UPDATED` is the `Updated:` line in the spec's README.
//! `GENERATOR_UPDATED` is the day this code was brought in line with it.
//! `SPEC_FINGERPRINT` is a hash of the spec folder without its rules or gaps.

pub mod personas;
pub mod prepare;
pub mod scenarios;
pub mod testkit;

use std::path::Path;

pub(crate) use freeorbit_testdata_base::{Scenario, Stamp, TestDataPlugin};

pub const SPEC_UPDATED: &str = "2026-12-15";
/// The day this generator last matched the spec.
pub const GENERATOR_UPDATED: &str = "2026-12-16";
pub const SPEC_FINGERPRINT: &str = "af146133e0f0f4a9";

pub fn plugin() -> TestDataPlugin {
    TestDataPlugin {
        id: freeorbit_crosslink::ID,
        name: "Crosslink",
        stamp: Stamp {
            spec_updated: SPEC_UPDATED,
            generator_updated: GENERATOR_UPDATED,
            spec_fingerprint: SPEC_FINGERPRINT,
        },
        // The size profiles are exports, which CH-98 first reads.
        profiles: &[],
        formats: &[],
        generate,
        write_fixtures,
        shape_check: None,
        choose_archive: None,
        scenarios: scenarios::all,
        scenario_hint: |_| None,
        scenario_today: |name| name.starts_with("pw-").then_some(personas::TODAY),
        scenario_ai_on: |_| false,
        mail_server_seed: None,
        model_script: None,
    }
}

fn generate(_profile: &str, _format: &str, _out: &Path, _seed: u64) -> Result<(), String> {
    Err("Crosslink has no size profiles yet: its exports come with CH-98.".into())
}

/// No stored fixture yet: CH-98 writes the first, the exports.
fn write_fixtures(_out: &Path) -> Result<(), String> {
    Ok(())
}
