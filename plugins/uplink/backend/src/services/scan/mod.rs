//! Find organizations from mail headers (GM-13).
//! Bodies are not read or stored. A row is one organization: a known subject
//! kind, list headers, mail the user sent to a non-personal domain, or more
//! than one message. Categories are applied when the list is read (GM-14),
//! so a newer catalog applies without a rescan, and a user's move is kept.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use freeorbit_plugin_api::{JobRun, JobSnapshot, JobState, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::mail::day::Clock;
use crate::takeout::archive;
use crate::takeout::{self, FILE_KEY};

pub(crate) mod organizations;
use organizations::absorb_noting;

/// How often a running scan saves. A save writes every organization changed
/// since the last (PERF-086), so it goes by the clock and not by the message.
const SAVE_EVERY: Duration = Duration::from_secs(5);

pub const JOB_KIND: &str = "service-scan";
pub const JOB_TITLE: &str = "Scanning mail";
pub const JOB_PART: &str = "accounts";
/// What a user reads when a row they acted on has left the checklist.
pub(crate) const NOT_LISTED: &str =
    "This service is no longer on your checklist. Go back to the list.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ScanPhase {
    /// No Takeout summary yet.
    NeedArchive,
    Idle,
    Running,
    Paused,
    Failed,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FoundService {
    pub organization: String,
    pub name: String,
    #[specta(type = specta_typescript::Number)]
    pub count: u64,
    /// `YYYY-MM-DD`, when a Date header set it.
    pub earliest: Option<String>,
    pub latest: Option<String>,
    pub kinds: Vec<String>,
    /// The category label. The scan list shows this and not the domains.
    pub category: String,
    pub category_id: String,
    #[specta(type = specta_typescript::Number)]
    pub group_position: u32,
    #[specta(type = specta_typescript::Number)]
    pub position: u32,
    /// Where its category came from, for the row's mark (GM-14.10).
    pub category_source: crate::services::placement::CategorySource,
    /// The importance score and its reasons, worked out on each read (GM-15.6, GM-15.8).
    #[specta(type = specta_typescript::Number)]
    pub score: i32,
    pub reasons: Vec<String>,
    /// Only mail the user wrote to a person (GM-36.11), and mail to a team
    /// address (D-GM-201), for Find new (MOD-334).
    pub only_wrote: bool,
    pub wrote_team: bool,
    /// A merged row's parts: their organizations, the lead first,
    /// which open shows with Split (GM-43). Empty for a row of its own.
    pub parts: Vec<String>,
    /// Seen hosts. The scan list does not render these.
    pub domains: Vec<String>,
    /// Seen addresses. The scan list does not render these.
    pub addresses: Vec<String>,
    /// To do until the user records one (GM-17).
    pub status: crate::services::checklist::ServiceStatus,
    /// The user added it by name (GM-32). It has no mail behind it.
    pub added: bool,
    pub guide: crate::services::guide::GuideState,
    /// The suggested task, from the guide or the category (GM-34).
    pub suggested: Option<crate::services::catalog::TaskId>,
    /// The suggested task's name, as the tabs show it (MOD-089).
    pub suggested_label: Option<String>,
    /// The status's name, as the row shows it (MOD-093).
    pub status_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScanStatus {
    pub phase: ScanPhase,
    #[specta(type = specta_typescript::Number)]
    pub done: u64,
    #[specta(type = specta_typescript::Number)]
    pub total: u64,
    pub message: String,
    pub services: Vec<FoundService>,
    pub order: crate::services::placement::ListOrder,
    pub categories: Vec<crate::services::placement::CategoryOption>,
}

/// One organization as seen in mail headers.
#[derive(Debug, Clone)]
pub(crate) struct Org {
    pub(crate) name: String,
    pub(crate) name_rank: i64,
    pub(crate) count: u64,
    pub(crate) earliest: Option<String>,
    pub(crate) latest: Option<String>,
    pub(crate) kinds: BTreeSet<String>,
    pub(crate) domains: BTreeSet<String>,
    pub(crate) addresses: BTreeSet<String>,
    /// The unsubscribe link from the newest mail that has one, with that
    /// mail's date (GM-16). It can carry the user's own token, so it stays in
    /// this plugin's storage and is never exported or handed over.
    pub(crate) unsubscribe: Option<Unsubscribe>,
}

/// An unsubscribe link from a List-Unsubscribe header, and its mail's date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Unsubscribe {
    pub(crate) link: String,
    /// The mail's day in the user's zone.
    pub(crate) date: String,
    /// When the mail was sent, in Unix seconds, so the newest wins by instant
    /// (GM-16.17). None for a link kept before chunk 38j3.
    pub(crate) at: Option<i64>,
    /// True when the link is off the service's site, so it is marked (GM-16.17).
    pub(crate) off_site: bool,
}

