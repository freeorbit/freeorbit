//! The `gmail-gtab-` states of `guides-tab.md`, DS-GM-40: DS-GM-23's `small`
//! archive scanned, the assistant on, and Claude connected to the stand-in,
//! with runs made through the plugin's own job against it (GM-35 to GM-38,
//! GM-40). Dates come from `FREEORBIT_TODAY`, as the page's do (D-WF-045).

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::{Plugin, PluginError};
use freeorbit_uplink::{
    self as gmail, GuideBody, GuideSection, OwnGuide, Uplink, GUIDES_JOB_KIND, GUIDES_TOOL_LINE,
};

use crate::scenarios::Scenario;
use crate::stand_in;
use crate::uplink::checklist_mailbox::Profile;
use crate::uplink::updates::scanned;

const UPLINK: &str = freeorbit_uplink::ID;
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
        Scenario { name: "gmail-gtab-review", about: "Two runs on 2026-11-10 and 2026-11-13, their guides not checked, one marked checked, and an own guide written later on one found guide's tab.", states: &["gmail-gtab-review"], build: review },
    ]
}

fn other(err: impl std::fmt::Display) -> CoreError {
    PluginError::Other(err.to_string()).into()
}

fn base(core: &Core, key: Option<&str>) -> Result<(), CoreError> {
    std::env::set_var("FREEORBIT_TODAY", "2026-11-13");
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
    // Today is read from the environment, which every thread shares, so runs
    // on different days take turns.
    static TODAY: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _today = TODAY
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    std::env::set_var("FREEORBIT_TODAY", today);
    let ctx = core.context(UPLINK)?;
    let started = gmail::start_guides_run(&ctx, cap_cents)?;
    core.allow_claude_tasks(UPLINK, GUIDES_TOOL_LINE, started.tasks)?;
    Uplink.run_job(&ctx, GUIDES_JOB_KIND, &mut || false)?;
    std::env::set_var("FREEORBIT_TODAY", "2026-11-13");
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
    gmail::start_guides_run(&core.context(UPLINK)?, 500)?;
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
    let view = gmail::guides_view(&ctx)?;
    let first = view
        .lists
        .review
        .last()
        .ok_or_else(|| other("no found guide to check"))?;
    gmail::mark_guides_checked(
        &ctx,
        &[gmail::GuidePick {
            organization: first.organization.clone(),
            task: first.task,
        }],
    )?;
    let own = view
        .lists
        .review
        .first()
        .ok_or_else(|| other("no found guide"))?;
    gmail::save_guide(
        &ctx,
        &own.organization,
        own.task.id(),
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

    // GM-37.8, GM-37.19, R-GM-25: a refused account stops the run with
    // Claude's words, keeps the rest ticked, and the key is in no file but
    // the keychain stand-in.
    #[test]
    fn a_refused_account_ends_the_run_without_the_key() {
        let (dir, core) = built("gmail-gtab-refused");
        let view = gmail::guides_view(&core.context(UPLINK).unwrap()).unwrap();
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

    // GM-37.5, GM-37.7, GM-37.13: no service starts past the cap; the rest
    // stay ticked, and one that failed stays in Find new unticked.
    #[test]
    fn a_run_stops_before_the_cap() {
        let (_dir, core) = built("gmail-gtab-cap-reached");
        let view = gmail::guides_view(&core.context(UPLINK).unwrap()).unwrap();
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
        assert_eq!(started, 1, "one service fits a $0.10 cap");
        assert!(view.lists.find_new.iter().filter(|r| r.ticked).count() > 0);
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

    // GM-36.8: with Claude connected and the top services ticked, nothing is
    // sent and nothing spent until Fetch starts a run.
    #[test]
    fn nothing_is_sent_before_fetch() {
        let (_dir, core) = built("gmail-gtab-first-open");
        let view = gmail::guides_view(&core.context(UPLINK).unwrap()).unwrap();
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
        let markdown = gmail::export_checklist(&ctx, "markdown").unwrap();
        assert!(markdown.contains("## Found by the assistant"));
        assert!(markdown.contains("Not checked yet."));
        assert!(markdown.contains("checked by you on"));
        let csv = gmail::export_checklist(&ctx, "csv").unwrap();
        assert!(csv.lines().next().unwrap().contains("Found guides"));
        assert!(csv.contains("Not checked yet."));
    }

    // GM-38.1, GM-40.1, R-GM-235: found guides are kept per service and task,
    // newest run first, and one marked checked leaves Review (GM-40.3).
    #[test]
    fn found_guides_are_kept_and_reviewed_newest_first() {
        let (_dir, core) = built("gmail-gtab-review");
        let view = gmail::guides_view(&core.context(UPLINK).unwrap()).unwrap();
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
        let own = gmail::guides_view(&ctx).unwrap().lists.review[0].clone();
        let before = gmail::service_guide(&ctx, &own.organization).unwrap();
        let pick = gmail::GuidePick {
            organization: own.organization.clone(),
            task: own.task,
        };
        let view = gmail::discard_found_guides(&ctx, &[pick]).unwrap();
        assert!(!view
            .lists
            .review
            .iter()
            .any(|r| r.organization == own.organization && r.task == own.task));
        let after = gmail::service_guide(&ctx, &own.organization).unwrap();
        assert_eq!(
            after.tab(own.task.id()).unwrap().own,
            before.tab(own.task.id()).unwrap().own
        );
        assert!(after.tab(own.task.id()).unwrap().own.is_some());
    }
}
