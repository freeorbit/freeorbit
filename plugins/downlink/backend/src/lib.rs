//! Downlink: ask companies what they hold about you, and keep every deadline.
//! The plugin writes each request and keeps its dates. It never sends
//! anything. See docs/plugins/downlink/architecture.md.

mod dates;
mod laws;
mod migrations;
mod residence;

use std::sync::OnceLock;

use freeorbit_plugin_api::rusqlite::OptionalExtension;
use freeorbit_plugin_api::{Manifest, Migration, Plugin, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

pub use dates::{due_date, BadDate, Date};
pub use laws::{shipped as shipped_laws, Country, IdRule, Law, Laws, Regulator, Rule};
pub use residence::{
    country_choices, residence, set_residence, CountryChoice, LawView, RegulatorView, Residence,
    StateView,
};

pub const ID: &str = "downlink";

const MANIFEST: &str = include_str!("../../manifest.toml");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
#[serde(rename = "DownlinkJourneyStatus")]
pub enum JourneyStatus {
    NotStarted,
    InProgress,
    Finished,
}

/// What the overview shows (DR-01). The rest of its counts come with the
/// chunks that build requests (chunks 29 to 31).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DownlinkOverview")]
pub struct Overview {
    pub residence: Option<Residence>,
    pub companies: u32,
}

#[derive(Debug, Default)]
pub struct Downlink;

impl Downlink {
    pub fn new() -> Self {
        Self
    }
}

impl Plugin for Downlink {
    fn manifest(&self) -> &Manifest {
        static PARSED: OnceLock<Manifest> = OnceLock::new();
        PARSED.get_or_init(|| {
            Manifest::from_toml(MANIFEST).expect("plugins/downlink/manifest.toml is valid")
        })
    }

    fn migrations(&self) -> &'static [Migration] {
        migrations::MIGRATIONS
    }
}

/// Whether the journey has started, from the plugin's own database.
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

/// What the overview shows, read afresh on each open (DR-01).
pub fn overview(ctx: &PluginContext) -> Result<Overview, PluginError> {
    let companies: u32 = ctx.with_db(|conn| {
        Ok(conn.query_row("SELECT COUNT(*) FROM company", [], |row| row.get(0))?)
    })?;
    Ok(Overview {
        residence: residence(ctx)?,
        companies,
    })
}

/// A core with this plugin installed, in a folder that goes with the handle.
#[cfg(test)]
pub(crate) fn installed() -> (tempfile::TempDir, freeorbit_core::Core) {
    use std::sync::Arc;

    use freeorbit_core::{Core, MemorySecrets};

    let dir = tempfile::tempdir().unwrap();
    let core = Core::open(
        dir.path(),
        vec![Arc::new(Downlink::new())],
        Arc::new(MemorySecrets::default()),
    )
    .unwrap();
    core.install(ID, &[]).unwrap();
    (dir, core)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_plugin_has_no_residence_and_no_companies() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        assert_eq!(journey_status(&ctx).unwrap(), JourneyStatus::NotStarted);
        assert_eq!(start_journey(&ctx).unwrap(), JourneyStatus::InProgress);
        let view = overview(&ctx).unwrap();
        assert!(view.residence.is_none());
        assert_eq!(view.companies, 0);
    }

    #[test]
    fn where_you_live_is_kept_and_can_change() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "DE", Some("DE-BY")).unwrap();
        let kept = residence(&ctx).unwrap().unwrap();
        assert_eq!(kept.state.as_deref(), Some("DE-BY"));
        // Moving to a country with no states drops the state.
        set_residence(&ctx, "NL", None).unwrap();
        let kept = overview(&ctx).unwrap().residence.unwrap();
        assert_eq!((kept.country.as_str(), kept.state), ("NL", None));
        // A country not covered is kept, with no law.
        set_residence(&ctx, "CA", None).unwrap();
        assert!(residence(&ctx).unwrap().unwrap().law.is_none());
        // A refused pick leaves the last one.
        assert!(set_residence(&ctx, "DE", None).is_err());
        assert_eq!(residence(&ctx).unwrap().unwrap().country, "CA");
    }

    #[test]
    fn manifest_is_valid() {
        let manifest = Downlink::new().manifest().clone();
        assert_eq!(manifest.id, ID);
        assert_eq!(manifest.story_prefix, "DR");
        assert!(manifest.hosts.is_empty() && manifest.accounts.is_empty());
    }
}
