//! The Guides tab's lists, read afresh each time so a new scan or an added
//! service shows at once: Find new, in the checklist's order with the default
//! ticks, and Review (GM-35, GM-36, GM-40).

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use super::run::{MAX_CAP_CENTS, MIN_CAP_CENTS};
use super::store::{self, TaskPicks};
use super::tasks::{fixed_estimate_cents, picked, tasks_for, OWN_AVERAGE_AFTER};
use crate::services::catalog::{Catalog, Category, Service, TaskId};
use crate::services::checklist::ServiceStatus;
use crate::services::guide::{all_own_tasks, covers, has_own, own_guides, shipped_for, OwnTab};
use crate::services::guide_store::found::{found_guides, FoundGuide, StoredGuide};
use crate::services::scan::{load_visible, FoundService};

/// The cap a first run starts with, in cents (D-GM-068).
pub const FIRST_CAP_CENTS: u32 = 500;

/// One row of Find new.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FindRow {
    pub organization: String,
    pub name: String,
    pub category: String,
    pub category_id: String,
    /// The tasks a run would ask, by id.
    pub tasks: Vec<TaskId>,
    /// Their names, in the same order, as their tabs show them (MOD-202).
    pub labels: Vec<String>,
    /// Why it is listed: no guide, or which tasks are missing.
    pub why: FindWhy,
    #[specta(type = specta_typescript::Number)]
    pub estimate_cents: u32,
    pub ticked: bool,
    /// Why it cannot be ticked, such as a service marked done (GM-36.2).
    pub held: Option<String>,
    /// Tasks the user added that a run would ask, by name (GM-36.4).
    pub added: Vec<AddedTask>,
    /// Delete account can be asked too, from the row (GM-36.4).
    pub delete_offered: bool,
    /// The user asked Delete account for this service from its row.
    pub delete_asked: bool,
    /// Its importance score, which the first ticks follow (GM-36.3, D-GM-188).
    #[specta(type = specta_typescript::Number)]
    pub score: i32,
    /// Its only kind is mail the user wrote to a person, so the first ticks
    /// pass over it, as a held row (GM-36.11, D-GM-195).
    pub only_wrote: bool,
    /// The user wrote to its team address, which the row says (D-GM-201).
    pub wrote_team: bool,
    /// Its category is key: counted in "to find" and listed first; the rest
    /// fold under Other services and start unticked (D-GM-236, D-GM-237).
    pub key: bool,
}

/// Why a service is in Find new (MOD-202).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum FindWhy {
    /// No task it needs has a guide.
    NoGuide,
    /// Some tasks have a guide, and these do not.
    Missing,
}

/// A task the user added, as a run asks it: by the name they gave it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AddedTask {
    pub id: String,
    pub name: String,
}

/// One found guide in Review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FoundReviewRow {
    pub organization: String,
    pub name: String,
    /// The tab's id: a built-in task's, or `own-<n>` (GM-36.4).
    pub task: String,
    /// The task's name, as its tab shows it.
    pub label: String,
    #[specta(type = specta_typescript::Number)]
    pub run: i64,
    pub found: String,
    #[specta(type = specta_typescript::Number)]
    pub steps: u32,
    #[specta(type = specta_typescript::Number)]
    pub sources: u32,
    /// Such as a task the sources did not cover.
    pub warning: Option<String>,
}

/// The tab's lists and counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GuideLists {
    pub find_new: Vec<FindRow>,
    pub review: Vec<FoundReviewRow>,
    /// The cap the next run starts with (GM-37.2).
    #[specta(type = specta_typescript::Number)]
    pub cap_cents: u32,
    /// The range a cap may take, in cents (D-GM-120).
    #[specta(type = specta_typescript::Number)]
    pub min_cap_cents: u32,
    #[specta(type = specta_typescript::Number)]
    pub max_cap_cents: u32,
    /// Services that already have a guide for every task they need, for the
    /// line above a first Find new (GM-35.3).
    #[specta(type = specta_typescript::Number)]
    pub with_guide: u32,
    /// Key services left to do, for the progress line's "of your 14 key
    /// services" (GM-35.5, D-GM-239).
    #[specta(type = specta_typescript::Number)]
    pub key_services: u32,
    /// Those with no guide for a task their category asks: the tab's "to
    /// find" and the line's gap, one count for both (GM-35.9, UI-061).
    #[specta(type = specta_typescript::Number)]
    pub key_to_find: u32,
    /// The tasks the next run asks, for every ticked service (GM-36.12).
    pub task_picks: TaskPicks,
}

