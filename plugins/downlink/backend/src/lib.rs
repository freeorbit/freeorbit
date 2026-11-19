//! Downlink: ask companies what they hold about you, and keep every deadline.
//! The plugin writes each request and keeps its dates. It never sends
//! anything. See docs/plugins/downlink/architecture.md.

mod assistant;
mod companies;
mod dates;
mod export;
mod laws;
mod migrations;
mod remove;
mod requests;
mod residence;
#[cfg(test)]
mod test_support;

use std::sync::OnceLock;

use freeorbit_plugin_api::{
    AssistantDraft, AssistantTopic, HandoverFields, HandoverReceipt, Manifest, Masked, Migration,
    Plugin, PluginContext, PluginError,
};
use serde::Serialize;
use specta::Type;

pub use assistant::{
    draft as assistant_draft, topic as assistant_topic, REPLY_ACTION, REWORD_ACTION, RIGHTS_ACTION,
};
pub use companies::handover::{last as last_handover, Handover};
pub use companies::list::{
    load_test_list, parse as parse_company_list, shipped as shipped_companies, CompanyList,
    ListedCompany,
};
pub use companies::mine::{
    my_companies, pick as pick_companies, save_own, Contact, MyCompany, Origin, OwnSaved,
};
pub use companies::own::{check_own, OwnCompany, OwnProblems};
pub use companies::search::{search as search_companies, ListMatch, ListSearch};
pub use dates::{due_date, BadDate, Date};
pub use export::{export, write_export, Target, EXPORT_FILE};
pub use freeorbit_plugin_api::JourneyStatus;
pub use laws::{
    shipped as shipped_laws, Country, IdRule, Law, Laws, LetterParts, Regulator, Right, RightId,
    Rule,
};
pub use remove::{removal, remove, Removal};
pub use requests::{
    check_again, close, default_check, due_preview, letter_check, mark, mark_sent, new_choices,
    reopen, request, requests, save_follow_file, save_letter_file, set_check, set_dates,
    set_details, set_draft, set_letter, set_rights, start_request, undo, ways, AnswerCount,
    Attachment, CloseOutcome, Closed, Deadline, DefaultCheck, Details, Draft, Due, Event,
    EventKind, FollowView, LastAnswer, LetterCheck, MoveNote, NewChoices, Offer, Periods,
    RequestMark, RequestRow, RequestView, RightChoice, SentBy, Status, LETTER_FILE,
};
pub use residence::{
    country_choices, residence, set_residence, CountryChoice, LawView, RegulatorView, Residence,
    StateView,
};

pub const ID: &str = "downlink";

const MANIFEST: &str = include_str!("../../manifest.toml");

/// Where the user lives and how many companies are on the list. The page
/// takes each block's requests from the Requests list (DR-01).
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

    fn instructions(&self) -> Option<&str> {
        Some(include_str!("../../data/assistant.md"))
    }

    fn assistant_topic(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        subject: &str,
    ) -> Result<Option<AssistantTopic>, PluginError> {
        assistant::topic(ctx, action_id, subject)
    }

    fn assistant_draft(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        subject: &str,
    ) -> Result<Option<AssistantDraft>, PluginError> {
        assistant::draft(ctx, action_id, subject)
    }

    fn assistant_masked(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        subject: &str,
    ) -> Result<Vec<Masked>, PluginError> {
        assistant::masked(ctx, action_id, subject)
    }

    fn handover_receive(
        &self,
        ctx: &PluginContext,
        kind: &str,
        from: &str,
        day: &str,
        items: &[HandoverFields],
    ) -> Result<HandoverReceipt, PluginError> {
        companies::handover::receive(ctx, kind, from, day, items)
    }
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
        assert_eq!(ctx.journey_status().unwrap(), JourneyStatus::NotStarted);
        assert_eq!(ctx.start_journey().unwrap(), JourneyStatus::InProgress);
        let view = overview(&ctx).unwrap();
        assert!(view.residence.is_none());
        assert_eq!(view.companies, 0);
    }

    #[test]
    fn where_you_live_is_kept_and_can_change() {
        // R-DR-86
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
        // R-DR-06
        let manifest = Downlink::new().manifest().clone();
        assert_eq!(manifest.id, ID);
        assert_eq!(manifest.story_prefix, "DR");
        assert!(manifest.hosts.is_empty() && manifest.accounts.is_empty());
    }
}
