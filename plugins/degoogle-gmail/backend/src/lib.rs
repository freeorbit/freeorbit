//! De-Google Gmail. Stories are `GM-` in `docs/plugins/degoogle-gmail/`.

mod choice;
mod providers;

use std::sync::OnceLock;

use dealphabet_plugin_api::rusqlite::OptionalExtension;
use dealphabet_plugin_api::{Manifest, Migration, Plugin, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

pub use choice::{pick_provider, provider_choice, ProviderChoice, ProviderRow};

const MANIFEST: &str = include_str!("../../manifest.toml");

const MIGRATIONS: &[Migration] = &[
    "CREATE TABLE journey (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        status TEXT NOT NULL
    );",
    "CREATE TABLE provider_choice (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        privacy TEXT NOT NULL,
        price TEXT NOT NULL,
        domain TEXT NOT NULL,
        encryption TEXT NOT NULL,
        storage TEXT NOT NULL,
        provider_id TEXT
    );",
    "CREATE TABLE provider_pick (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        provider_id TEXT NOT NULL
    );
    INSERT INTO provider_pick (id, provider_id)
        SELECT 1, provider_id FROM provider_choice WHERE provider_id IS NOT NULL;
    DROP TABLE provider_choice;",
];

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

    fn installed() -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = Core::open(
            dir.path(),
            vec![Arc::new(DegoogleGmail::new())],
            Arc::new(MemorySecrets::default()),
        )
        .unwrap();
        core.install("degoogle-gmail", &[]).unwrap();
        (dir, core)
    }

    #[test]
    fn the_list_is_the_snapshot_in_file_order_with_nothing_picked() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        let choice = provider_choice(&ctx).unwrap();
        assert_eq!(choice.snapshot, "October 2026");
        assert_eq!(choice.picked_id, None);
        assert_eq!(
            choice
                .providers
                .iter()
                .map(|row| row.id.as_str())
                .collect::<Vec<_>>(),
            vec!["proton", "tuta", "mailfence", "zoho", "fastmail"]
        );
        for row in &choice.providers {
            for fact in [
                &row.privacy,
                &row.price,
                &row.domain,
                &row.encryption,
                &row.storage,
            ] {
                assert!(!fact.is_empty(), "{} is missing a fact", row.id);
            }
        }
    }

    #[test]
    fn picking_again_replaces_the_pick() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        let picked = pick_provider(&ctx, "mailfence").unwrap();
        assert_eq!(picked.picked_id.as_deref(), Some("mailfence"));
        let changed = pick_provider(&ctx, "zoho").unwrap();
        assert_eq!(changed.picked_id.as_deref(), Some("zoho"));
        assert_eq!(changed.providers.len(), 5);
    }

    #[test]
    fn an_unknown_provider_is_refused() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        assert!(pick_provider(&ctx, "no-such").is_err());
        assert_eq!(provider_choice(&ctx).unwrap().picked_id, None);
    }

    #[test]
    fn a_pick_from_the_questionnaire_survives_the_migration() {
        use dealphabet_plugin_api::rusqlite::Connection;

        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(MIGRATIONS[0]).unwrap();
        conn.execute_batch(MIGRATIONS[1]).unwrap();
        conn.execute(
            "INSERT INTO provider_choice VALUES (1, 'strong', 'skip', 'skip', 'skip', 'skip', 'tuta')",
            [],
        )
        .unwrap();
        conn.execute_batch(MIGRATIONS[2]).unwrap();
        let picked: String = conn
            .query_row(
                "SELECT provider_id FROM provider_pick WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(picked, "tuta");
    }
}
