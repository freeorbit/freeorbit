//! Downlink: ask companies what they hold about you, and keep every deadline.
//! The plugin writes each request and keeps its dates. It never sends
//! anything. See docs/plugins/downlink/architecture.md.

mod companies;
mod dates;
mod laws;
mod migrations;
mod requests;
mod residence;

use std::sync::OnceLock;

use freeorbit_plugin_api::{Manifest, Migration, Plugin, PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

pub use companies::list::{
    parse as parse_company_list, shipped as shipped_companies, CompanyList, ListedCompany,
};
pub use companies::mine::{
    my_companies, pick as pick_companies, remove_company, requests_for, save_own, Contact,
    MyCompany, Origin, OwnSaved,
};
pub use companies::own::{check_own, OwnCompany, OwnProblems};
pub use companies::search::{search as search_companies, ListMatch, ListSearch};
pub use dates::{due_date, BadDate, Date};
pub use freeorbit_plugin_api::JourneyStatus;
pub use laws::{
    shipped as shipped_laws, Country, IdRule, Law, Laws, LetterParts, Regulator, Right, RightId,
    Rule,
};
pub use requests::{
    due_preview, mark_sent, new_choices, request, requests, save_letter_file, set_details,
    set_letter, set_rights, start_request, ways, Details, Due, NewChoices, Offer, RequestRow,
    RequestView, RightChoice, SentBy, LETTER_FILE,
};
pub use residence::{
    country_choices, residence, set_residence, CountryChoice, LawView, RegulatorView, Residence,
    StateView,
};

pub const ID: &str = "downlink";

const MANIFEST: &str = include_str!("../../manifest.toml");

/// What the overview shows (DR-01). Due dates, late, and follow-up counts
/// come with chunks 30 and 31.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DownlinkOverview")]
pub struct Overview {
    pub residence: Option<Residence>,
    pub companies: u32,
    /// Requests and companies not asked yet, whose letter is not sent.
    pub not_sent: u32,
    pub sent: u32,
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

/// What the overview shows, read afresh on each open (DR-01).
pub fn overview(ctx: &PluginContext) -> Result<Overview, PluginError> {
    let companies: u32 = ctx.with_db(|conn| {
        Ok(conn.query_row("SELECT COUNT(*) FROM company", [], |row| row.get(0))?)
    })?;
    let rows = requests(ctx)?;
    let sent = rows.iter().filter(|row| row.sent_on.is_some()).count() as u32;
    Ok(Overview {
        residence: residence(ctx)?,
        companies,
        not_sent: rows.len() as u32 - sent,
        sent,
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
        assert_eq!(ctx.journey_status().unwrap(), JourneyStatus::NotStarted);
        assert_eq!(ctx.start_journey().unwrap(), JourneyStatus::InProgress);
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