/// Whether a task already has a guide: mine, ours that covers it, or one
/// found. The row's shipped service is looked up once by the caller, and ours
/// is tested with nothing copied (PERF-042).
fn has_guide(
    task: TaskId,
    row: &FoundService,
    service: Option<&Service>,
    own: Option<&Vec<OwnTab>>,
    found: &BTreeMap<(String, String), FoundGuide>,
) -> bool {
    has_own(own, task)
        || service.is_some_and(|service| covers(service, task))
        || found.contains_key(&(row.organization.clone(), task.id().to_owned()))
}

/// Why a row's status keeps it unticked (GM-36.2).
pub(super) fn held(status: ServiceStatus) -> Option<String> {
    match status {
        ServiceStatus::Done => Some("Marked done".into()),
        ServiceStatus::Skipped => Some("Skipped".into()),
        ServiceStatus::DeleteAccount => Some("Delete account instead".into()),
        ServiceStatus::Todo | ServiceStatus::Unsubscribe => None,
    }
}

/// The user's own average cost a service, in cents, once their runs hold
/// enough finished services (D-GM-073). Worked out once a read (PERF-087).
fn own_average(count: u64, total_micros: u64) -> Option<u32> {
    if count < OWN_AVERAGE_AFTER as u64 {
        return None;
    }
    let average = total_micros / count;
    Some(
        u32::try_from(average.div_ceil(10_000))
            .unwrap_or(u32::MAX)
            .max(1),
    )
}

/// A service's estimate: the fixed figures, or the user's own average.
fn estimate(tasks: usize, own_average: Option<u32>) -> u32 {
    own_average.unwrap_or_else(|| fixed_estimate_cents(tasks))
}

/// A row a run can tick: Find new's and Check existing's.
pub(super) trait Pick {
    fn organization(&self) -> &str;
    fn estimate(&self) -> u32;
    fn ticked(&self) -> bool;
    fn held(&self) -> bool;
    fn tick(&mut self, on: bool);
    /// The order the first ticks follow, highest first; a list with no score
    /// keeps its own order.
    fn score(&self) -> i32 {
        0
    }
    /// Left unticked by the first ticks, which go on past it (GM-36.11).
    fn passed_over(&self) -> bool {
        false
    }
}

impl Pick for FindRow {
    fn organization(&self) -> &str {
        &self.organization
    }
    fn estimate(&self) -> u32 {
        self.estimate_cents
    }
    fn ticked(&self) -> bool {
        self.ticked
    }
    fn held(&self) -> bool {
        self.held.is_some()
    }
    fn tick(&mut self, on: bool) {
        self.ticked = on;
    }
    fn score(&self) -> i32 {
        self.score
    }
    fn passed_over(&self) -> bool {
        // Other services start unticked (GM-36.3, D-GM-237).
        self.only_wrote || !self.key
    }
}

/// The rows a run would send, each with its estimate: ticked and not held.
/// The one read of a list's ticked rows, for either kind (MOD-203).
pub(super) fn ticked<'a, R: Pick + 'a>(
    rows: impl IntoIterator<Item = &'a R>,
) -> Vec<(String, u32)> {
    rows.into_iter()
        .filter(|row| row.ticked() && !row.held())
        .map(|row| (row.organization().to_owned(), row.estimate()))
        .collect()
}

/// Apply the user's tick changes to a list's rows, and return every row's
/// tick to save. A held row is left out and stays unticked (GM-36.2).
pub(super) fn apply_ticks<'a, R: Pick + 'a>(
    rows: impl IntoIterator<Item = &'a mut R>,
    changes: &BTreeMap<String, bool>,
) -> BTreeMap<String, bool> {
    let mut ticks = BTreeMap::new();
    for row in rows.into_iter().filter(|row| !row.held()) {
        if let Some(&on) = changes.get(row.organization()) {
            row.tick(on);
        }
        ticks.insert(row.organization().to_owned(), row.ticked());
    }
    ticks
}

/// The cap the lists' default ticks and the next run start from: the last
/// run's, or the first. The one place it is read (MOD-203).
pub(super) fn next_cap(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
) -> Result<u32, PluginError> {
    Ok(store::last_cap(conn)?.unwrap_or(FIRST_CAP_CENTS))
}