impl Org {
    /// An organization with this name and nothing seen yet (MOD-091).
    pub(crate) fn named(name: String) -> Self {
        Self {
            name,
            name_rank: 0,
            count: 0,
            earliest: None,
            latest: None,
            kinds: BTreeSet::new(),
            domains: BTreeSet::new(),
            addresses: BTreeSet::new(),
            unsubscribe: None,
        }
    }

    /// This organization as a row to place.
    pub(crate) fn bare(&self, organization: &str) -> crate::services::placement::BareRow {
        crate::services::placement::BareRow {
            organization: organization.to_owned(),
            name: self.name.clone(),
            kinds: self.kinds.clone(),
            domains: self.domains.clone(),
            addresses: self.addresses.clone(),
            count: self.count,
            first: self.earliest.clone(),
            last: self.latest.clone(),
        }
    }
}

/// Drops the scan. A category the user set, and any reorder, stay so the
/// next scan of the same organizations keeps them.
pub fn clear(ctx: &PluginContext) -> Result<(), PluginError> {
    ctx.with_db(|conn| Ok(crate::services::store::clear_archive_scan(conn)?))
}

/// The scan tab: its phase, its progress, and the rows so far.
pub fn status(ctx: &PluginContext, job: Option<&JobSnapshot>) -> Result<ScanStatus, PluginError> {
    let summary = takeout::summary(ctx)?;
    let (services, order) = load_visible(ctx)?;
    // A running scan reports its own count. Otherwise the saved progress is
    // what was read, since a paused job's count may be from before a restart.
    let saved = progress_messages(ctx)?;
    let (done, total, message) = match job {
        Some(job) if job.state == JobState::Running => (job.done, job.total, job.message.clone()),
        Some(job) => (job.done.max(saved), job.total, job.message.clone()),
        None => (
            saved,
            summary.as_ref().map(|s| s.messages).unwrap_or(0),
            String::new(),
        ),
    };
    let finished = finished(ctx)?;
    let phase = if summary.is_none() {
        ScanPhase::NeedArchive
    } else if matches!(job.map(|job| job.state), Some(JobState::Running)) {
        ScanPhase::Running
    } else if matches!(job.map(|job| job.state), Some(JobState::Paused)) {
        ScanPhase::Paused
    } else if matches!(job.map(|job| job.state), Some(JobState::Failed)) {
        ScanPhase::Failed
    } else if finished {
        ScanPhase::Done
    } else {
        ScanPhase::Idle
    };
    Ok(ScanStatus {
        phase,
        done,
        total: if total == 0 {
            summary.as_ref().map(|s| s.messages).unwrap_or(0)
        } else {
            total
        },
        message,
        services,
        order,
        categories: crate::services::placement::category_options(),
    })
}

/// Scan the mailbox that was already read, from the Takeout archive or from
/// Gmail over IMAP, whichever is where mail comes from. A pause keeps the rows so far.
pub fn read(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    read_in(ctx, &Clock::of(ctx), pause)
}

