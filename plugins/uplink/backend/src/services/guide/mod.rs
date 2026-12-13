//! The guide on an open service (GM-16, GM-31, GM-34, APP-24). A guide has
//! four task tabs, and each is a guide of its own: our sections from the
//! catalog, or the user's own sections or pasted note. The user can add tasks
//! of their own after ours. An own guide is stored per tab in `own_guide`, with
//! a fingerprint of our sections on that tab when they saved it. When ours no
//! longer match it, "Our guide was updated" shows on that tab.

use std::collections::BTreeSet;

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::services::catalog::{
    is_web_address, Catalog, Category, GuideBody, GuideLink, GuideSection, GuideSource, Service,
    TaskGuide, TaskId,
};
use crate::services::scan::FoundService;

mod stored;
mod tasks;
mod tidy;

use stored::load_all;
#[cfg(test)]
use stored::parse;
pub(crate) use stored::{own_guides, OwnTab};
pub(crate) use tasks::all_own_tasks;
pub use tasks::{
    add_task, add_task_with, remove_task, remove_task_with, rename_task, rename_task_with,
};
use tasks::{own_tasks, require_tab};
pub(crate) use tidy::label_or_address;
use tidy::tidy;
pub use tidy::web_address;

/// What a user reads when their saved guide no longer parses.
const UNREADABLE_GUIDE: &str = "Your saved guide could not be read. Clear it, then write it again.";
/// The longest task name kept, far past any real one.
const MAX_TASK_NAME: usize = 300;

/// What the user wrote: sections, or one pasted note. Never both (GM-31).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum OwnGuide {
    Sections {
        sections: Vec<GuideSection>,
        /// From a saved proposal. A guide written by hand has none.
        #[serde(default)]
        sources: Vec<GuideSource>,
    },
    Note {
        note: String,
    },
}

/// Which guide a checklist row shows. The row line says "No guide yet" or
/// "Your own guide".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum GuideState {
    Ours,
    Yours,
    /// The assistant found one that is not checked yet, and there is no own
    /// guide (GM-38).
    Found,
    /// The user flagged one of its guides as wrong (GM-39.2).
    Flagged,
    /// No guide, but a Shopping or Newsletters service whose mail has an
    /// unsubscribe link, which its Unsubscribe tab offers: not a gap, so the
    /// row shows no mark (GM-16.21, D-GM-238).
    Unsubscribe,
    None,
}

/// A guide the assistant found for one tab (GM-38), shown with its mark.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FoundTab {
    /// Empty when the pages it read did not cover this task.
    pub sections: Vec<GuideSection>,
    pub sources: Vec<GuideSource>,
    /// `YYYY-MM-DD`, the day it was found, in the user's zone.
    pub found: String,
    /// `YYYY-MM-DD`, the day the user marked it checked.
    pub checked: Option<String>,
    /// Newer than ours by calendar day, so it opens first; the same day, ours
    /// does (GM-38.9, GM-38.11).
    pub newer_than_ours: bool,
}

/// What our guide holds on one tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum OurTask {
    /// Our sections are on this tab.
    Covered,
    /// The pages behind our guide do not cover this task.
    NotCovered,
    /// We have no guide for this task.
    None,
}

/// One task tab of an open service (GM-16).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GuideTab {
    /// `change-email`, `other-emails`, `unsubscribe`, `delete-account`, or
    /// `own-<n>` for a task the user added.
    pub id: String,
    pub label: String,
    /// The user added this task. They can rename and remove it.
    pub added: bool,
    /// The suggested task (GM-34). At most one tab is.
    pub suggested: bool,
    pub ours: OurTask,
    /// Our sections. Empty unless `ours` is covered.
    pub shipped: Vec<GuideSection>,
    pub shipped_sources: Vec<GuideSource>,
    /// `YYYY-MM-DD`, when our guide for this task was last checked.
    pub checked: Option<String>,
    pub own: Option<OwnGuide>,
    /// Our sections on this tab changed since the user saved theirs.
    pub ours_updated: bool,
    /// A guide the assistant found for this tab (GM-38).
    pub found: Option<FoundTab>,
    /// The user's flag on our guide or the found guide (GM-39.2).
    pub flag: Option<crate::services::guide_store::flags::GuideFlag>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ServiceGuide {
    pub organization: String,
    /// Ours in order, then the user's own.
    pub tabs: Vec<GuideTab>,
    /// The tab that opens first: the suggested one, or Change email.
    pub opens: String,
    /// The service's help page, for a tab our sources do not cover.
    pub help: Option<String>,
    /// The unsubscribe link from the user's own newest mail that has one,
    /// shown on the Unsubscribe tab above any guide (GM-16). It never leaves
    /// this computer.
    pub from_mail: Option<MailUnsubscribe>,
}

/// An unsubscribe link the scan kept from the user's own mail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MailUnsubscribe {
    /// An `https` address, or a `mailto` address when the mail had no web link.
    pub link: String,
    /// The date of the mail it came from, as the scan read it.
    pub date: String,
    /// True when the link is off the service's site, so the tab marks it as
    /// the assistant marks a link (GM-16.17).
    pub off_site: bool,
}

/// The kept unsubscribe link for one organization, as the guide shows it.
fn mail_unsubscribe(
    ctx: &PluginContext,
    organization: &str,
) -> Result<Option<MailUnsubscribe>, PluginError> {
    Ok(
        crate::services::scan::unsubscribe_for(ctx, organization)?.map(|kept| MailUnsubscribe {
            link: kept.link,
            date: kept.date,
            off_site: kept.off_site,
        }),
    )
}