/// Tick down the score, whatever the category, while the total stays within
/// the cap, stopping at the first that would pass it (GM-36.3, GM-36.10,
/// GM-39.3, D-GM-188). A held row, and one the user only wrote to, stay
/// unticked, and ticking goes on past them (GM-36.11). Equal scores keep the
/// list's order.
pub(super) fn default_ticks<R: Pick>(rows: &mut [R], cap_cents: u32) {
    let mut order: Vec<usize> = (0..rows.len()).filter(|&i| !rows[i].held()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(rows[i].score()));
    let mut total = 0u32;
    let mut full = false;
    for i in order {
        let row = &mut rows[i];
        if row.passed_over() {
            row.tick(false);
            continue;
        }
        full |= total + row.estimate() > cap_cents;
        row.tick(!full);
        if !full {
            total += row.estimate();
        }
    }
}

/// What both lists are built from, read once for a view or a run, so one
/// view does not read the checklist and the found guides again for each list
/// (MOD-201).
pub(super) struct Reads {
    /// The checklist's rows, in its order: its category groups, then each
    /// row's place (GM-36.1).
    pub services: Vec<FoundService>,
    pub own: BTreeMap<String, Vec<OwnTab>>,
    pub found: BTreeMap<(String, String), FoundGuide>,
    /// Each row's place in `services`, by its key (PERF-036).
    at: BTreeMap<String, usize>,
}

impl Reads {
    /// Read the visible checklist rows into the checklist's order, the user's
    /// own guides, and the found guides, once.
    pub fn read(ctx: &PluginContext) -> Result<Self, PluginError> {
        let (mut services, _) = load_visible(ctx)?;
        services.sort_by_key(|row| (row.group_position, row.position));
        let mut at = BTreeMap::new();
        for (i, row) in services.iter().enumerate() {
            at.entry(row.organization.clone()).or_insert(i);
        }
        Ok(Self {
            services,
            own: own_guides(ctx)?,
            found: found_guides(ctx)?,
            at,
        })
    }

    /// One visible row, by its key.
    pub fn service(&self, organization: &str) -> Option<&FoundService> {
        self.at.get(organization).map(|&i| &self.services[i])
    }
}

/// The tab's lists, from what was read.
pub(super) fn lists(
    ctx: &PluginContext,
    catalog: &Catalog,
    reads: &Reads,
) -> Result<GuideLists, PluginError> {
    let Reads {
        services, found, ..
    } = reads;
    let own_tasks = all_own_tasks(ctx)?;
    let (ticks, cap_cents, (finished, finished_micros), delete_asked, task_picks) =
        ctx.with_db(|conn| {
            Ok((
                store::ticks(conn, store::RunKind::Find)?,
                next_cap(conn)?,
                store::finished_costs(conn)?,
                store::delete_asked(conn)?,
                store::task_picks(conn)?,
            ))
        })?;
    let asks = Asks {
        catalog,
        reads,
        own_tasks: &own_tasks,
        delete_asked: &delete_asked,
        own_average: own_average(finished, finished_micros),
        picks: task_picks,
    };
    let mut find_new = Vec::new();
    let mut with_guide = 0;
    let mut key_services = 0;
    let mut key_to_find = 0;
    for row in services {
        let category = Category::parse(&row.category_id).unwrap_or(Category::Unsorted);
        if category.is_key() && held(row.status).is_none() {
            key_services += 1;
            // A gap whatever the run's task picks leave out (UI-061).
            key_to_find += u32::from(asks.needs_guide(row, category));
        }
        match asks.find_row(row) {
            Listing::Listed(find) => find_new.push(*find),
            Listing::Covered { asked } => with_guide += u32::from(asked),
            Listing::NotPicked => {}
        }
    }
    match &ticks {
        Some(saved) => {
            for row in find_new.iter_mut().filter(|row| row.held.is_none()) {
                row.ticked = saved.get(&row.organization).copied().unwrap_or(false);
            }
        }
        None => default_ticks(&mut find_new, cap_cents),
    }
    let review = review_rows(services, found);
    Ok(GuideLists {
        find_new,
        review,
        cap_cents,
        min_cap_cents: MIN_CAP_CENTS,
        max_cap_cents: MAX_CAP_CENTS,
        with_guide,
        key_services,
        key_to_find,
        task_picks,
    })
}

