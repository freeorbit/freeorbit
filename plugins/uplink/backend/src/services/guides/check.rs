//! Check existing: our guides and found guides checked more than 12 months
//! ago, or flagged (GM-39). The user's own guides are never listed, nor ours
//! behind one (D-GM-129); a found guide not checked yet stays in Review.

use std::collections::BTreeMap;

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use super::list::{default_ticks, held, next_cap, Pick, Reads};
use super::store;
use crate::services::catalog::{Catalog, GuideSection, Service, TaskId};
use crate::services::guide::{has_own, our_checked, our_guide, shipped_for, OwnTab};
use crate::services::guide_store::flags::{self, CheckedOurs, GuideFlag, GuideWhich};
use crate::services::guide_store::found::{FoundGuide, StoredGuide};
use crate::services::guide_store::today;

/// One guide a check would ask about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GuideCheckTask {
    pub task: TaskId,
    /// The task's name, as its tab shows it (MOD-202).
    pub label: String,
    pub which: GuideWhich,
    /// Such as "Ours, checked Nov 2025 · older than 12 months".
    pub why: String,
}

/// One row of Check existing: a service and its stale guides.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GuideCheckRow {
    pub organization: String,
    pub name: String,
    pub category: String,
    pub category_id: String,
    pub tasks: Vec<GuideCheckTask>,
    #[specta(type = specta_typescript::Number)]
    pub estimate_cents: u32,
    pub ticked: bool,
    /// Why it cannot be ticked, such as a service marked done.
    pub held: Option<String>,
}

impl Pick for GuideCheckRow {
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
}

/// A guide as a check sends it: its sections now, and why it may be stale.
/// A flag says only that the user flagged it, never the reason (GM-39.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Current {
    pub task: TaskId,
    pub which: GuideWhich,
    pub sections: Vec<GuideSection>,
    pub flagged: bool,
}

/// A check costs less than a new guide (GM-39.3): 3 cents, and 1 a guide.
pub fn check_estimate_cents(guides: usize) -> u32 {
    match guides {
        0 => 0,
        n => 3 + n as u32,
    }
}

/// Whether a guide checked on `day` is stale on `today`: more than 12 months
/// back. The same calendar day 12 months back is not stale yet (GM-39.11).
pub fn stale(day: &str, today: &str) -> bool {
    let Some((year, rest)) = today.split_once('-') else {
        return false;
    };
    let Ok(year) = year.parse::<i32>() else {
        return false;
    };
    day < format!("{}-{rest}", year - 1).as_str()
}

/// "Nov 2025" for `2025-11-02`.
fn month_year(day: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut parts = day.split('-');
    let (Some(year), Some(month)) = (parts.next(), parts.next()) else {
        return day.to_owned();
    };
    let month = month
        .parse::<usize>()
        .ok()
        .and_then(|m| MONTHS.get(m.wrapping_sub(1)));
    month.map_or_else(|| day.to_owned(), |m| format!("{m} {year}"))
}

/// Why a guide is listed, or None when it is not stale and not flagged.
fn why(
    which: GuideWhich,
    day: Option<&str>,
    flag: Option<&GuideFlag>,
    today: &str,
) -> Option<String> {
    let name = match which {
        GuideWhich::Ours => "Ours",
        GuideWhich::Found => "Found",
    };
    if let Some(flag) = flag.filter(|f| f.which == which) {
        return Some(match &flag.reason {
            Some(reason) => format!("Flagged by you · “{reason}”"),
            None => "Flagged by you".to_owned(),
        });
    }
    let day = day?;
    stale(day, today).then(|| match which {
        GuideWhich::Ours => format!("{name}, checked {} · older than 12 months", month_year(day)),
        GuideWhich::Found => format!(
            "{name}, checked by you {} · older than 12 months",
            month_year(day)
        ),
    })
}

/// The stale and flagged guides for one service, with what a check sends.
fn stale_tasks(
    service: Option<&Service>,
    organization: &str,
    own: Option<&Vec<OwnTab>>,
    found: &BTreeMap<(String, String), FoundGuide>,
    flags: &BTreeMap<(String, TaskId), GuideFlag>,
    checked: &BTreeMap<(String, TaskId), CheckedOurs>,
    today: &str,
) -> Vec<(GuideCheckTask, Current)> {
    let mut out = Vec::new();
    for task in TaskId::ALL {
        let key = (organization.to_owned(), task);
        if has_own(own, task) {
            continue;
        }
        let flag = flags.get(&key);
        let recheck = checked.get(&key);
        let found = found.get(&(organization.to_owned(), task.id().to_owned()));
        // The day first, so only a listed guide's sections are copied (PERF-042).
        let picked = match found {
            // Not checked yet: it stays in Review (GM-39.8, GM-39.12).
            Some(guide) if guide.checked.is_none() => None,
            Some(guide) => Some((GuideWhich::Found, guide.checked.clone())),
            None => service
                .and_then(|s| our_checked(s, task, recheck))
                .map(|day| (GuideWhich::Ours, day)),
        };
        let Some((which, day)) = picked else {
            continue;
        };
        if let Some(why) = why(which, day.as_deref(), flag, today) {
            let sections = match (which, found) {
                (GuideWhich::Found, Some(guide)) => match &guide.guide {
                    StoredGuide::Covered { sections, .. } => sections.clone(),
                    StoredGuide::NotCovered => Vec::new(),
                },
                _ => service
                    .and_then(|s| our_guide(s, task, recheck))
                    .map(|ours| ours.sections)
                    .unwrap_or_default(),
            };
            out.push((
                GuideCheckTask {
                    task,
                    label: task.label().to_owned(),
                    which,
                    why,
                },
                Current {
                    task,
                    which,
                    sections,
                    flagged: flag.is_some_and(|f| f.which == which),
                },
            ));
        }
    }
    out
}