impl ServiceGuide {
    /// One tab, by id.
    pub fn tab(&self, id: &str) -> Option<&GuideTab> {
        self.tabs.iter().find(|tab| tab.id == id)
    }
}

/// The task to suggest for a service (GM-34): the one its guide names, or one
/// from its category. A guide naming a task that is never suggested falls back.
pub fn suggested_task(service: Option<&Service>, category: Category) -> Option<TaskId> {
    if let Some(named) = service
        .and_then(|s| s.suggested)
        .filter(|t| t.can_be_suggested())
    {
        return Some(named);
    }
    match category {
        Category::Newsletters | Category::Shopping => Some(TaskId::Unsubscribe),
        Category::Unsorted => None,
        _ => Some(TaskId::ChangeEmail),
    }
}

/// The shipped service behind a row. An added name matches by name (GM-32).
pub(crate) fn shipped_for<'a>(row: &FoundService, catalog: &'a Catalog) -> Option<&'a Service> {
    let domains: BTreeSet<String> = row.domains.iter().cloned().collect();
    let addresses: BTreeSet<String> = row.addresses.iter().cloned().collect();
    service_for(
        row.added,
        &row.name,
        &row.organization,
        &domains,
        &addresses,
        catalog,
    )
}

/// The one lookup of a row's shipped service, for the list and the open service.
fn service_for<'a>(
    added: bool,
    name: &str,
    organization: &str,
    domains: &BTreeSet<String>,
    addresses: &BTreeSet<String>,
    catalog: &'a Catalog,
) -> Option<&'a Service> {
    if added {
        catalog.named(name)
    } else {
        catalog.hit(organization, domains, addresses)
    }
}

/// Our guide for one task: its sections, its pages, and the day it was last
/// checked. A task guide with no date of its own takes the service's, and a
/// check's newer date and pages win over the shipped ones (GM-39.9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OurGuide {
    pub(crate) sections: Vec<GuideSection>,
    pub(crate) sources: Vec<GuideSource>,
    pub(crate) checked: Option<String>,
}

/// Our guide for a task, borrowed from the catalog, if it covers it. The one
/// place this is decided (MOD-200).
fn our_parts(
    service: &Service,
    task: TaskId,
) -> Option<(&[GuideSection], &[GuideSource], Option<&str>)> {
    match task {
        TaskId::ChangeEmail if service.sections.is_empty() => None,
        TaskId::ChangeEmail => Some((
            &service.sections,
            &service.sources,
            service.checked.as_deref(),
        )),
        other => match service.task(other) {
            Some(TaskGuide::Covered {
                sections,
                sources,
                checked,
            }) => Some((
                sections,
                sources,
                checked.as_deref().or(service.checked.as_deref()),
            )),
            _ => None,
        },
    }
}

/// Whether our guide covers a task, with nothing copied (PERF-042).
pub(crate) fn covers(service: &Service, task: TaskId) -> bool {
    our_parts(service, task).is_some()
}

/// The day our guide for a task was last checked, a check's newer day
/// winning: None when ours does not cover it, Some(None) when it has no day.
pub(crate) fn our_checked(
    service: &Service,
    task: TaskId,
    recheck: Option<&crate::services::guide_store::flags::CheckedOurs>,
) -> Option<Option<String>> {
    let (_, _, checked) = our_parts(service, task)?;
    Some(match recheck {
        Some(again) if checked.is_none_or(|day| again.checked.as_str() > day) => {
            Some(again.checked.clone())
        }
        _ => checked.map(str::to_owned),
    })
}

/// Our guide for a task, if it covers it, copied with a check's newer day and
/// pages (GM-39.9).
pub(crate) fn our_guide(
    service: &Service,
    task: TaskId,
    recheck: Option<&crate::services::guide_store::flags::CheckedOurs>,
) -> Option<OurGuide> {
    let (sections, sources, checked) = our_parts(service, task)?;
    let mut guide = OurGuide {
        sections: sections.to_vec(),
        sources: sources.to_vec(),
        checked: checked.map(str::to_owned),
    };
    if let Some(again) = recheck {
        if guide
            .checked
            .as_deref()
            .is_none_or(|day| again.checked.as_str() > day)
        {
            guide.checked = Some(again.checked.clone());
            guide.sources = again.sources.clone();
        }
    }
    Some(guide)
}

/// Whether the user's own guide covers a built-in task.
pub(crate) fn has_own(tabs: Option<&Vec<OwnTab>>, task: TaskId) -> bool {
    tabs.is_some_and(|tabs| {
        tabs.iter()
            .any(|tab| !tab.added && tab.label == task.label() && tab.guide.is_some())
    })
}

/// Our sections, sources, and date for a task, and what our guide holds for it.
fn ours_for(
    service: Option<&Service>,
    task: TaskId,
    recheck: Option<&crate::services::guide_store::flags::CheckedOurs>,
) -> (OurTask, Vec<GuideSection>, Vec<GuideSource>, Option<String>) {
    let Some(service) = service else {
        return (OurTask::None, Vec::new(), Vec::new(), None);
    };
    match our_guide(service, task, recheck) {
        Some(ours) => (OurTask::Covered, ours.sections, ours.sources, ours.checked),
        None if task != TaskId::ChangeEmail
            && matches!(service.task(task), Some(TaskGuide::NotCovered)) =>
        {
            (OurTask::NotCovered, Vec::new(), Vec::new(), None)
        }
        None => (OurTask::None, Vec::new(), Vec::new(), None),
    }
}