/// What one service is listed with in Find new, from its row.
struct Asks<'a> {
    catalog: &'a Catalog,
    reads: &'a Reads,
    own_tasks: &'a BTreeMap<String, Vec<(String, String)>>,
    delete_asked: &'a BTreeSet<String>,
    own_average: Option<u32>,
    picks: TaskPicks,
}

/// One service in Find new, or that it has a guide for every task it needs.
enum Listing {
    Listed(Box<FindRow>),
    /// `asked` is whether it needs any task at all, for the count of
    /// services with a guide (GM-35.3).
    Covered {
        asked: bool,
    },
    /// It needs only tasks the run leaves out (GM-36.12).
    NotPicked,
}

impl Asks<'_> {
    /// Whether a service has no guide for a task its category asks (GM-35.9).
    fn needs_guide(&self, row: &FoundService, category: Category) -> bool {
        let tabs = self.reads.own.get(&row.organization);
        let service = shipped_for(row, self.catalog);
        tasks_for(category)
            .into_iter()
            .any(|task| !has_guide(task, row, service, tabs, &self.reads.found))
    }

    /// One service's Find new row: the tasks with no guide, and the tasks the
    /// user added with none (GM-36.1, GM-36.4).
    fn find_row(&self, row: &FoundService) -> Listing {
        let category = Category::parse(&row.category_id).unwrap_or(Category::Unsorted);
        let mut asked = tasks_for(category);
        let tabs = self.reads.own.get(&row.organization);
        let service = shipped_for(row, self.catalog);
        let has = |task: TaskId| has_guide(task, row, service, tabs, &self.reads.found);
        // Delete account is asked when the user added it from the row, or
        // picked it for the whole run; never for a Newsletters service.
        let delete_offered = !has(TaskId::DeleteAccount);
        let delete_asked = self.delete_asked.contains(&row.organization);
        let delete_all = self.picks.delete_account && !asked.is_empty();
        if delete_offered && (delete_asked || delete_all) {
            asked.push(TaskId::DeleteAccount);
        }
        let needed = asked.iter().any(|task| !has(*task));
        let missing: Vec<TaskId> = picked(&asked, self.picks)
            .filter(|task| !has(*task))
            .collect();
        // A task the user added with no guide yet, mine or found (GM-36.4,
        // GM-36.9); a Newsletters service is listed for these only.
        let added: Vec<AddedTask> = self
            .own_tasks
            .get(&row.organization)
            .into_iter()
            .flatten()
            .filter(|(id, _)| {
                let written = tabs.is_some_and(|tabs| {
                    tabs.iter()
                        .any(|tab| tab.added && tab.id == *id && tab.guide.is_some())
                });
                let key = (row.organization.clone(), id.clone());
                !written && !self.reads.found.contains_key(&key)
            })
            .map(|(id, name)| AddedTask {
                id: id.clone(),
                name: name.clone(),
            })
            .collect();
        if !needed && added.is_empty() {
            return Listing::Covered {
                asked: !asked.is_empty(),
            };
        }
        if missing.is_empty() && added.is_empty() {
            return Listing::NotPicked;
        }
        let why = match missing.len() == picked(&asked, self.picks).count() && !missing.is_empty() {
            true => FindWhy::NoGuide,
            false => FindWhy::Missing,
        };
        Listing::Listed(Box::new(FindRow {
            organization: row.organization.clone(),
            name: row.name.clone(),
            category: row.category.clone(),
            category_id: row.category_id.clone(),
            estimate_cents: estimate(missing.len() + added.len(), self.own_average),
            labels: missing.iter().map(|t| t.label().to_owned()).collect(),
            tasks: missing,
            why,
            ticked: false,
            held: held(row.status),
            added,
            delete_offered: delete_offered && !delete_asked && !delete_all,
            delete_asked: delete_offered && delete_asked && !delete_all,
            score: row.score,
            only_wrote: row.only_wrote,
            wrote_team: row.wrote_team,
            key: category.is_key(),
        }))
    }
}

/// Review: the found guides not checked yet, newest run first (GM-38).
fn review_rows(
    services: &[FoundService],
    found: &BTreeMap<(String, String), FoundGuide>,
) -> Vec<FoundReviewRow> {
    let names: BTreeMap<&str, &str> = services
        .iter()
        .map(|s| (s.organization.as_str(), s.name.as_str()))
        .collect();
    let mut review: Vec<FoundReviewRow> = found
        .values()
        .filter(|guide| guide.checked.is_none())
        .map(|guide| review_row(guide, names.get(guide.organization.as_str()).copied()))
        .collect();
    review.sort_by(|a, b| b.run.cmp(&a.run).then(a.found.cmp(&b.found)));
    review
}

