//! The `gmail-gtab-` states of `guides-tab.md`, DS-GM-40: DS-GM-23's `small`
//! archive scanned, the assistant on, and Claude connected to the stand-in,
//! with runs made through the plugin's own job against it (GM-35 to GM-38,
//! GM-40). Dates come from each app's own day (37g); the app opened on a
//! state starts on its day through `FREEORBIT_TODAY` (D-WF-045).

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::{Plugin, PluginError};
use freeorbit_uplink::{
    self as uplink, GuideBody, GuideSection, OwnGuide, Uplink, GUIDES_JOB_KIND, GUIDES_TOOL_LINE,
};

use crate::checklist_mailbox::Profile;
use crate::stand_in;
use crate::testkit::Scenario;
use crate::updates::scanned;

const UPLINK: &str = freeorbit_uplink::ID;
/// The service whose found guide gets my own guide written over it.
const OWN_OVER_FOUND: &str = "amber-anchor.test";
/// DS-GM-40's flag-reason canary (R-GM-21, R-GM-26). Test data only.
pub const FLAG_REASON: &str = "DLPH-D40-CANARY-FLAG-0001 The menu is called Account now.";
/// The day Check existing's states open on: a year after our guides were
/// checked, so they are stale (GM-39.1).
pub const CHECK_TODAY: &str = "2027-11-13";
/// DS-GM-40's Claude-key canary (R-GM-21, R-GM-30). Test data only.
pub const KEY: &str = "DLPH-D40-CANARY-KEY-0001";
/// The same key, as the stand-in refuses it for no credit (GM-37.6).
pub const NO_CREDIT_KEY: &str = "DLPH-D40-CANARY-KEY-nofunds-0002";

/// The Guides tab's states.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario { name: "gmail-gtab-first-open", about: "DS-GM-40: DS-GM-23 small scanned on 2026-11-13, AI on, Claude connected to the stand-in; nothing fetched, ticks untouched, cap never set.", states: &["gmail-gtab-first-open", "gmail-gtab-confirm"], build: first_open },
        Scenario { name: "gmail-gtab-no-claude", about: "As gmail-gtab-first-open, with Claude not connected.", states: &["gmail-gtab-no-claude"], build: no_claude },
        Scenario { name: "gmail-gtab-stopped", about: "A run started and cut off by the app's exit; the next start marks it stopped, nothing found.", states: &["gmail-gtab-stopped", "gmail-gtab-running"], build: stopped },
        Scenario { name: "gmail-gtab-refused", about: "A run that Claude stopped by refusing the account for no credit, its key echoed back.", states: &["gmail-gtab-refused"], build: refused },
        Scenario { name: "gmail-gtab-cap-reached", about: "A run with a $0.10 cap that ended when the next service's estimate would pass it; the rest stay ticked.", states: &["gmail-gtab-cap-reached"], build: cap_reached },
        Scenario { name: "gmail-gtab-check-open", about: "DS-GM-40 for Check existing, on 2027-11-13: our guides a year old, found guides checked 2026-11-12 and 2026-11-13, our Netflix guide flagged with the flag-reason canary, an own guide over ours on GitHub, and a found guide not checked yet, flagged.", states: &["gmail-gtab-check-open", "gmail-gtab-check-confirm"], build: check_open },
        Scenario { name: "gmail-gtab-review", about: "Two runs on 2026-11-10 and 2026-11-13, their guides not checked, one marked checked, and an own guide written later on one found guide's tab.", states: &["gmail-gtab-review"], build: review },
    ]
}

fn other(err: impl std::fmt::Display) -> CoreError {
    PluginError::Other(err.to_string()).into()
}

fn base(core: &Core, key: Option<&str>) -> Result<(), CoreError> {
    core.set_today(Some("2026-11-13"))?;
    scanned(core, Profile::Small)?;
    core.set_assistant_on(true)?;
    if let Some(key) = key {
        stand_in::use_claude(core)?;
        core.connect_claude(key)?;
    }
    Ok(())
}