/// Our sections on a tab, for its fingerprint. A task the user added has none.
fn shipped_on(service: Option<&Service>, tab: &str) -> Vec<GuideSection> {
    TaskId::parse(tab)
        .map(|task| ours_for(service, task, None).1)
        .unwrap_or_default()
}

/// What the open service shows, against the shipped catalog.
pub fn service_guide(ctx: &PluginContext, organization: &str) -> Result<ServiceGuide, PluginError> {
    service_guide_with(ctx, organization, crate::services::catalog::shipped())
}

/// `service_guide` with the catalog passed in, as after a plugin update.
pub fn service_guide_with(
    ctx: &PluginContext,
    organization: &str,
    catalog: &Catalog,
) -> Result<ServiceGuide, PluginError> {
    let (service, category) = shipped_service(ctx, organization, catalog)?;
    let suggested = suggested_task(service, category);
    let stored = load_all(ctx, organization)?;
    // Only this service's rows, read by its key (PERF-019).
    let found = crate::services::guide_store::found::found_guides_of(ctx, organization)?;
    let flags = crate::services::guide_store::flags::flags_of(ctx, organization)?;
    let rechecked = crate::services::guide_store::flags::checked_ours_of(ctx, organization)?;
    let mut tabs = Vec::new();
    for task in TaskId::ALL {
        let key = (organization.to_owned(), task);
        let (ours, shipped, shipped_sources, checked) =
            ours_for(service, task, rechecked.get(&key));
        let ours_day = checked.clone();
        let saved = stored.get(task.id());
        tabs.push(GuideTab {
            id: task.id().to_owned(),
            label: task.label().to_owned(),
            added: false,
            suggested: suggested == Some(task),
            ours_updated: !shipped.is_empty()
                && saved.is_some_and(|(_, seen)| *seen != fingerprint(&shipped)),
            ours,
            shipped,
            shipped_sources,
            checked,
            own: saved.map(|(guide, _)| guide.clone()),
            found: found
                .get(&(organization.to_owned(), task.id().to_owned()))
                .map(|guide| found_tab(guide, ours_day.clone())),
            flag: flags.get(&key).cloned(),
        });
    }
    for (id, name) in own_tasks(ctx, organization)? {
        let id_for_found = id.clone();
        tabs.push(GuideTab {
            own: stored.get(&id).map(|(guide, _)| guide.clone()),
            id,
            label: name,
            added: true,
            suggested: false,
            ours: OurTask::None,
            shipped: Vec::new(),
            shipped_sources: Vec::new(),
            checked: None,
            ours_updated: false,
            // A guide found for a task the user added (GM-36.4); it has no
            // guide of ours to be newer than.
            found: found
                .get(&(organization.to_owned(), id_for_found.clone()))
                .map(|guide| found_tab(guide, None)),
            flag: None,
        });
    }
    Ok(ServiceGuide {
        organization: organization.to_owned(),
        tabs,
        opens: suggested.unwrap_or(TaskId::ChangeEmail).id().to_owned(),
        help: service.and_then(|s| s.help.clone()),
        from_mail: mail_unsubscribe(ctx, organization)?,
    })
}

/// Save the user's guide on one tab. Blank sections and buttons are dropped.
/// With nothing left it works like Clear.
pub fn save_guide(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
    guide: OwnGuide,
) -> Result<ServiceGuide, PluginError> {
    save_guide_with(
        ctx,
        organization,
        tab,
        guide,
        crate::services::catalog::shipped(),
    )
}

/// `save_guide` with the catalog passed in.
pub fn save_guide_with(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
    guide: OwnGuide,
    catalog: &Catalog,
) -> Result<ServiceGuide, PluginError> {
    save_guide_from(ctx, organization, tab, guide, catalog, false)
}

/// Save the user's guide, marked as saved from a side-panel proposal when
/// `from_proposal` (GM-41, D-GM-178). An edit keeps the mark it had.
pub(crate) fn save_guide_from(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
    guide: OwnGuide,
    catalog: &Catalog,
    from_proposal: bool,
) -> Result<ServiceGuide, PluginError> {
    let (service, _) = shipped_service(ctx, organization, catalog)?;
    require_tab(ctx, organization, tab)?;
    let Some(guide) = tidy(guide)? else {
        return clear_guide_with(ctx, organization, tab, catalog);
    };
    let json = serde_json::to_string(&guide).map_err(|err| PluginError::Other(err.to_string()))?;
    let seen = fingerprint(&shipped_on(service, tab));
    ctx.with_db(|conn| {
        Ok(crate::services::store::save_own_guide(
            conn,
            organization,
            tab,
            &json,
            &seen,
            from_proposal,
        )?)
    })?;
    service_guide_with(ctx, organization, catalog)
}

/// Clear and "Use our guide" both remove the user's guide on one tab.
pub fn clear_guide(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
) -> Result<ServiceGuide, PluginError> {
    clear_guide_with(ctx, organization, tab, crate::services::catalog::shipped())
}

/// `clear_guide` with the catalog passed in.
pub fn clear_guide_with(
    ctx: &PluginContext,
    organization: &str,
    tab: &str,
    catalog: &Catalog,
) -> Result<ServiceGuide, PluginError> {
    shipped_service(ctx, organization, catalog)?;
    require_tab(ctx, organization, tab)?;
    ctx.with_db(|conn| {
        Ok(crate::services::store::clear_own_guide(
            conn,
            organization,
            tab,
        )?)
    })?;
    service_guide_with(ctx, organization, catalog)
}