/// The scan, with each mail's day read in this clock's zone and today
/// (D-GM-106), so a test can name its zone and day.
pub fn read_in(
    ctx: &PluginContext,
    clock: &Clock,
    pause: &mut dyn FnMut() -> bool,
) -> Result<JobRun, PluginError> {
    if finished(ctx)? {
        return Ok(JobRun::Finished);
    }
    let summary = takeout::summary(ctx)?
        .ok_or_else(|| PluginError::Other("Bring in your mail before scanning it.".into()))?;
    let total = summary.messages;
    let skip = progress_messages(ctx)?;
    let orgs = std::cell::RefCell::new(load_all(ctx)?);
    // What changed since the last save, so a save writes only that (PERF-086).
    let changed = std::cell::RefCell::new(BTreeSet::new());
    let seen = std::cell::Cell::new(skip);
    let saved_at = std::cell::Cell::new(Instant::now());
    let failed: std::cell::RefCell<Option<PluginError>> = std::cell::RefCell::new(None);
    let mut progress = |n: u64| {
        seen.set(n);
        ctx.report(n, total, "Scanning mail");
        if failed.borrow().is_none() && saved_at.get().elapsed() >= SAVE_EVERY {
            saved_at.set(Instant::now());
            if let Err(err) = save(ctx, n, false, &orgs.borrow(), &mut changed.borrow_mut()) {
                *failed.borrow_mut() = Some(err);
            }
        }
    };
    let mut visit = |headers: &[(String, String)]| {
        if failed.borrow().is_none() {
            absorb_noting(
                &mut orgs.borrow_mut(),
                &mut changed.borrow_mut(),
                headers,
                clock,
            );
        }
    };
    let (end, paused) = if ctx.with_db(crate::gmail_imap::mail_is_from_gmail)? {
        crate::gmail_imap::each_header(ctx, skip, pause, &mut progress, &mut visit)?
    } else {
        let mut files = archive::open(ctx, FILE_KEY, archive::CHOOSE_ARCHIVE)?;
        crate::takeout::mail_pass::scan_mail(
            &mut files,
            skip,
            pause,
            &mut progress,
            &mut |headers| visit(headers),
        )?
    };
    if let Some(err) = failed.into_inner() {
        return Err(err);
    }
    seen.set(end);
    save(
        ctx,
        seen.get(),
        !paused,
        &orgs.borrow(),
        &mut changed.borrow_mut(),
    )?;
    ctx.report(seen.get(), total, "Scanning mail");
    if paused {
        Ok(JobRun::Paused)
    } else {
        Ok(JobRun::Finished)
    }
}

fn finished(ctx: &PluginContext) -> Result<bool, PluginError> {
    let progress = ctx.with_db(|conn| Ok(crate::services::store::scan_progress(conn)?))?;
    Ok(progress.is_some_and(|(_, finished)| finished))
}

fn progress_messages(ctx: &PluginContext) -> Result<u64, PluginError> {
    let progress = ctx.with_db(|conn| Ok(crate::services::store::scan_progress(conn)?))?;
    Ok(progress.map_or(0, |(messages, _)| messages))
}

/// Save the organizations changed since the last save, and the progress.
/// The set empties once they are written.
fn save(
    ctx: &PluginContext,
    messages: u64,
    done: bool,
    orgs: &BTreeMap<String, Org>,
    changed: &mut BTreeSet<String>,
) -> Result<(), PluginError> {
    ctx.with_tx(|tx| {
        Ok(crate::services::store::save_scan(
            tx, messages, done, orgs, changed,
        )?)
    })?;
    changed.clear();
    Ok(())
}

/// The unsubscribe link the scan kept for one organization, if any (GM-16).
pub(crate) fn unsubscribe_for(
    ctx: &PluginContext,
    organization: &str,
) -> Result<Option<Unsubscribe>, PluginError> {
    ctx.with_db(|conn| Ok(crate::services::store::unsubscribe_for(conn, organization)?))
}

fn load_all(ctx: &PluginContext) -> Result<BTreeMap<String, Org>, PluginError> {
    ctx.with_db(|conn| Ok(crate::services::store::scanned(conn)?))
}