/// One run of the ticked services within `cap_cents`, through the plugin's
/// own job, on the day `today`.
fn run(core: &Core, cap_cents: u32, today: &str) -> Result<(), CoreError> {
    on_day(core, today, || {
        let ctx = core.context(UPLINK)?;
        let started = uplink::start_guides_run(&ctx, uplink::GuidesRunKind::Find, cap_cents)?;
        core.allow_claude_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)?;
        Uplink.run_job(&ctx, GUIDES_JOB_KIND, &mut || false)?;
        Ok(())
    })
}

/// Run `f` on `day` in this app, then go back to the day it was on. Each
/// test's app has its own day, so tests run side by side (37g).
fn on_day<T>(core: &Core, day: &str, f: impl FnOnce() -> T) -> T {
    let before = core.today();
    core.set_today(Some(day)).expect("a YYYY-MM-DD day");
    let out = f();
    core.set_today(before.as_deref())
        .expect("the day it was on");
    out
}

/// DS-GM-40's GT12 to GT17, for Check existing (GM-39).
fn check_open(core: &Core) -> Result<(), CoreError> {
    base(core, Some(KEY))?;
    run(core, 30, "2026-11-12")?;
    let ctx = core.context(UPLINK)?;
    let found = uplink::guides_view(&ctx)?.lists.review;
    let pick = |at: usize| -> Result<uplink::GuidePick, CoreError> {
        let row = found.get(at).ok_or_else(|| other("too few found guides"))?;
        Ok(uplink::GuidePick {
            organization: row.organization.clone(),
            task: row.task.clone(),
        })
    };
    // GT14: checked more than a year back; GT13: the same day a year back.
    let (old, boundary, unchecked) = (pick(0)?, pick(1)?, pick(2)?);
    on_day(core, "2026-11-12", || {
        uplink::mark_guides_checked(&ctx, std::slice::from_ref(&old))
    })?;
    // GT13: flagged with no reason.
    uplink::flag_guide(
        &ctx,
        &old.organization,
        uplink::TaskId::parse(&old.task).ok_or_else(|| other("not a built-in task"))?,
        uplink::GuideWhich::Found,
        None,
    )?;
    on_day(core, "2026-11-13", || {
        uplink::mark_guides_checked(&ctx, &[boundary])
    })?;
    // GT17: a found guide not checked yet, flagged; it stays in Review.
    uplink::flag_guide(
        &ctx,
        &unchecked.organization,
        uplink::TaskId::parse(&unchecked.task).ok_or_else(|| other("not a built-in task"))?,
        uplink::GuideWhich::Found,
        Some(FLAG_REASON),
    )?;
    // GT15: our guide flagged with the flag-reason canary.
    uplink::flag_guide(
        &ctx,
        "netflix.com",
        uplink::TaskId::ChangeEmail,
        uplink::GuideWhich::Ours,
        Some(FLAG_REASON),
    )?;
    // GT16: my own guide over ours; neither is listed (D-GM-129).
    uplink::save_guide(
        &ctx,
        "github.com",
        uplink::TaskId::ChangeEmail.id(),
        OwnGuide::Sections {
            sections: vec![GuideSection {
                heading: "My steps".into(),
                body: GuideBody::Paragraph {
                    text: "DLPH-D40-CANARY-OWN-0002 My own GitHub steps.".into(),
                },
                links: Vec::new(),
            }],
            sources: Vec::new(),
        },
    )?;
    core.set_today(Some(CHECK_TODAY))?;
    Ok(())
}

fn first_open(core: &Core) -> Result<(), CoreError> {
    base(core, Some(KEY))
}

fn no_claude(core: &Core) -> Result<(), CoreError> {
    base(core, None)
}

fn stopped(core: &Core) -> Result<(), CoreError> {
    base(core, Some(KEY))?;
    uplink::start_guides_run(&core.context(UPLINK)?, uplink::GuidesRunKind::Find, 500)?;
    Ok(())
}

fn refused(core: &Core) -> Result<(), CoreError> {
    base(core, Some(NO_CREDIT_KEY))?;
    run(core, 500, "2026-11-13")
}

fn cap_reached(core: &Core) -> Result<(), CoreError> {
    base(core, Some(KEY))?;
    run(core, 10, "2026-11-13")
}