/// Check existing's rows, in the checklist's order, with the default ticks
/// up to the next run's cap, and what each would send.
pub(super) fn check_rows(
    ctx: &PluginContext,
    catalog: &Catalog,
    reads: &Reads,
) -> Result<Vec<(GuideCheckRow, Vec<Current>)>, PluginError> {
    let Reads {
        services,
        own,
        found,
        ..
    } = reads;
    let flags = flags::flags(ctx)?;
    let checked = flags::checked_ours(ctx)?;
    let (ticks, cap_cents) =
        ctx.with_db(|conn| Ok((store::ticks(conn, store::RunKind::Check)?, next_cap(conn)?)))?;
    let today = today(ctx);
    let mut rows = Vec::new();
    for row in services {
        let stale = stale_tasks(
            shipped_for(row, catalog),
            &row.organization,
            own.get(&row.organization),
            found,
            &flags,
            &checked,
            &today,
        );
        if stale.is_empty() {
            continue;
        }
        let (tasks, current): (Vec<_>, Vec<_>) = stale.into_iter().unzip();
        rows.push((
            GuideCheckRow {
                organization: row.organization.clone(),
                name: row.name.clone(),
                category: row.category.clone(),
                category_id: row.category_id.clone(),
                estimate_cents: check_estimate_cents(tasks.len()),
                tasks,
                ticked: false,
                held: held(row.status),
            },
            current,
        ));
    }
    match &ticks {
        Some(saved) => {
            for (row, _) in rows.iter_mut().filter(|(row, _)| row.held.is_none()) {
                row.ticked = saved.get(&row.organization).copied().unwrap_or(false);
            }
        }
        None => {
            let mut list: Vec<GuideCheckRow> = rows.iter().map(|(row, _)| row.clone()).collect();
            default_ticks(&mut list, cap_cents);
            for ((row, _), ticked) in rows.iter_mut().zip(list) {
                row.ticked = ticked.ticked;
            }
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    // GM-39.1, GM-39.11: more than 12 months back is stale; the same calendar
    // day 12 months back is not yet.
    #[test]
    fn stale_is_past_the_same_day_a_year_back() {
        assert!(stale("2025-11-12", "2026-11-13"));
        assert!(!stale("2025-11-13", "2026-11-13"));
        assert!(!stale("2026-06-01", "2026-11-13"));
    }

    // GM-39.3: a check costs less than a new guide.
    #[test]
    fn a_check_costs_less_than_a_new_guide() {
        for guides in 1..4 {
            assert!(
                check_estimate_cents(guides) < super::super::tasks::fixed_estimate_cents(guides)
            );
        }
    }

    // GM-39.9: a check's date wins over the shipped one only while newer, so
    // a later plugin update with a newer date shows its own.
    #[test]
    fn the_newer_checked_date_wins() {
        use crate::services::catalog::{Category, Service};
        let service = |checked: &str| Service {
            id: "s".into(),
            name: "S".into(),
            category: Category::Finance,
            domains: Vec::new(),
            addresses: Vec::new(),
            sections: vec![GuideSection {
                heading: "Steps".into(),
                body: crate::services::catalog::GuideBody::Paragraph {
                    text: "Open it.".into(),
                },
                links: Vec::new(),
            }],
            sources: Vec::new(),
            checked: Some(checked.into()),
            tasks: Vec::new(),
            suggested: None,
            help: None,
        };
        let again = CheckedOurs {
            checked: "2026-11-13".into(),
            sources: Vec::new(),
        };
        let day = |shipped| {
            our_guide(&service(shipped), TaskId::ChangeEmail, Some(&again))
                .unwrap()
                .checked
        };
        assert_eq!(day("2026-06-01").as_deref(), Some("2026-11-13"));
        assert_eq!(day("2026-12-01").as_deref(), Some("2026-12-01"));
        // MOD-200: a task guide with no date of its own takes the service's,
        // so an older check does not win over it.
        let mut with_task = service("2026-12-01");
        with_task.tasks = vec![(
            TaskId::OtherEmails,
            crate::services::catalog::TaskGuide::Covered {
                sections: with_task.sections.clone(),
                sources: Vec::new(),
                checked: None,
            },
        )];
        let other = our_guide(&with_task, TaskId::OtherEmails, Some(&again)).unwrap();
        assert_eq!(other.checked.as_deref(), Some("2026-12-01"));
    }

    // GM-39.1, GM-39.2: each row says which guide and why; a flag shows its
    // reason on screen.
    #[test]
    fn a_row_says_which_guide_and_why() {
        let today = "2026-11-13";
        assert_eq!(
            why(GuideWhich::Ours, Some("2025-11-02"), None, today).as_deref(),
            Some("Ours, checked Nov 2025 · older than 12 months")
        );
        assert_eq!(why(GuideWhich::Ours, Some("2026-01-02"), None, today), None);
        let flag = GuideFlag {
            which: GuideWhich::Ours,
            reason: Some("The menu moved".into()),
            flagged: today.into(),
        };
        assert_eq!(
            why(GuideWhich::Ours, Some("2026-11-02"), Some(&flag), today).as_deref(),
            Some("Flagged by you · “The menu moved”")
        );
        assert_eq!(
            why(GuideWhich::Found, Some("2026-11-02"), Some(&flag), today),
            None,
            "a flag on ours does not list the found guide"
        );
    }
}