/// Whether a row with this many messages and kinds is shown (GM-13).
pub(crate) fn is_visible(org: &Org) -> bool {
    org.count >= 2 || !org.kinds.is_empty()
}

/// Organizations the scan found, shown or not, so the watch does not
/// propose one the archive already had.
pub(crate) fn scanned_keys(ctx: &PluginContext) -> Result<BTreeSet<String>, PluginError> {
    ctx.with_db(|conn| Ok(crate::services::store::scanned_keys(conn)?))
}

/// The newest message date in the Prepare archive's scan, `YYYY-MM-DD`.
pub(crate) fn newest_scanned(ctx: &PluginContext) -> Result<Option<String>, PluginError> {
    // One value, read in the database (PERF-005): Finish shows it on each read.
    ctx.with_db(|conn| Ok(crate::services::store::newest_scanned(conn)?))
}

/// The rows on the checklist, the names the user added, and each merged
/// row's parts (GM-43).
pub(crate) type VisibleOrgs = (
    BTreeMap<String, Org>,
    BTreeMap<String, String>,
    crate::services::store::Merged,
);

/// The one definition of what is on the checklist: rows the scan shows,
/// one organization's parts as one merged row (GM-43), watched senders the user
/// accepted (GM-21), and services added by name (GM-32). Unsorted, with the
/// added ones also listed by name.
pub(crate) fn visible_orgs(ctx: &PluginContext) -> Result<VisibleOrgs, PluginError> {
    // `is_visible`'s rule, read in the database (PERF-005, MOD-227); a test
    // holds the two together.
    let (mut map, merged) =
        ctx.with_db(|conn| Ok(crate::services::store::scanned_visible(conn)?))?;
    for (organization, org) in crate::finish::watch::accepted(ctx)? {
        map.entry(organization).or_insert(org);
    }
    let added = crate::services::checklist::added(ctx)?;
    for (organization, name) in &added {
        map.insert(organization.clone(), Org::named(name.clone()));
    }
    Ok((map, added, merged))
}

/// One row's facts for finding its shipped guide, with no sorting.
pub(crate) struct VisibleRow {
    pub(crate) name: String,
    pub(crate) added: bool,
    pub(crate) kinds: BTreeSet<String>,
    pub(crate) domains: BTreeSet<String>,
    pub(crate) addresses: BTreeSet<String>,
}

/// One checklist row, without working out the whole list's order.
pub(crate) fn visible_row(
    ctx: &PluginContext,
    organization: &str,
) -> Result<Option<VisibleRow>, PluginError> {
    let added = crate::services::checklist::added(ctx)?;
    if let Some(name) = added.get(organization) {
        let org = Org::named(name.clone());
        return Ok(Some(VisibleRow {
            name: org.name,
            added: true,
            kinds: org.kinds,
            domains: org.domains,
            addresses: org.addresses,
        }));
    }
    // One row by its key, not every row read to find it (PERF-005). A part
    // of a merged row is not on the checklist by itself (GM-43).
    let found = ctx
        .with_db(|conn| Ok(crate::services::store::listed_one(conn, organization)?))?
        .filter(is_visible);
    let org = match found {
        Some(org) => Some(org),
        None => crate::finish::watch::accepted(ctx)?.remove(organization),
    };
    Ok(org.map(|org| VisibleRow {
        name: org.name,
        added: false,
        kinds: org.kinds,
        domains: org.domains,
        addresses: org.addresses,
    }))
}

/// The hosts and addresses one row's mail came from, for its open detail.
/// The list leaves them out, since it never shows them (PERF-005).
pub fn seen(ctx: &PluginContext, organization: &str) -> Result<Vec<String>, PluginError> {
    Ok(visible_row(ctx, organization)?
        .map(|row| row.domains.into_iter().chain(row.addresses).collect())
        .unwrap_or_default())
}

/// The scan status as the list shows it: each row without its hosts and
/// addresses, which [`seen`] gives for the open row (PERF-005).
pub fn for_list(mut status: ScanStatus) -> ScanStatus {
    for row in &mut status.services {
        row.domains = Vec::new();
        row.addresses = Vec::new();
    }
    status
}