fn review(core: &Core) -> Result<(), CoreError> {
    base(core, Some(KEY))?;
    run(core, 20, "2026-11-10")?;
    // The second run finishes within its cap (gm-guides-done).
    run(core, 500, "2026-11-13")?;
    let ctx = core.context(UPLINK)?;
    let view = uplink::guides_view(&ctx)?;
    let first = view
        .lists
        .review
        .last()
        .ok_or_else(|| other("no found guide to check"))?;
    uplink::mark_guides_checked(
        &ctx,
        &[uplink::GuidePick {
            organization: first.organization.clone(),
            task: first.task.clone(),
        }],
    )?;
    // GT1's Amber Anchor: the screen list opens it (gm-accounts-found-mine).
    let own = view
        .lists
        .review
        .iter()
        .find(|r| r.organization == OWN_OVER_FOUND && r.task == uplink::TaskId::ChangeEmail.id())
        .ok_or_else(|| other("no found guide on Amber Anchor"))?;
    uplink::save_guide(
        &ctx,
        &own.organization,
        &own.task,
        OwnGuide::Sections {
            sections: vec![GuideSection {
                heading: "My steps".into(),
                body: GuideBody::Paragraph {
                    text: "DLPH-D40-CANARY-OWN-0001 I wrote this after the run.".into(),
                },
                links: Vec::new(),
            }],
            sources: Vec::new(),
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use freeorbit_uplink::{GuidesRunState, GuidesServiceState};

    fn built(name: &str) -> (tempfile::TempDir, Core) {
        let scenario = all().into_iter().find(|s| s.name == name).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        (scenario.build)(&core).unwrap_or_else(|err| panic!("{name}: {err}"));
        (dir, core)
    }

    fn walkdir(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            match path.is_dir() {
                true => out.extend(walkdir(&path)),
                false => out.push(path),
            }
        }
        out
    }

    // TEST-054, PERF-044, D-GM-173: a pause while a web task runs stops the
    // run at once, not after the task's round; the service it was on fails
    // as stopped and is unticked, to be asked again.
    #[test]
    fn a_pause_stops_a_running_web_task_at_once() {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        base(&core, Some(KEY)).unwrap();
        let ctx = core.context(UPLINK).unwrap();
        let first = uplink::guides_view(&ctx).unwrap().lists.find_new[0]
            .organization
            .clone();
        uplink::add_task(&ctx, &first, stand_in::claude::HELD_TASK).unwrap();
        let ticks: std::collections::BTreeMap<String, bool> = uplink::guides_view(&ctx)
            .unwrap()
            .lists
            .find_new
            .iter()
            .map(|row| (row.organization.clone(), row.organization == first))
            .collect();
        uplink::set_guide_ticks(&ctx, uplink::GuidesRunKind::Find, &ticks).unwrap();
        let started = uplink::start_guides_run(&ctx, uplink::GuidesRunKind::Find, 500).unwrap();
        core.allow_claude_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)
            .unwrap();
        let begun = std::time::Instant::now();
        let pause_at = std::time::Duration::from_millis(400);
        Uplink
            .run_job(&ctx, GUIDES_JOB_KIND, &mut || begun.elapsed() > pause_at)
            .unwrap();
        assert!(
            begun.elapsed() < stand_in::claude::HOLD / 2,
            "stopped after {:?}",
            begun.elapsed()
        );
        let view = uplink::guides_view(&ctx).unwrap();
        let run = view.run.unwrap();
        assert_eq!(run.state, GuidesRunState::Stopped);
        let service = run
            .services
            .iter()
            .find(|s| s.organization == first)
            .unwrap();
        assert_eq!(service.state, GuidesServiceState::Failed);
        assert!(view
            .lists
            .find_new
            .iter()
            .find(|row| row.organization == first)
            .is_some_and(|row| !row.ticked));
    }

    // GM-37.8, GM-37.19, R-GM-25: a refused account stops the run with
    // Claude's words, keeps the rest ticked, and the key is in no file but
    // the keychain stand-in.
    #[test]
    fn a_refused_account_ends_the_run_without_the_key() {
        let (dir, core) = built("gmail-gtab-refused");
        let view = uplink::guides_view(&core.context(UPLINK).unwrap()).unwrap();
        let run = view.run.unwrap();
        assert_eq!(run.state, GuidesRunState::Refused);
        assert!(run.said.unwrap().contains("credit balance"));
        assert!(run
            .services
            .iter()
            .any(|s| s.state == GuidesServiceState::Waiting));
        let waiting = run
            .services
            .iter()
            .find(|s| s.state == GuidesServiceState::Waiting)
            .unwrap();
        assert!(view
            .lists
            .find_new
            .iter()
            .any(|r| r.organization == waiting.organization && r.ticked));
        // The keychain stand-in file is the one place the key is kept.
        let leaked: Vec<_> = walkdir(dir.path())
            .into_iter()
            .filter(|path| !path.ends_with("test-secrets.json"))
            .filter(|path| {
                String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default())
                    .contains("nofunds-0002")
            })
            .collect();
        assert!(leaked.is_empty(), "{leaked:?}");
    }

    // GM-37.5, GM-37.7, GM-37.13, SEC-098: the run stays within its cap; the
    // rest stay ticked, and one that failed stays in Find new unticked.
    #[test]
    fn a_run_stops_before_the_cap() {
        let (_dir, core) = built("gmail-gtab-cap-reached");
        let view = uplink::guides_view(&core.context(UPLINK).unwrap()).unwrap();
        let run = view.run.unwrap();
        assert_eq!(run.state, GuidesRunState::AtCap);
        let started = run
            .services
            .iter()
            .filter(|s| {
                matches!(
                    s.state,
                    GuidesServiceState::Done | GuidesServiceState::Failed
                )
            })
            .count();
        assert!(started >= 1);
        assert!(
            run.spent_cents <= run.cap_cents,
            "the run stays within its cap (SEC-098)"
        );
        assert!(view.lists.find_new.iter().filter(|r| r.ticked).count() > 0);
        // A service core would not start within its share waits, ticked; it
        // is never failed for the cap (SEC-098).
        assert!(run
            .services
            .iter()
            .all(|s| !s.reason.as_deref().unwrap_or("").contains("cap")));
        for failed in run
            .services
            .iter()
            .filter(|s| s.state == GuidesServiceState::Failed)
        {
            let row = view
                .lists
                .find_new
                .iter()
                .find(|r| r.organization == failed.organization);
            assert!(row.is_some_and(|r| !r.ticked), "{}", failed.organization);
        }
    }

    // GM-39.1, GM-39.8, GM-39.10, GM-39.11, GM-39.12, D-GM-129: Check existing
    // lists our year-old guides and the found guide checked past a year,
    // with why; not my own, not ours behind it, not the found guide checked
    // a year to the day, and not a flagged found guide not checked yet.
    #[test]
    fn check_existing_lists_stale_and_flagged_guides() {
        let (_dir, core) = built("gmail-gtab-check-open");
        let ctx = core.context(UPLINK).unwrap();
        let view = on_day(&core, CHECK_TODAY, || uplink::guides_view(&ctx).unwrap());
        let found = view.lists.review.clone();
        let rows = &view.check;
        let netflix = rows
            .iter()
            .find(|r| r.organization == "netflix.com")
            .unwrap();
        assert!(netflix
            .tasks
            .iter()
            .any(|t| t.why.starts_with("Flagged by you")));
        assert!(!rows.iter().any(|r| r.organization == "github.com"
            && r.tasks
                .iter()
                .any(|t| t.task == uplink::TaskId::ChangeEmail)));
        assert!(rows
            .iter()
            .any(|r| r.tasks.iter().any(|t| t.which == uplink::GuideWhich::Found)));
        assert_eq!(
            rows.iter()
                .flat_map(|r| &r.tasks)
                .filter(|t| t.which == uplink::GuideWhich::Found)
                .count(),
            1,
            "the found guide checked a year to the day is not stale"
        );
        for unchecked in &found {
            assert!(!rows.iter().any(|r| {
                r.organization == unchecked.organization
                    && r.tasks.iter().any(|t| {
                        t.task.id() == unchecked.task && t.which == uplink::GuideWhich::Found
                    })
            }));
        }
    }

    // GM-39.13: a check stopped before its answer leaves the guide as it was,
    // with its date, its sources, and my flag.
    #[test]
    fn a_stopped_check_leaves_the_guide_as_it_was() {
        let (_dir, core) = built("gmail-gtab-check-open");
        let ctx = core.context(UPLINK).unwrap();
        let before = uplink::service_guide(&ctx, "netflix.com").unwrap();
        on_day(&core, CHECK_TODAY, || {
            let started =
                uplink::start_guides_run(&ctx, uplink::GuidesRunKind::Check, 500).unwrap();
            core.allow_claude_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)
                .unwrap();
            Uplink.run_job(&ctx, GUIDES_JOB_KIND, &mut || true).unwrap();
        });
        let after = uplink::service_guide(&ctx, "netflix.com").unwrap();
        assert_eq!(after.tab("change-email"), before.tab("change-email"));
        assert!(after.tab("change-email").unwrap().flag.is_some());
        let run = on_day(&core, CHECK_TODAY, || uplink::guides_view(&ctx).unwrap())
            .run
            .unwrap();
        assert_eq!(run.state, GuidesRunState::Stopped);
    }

    // GM-39.14: removing my flag takes a guide off Check existing unless it
    // is stale; a stale one stays, without its flag.
    #[test]
    fn removing_a_flag_leaves_only_stale_guides() {
        let (_dir, core) = built("gmail-gtab-check-open");
        let ctx = core.context(UPLINK).unwrap();
        let stale = on_day(&core, CHECK_TODAY, || uplink::guides_view(&ctx).unwrap())
            .check
            .into_iter()
            .flat_map(|r| {
                r.tasks
                    .into_iter()
                    .map(move |t| (r.organization.clone(), t))
            })
            .find(|(_, t)| t.which == uplink::GuideWhich::Found)
            .unwrap();
        uplink::unflag_guide(&ctx, &stale.0, stale.1.task).unwrap();
        uplink::unflag_guide(&ctx, "netflix.com", uplink::TaskId::ChangeEmail).unwrap();
        let rows = on_day(&core, CHECK_TODAY, || uplink::guides_view(&ctx).unwrap()).check;
        let still = rows
            .iter()
            .find(|r| r.organization == stale.0)
            .and_then(|r| r.tasks.iter().find(|t| t.task == stale.1.task))
            .unwrap();
        assert!(still.why.contains("older than 12 months"), "{}", still.why);
        let netflix = rows.iter().find(|r| r.organization == "netflix.com");
        assert!(netflix.is_none_or(|r| r.tasks.iter().all(|t| !t.why.starts_with("Flagged"))));
    }

    // GM-39.4, GM-39.5, GM-39.6: our guide that still matches keeps its
    // sections with a new date, a changed found guide comes back not checked,
    // and either answer clears the flag.
    #[test]
    fn a_check_keeps_or_replaces_and_clears_the_flag() {
        let (_dir, core) = built("gmail-gtab-check-open");
        let ctx = core.context(UPLINK).unwrap();
        let before = uplink::service_guide(&ctx, "netflix.com").unwrap();
        let ours_before = before.tab("change-email").unwrap().clone();
        on_day(&core, CHECK_TODAY, || {
            let started =
                uplink::start_guides_run(&ctx, uplink::GuidesRunKind::Check, 500).unwrap();
            core.allow_claude_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)
                .unwrap();
            Uplink
                .run_job(&ctx, GUIDES_JOB_KIND, &mut || false)
                .unwrap();
        });
        let after = uplink::service_guide(&ctx, "netflix.com").unwrap();
        let ours_after = after.tab("change-email").unwrap();
        assert_eq!(
            ours_after.shipped, ours_before.shipped,
            "sections unchanged"
        );
        assert_eq!(ours_after.checked.as_deref(), Some(CHECK_TODAY));
        assert!(ours_after.flag.is_none(), "the flag is cleared");
        assert!(
            ours_after.found.is_none(),
            "no new found guide when it still matches"
        );
        let view = on_day(&core, CHECK_TODAY, || uplink::guides_view(&ctx).unwrap());
        assert_eq!(view.run.unwrap().kind, uplink::GuidesRunKind::Check);
        assert!(
            view.lists.review.iter().any(|r| r.found == CHECK_TODAY),
            "a changed found guide is back in Review"
        );
    }

    // GM-36.4, GM-36.9, R-GM-22: a task I added is listed and asked by its
    // name, a Newsletters service for that task only; Delete account can be
    // added from the row; the guides found sit on their tabs and in Review.
    #[test]
    fn added_tasks_and_delete_account_are_asked() {
        use crate::checklist_mailbox::{EXTRA_TASK, LOYALTY_TASK};
        let (_dir, core) = built("gmail-gtab-first-open");
        let ctx = core.context(UPLINK).unwrap();
        let news = uplink::scan_status(&ctx, None)
            .unwrap()
            .services
            .into_iter()
            .find(|s| s.category_id == "newsletters")
            .unwrap()
            .organization;
        uplink::add_task(&ctx, &news, EXTRA_TASK).unwrap();
        uplink::add_task(&ctx, "netflix.com", LOYALTY_TASK).unwrap();
        uplink::ask_guide_delete_account(&ctx, "netflix.com", true).unwrap();
        let view = uplink::guides_view(&ctx).unwrap();
        let row = |org: &str| {
            view.lists
                .find_new
                .iter()
                .find(|r| r.organization == org)
                .unwrap()
                .clone()
        };
        let newsletter = row(&news);
        assert!(
            newsletter.tasks.is_empty(),
            "a Newsletter asks its added task only"
        );
        assert_eq!(newsletter.added[0].name, EXTRA_TASK);
        let netflix = row("netflix.com");
        assert!(netflix.tasks.contains(&uplink::TaskId::DeleteAccount));
        assert!(netflix.added.iter().any(|t| t.name == LOYALTY_TASK));
        let ticks: Vec<_> = view
            .lists
            .find_new
            .iter()
            .map(|r| {
                (
                    r.organization.clone(),
                    r.organization == news || r.organization == "netflix.com",
                )
            })
            .collect();
        uplink::set_guide_ticks(
            &ctx,
            uplink::GuidesRunKind::Find,
            &ticks.into_iter().collect(),
        )
        .unwrap();
        on_day(&core, "2026-11-13", || {
            let started = uplink::start_guides_run(&ctx, uplink::GuidesRunKind::Find, 500).unwrap();
            assert_eq!(started.web_tasks, 2);
            core.allow_claude_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)
                .unwrap();
            Uplink
                .run_job(&ctx, GUIDES_JOB_KIND, &mut || false)
                .unwrap();
        });
        let guide = uplink::service_guide(&ctx, &news).unwrap();
        let tab = guide
            .tabs
            .iter()
            .find(|t| t.added && t.label == EXTRA_TASK)
            .unwrap();
        assert!(
            tab.found.is_some(),
            "the found guide sits on the added task's tab"
        );
        let review = uplink::guides_view(&ctx).unwrap().lists.review;
        assert!(review.iter().any(|r| r.label == EXTRA_TASK));
        assert!(review
            .iter()
            .any(|r| r.organization == "netflix.com" && r.label == LOYALTY_TASK));
        assert!(review
            .iter()
            .any(|r| r.organization == "netflix.com" && r.task == "delete-account"));
    }

    // ERR-071, SEC-100: removing an added task takes its found guide with it,
    // so a task added in its place starts with none; Delete account asked
    // from a row can be taken back (TEST-040).
    #[test]
    fn a_removed_task_takes_its_found_guide() {
        use crate::checklist_mailbox::LOYALTY_TASK;
        let (_dir, core) = built("gmail-gtab-first-open");
        let ctx = core.context(UPLINK).unwrap();
        let added = uplink::add_task(&ctx, "netflix.com", LOYALTY_TASK).unwrap();
        let id = added.tabs.iter().find(|t| t.added).unwrap().id.clone();
        uplink::ask_guide_delete_account(&ctx, "netflix.com", true).unwrap();
        uplink::ask_guide_delete_account(&ctx, "netflix.com", false).unwrap();
        let view = uplink::guides_view(&ctx).unwrap();
        let row = view
            .lists
            .find_new
            .iter()
            .find(|r| r.organization == "netflix.com")
            .unwrap();
        assert!(!row.delete_asked && row.delete_offered);
        let ticks = view
            .lists
            .find_new
            .iter()
            .map(|r| (r.organization.clone(), r.organization == "netflix.com"))
            .collect();
        uplink::set_guide_ticks(&ctx, uplink::GuidesRunKind::Find, &ticks).unwrap();
        on_day(&core, "2026-11-13", || {
            let started = uplink::start_guides_run(&ctx, uplink::GuidesRunKind::Find, 500).unwrap();
            core.allow_claude_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)
                .unwrap();
            Uplink
                .run_job(&ctx, GUIDES_JOB_KIND, &mut || false)
                .unwrap();
        });
        let found = |ctx: &freeorbit_plugin_api::PluginContext| {
            uplink::guides_view(ctx)
                .unwrap()
                .lists
                .review
                .into_iter()
                .any(|r| r.organization == "netflix.com" && r.task == id)
        };
        assert!(found(&ctx));
        uplink::remove_task(&ctx, "netflix.com", &id).unwrap();
        let again = uplink::add_task(&ctx, "netflix.com", "Another task").unwrap();
        let new = again.tabs.iter().find(|t| t.added).unwrap();
        assert!(
            new.found.is_none(),
            "a new task does not inherit the old guide"
        );
        assert!(!found(&ctx));
    }

    // GM-36.8: with Claude connected and the top services ticked, nothing is
    // sent and nothing spent until Fetch starts a run.
    #[test]
    fn nothing_is_sent_before_fetch() {
        let (_dir, core) = built("gmail-gtab-first-open");
        let view = uplink::guides_view(&core.context(UPLINK).unwrap()).unwrap();
        assert!(view.run.is_none());
        assert!(view.lists.find_new.iter().any(|r| r.ticked));
        assert!(view.lists.review.is_empty());
    }

    // GM-38.5: a found guide is in the export only with its mark, as the
    // user's own guides are, in both formats.
    #[test]
    fn the_export_holds_found_guides_with_their_mark() {
        let (_dir, core) = built("gmail-gtab-review");
        let ctx = core.context(UPLINK).unwrap();
        let markdown = uplink::export_checklist(&ctx, "markdown").unwrap();
        assert!(markdown.contains("## Found by the assistant"));
        assert!(markdown.contains("Not checked yet."));
        assert!(markdown.contains("checked by you on"));
        let csv = uplink::export_checklist(&ctx, "csv").unwrap();
        assert!(csv.lines().next().unwrap().contains("Found guides"));
        assert!(csv.contains("Not checked yet."));
    }

    // GM-38.1, GM-40.1, R-GM-235: found guides are kept per service and task,
    // newest run first, and one marked checked leaves Review (GM-40.3).
    #[test]
    fn found_guides_are_kept_and_reviewed_newest_first() {
        let (_dir, core) = built("gmail-gtab-review");
        let view = uplink::guides_view(&core.context(UPLINK).unwrap()).unwrap();
        let review = &view.lists.review;
        assert!(review.len() >= 2);
        assert!(review.windows(2).all(|w| w[0].run >= w[1].run));
        assert!(review.iter().any(|r| r.found == "2026-11-10"));
        // A service whose guide failed its checks keeps nothing (GM-37.11).
        let run = view.run.unwrap();
        let failed: Vec<_> = run
            .services
            .iter()
            .filter(|s| s.state == GuidesServiceState::Failed)
            .collect();
        assert!(failed
            .iter()
            .all(|s| !review.iter().any(|r| r.organization == s.organization)));
    }

    // GM-38.12, GM-40.3, GM-40.7: Discard removes only the found guide; the user's own
    // guide on that tab stays, and the service is back in Find new.
    #[test]
    fn discard_takes_only_the_found_guide() {
        let (_dir, core) = built("gmail-gtab-review");
        let ctx = core.context(UPLINK).unwrap();
        let own = uplink::guides_view(&ctx)
            .unwrap()
            .lists
            .review
            .into_iter()
            .find(|r| {
                r.organization == OWN_OVER_FOUND && r.task == uplink::TaskId::ChangeEmail.id()
            })
            .unwrap();
        let before = uplink::service_guide(&ctx, &own.organization).unwrap();
        let pick = uplink::GuidePick {
            organization: own.organization.clone(),
            task: own.task.clone(),
        };
        let view = uplink::discard_found_guides(&ctx, &[pick]).unwrap();
        assert!(!view
            .lists
            .review
            .iter()
            .any(|r| r.organization == own.organization && r.task == own.task));
        let after = uplink::service_guide(&ctx, &own.organization).unwrap();
        assert_eq!(
            after.tab(&own.task).unwrap().own,
            before.tab(&own.task).unwrap().own
        );
        assert!(after.tab(&own.task).unwrap().own.is_some());
    }
}