/// The guide and the suggested task each row shows, against the shipped
/// catalog. `unsubscribe` is the rows whose mail has a link the Unsubscribe
/// tab offers (D-GM-238).
pub(crate) fn mark_rows(
    ctx: &PluginContext,
    rows: &mut [FoundService],
    unsubscribe: &BTreeSet<&str>,
) -> Result<(), PluginError> {
    let (own, found_rows) = ctx.with_db(|conn| {
        Ok((
            crate::services::store::with_own_guide(conn)?,
            crate::services::guide_store::found::unchecked_organizations(conn)?,
        ))
    })?;
    let flagged: BTreeSet<String> = crate::services::guide_store::flags::flags(ctx)?
        .into_keys()
        .map(|(organization, _)| organization)
        .collect();
    let catalog = crate::services::catalog::shipped();
    for row in rows {
        let service = shipped_for(row, catalog);
        let category = Category::parse(&row.category_id).unwrap_or(Category::Unsorted);
        row.suggested = suggested_task(service, category);
        row.suggested_label = row.suggested.map(|task| task.label().to_owned());
        row.guide = if own.contains(&row.organization) {
            GuideState::Yours
        } else if found_rows.contains(&row.organization) {
            GuideState::Found
        } else if flagged.contains(&row.organization) {
            GuideState::Flagged
        } else if service
            .is_some_and(|service| !service.sections.is_empty() || !service.tasks.is_empty())
        {
            GuideState::Ours
        } else if matches!(category, Category::Shopping | Category::Newsletters)
            && unsubscribe.contains(row.organization.as_str())
        {
            GuideState::Unsubscribe
        } else {
            GuideState::None
        };
    }
    Ok(())
}

/// A found guide as its tab shows it. It is newer while its day, checked or
/// found, is later than ours; with no guide of ours it is newer (GM-38.9).
fn found_tab(
    guide: &crate::services::guide_store::found::FoundGuide,
    ours: Option<String>,
) -> FoundTab {
    use crate::services::guide_store::found::StoredGuide;
    let (sections, sources) = match &guide.guide {
        StoredGuide::Covered { sections, sources } => (sections.clone(), sources.clone()),
        StoredGuide::NotCovered => (Vec::new(), Vec::new()),
    };
    let day = guide.checked.clone().unwrap_or_else(|| guide.found.clone());
    FoundTab {
        sections,
        sources,
        found: guide.found.clone(),
        checked: guide.checked.clone(),
        newer_than_ours: ours.is_none_or(|ours| day > ours),
    }
}

/// The shipped service behind a row on the list, and the row's category now,
/// placed as the list places it against this catalog. One row, without the
/// whole list.
fn shipped_service<'a>(
    ctx: &PluginContext,
    organization: &str,
    catalog: &'a Catalog,
) -> Result<(Option<&'a Service>, Category), PluginError> {
    let row = crate::services::scan::visible_row(ctx, organization)?
        .ok_or_else(|| PluginError::Other(crate::services::scan::NOT_LISTED.to_owned()))?;
    let service = service_for(
        row.added,
        &row.name,
        organization,
        &row.domains,
        &row.addresses,
        catalog,
    );
    let bare = crate::services::placement::BareRow {
        organization: organization.to_owned(),
        name: row.name,
        kinds: if row.added {
            BTreeSet::new()
        } else {
            row.kinds
        },
        domains: row.domains,
        addresses: row.addresses,
        count: 0,
        first: None,
        last: None,
    };
    let choices = crate::services::placement::choices(ctx)?;
    let category = crate::services::placement::placed_category(&bare, catalog, &choices);
    Ok((service, category))
}

