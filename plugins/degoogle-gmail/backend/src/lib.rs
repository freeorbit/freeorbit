//! De-Google Gmail. Stories are `GM-` in `docs/plugins/degoogle-gmail/`.

use std::sync::OnceLock;

use dealphabet_plugin_api::rusqlite::OptionalExtension;
use dealphabet_plugin_api::{Manifest, Migration, Plugin, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

const MANIFEST: &str = include_str!("../../manifest.toml");

const MIGRATIONS: &[Migration] = &["CREATE TABLE journey (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        status TEXT NOT NULL
    );"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum JourneyStatus {
    NotStarted,
    InProgress,
    Finished,
}

#[derive(Debug, Default)]
pub struct DegoogleGmail;

impl DegoogleGmail {
    pub fn new() -> Self {
        Self
    }
}

impl Plugin for DegoogleGmail {
    fn manifest(&self) -> &Manifest {
        static PARSED: OnceLock<Manifest> = OnceLock::new();
        PARSED.get_or_init(|| {
            Manifest::from_toml(MANIFEST).expect("plugins/degoogle-gmail/manifest.toml is valid")
        })
    }

    fn migrations(&self) -> &'static [Migration] {
        MIGRATIONS
    }
}

pub fn journey_status(ctx: &PluginContext) -> Result<JourneyStatus, PluginError> {
    ctx.with_db(|conn| {
        let status: Option<String> = conn
            .query_row("SELECT status FROM journey WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        Ok(match status.as_deref() {
            Some("in-progress") => JourneyStatus::InProgress,
            Some("finished") => JourneyStatus::Finished,
            _ => JourneyStatus::NotStarted,
        })
    })
}

/// Opening the plugin records the journey as in progress (APP-09).
/// A finished journey stays finished.
pub fn start_journey(ctx: &PluginContext) -> Result<JourneyStatus, PluginError> {
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO journey (id, status) VALUES (1, 'in-progress')
             ON CONFLICT(id) DO NOTHING",
            [],
        )?;
        Ok(())
    })?;
    journey_status(ctx)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dealphabet_core::{Core, MemorySecrets};

    use super::*;

    #[test]
    fn manifest_is_valid() {
        let manifest = DegoogleGmail::new().manifest().clone();
        assert_eq!(manifest.id, "degoogle-gmail");
        assert_eq!(manifest.story_prefix, "GM");
    }

    #[test]
    fn a_new_journey_is_not_started() {
        let dir = tempfile::tempdir().unwrap();
        let core = Core::open(
            dir.path(),
            vec![Arc::new(DegoogleGmail::new())],
            Arc::new(MemorySecrets::default()),
        )
        .unwrap();
        core.install("degoogle-gmail", &[]).unwrap();
        let ctx = core.context("degoogle-gmail").unwrap();
        assert_eq!(journey_status(&ctx).unwrap(), JourneyStatus::NotStarted);
        assert_eq!(start_journey(&ctx).unwrap(), JourneyStatus::InProgress);
        assert_eq!(start_journey(&ctx).unwrap(), JourneyStatus::InProgress);
    }
}