/// Every checklist row, placed and sorted.
pub(crate) fn load_visible(
    ctx: &PluginContext,
) -> Result<(Vec<FoundService>, crate::services::placement::ListOrder), PluginError> {
    let (map, added, merged) = visible_orgs(ctx)?;
    let marked = crate::services::checklist::statuses(ctx)?;
    let bare: Vec<crate::services::placement::BareRow> = map
        .iter()
        .map(|(organization, org)| org.bare(organization))
        .collect();
    let (decorations, order) = crate::services::placement::decorate(ctx, &bare)?;
    let mut rows: Vec<FoundService> = decorations
        .into_iter()
        .filter_map(|decoration| {
            let org = map.get(&decoration.organization)?;
            let status = marked
                .get(&decoration.organization)
                .copied()
                .unwrap_or_default();
            let is_added = added.contains_key(&decoration.organization);
            let parts = merged
                .get(&decoration.organization)
                .cloned()
                .unwrap_or_default();
            Some(FoundService {
                organization: decoration.organization,
                name: decoration.name,
                count: org.count,
                earliest: org.earliest.clone(),
                latest: org.latest.clone(),
                kinds: crate::services::placement::labels_in_order(&org.kinds),
                category: decoration.category.label().to_owned(),
                category_id: decoration.category.id().to_owned(),
                group_position: decoration.group_position,
                position: decoration.position,
                category_source: decoration.source,
                score: decoration.score.points,
                reasons: decoration.score.reasons,
                only_wrote: decoration.only_wrote,
                wrote_team: decoration.wrote_team,
                parts,
                domains: org.domains.iter().cloned().collect(),
                addresses: org.addresses.iter().cloned().collect(),
                status_label: status.label().to_owned(),
                status,
                added: is_added,
                guide: crate::services::guide::GuideState::None,
                suggested: None,
                suggested_label: None,
            })
        })
        .collect();
    // The links as the Unsubscribe tab offers them, merged parts folded in,
    // from the read above (UI-060, D-GM-238).
    let unsubscribe: std::collections::BTreeSet<&str> = map
        .iter()
        .filter(|(_, org)| org.unsubscribe.is_some())
        .map(|(organization, _)| organization.as_str())
        .collect();
    crate::services::guide::mark_rows(ctx, &mut rows, &unsubscribe)?;
    rows.sort_by(|a, b| {
        b.latest
            .as_deref()
            .unwrap_or("")
            .cmp(a.latest.as_deref().unwrap_or(""))
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok((rows, order))
}

#[cfg(test)]
mod visible_tests {
    use super::*;

    // MOD-227: the SQL that reads the shown rows keeps exactly the rows
    // `is_visible` keeps.
    #[test]
    fn the_sql_and_the_rule_agree() {
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_tx(|conn| {
            for (organization, count, kinds) in [
                ("one.test", 1, ""),
                ("one-kind.test", 1, "invoice"),
                ("two.test", 2, ""),
                ("many.test", 9, "newsletter"),
                ("zero.test", 0, ""),
            ] {
                let kinds: Vec<&str> = kinds.split(',').filter(|k| !k.is_empty()).collect();
                crate::services::store::seed_found(conn, organization, count, &kinds)?;
            }
            Ok(())
        })
        .unwrap();
        let mut by_rule: Vec<String> = load_all(&ctx)
            .unwrap()
            .into_iter()
            .filter(|(_, org)| is_visible(org))
            .map(|(organization, _)| organization)
            .collect();
        let mut by_sql: Vec<String> = ctx
            .with_db(|conn| Ok(crate::services::store::scanned_visible(conn)?))
            .unwrap()
            .0
            .into_keys()
            .collect();
        by_rule.sort();
        by_sql.sort();
        assert_eq!(by_sql, by_rule);
        assert_eq!(by_sql, ["many.test", "one-kind.test", "two.test"]);
    }
}