/// FNV-1a over the sections as JSON. The hash is fixed, so a stored value
/// still compares after a Rust or plugin update.
fn fingerprint(sections: &[GuideSection]) -> String {
    let json = serde_json::to_string(sections).unwrap_or_default();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in json.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use freeorbit_core::Core;

    use super::*;

    // GM-38.9, GM-38.11: a found guide is newer than ours while its day,
    // checked or found, is later; with no guide of ours it is newer.
    #[test]
    fn a_found_guide_is_newer_while_its_day_is_later() {
        use crate::services::guide_store::found::{FoundGuide, StoredGuide};
        let guide = |checked: Option<&str>| FoundGuide {
            organization: "northbank.test".into(),
            task: "change-email".into(),
            label: "Change email".into(),
            guide: StoredGuide::NotCovered,
            run: 1,
            found: "2026-11-10".into(),
            checked: checked.map(str::to_owned),
        };
        let newer = |g: &FoundGuide, ours: Option<&str>| {
            found_tab(g, ours.map(str::to_owned)).newer_than_ours
        };
        assert!(newer(&guide(None), None));
        assert!(newer(&guide(None), Some("2026-11-02")));
        assert!(
            !newer(&guide(None), Some("2026-11-10")),
            "the same day is not newer"
        );
        assert!(newer(&guide(Some("2026-11-20")), Some("2026-11-15")));
    }

    const V1: &str = r#"
id = "first-harbor-bank"
name = "First Harbor Bank"
category = "finance"
domains = ["first-harbor-bank.test"]

[[section]]
heading = "Profile"
text = "Open the profile page. DLPH-OUR-GUIDE-v1-1"

[[section.link]]
label = "Contact info DLPH-LINK-1"
address = "https://help.first-harbor-bank.test/profile/contact"

[[section]]
heading = "Steps"
steps = ["Sign in.", "Open Profile.", "Change the email. DLPH-OUR-GUIDE-v1-2"]
"#;

    fn installed() -> (tempfile::TempDir, Core) {
        let (dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            let org = crate::services::store::test_org(
                "First Harbor",
                3,
                "invoice",
                "first-harbor-bank.test",
                "",
            );
            Ok(crate::services::store::seed_scanned(
                conn,
                "first-harbor-bank.test",
                &org,
            )?)
        })
        .unwrap();
        (dir, core)
    }

    fn v1() -> Catalog {
        crate::services::catalog::parse_files(&[("first-harbor-bank.toml", V1)])
    }

    fn v2() -> Catalog {
        let file = V1
            .replace("v1-1", "v2-1")
            .replace("v1-2", "v2-2")
            .replace("\"Change the email.", "\"Save.\", \"Change the email.");
        crate::services::catalog::parse_files(&[("first-harbor-bank.toml", &file)])
    }

    fn mine(marker: &str) -> OwnGuide {
        OwnGuide::Sections {
            sections: vec![GuideSection {
                heading: "Where I changed it".into(),
                body: GuideBody::Paragraph {
                    text: format!("Profile, then Contact. {marker}"),
                },
                links: vec![GuideLink {
                    label: "Mein Profil DLPH-LINK-31".into(),
                    address:
                        "https://help.first-harbor-bank.test/profile/contact,email|new(1)#step%202"
                            .into(),
                }],
            }],
            sources: Vec::new(),
        }
    }

    const ORG: &str = "first-harbor-bank.test";
    const CE: &str = "change-email";

    /// The Change email tab, where these tests' guides sit.
    fn ce(guide: ServiceGuide) -> GuideTab {
        guide.tab(CE).unwrap().clone()
    }

    #[test]
    fn the_open_service_shows_our_sections_until_the_user_writes_theirs() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let guide = ce(service_guide_with(&ctx, ORG, &v1()).unwrap());
        assert_eq!(guide.shipped.len(), 2);
        assert!(guide.own.is_none());
        assert!(!guide.ours_updated);

        let saved =
            ce(save_guide_with(&ctx, ORG, CE, mine("DLPH-OWN-GUIDE-11-S1"), &v1()).unwrap());
        assert_eq!(saved.own, Some(mine("DLPH-OWN-GUIDE-11-S1")));
        assert!(!saved.ours_updated);

        let ours = ce(clear_guide_with(&ctx, ORG, CE, &v1()).unwrap());
        assert!(ours.own.is_none());
        assert_eq!(ours.shipped.len(), 2);
    }

    #[test]
    fn a_newer_guide_shows_the_note_until_the_user_saves_or_uses_ours() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        ce(save_guide_with(&ctx, ORG, CE, mine("DLPH-OWN-GUIDE-11-S1"), &v1()).unwrap());
        assert!(!ce(service_guide_with(&ctx, ORG, &v1()).unwrap()).ours_updated);

        let updated = ce(service_guide_with(&ctx, ORG, &v2()).unwrap());
        assert!(updated.ours_updated);
        assert_eq!(updated.own, Some(mine("DLPH-OWN-GUIDE-11-S1")));
        assert!(format!("{:?}", updated.shipped).contains("DLPH-OUR-GUIDE-v2-2"));

        let edited =
            ce(save_guide_with(&ctx, ORG, CE, mine("DLPH-OWN-GUIDE-11-S2"), &v2()).unwrap());
        assert!(!edited.ours_updated);

        let reverted = ce(service_guide_with(&ctx, ORG, &v1()).unwrap());
        assert!(reverted.ours_updated);
        assert!(!ce(clear_guide_with(&ctx, ORG, CE, &v1()).unwrap()).ours_updated);
    }

    #[test]
    fn a_note_replaces_the_sections_and_sections_replace_the_note() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        ce(save_guide_with(&ctx, ORG, CE, mine("DLPH-OWN-GUIDE-12-S1"), &v1()).unwrap());
        let note = OwnGuide::Note {
            note: "=Find \"login\".\r\n# Not a heading DLPH-OWN-GUIDE-12-NOTE".into(),
        };
        assert_eq!(
            ce(save_guide_with(&ctx, ORG, CE, note.clone(), &v1()).unwrap()).own,
            Some(note)
        );
        let back = ce(save_guide_with(&ctx, ORG, CE, mine("DLPH-OWN-GUIDE-12-S1"), &v1()).unwrap());
        assert!(!format!("{:?}", back.own).contains("NOTE"));
    }

    #[test]
    fn save_drops_blanks_and_with_nothing_left_works_like_clear() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let guide = OwnGuide::Sections {
            sections: vec![
                GuideSection {
                    heading: " Steps ".into(),
                    body: GuideBody::Steps {
                        steps: vec![" Sign in. ".into(), "  ".into(), "Save.".into()],
                    },
                    links: vec![
                        GuideLink {
                            label: " ".into(),
                            address: "".into(),
                        },
                        GuideLink {
                            label: "".into(),
                            address: "first-harbor-bank.test/profile".into(),
                        },
                    ],
                },
                GuideSection {
                    heading: "  ".into(),
                    body: GuideBody::Paragraph { text: "\n".into() },
                    links: vec![],
                },
            ],
            sources: Vec::new(),
        };
        let saved = ce(save_guide_with(&ctx, ORG, CE, guide, &v1()).unwrap());
        assert_eq!(
            saved.own,
            Some(OwnGuide::Sections {
                sections: vec![GuideSection {
                    heading: "Steps".into(),
                    body: GuideBody::Steps {
                        steps: vec!["Sign in.".into(), "Save.".into()],
                    },
                    links: vec![GuideLink {
                        label: "https://first-harbor-bank.test/profile".into(),
                        address: "https://first-harbor-bank.test/profile".into(),
                    }],
                }],
                sources: Vec::new(),
            })
        );

        let nothing = OwnGuide::Sections {
            sections: vec![GuideSection {
                heading: "".into(),
                body: GuideBody::Steps { steps: vec![] },
                links: vec![],
            }],
            sources: Vec::new(),
        };
        assert!(ce(save_guide_with(&ctx, ORG, CE, nothing, &v1()).unwrap())
            .own
            .is_none());
        let blank_note = OwnGuide::Note { note: " \n".into() };
        ce(save_guide_with(&ctx, ORG, CE, mine("DLPH-OWN-GUIDE-11-S1"), &v1()).unwrap());
        assert!(
            ce(save_guide_with(&ctx, ORG, CE, blank_note, &v1()).unwrap())
                .own
                .is_none()
        );
    }

    #[test]
    fn a_button_that_is_not_a_web_address_is_refused_and_nothing_is_saved() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        for address in [
            "javascript:alert(1)",
            "mailto:",
            "file:///etc/passwd",
            "a b",
        ] {
            let guide = OwnGuide::Sections {
                sections: vec![GuideSection {
                    heading: "Profile".into(),
                    body: GuideBody::Paragraph {
                        text: "Open it.".into(),
                    },
                    links: vec![GuideLink {
                        label: "Open".into(),
                        address: address.into(),
                    }],
                }],
                sources: Vec::new(),
            };
            let err = save_guide_with(&ctx, ORG, CE, guide, &v1()).unwrap_err();
            assert!(
                err.to_string().contains("Use a web or mailto address"),
                "{address}"
            );
        }
        assert!(ce(service_guide_with(&ctx, ORG, &v1()).unwrap())
            .own
            .is_none());
    }

    #[test]
    fn a_mailto_button_is_kept_as_typed() {
        // APP-24.10, D-APP-058: a help mailbox is a button; http saves and shows as text.
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let guide = OwnGuide::Sections {
            sections: vec![GuideSection {
                heading: "Ask them".into(),
                body: GuideBody::Paragraph {
                    text: "Write to support.".into(),
                },
                links: vec![
                    GuideLink {
                        label: "Support".into(),
                        address: " mailto:help@lumen.test ".into(),
                    },
                    GuideLink {
                        label: "Old page".into(),
                        address: "http://lumen.test/old".into(),
                    },
                ],
            }],
            sources: Vec::new(),
        };
        let saved = ce(save_guide_with(&ctx, ORG, CE, guide, &v1()).unwrap()).own;
        let Some(OwnGuide::Sections { sections, .. }) = saved else {
            panic!("{saved:?}");
        };
        let addresses: Vec<&str> = sections[0]
            .links
            .iter()
            .map(|link| link.address.as_str())
            .collect();
        assert_eq!(
            addresses,
            ["mailto:help@lumen.test", "http://lumen.test/old"]
        );
    }

    #[test]
    fn web_addresses_get_https_and_other_schemes_do_not() {
        assert_eq!(
            web_address(" chase.com/profile ").as_deref(),
            Some("https://chase.com/profile")
        );
        assert_eq!(
            web_address("chase.com:443/x").as_deref(),
            Some("https://chase.com:443/x")
        );
        assert_eq!(
            web_address("http://chase.com").as_deref(),
            Some("http://chase.com")
        );
        assert_eq!(web_address("javascript:alert(1)"), None);
        assert_eq!(web_address(""), None);
    }

    #[test]
    fn a_long_note_survives_as_written() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let mut note = String::new();
        while note.len() < 100_000 {
            note.push_str("連絡先\tline\r\nnext\n");
        }
        note.push_str("DLPH-OWN-GUIDE-15-NOTE");
        let saved =
            ce(
                save_guide_with(&ctx, ORG, CE, OwnGuide::Note { note: note.clone() }, &v1())
                    .unwrap(),
            );
        assert_eq!(saved.own, Some(OwnGuide::Note { note }));
    }

    #[test]
    fn a_row_not_on_the_list_has_no_guide() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        assert!(service_guide_with(&ctx, "nowhere.test", &v1()).is_err());
        assert!(save_guide_with(&ctx, "nowhere.test", CE, mine("x"), &v1()).is_err());
    }

    #[test]
    fn each_row_says_which_guide_it_shows() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            let org = crate::services::store::test_org("Netflix", 2, "receipt", "netflix.com", "");
            Ok(crate::services::store::seed_scanned(
                conn,
                "netflix.com",
                &org,
            )?)
        })
        .unwrap();
        let guide = |org: &str| {
            crate::services::scan::status(&ctx, None)
                .unwrap()
                .services
                .into_iter()
                .find(|row| row.organization == org)
                .unwrap()
                .guide
        };
        assert_eq!(guide("netflix.com"), GuideState::Ours);
        assert_eq!(guide(ORG), GuideState::None);
        save_guide(&ctx, ORG, CE, mine("DLPH-OWN-GUIDE-11-S1")).unwrap();
        assert_eq!(guide(ORG), GuideState::Yours);
        clear_guide(&ctx, ORG, CE).unwrap();
        assert_eq!(guide(ORG), GuideState::None);
    }

    // GM-16.21, D-GM-238: a Shopping or Newsletters row with no guide whose
    // mail has an unsubscribe link is not a gap; a Finance one still is.
    #[test]
    fn an_unsubscribe_link_covers_shopping_and_newsletters() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let link = || {
            Some(crate::services::scan::Unsubscribe {
                link: "https://shop.test/unsubscribe".into(),
                date: "2026-05-01".into(),
                at: None,
                off_site: false,
            })
        };
        ctx.with_db(|conn| {
            for (domain, name) in [("shop.test", "Shop"), ("bank.test", "Bank")] {
                let mut org = crate::services::store::test_org(name, 3, "receipt", domain, "");
                org.unsubscribe = link();
                crate::services::store::seed_scanned(conn, domain, &org)?;
            }
            crate::services::store::set_category(conn, "shop.test", "shopping")?;
            crate::services::store::set_category(conn, "bank.test", "finance")?;
            Ok(())
        })
        .unwrap();
        let rows = crate::services::scan::status(&ctx, None).unwrap().services;
        let guide = |org: &str| {
            rows.iter()
                .find(|row| row.organization == org)
                .unwrap()
                .guide
        };
        assert_eq!(guide("shop.test"), GuideState::Unsubscribe);
        assert_eq!(guide("bank.test"), GuideState::None);
    }

    // UI-060: a merged row whose link came from a part is covered too, as
    // its Unsubscribe tab offers that link (GM-43, D-GM-238).
    #[test]
    fn a_part_s_unsubscribe_link_covers_its_merged_row() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            let lead = crate::services::store::test_org("Shoppa", 9, "receipt", "shoppa.test", "");
            crate::services::store::seed_scanned(conn, "shoppa.test", &lead)?;
            let mut part =
                crate::services::store::test_org("Shoppa", 3, "receipt", "shoppa.invalid", "");
            part.unsubscribe = Some(crate::services::scan::Unsubscribe {
                link: "https://shoppa.invalid/unsubscribe".into(),
                date: "2026-05-01".into(),
                at: None,
                off_site: false,
            });
            crate::services::store::seed_scanned(conn, "shoppa.invalid", &part)?;
            crate::services::store::merge_parts(conn)?;
            crate::services::store::set_category(conn, "shoppa.test", "shopping")?;
            Ok(())
        })
        .unwrap();
        let rows = crate::services::scan::status(&ctx, None).unwrap().services;
        let lead = rows
            .iter()
            .find(|row| row.organization == "shoppa.test")
            .unwrap();
        assert_eq!(lead.guide, GuideState::Unsubscribe);
    }

    #[test]
    fn a_guide_saved_before_sources_still_reads() {
        let old = r#"{"kind":"sections","sections":[]}"#;
        assert_eq!(
            parse(old).unwrap(),
            OwnGuide::Sections {
                sections: Vec::new(),
                sources: Vec::new()
            }
        );
    }

    /// V1 with the other three tasks: one covered, one not, one with none.
    fn tasks() -> Catalog {
        // TOML needs top-level keys before tables, so build the file in order.
        let head =
            "id = \"first-harbor-bank\"\nname = \"First Harbor Bank\"\ncategory = \"finance\"\n\
                    domains = [\"first-harbor-bank.test\"]\nsuggested = \"unsubscribe\"\n\
                    help = \"https://help.first-harbor-bank.test/\"\n";
        let text = format!(
            "{head}\n[[section]]\nheading = \"Profile\"\ntext = \"Open the profile. DLPH-OUR-GUIDE-v1-1\"\n\n\
             [[task]]\nid = \"other-emails\"\nchecked = \"2026-09-24\"\n\n\
             [[task.section]]\nheading = \"Alerts\"\nsteps = [\"Open Alerts. DLPH-OUR-GUIDE-v1-11\"]\n\n\
             [[task.source]]\nlabel = \"Alerts help\"\naddress = \"https://help.first-harbor-bank.test/DLPH-SOURCE-7/alerts\"\n\n\
             [[task]]\nid = \"delete-account\"\ncovered = false\n"
        );
        crate::services::catalog::parse_files(&[("first-harbor-bank.toml", &text)])
    }

    #[test]
    fn a_guide_has_four_task_tabs_each_with_what_our_guide_holds() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let guide = service_guide_with(&ctx, ORG, &tasks()).unwrap();
        let ids: Vec<&str> = guide.tabs.iter().map(|tab| tab.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "change-email",
                "other-emails",
                "unsubscribe",
                "delete-account"
            ]
        );
        let ours: Vec<OurTask> = guide.tabs.iter().map(|tab| tab.ours).collect();
        assert_eq!(
            ours,
            [
                OurTask::Covered,
                OurTask::Covered,
                OurTask::None,
                OurTask::NotCovered
            ]
        );
        let other = guide.tab("other-emails").unwrap();
        assert_eq!(other.checked.as_deref(), Some("2026-09-24"));
        assert!(other.shipped_sources[0].address.contains("DLPH-SOURCE-7"));
        assert!(guide.tab(CE).unwrap().shipped_sources.is_empty());
        assert_eq!(
            guide.help.as_deref(),
            Some("https://help.first-harbor-bank.test/")
        );
        // The guide names Unsubscribe, so it opens there, the only tab marked.
        assert_eq!(guide.opens, "unsubscribe");
        let marked: Vec<&str> = guide
            .tabs
            .iter()
            .filter(|t| t.suggested)
            .map(|t| t.id.as_str())
            .collect();
        assert_eq!(marked, ["unsubscribe"]);
    }

    #[test]
    fn the_suggestion_comes_from_the_guide_or_the_category() {
        use crate::services::catalog::Category::*;
        let catalog = tasks();
        let named = catalog.get("first-harbor-bank");
        assert_eq!(suggested_task(named, Unsorted), Some(TaskId::Unsubscribe));
        assert_eq!(suggested_task(None, Newsletters), Some(TaskId::Unsubscribe));
        assert_eq!(suggested_task(None, Shopping), Some(TaskId::Unsubscribe));
        assert_eq!(suggested_task(None, Finance), Some(TaskId::ChangeEmail));
        assert_eq!(suggested_task(None, Health), Some(TaskId::ChangeEmail));
        assert_eq!(suggested_task(None, Unsorted), None);
        // V1 names none, so a Finance row suggests Change email and opens there.
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        assert_eq!(service_guide_with(&ctx, ORG, &v1()).unwrap().opens, CE);
    }

    #[test]
    fn a_guide_naming_a_task_never_suggested_falls_back_to_its_category() {
        use crate::services::catalog::Category::*;
        let file = "id = \"a\"\nname = \"A\"\ncategory = \"finance\"\ndomains = [\"a.test\"]\n\
                    suggested = \"delete-account\"\n";
        let catalog = crate::services::catalog::parse_files(&[("a.toml", file)]);
        assert_eq!(
            suggested_task(catalog.get("a"), Finance),
            Some(TaskId::ChangeEmail)
        );
        assert_eq!(
            suggested_task(catalog.get("a"), Shopping),
            Some(TaskId::Unsubscribe)
        );
    }

    #[test]
    fn every_shipped_suggestion_is_one_that_can_be_suggested() {
        for service in crate::services::catalog::shipped().services() {
            assert!(
                service.suggested.is_none_or(TaskId::can_be_suggested),
                "{}",
                service.id
            );
            for (task, guide) in &service.tasks {
                if let TaskGuide::Covered {
                    sections,
                    sources,
                    checked,
                } = guide
                {
                    let steps = sections
                        .iter()
                        .any(|s| matches!(s.body, GuideBody::Steps { .. }));
                    assert!(
                        !steps || (!sources.is_empty() && checked.is_some()),
                        "{} {}",
                        service.id,
                        task.id()
                    );
                }
            }
        }
    }

    #[test]
    fn each_tab_keeps_its_own_guide_and_update_note() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        save_guide_with(&ctx, ORG, CE, mine("DLPH-OWN-GUIDE-11-S1"), &tasks()).unwrap();
        let both = save_guide_with(
            &ctx,
            ORG,
            "unsubscribe",
            mine("DLPH-OWN-GUIDE-18-S1"),
            &tasks(),
        )
        .unwrap();
        assert_eq!(
            both.tab(CE).unwrap().own,
            Some(mine("DLPH-OWN-GUIDE-11-S1"))
        );
        assert_eq!(
            both.tab("unsubscribe").unwrap().own,
            Some(mine("DLPH-OWN-GUIDE-18-S1"))
        );
        assert!(both.tab("other-emails").unwrap().own.is_none());
        // Clear on one tab leaves the other.
        let one = clear_guide_with(&ctx, ORG, "unsubscribe", &tasks()).unwrap();
        assert!(one.tab("unsubscribe").unwrap().own.is_none());
        assert!(one.tab(CE).unwrap().own.is_some());
        // A tab the service does not have is refused.
        assert!(save_guide_with(&ctx, ORG, "own-9", mine("x"), &tasks()).is_err());
    }

    #[test]
    fn the_user_adds_renames_and_removes_tasks_of_their_own() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let added = add_task_with(&ctx, ORG, "  Close joint account ", &v1()).unwrap();
        let mine_tab = added.tabs.last().unwrap().clone();
        assert!(mine_tab.added && !mine_tab.suggested);
        assert_eq!(mine_tab.label, "Close joint account");
        // Blank, a name of ours, and a name already there add nothing.
        for name in [
            "",
            " \t\u{a0}",
            "unsubscribe",
            "Other Emails",
            "CLOSE JOINT ACCOUNT",
        ] {
            assert_eq!(
                add_task_with(&ctx, ORG, name, &v1()).unwrap().tabs.len(),
                5,
                "{name:?}"
            );
        }
        let saved =
            save_guide_with(&ctx, ORG, &mine_tab.id, mine("DLPH-OWN-GUIDE-19-S1"), &v1()).unwrap();
        assert_eq!(
            saved.tab(&mine_tab.id).unwrap().own,
            Some(mine("DLPH-OWN-GUIDE-19-S1"))
        );
        let renamed = rename_task_with(
            &ctx,
            ORG,
            &mine_tab.id,
            "Cerrar cuenta | \"conjunta\"",
            &v1(),
        )
        .unwrap();
        assert_eq!(
            renamed.tab(&mine_tab.id).unwrap().label,
            "Cerrar cuenta | \"conjunta\""
        );
        // Ours cannot be renamed or removed.
        assert!(rename_task_with(&ctx, ORG, CE, "Mine", &v1()).is_err());
        // A blank or taken name is refused with a message, and the name stays.
        for name in ["  ", "Unsubscribe"] {
            let err = rename_task_with(&ctx, ORG, &mine_tab.id, name, &v1()).unwrap_err();
            assert!(err.to_string().contains("no other tab"), "{name:?}");
        }
        assert!(remove_task_with(&ctx, ORG, CE, &v1()).is_err());
        let removed = remove_task_with(&ctx, ORG, &mine_tab.id, &v1()).unwrap();
        assert_eq!(removed.tabs.len(), 4);
        assert!(own_guides(&ctx).unwrap().is_empty());
    }

    #[test]
    fn the_fingerprint_is_fixed() {
        assert_eq!(fingerprint(&[]), "09612b07b5ecb5a5");
    }
}