fn review_row(guide: &FoundGuide, name: Option<&str>) -> FoundReviewRow {
    let (steps, sources, warning) = match &guide.guide {
        StoredGuide::Covered { sections, sources } => {
            let steps = sections
                .iter()
                .map(|s| match &s.body {
                    crate::services::catalog::GuideBody::Steps { steps } => steps.len(),
                    crate::services::catalog::GuideBody::Paragraph { .. } => 1,
                })
                .sum::<usize>();
            (steps as u32, sources.len() as u32, None)
        }
        StoredGuide::NotCovered => (0, 0, Some(format!("{}: not in its sources", guide.label))),
    };
    FoundReviewRow {
        organization: guide.organization.clone(),
        name: name.unwrap_or(&guide.organization).to_owned(),
        task: guide.task.clone(),
        label: guide.label.clone(),
        run: guide.run,
        found: guide.found.clone(),
        steps,
        sources,
        warning,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(estimate: u32, held: Option<&str>) -> FindRow {
        FindRow {
            organization: format!("o{estimate}"),
            name: String::new(),
            category: String::new(),
            category_id: String::new(),
            tasks: vec![TaskId::ChangeEmail],
            labels: vec![TaskId::ChangeEmail.label().to_owned()],
            why: FindWhy::Missing,
            estimate_cents: estimate,
            ticked: false,
            held: held.map(str::to_owned),
            added: Vec::new(),
            delete_offered: false,
            delete_asked: false,
            score: 0,
            only_wrote: false,
            wrote_team: false,
            key: true,
        }
    }

    /// A Find new row with its estimate, score, hold, only-wrote, and key.
    fn scored(
        estimate: u32,
        score: i32,
        held: Option<&str>,
        only_wrote: bool,
        key: bool,
    ) -> FindRow {
        FindRow {
            score,
            only_wrote,
            key,
            ..row(estimate, held)
        }
    }

    // GM-36.3, GM-36.10, GM-36.2, GM-36.11, D-GM-188, D-GM-195, D-GM-237: the
    // first ticks, one table of each case's rows, cap, and ticks.
    #[test]
    fn first_ticks() {
        let done = Some("Marked done");
        let cases: Vec<(&str, Vec<FindRow>, u32, Vec<bool>)> = vec![
            // Up to the cap, stopping at the first that would pass it, never
            // skipping to a cheaper one; a held row stays unticked.
            (
                "stop at the first past the cap",
                vec![
                    scored(6, 0, None, false, true),
                    scored(8, 0, done, false, true),
                    scored(8, 0, None, false, true),
                    scored(10, 0, None, false, true),
                    scored(1, 0, None, false, true),
                ],
                15,
                vec![true, false, true, false, false],
            ),
            // The score, whatever the order (gtab-first-ticks).
            (
                "follow the score",
                vec![
                    scored(250, 7, None, false, true),
                    scored(200, 9, None, false, true),
                    scored(90, 5, None, false, true),
                    scored(10, 3, None, false, true),
                ],
                500,
                vec![true, true, false, false],
            ),
            // Held rows and mail I only wrote stay unticked in their place.
            (
                "pass over held and only-wrote rows",
                vec![
                    scored(10, 9, done, false, true),
                    scored(10, 8, None, true, true),
                    scored(10, 7, None, false, true),
                    scored(10, 6, None, false, true),
                ],
                500,
                vec![false, false, true, true],
            ),
            // Other services start unticked, and ticking goes on past them.
            (
                "pass over Other services",
                vec![
                    scored(6, 9, None, false, false),
                    scored(8, 4, None, false, true),
                ],
                10,
                vec![false, true],
            ),
        ];
        for (name, mut rows, cap, expected) in cases {
            default_ticks(&mut rows, cap);
            let ticked: Vec<bool> = rows.iter().map(|r| r.ticked).collect();
            assert_eq!(ticked, expected, "{name}");
        }
    }

    // D-GM-073: the user's own average after 10 services.
    #[test]
    fn the_estimate_learns_after_ten_services() {
        assert_eq!(estimate(2, own_average(9, 9 * 50_000)), 8);
        assert_eq!(estimate(2, own_average(10, 10 * 50_000)), 5);
    }
}
