//! Downlink's synthetic data, from docs/plugins/downlink/test-data/. Chunk
//! 38f built D17 to D34 here, one module per flow area on top of `shared`,
//! beside the old D1 to D16 in `scenarios.rs` and `seeded.rs`, which 38f2
//! retires. Downlink reads no archive and no mail server.
//!
//! `SPEC_UPDATED` is the `Updated:` line in the spec's README.
//! `GENERATOR_UPDATED` is the day this code was brought in line with it.
//! `SPEC_FINGERPRINT` is a hash of the spec folder without its rules.

pub mod ask;
pub mod fixtures;
pub mod follow_up;
pub mod hand_over;
pub mod manifest;
pub mod optional_ai;
pub mod overview;
#[cfg(test)]
mod plugin_tests;
pub mod prepare;
pub mod records;
pub mod scenarios;
mod seeded;
pub mod shared;
pub mod wait;

use std::path::Path;

use freeorbit_core::Core;

use crate::{ProfileInfo, TestDataPlugin};
use shared::sizes::{self, Profile};

pub const SPEC_UPDATED: &str = "2026-11-14";
/// The day this generator last matched the spec. Known gaps, for 38h: no
/// call loads a test company list, so `downlink-list-v2-arrived` is not
/// built; no undo, so Moss & Pike's part answer is not undone; one reminder
/// per request, so `downlink-rec-long-letters` has a complaint for the second.
pub const GENERATOR_UPDATED: &str = "2026-11-14";
pub const SPEC_FINGERPRINT: &str = "a9d1fb8fc4c6c37e";

const PROFILES: &[ProfileInfo] = &[
    ProfileInfo {
        name: "empty",
        about: "No companies or requests, and list v1 of 30 entries",
        slow: false,
    },
    ProfileInfo {
        name: "small",
        about: "p-uk: 12 companies, 16 requests, about 60 events, list v1 of 30",
        slow: false,
    },
    ProfileInfo {
        name: "medium",
        about: "p-uk: 60 companies, 90 requests, about 450 events, lists v1 and v2 of 300, an Uplink payload of 40",
        slow: false,
    },
    ProfileInfo {
        name: "large",
        about: "p-uk: 500 companies, 1,200 requests, about 10,000 events, a list of 5,000, an Uplink payload of 400",
        slow: false,
    },
];

pub fn plugin() -> TestDataPlugin {
    TestDataPlugin {
        id: freeorbit_downlink::ID,
        name: "Downlink",
        profiles: PROFILES,
        formats: &["json"],
        generate,
        write_fixtures: fixtures::write_fixtures,
        shape_check,
        choose_archive,
        scenarios: scenarios::all,
        scenario_hint: |_| None,
        scenario_today: |name| Some(scenarios::today(name)),
        mail_server_seed: None,
        model_script: Some(include_str!("../../models/downlink.toml")),
    }
}

/// Write a profile's manifest at `out`, and beside it its company lists and
/// any Uplink payload: `<stem>-companies-v1.toml`, `-v2`, `<stem>-payload.json`.
fn generate(profile: &str, format: &str, out: &Path, seed: u64) -> Result<(), String> {
    if format != "json" {
        return Err(
            "Downlink writes json: a manifest, with its lists and payload beside it".into(),
        );
    }
    let Some(profile) = Profile::parse(profile) else {
        let names: Vec<_> = PROFILES.iter().map(|p| p.name).collect();
        return Err(format!("profile must be one of: {}", names.join(", ")));
    };
    let seed = shared::seed_or_default(seed);
    let plan = sizes::plan(profile, seed);
    let write = |path: &Path, text: String| {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("wrote {} ({}, seed {seed})", path.display(), profile.name());
        Ok::<(), String>(())
    };
    write(out, manifest::pretty(&sizes::manifest(&plan)))?;
    let stem = out.with_extension("");
    let beside = |suffix: &str| std::path::PathBuf::from(format!("{}-{suffix}", stem.display()));
    let (_, _, _, entries, payload) = profile.counts();
    let versions: &[u8] = if profile == Profile::Medium {
        &[1, 2]
    } else {
        &[1]
    };
    for version in versions {
        let text = shared::companies::list_toml(*version, entries, seed);
        write(&beside(&format!("companies-v{version}.toml")), text)?;
    }
    if payload > 0 {
        write(
            &beside("payload.json"),
            manifest::pretty(&sizes::payload(profile, seed)),
        )?;
    }
    Ok(())
}

fn shape_check(_path: &Path) -> Result<String, String> {
    Err("Downlink reads no outside file to check the shape of.".into())
}

fn choose_archive(_core: &Core, _path: &Path, _read_it: bool) -> Result<String, String> {
    Err("Downlink reads no archive.".into())
}
