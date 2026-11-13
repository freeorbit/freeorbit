//! Downlink's synthetic data, from docs/plugins/downlink/test-data/.
//! Chunk 27 needs only journey points: Downlink reads no archive and no mail
//! server. Datasets and fixtures arrive with the chunks that use them.

#[cfg(test)]
mod plugin_tests;
pub mod scenarios;
mod seeded;

use std::path::Path;

use freeorbit_core::Core;

use crate::TestDataPlugin;

pub const SPEC_UPDATED: &str = "2026-11-09";
pub const GENERATOR_UPDATED: &str = "2026-11-09";
pub const SPEC_FINGERPRINT: &str = "904ee32951d23e11";

pub fn plugin() -> TestDataPlugin {
    TestDataPlugin {
        id: freeorbit_downlink::ID,
        name: "Downlink",
        profiles: &[],
        formats: &[],
        generate,
        write_fixtures,
        shape_check,
        choose_archive,
        scenarios: scenarios::all,
        scenario_hint: |_| None,
        scenario_today: |_| Some(scenarios::TODAY),
        mail_server_seed: None,
        model_script: Some(include_str!("../../models/downlink.toml")),
    }
}

fn generate(_profile: &str, _format: &str, _out: &Path, _seed: u64) -> Result<(), String> {
    Err("Downlink has no size profiles yet. Its company list ships with the plugin.".into())
}

fn write_fixtures(_out: &Path) -> Result<(), String> {
    Err("Downlink has no fixtures yet. They arrive with the chunks that use them.".into())
}

fn shape_check(_path: &Path) -> Result<String, String> {
    Err("Downlink reads no outside file to check the shape of.".into())
}

fn choose_archive(_core: &Core, _path: &Path, _read_it: bool) -> Result<String, String> {
    Err("Downlink reads no archive.".into())
}
