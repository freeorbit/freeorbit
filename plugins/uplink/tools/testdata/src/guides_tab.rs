//! The `gmail-gtab-` states of `guides-tab/data.md`, DS-GM-40: DS-GM-23's `small`
//! archive scanned, the assistant on, and Claude connected to the stand-in,
//! with runs made through the plugin's own job against it (GM-35 to GM-38,
//! GM-40). Dates come from each app's own day (37g); the app opened on a
//! state starts on its day through `FREEORBIT_TODAY` (D-WF-045).

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::{Plugin, PluginError};
use freeorbit_uplink::{
    self as uplink, GuideBody, GuideSection, OwnGuide, Uplink, GUIDES_JOB_KIND, GUIDES_TOOL_LINE,
};

use crate::checklist_mailbox::{Profile, Stamp, MARA};
use crate::discover::mbox::MARA_ADDRESS;
use crate::stand_in;
use crate::testkit::Scenario;
use crate::updates::scanned_with;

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
        Scenario { name: "gmail-gtab-first-open", about: "DS-GM-40: DS-GM-23 small with GT21's sent mail scanned on 2026-11-13, AI on, Claude connected to the stand-in; nothing fetched, ticks untouched, cap never set.", states: &["gmail-gtab-first-open", "gmail-gtab-confirm"], build: first_open },
        Scenario { name: "gmail-gtab-update-ready", about: "As gmail-gtab-first-open, with the app pointed at the stand-in's update feed, which offers a newer version. Claude answers at a person's pace, so a Guides run started on screen is still running when Install is pressed (app-confirm-update, D-APP-171).", states: &[], build: update_ready },
        Scenario { name: "gmail-gtab-no-claude", about: "As gmail-gtab-first-open, with Claude not connected.", states: &["gmail-gtab-no-claude"], build: no_claude },
        Scenario { name: "gmail-gtab-stopped", about: "A run started and cut off by the app's exit; the next start marks it stopped, nothing found.", states: &["gmail-gtab-stopped", "gmail-gtab-running"], build: stopped },
        Scenario { name: "gmail-gtab-refused", about: "A run that Claude stopped by refusing the account for no credit, its key echoed back.", states: &["gmail-gtab-refused"], build: refused },
        Scenario { name: "gmail-gtab-cap-reached", about: "A run with a $0.10 cap that ended when the next service's estimate would pass it; the rest stay ticked.", states: &["gmail-gtab-cap-reached"], build: cap_reached },
        Scenario { name: "gmail-gtab-check-open", about: "DS-GM-40 for Check existing, on 2027-11-13: our guides a year old, found guides checked 2026-11-12 and 2026-11-13, our Netflix guide flagged with the flag-reason canary, an own guide over ours on GitHub, and a found guide not checked yet, flagged.", states: &["gmail-gtab-check-open", "gmail-gtab-check-confirm"], build: check_open },
        Scenario { name: "gmail-gtab-review", about: "Two runs on 2026-11-10 and 2026-11-13, their guides not checked, one marked checked, and an own guide written later on one found guide's tab.", states: &["gmail-gtab-review"], build: review },
        Scenario { name: "gmail-gtab-ship-list", about: "A developer build's Shipping list (GM-41): gmail-gtab-review, then the newer run's found guides marked checked on 2026-11-12, a side-panel guide saved 2026-11-11 and edited since, one hand-written and one with its sources removed, and a scratch copy of the catalog picked.", states: &["gmail-gtab-ship-list"], build: ship_list },
    ]
}

fn other(err: impl std::fmt::Display) -> CoreError {
    PluginError::Other(err.to_string()).into()
}

/// GT21's three services, whose only mail is mail Mara wrote (D-GM-234): to a
/// person at its domain, to its `support@`, and to a person where the
/// assistant has said yes to an account.
const GT21_PERSON: &str = "fernhill-studio.test";
const GT21_TEAM: &str = "kestrel-works.test";
const GT21_ASKED: &str = "wren-lettings.test";

/// GT21's sent mail as Takeout's mbox writes it, each with DS-GM-40's marker
/// and mail canaries (R-GM-21), layered on DS-GM-23 `small` (D-GM-234). Each
/// date is one stamp, in Sydney's summer time.
fn gt21_mail() -> Vec<u8> {
    let sent = [
        (1, "Olive Marsh", "olive.marsh", GT21_PERSON, 13, 10),
        (2, "Kestrel Works support", "support", GT21_TEAM, 14, 11),
        (3, "Ana Reyes", "ana.reyes", GT21_ASKED, 15, 12),
    ];
    let mut out = String::new();
    for (n, display, local, host, day, hour) in sent {
        let date = Stamp::new(2026, 10, day, hour, 0, 660);
        out.push_str(&format!(
            "From {MARA_ADDRESS} {}\n\
             From: {MARA}\n\
             To: {display} <{local}+DLPH-D40-CANARY-ADDRESS-{n}@{host}>\n\
             Subject: A question DLPH-D40-CANARY-SUBJECT-{n}\n\
             Date: {}\n\
             Message-ID: <DLPH-D40-GT21-{n}@gmail.test>\n\
             X-Gmail-Labels: Sent\n\
             Content-Type: text/plain; charset=UTF-8\n\
             Content-Transfer-Encoding: 7bit\n\n\
             DLPH-D40-MSG-GT21-{n}\n\
             DLPH-D40-CANARY-BODY-{n}\n\n",
            date.asctime(),
            date.header(),
        ));
    }
    out.into_bytes()
}

fn base(core: &Core, key: Option<&str>) -> Result<(), CoreError> {
    core.set_today(Some("2026-11-13"))?;
    scanned_with(core, Profile::Small, &gt21_mail())?;
    core.set_assistant_on(true)?;
    // GT21's third: the assistant's stored yes to an account (GM-15.9), from
    // one Suggest categories run of that service alone, confirmed so the
    // checklist shows no suggestion bar the frames do not draw.
    stand_in::use_claude(core)?;
    core.connect_claude(KEY)?;
    crate::suggest::run_for(core, |s| s.organization == GT21_ASKED)?;
    uplink::confirm_suggestions(&core.context(UPLINK)?, Some(vec![GT21_ASKED.to_owned()]))?;
    match key {
        Some(key) if key == KEY => {}
        Some(key) => {
            core.connect_claude(key)?;
        }
        None => {
            core.remove_claude_key()?;
        }
    }
    Ok(())
}

/// One run of the ticked services within `cap_cents`, through the plugin's
/// own job, on the day `today`.
fn run(core: &Core, cap_cents: u32, today: &str) -> Result<(), CoreError> {
    on_day(core, today, || {
        let ctx = core.context(UPLINK)?;
        let started = uplink::start_guides_run(&ctx, uplink::GuidesRunKind::Find, cap_cents)?;
        core.allow_web_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)?;
        Uplink.run_job(&ctx, GUIDES_JOB_KIND, &mut || false)?;
        Ok(())
    })
}

/// Set Find new's ticks as `pick` says, as the user does by hand, such as
/// opening Other services and ticking it (D-GM-237).
fn tick_listed(
    core: &Core,
    pick: impl FnOnce(&[uplink::FindRow]) -> std::collections::BTreeMap<String, bool>,
) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    let rows = uplink::guides_view(&ctx)?.lists.find_new;
    uplink::set_guide_ticks(&ctx, uplink::GuidesRunKind::Find, &pick(&rows))?;
    Ok(())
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

/// `gmail-gtab-update-ready`: first open, and the feed offers the next build.
fn update_ready(core: &Core) -> Result<(), CoreError> {
    first_open(core)?;
    stand_in::use_update_feed(core)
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
    found_beside_ours(core)?;
    // The first run leaves three of the lowest key services unticked, so the
    // checklist still has key services to find (gm-accounts-found: "Guides
    // for 9 of your 12 key services"); the second is the Other services the
    // user opened and ticked, since they start unticked (D-GM-237). It
    // finishes within its cap (gm-guides-done).
    tick_listed(core, |rows| {
        // GT22 is fetched in the first run, so the three left out are others.
        let gt22 = freeorbit_testdata_base::stand_in::claude::CHANGE_EMAIL_GAP;
        let left_out: Vec<&str> = rows
            .iter()
            .rev()
            .filter(|r| r.key && r.organization != gt22)
            .take(3)
            .map(|r| r.organization.as_str())
            .collect();
        rows.iter()
            .map(|r| {
                let on = r.key && !left_out.contains(&r.organization.as_str());
                (r.organization.clone(), on)
            })
            .collect()
    })?;
    run(core, 20, "2026-11-10")?;
    tick_listed(core, |rows| {
        rows.iter()
            .map(|r| (r.organization.clone(), !r.key))
            .collect()
    })?;
    run(core, 500, "2026-11-13")?;
    let ctx = core.context(UPLINK)?;
    let view = uplink::guides_view(&ctx)?;
    let first = view
        .lists
        .review
        .iter()
        .rev()
        .find(|r| ![OURS_AND_FOUND, MINE_OURS_FOUND].contains(&r.organization.as_str()))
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
    // Mine over GitHub's ours and found Other emails (gm-accounts-found-mine).
    uplink::save_guide(
        &ctx,
        MINE_OURS_FOUND,
        beside_ours_task(MINE_OURS_FOUND).id(),
        OwnGuide::Sections {
            sections: vec![GuideSection {
                heading: "My steps".into(),
                body: GuideBody::Paragraph {
                    text: "DLPH-D40-CANARY-OWN-0003 I wrote this beside both.".into(),
                },
                links: Vec::new(),
            }],
            sources: Vec::new(),
        },
    )?;
    Ok(())
}

/// Shipped guides a check finds newer steps for (the stand-in answers new
/// steps to a guide headed "Change your email" or "Other addresses"), so a
/// found guide sits beside ours (cases.md: Ours and Found; Mine, Ours, and
/// Found): Etsy's Change email, and GitHub's Other emails.
const OURS_AND_FOUND: &str = "etsy.com";
const MINE_OURS_FOUND: &str = "github.com";
/// The tab each of the two is checked on.
fn beside_ours_task(organization: &str) -> uplink::TaskId {
    match organization {
        MINE_OURS_FOUND => uplink::TaskId::OtherEmails,
        _ => uplink::TaskId::ChangeEmail,
    }
}

/// A Check run on 2026-11-09, before the Find runs, of those two flagged
/// guides. The answer clears each flag and leaves a found guide, not
/// checked, beside ours.
fn found_beside_ours(core: &Core) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    for organization in [OURS_AND_FOUND, MINE_OURS_FOUND] {
        uplink::flag_guide(
            &ctx,
            organization,
            beside_ours_task(organization),
            uplink::GuideWhich::Ours,
            None,
        )?;
    }
    let ticks: std::collections::BTreeMap<String, bool> = uplink::guides_view(&ctx)?
        .check
        .iter()
        .map(|row| {
            let org = row.organization.as_str();
            (
                org.to_owned(),
                [OURS_AND_FOUND, MINE_OURS_FOUND].contains(&org),
            )
        })
        .collect();
    uplink::set_guide_ticks(&ctx, uplink::GuidesRunKind::Check, &ticks)?;
    on_day(core, "2026-11-09", || {
        let started = uplink::start_guides_run(&ctx, uplink::GuidesRunKind::Check, 500)?;
        core.allow_web_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)?;
        Uplink.run_job(&ctx, GUIDES_JOB_KIND, &mut || false)?;
        Ok::<(), CoreError>(())
    })
}

/// The save-folder key a developer build's Add to shipped catalog writes
/// through (`freeorbit_uplink::SHIP_TARGET`, compiled only with dev-catalog).
const SHIP_TARGET: &str = "dev-catalog-services";

/// gmail-gtab-ship-list (DS-GM-40, GM-41): the review state, then the newer
/// run's found guides checked, side-panel guides as GT19 and GT20 say, and a
/// scratch copy of the catalog picked (R-GM-41). The Shipping list itself
/// shows only in a developer build (D-GM-137).
fn ship_list(core: &Core) -> Result<(), CoreError> {
    review(core)?;
    let ctx = core.context(UPLINK)?;
    // The Shipping list keeps GT19, GT20 and Amber Anchor only: Etsy's own
    // guide is the review state's (gm-accounts-found-mine).
    uplink::clear_guide(
        &ctx,
        MINE_OURS_FOUND,
        beside_ours_task(MINE_OURS_FOUND).id(),
    )?;
    let view = uplink::guides_view(&ctx)?;
    let newest = view
        .lists
        .review
        .iter()
        .map(|r| r.run)
        .max()
        .unwrap_or_default();
    let picks: Vec<uplink::GuidePick> = view
        .lists
        .review
        .iter()
        .filter(|r| r.run == newest && r.organization != OWN_OVER_FOUND)
        .map(|r| uplink::GuidePick {
            organization: r.organization.clone(),
            task: r.task.clone(),
        })
        .collect();
    on_day(core, "2026-11-12", || {
        uplink::mark_guides_checked(&ctx, &picks)
    })?;
    // GT19 and GT20's second: services with no guide found, given a side-panel
    // guide each.
    let mut free = view
        .lists
        .find_new
        .iter()
        .map(|row| row.organization.clone())
        .filter(|org| org.ends_with(".test"));
    let edited = free.next().ok_or_else(|| other("no service for GT19"))?;
    let stripped = free.next().ok_or_else(|| other("no service for GT20"))?;
    for org in [&edited, &stripped] {
        save_panel_guide(&ctx, org)?;
    }
    // Saved on 2026-11-11, so the edit below is later (D-GM-160, D-GM-163).
    ctx.with_db(|conn| {
        conn.execute(
            "UPDATE own_guide SET proposal_saved_at = '2026-11-11T01:00:00Z'
             WHERE proposal_saved_at IS NOT NULL",
            [],
        )?;
        Ok(())
    })?;
    rewrite_panel_guide(&ctx, &edited, true)?;
    rewrite_panel_guide(&ctx, &stripped, false)?;
    let copy = core.data_dir().join("repository-copy");
    let services = copy.join("plugins/uplink/data/services");
    std::fs::create_dir_all(&services).map_err(other)?;
    let shipped = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/services");
    for entry in std::fs::read_dir(&shipped).map_err(other)? {
        let path = entry.map_err(other)?.path();
        if let Some(name) = path.file_name() {
            std::fs::copy(&path, services.join(name)).map_err(other)?;
        }
    }
    std::fs::write(
        services.join("README.md"),
        "DS-GM-40's scratch catalog copy (R-GM-41).\n",
    )
    .map_err(other)?;
    core.note_save_target(UPLINK, SHIP_TARGET, &services, true)?;
    Ok(())
}

/// Save a side-panel proposal for `org`'s Change email, as GM-29's Save as
/// my guide does, with two sources on the service's own domain.
fn save_panel_guide(ctx: &freeorbit_plugin_api::PluginContext, org: &str) -> Result<(), CoreError> {
    let page = |n: u32| format!("https://help.{org}/DLPH-D40-PANEL-{n}");
    let reply = serde_json::json!({
        "sections": [{
            "heading": "Where to change it",
            "steps": ["Sign in and open Profile.", "Choose Email, then enter the new address."],
            "links": [{ "label": "Profile", "address": page(1) }],
        }],
        "sources": [
            { "label": "Change your email", "address": page(1) },
            { "label": "Account help", "address": page(2) },
        ],
    })
    .to_string();
    let subject = uplink::guide_subject(org, uplink::TaskId::ChangeEmail.id());
    Uplink.assistant_save_proposal(
        ctx,
        uplink::GUIDE_ACTION,
        &subject,
        &reply,
        &[page(1), page(2)],
    )?;
    Ok(())
}

/// Edit a side-panel guide after Save: a changed step, or every source
/// removed (GT19, GT20).
fn rewrite_panel_guide(
    ctx: &freeorbit_plugin_api::PluginContext,
    org: &str,
    keep_sources: bool,
) -> Result<(), CoreError> {
    let tab = uplink::TaskId::ChangeEmail.id();
    let guide = uplink::service_guide(ctx, org)?;
    let Some(OwnGuide::Sections {
        mut sections,
        sources,
    }) = guide.tab(tab).and_then(|t| t.own.clone())
    else {
        return Err(other("no side-panel guide to edit"));
    };
    if let Some(GuideBody::Steps { steps }) = sections.first_mut().map(|s| &mut s.body) {
        steps.push("DLPH-D40-CANARY-EDITED-0001 Confirm the code it sends.".into());
    }
    let sources = if keep_sources { sources } else { Vec::new() };
    uplink::save_guide(ctx, org, tab, OwnGuide::Sections { sections, sources })?;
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
        core.allow_web_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)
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
            core.allow_web_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)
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
            core.allow_web_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)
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

    // GT21, GM-36.11, GM-15.9, D-GM-234: a service with only mail I wrote
    // to a person is listed in its place, not ticked on first open; the
    // assistant's yes to an account ticks by score. Mail to a team, Unsorted
    // here, waits under Other services, unticked (D-GM-237). What a run is
    // built from names no address.
    // GM-35.1, GM-35.5, GM-36.3, D-GM-236, D-GM-237, D-GM-239, DS-GM-40's
    // expected counts: on first open only key services are ticked and
    // counted; the Other services are listed, folded, and unticked; the line's
    // total counts every key service left to do, those with our guide too.
    #[test]
    fn first_open_ticks_and_counts_key_services_only() {
        let (_dir, core) = built("gmail-gtab-first-open");
        let ctx = core.context(UPLINK).unwrap();
        let lists = uplink::guides_view(&ctx).unwrap().lists;
        let key_to_find = lists.key_to_find;
        assert!(key_to_find > 0, "key services to find");
        assert!(
            lists.find_new.iter().any(|row| !row.key),
            "Other services listed"
        );
        assert!(lists
            .find_new
            .iter()
            .filter(|row| !row.key)
            .all(|row| !row.ticked));
        assert!(
            lists.key_services > key_to_find,
            "some key services already have our guide: {} of {}",
            key_to_find,
            lists.key_services
        );
    }

    #[test]
    fn gt21_only_mail_i_wrote_is_ticked_by_its_kind() {
        let (_dir, core) = built("gmail-gtab-first-open");
        let ctx = core.context(UPLINK).unwrap();
        let rows = uplink::guides_view(&ctx).unwrap().lists.find_new;
        let at = |org: &str| {
            rows.iter()
                .position(|r| r.organization == org)
                .unwrap_or_else(|| panic!("{org} listed in Find new"))
        };
        assert!(
            !rows[at(GT21_PERSON)].ticked,
            "only mail I wrote to a person"
        );
        let team = &rows[at(GT21_TEAM)];
        assert!(
            !team.key && !team.ticked,
            "mail to its team, under Other services"
        );
        assert!(rows[at(GT21_ASKED)].ticked, "the assistant's yes");
        for org in [GT21_PERSON, GT21_TEAM, GT21_ASKED] {
            let row = format!("{:?}", rows[at(org)]);
            assert!(!row.contains("CANARY-ADDRESS"), "R-GM-22: {row}");
        }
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
            core.allow_web_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)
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
            core.allow_web_tasks(UPLINK, GUIDES_TOOL_LINE, started.web_tasks)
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

    // GM-41.14, GM-41.19, GM-41.21, R-GM-41: the Shipping list's state holds
    // checked found guides, a side-panel guide edited since with its
    // sources, one with every source removed, and a scratch catalog copy.
    #[test]
    fn the_ship_list_state_holds_its_guides_and_a_copy() {
        let (dir, core) = built("gmail-gtab-ship-list");
        let ctx = core.context(UPLINK).unwrap();
        let view = uplink::guides_view(&ctx).unwrap();
        assert!(view
            .lists
            .review
            .iter()
            .all(|r| r.found != "2026-11-13" || r.organization == OWN_OVER_FOUND));
        let mut with_sources = 0;
        let mut without = 0;
        for row in uplink::scan_status(&ctx, None).unwrap().services {
            let guide = uplink::service_guide(&ctx, &row.organization).unwrap();
            if let Some(OwnGuide::Sections { sections, sources }) = guide
                .tab(uplink::TaskId::ChangeEmail.id())
                .and_then(|t| t.own.clone())
            {
                if sources.is_empty() {
                    without += 1;
                } else {
                    with_sources += 1;
                    assert!(format!("{sections:?}").contains("DLPH-D40-CANARY-EDITED-0001"));
                }
            }
        }
        // GT19 with its sources; GT20: the one stripped, and Amber Anchor by hand.
        assert_eq!((with_sources, without), (1, 2));
        let copy = dir
            .path()
            .join("repository-copy/plugins/uplink/data/services");
        assert!(copy.join("README.md").is_file());
        assert!(copy.join("chase.toml").is_file());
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

    // GM-37.20, GM-40.1, G-GM-41: GT22's pages leave Change email out; the
    // service is done, its Change email kept as not in its sources, its Review
    // row warns, and it leaves Find new.
    #[test]
    fn a_change_email_gap_is_kept_and_leaves_find_new() {
        use freeorbit_testdata_base::stand_in::claude::CHANGE_EMAIL_GAP;
        let (_dir, core) = built("gmail-gtab-review");
        let view = uplink::guides_view(&core.context(UPLINK).unwrap()).unwrap();
        // A failed service keeps nothing (GM-37.11), so a kept gap is a done one.
        let gap = view
            .lists
            .review
            .iter()
            .find(|r| r.organization == CHANGE_EMAIL_GAP && r.task == "change-email")
            .unwrap();
        assert_eq!(
            gap.warning.as_deref(),
            Some("Change email: not in its sources")
        );
        assert!(view
            .lists
            .review
            .iter()
            .any(|r| r.organization == CHANGE_EMAIL_GAP
                && r.task == "other-emails"
                && r.warning.is_none()));
        assert!(!view
            .lists
            .find_new
            .iter()
            .any(|r| r.organization == CHANGE_EMAIL_GAP));
    }

    // GM-36.12, D-GM-223, G-GM-38 to G-GM-40: the run's tasks start as the
    // category says; a task left out is asked of no one, and a service with
    // nothing left is not listed; Delete account on asks it of every listed
    // service but Newsletters; a row's own Delete account stays.
    #[test]
    fn the_run_asks_only_the_tasks_picked() {
        use uplink::TaskId::{ChangeEmail, DeleteAccount, OtherEmails};
        let (_dir, core) = built("gmail-gtab-first-open");
        let ctx = core.context(UPLINK).unwrap();
        let start = uplink::guides_view(&ctx).unwrap().lists;
        assert_eq!(start.task_picks, uplink::GuideTaskPicks::default());
        assert!(start
            .find_new
            .iter()
            .all(|r| !r.tasks.contains(&DeleteAccount)));
        let shopping = start
            .find_new
            .iter()
            .find(|r| r.category_id == "shopping")
            .unwrap();
        assert_eq!(shopping.tasks, [ChangeEmail], "a pick follows the category");

        let lists = uplink::pick_guide_task(&ctx, uplink::GuideRunTask::OtherEmails, false)
            .unwrap()
            .lists;
        assert!(!lists.task_picks.other_emails);
        assert!(lists
            .find_new
            .iter()
            .all(|r| !r.tasks.contains(&OtherEmails)));
        assert!(
            !lists
                .find_new
                .iter()
                .any(|r| r.organization == "netflix.com"),
            "Netflix needs only Other emails, so it is not listed"
        );
        assert!(
            lists.with_guide <= start.with_guide,
            "a left-out task is not a guide"
        );

        uplink::ask_guide_delete_account(&ctx, "netflix.com", true).unwrap();
        let lists = uplink::guides_view(&ctx).unwrap().lists;
        let netflix = lists
            .find_new
            .iter()
            .find(|r| r.organization == "netflix.com")
            .unwrap();
        assert_eq!(netflix.tasks, [DeleteAccount], "a row's own task stays");

        let lists = uplink::pick_guide_task(&ctx, uplink::GuideRunTask::DeleteAccount, true)
            .unwrap()
            .lists;
        assert!(lists
            .find_new
            .iter()
            .filter(|r| r.category_id != "newsletters")
            .all(|r| r.tasks.contains(&DeleteAccount) && !r.delete_offered && !r.delete_asked));
        assert!(lists
            .find_new
            .iter()
            .filter(|r| r.category_id == "newsletters")
            .all(|r| r.tasks.is_empty()));
        // No run picks Unsubscribe, and the command cannot be given it (MOD-345).
        assert_eq!(uplink::GuideRunTask::of(uplink::TaskId::Unsubscribe), None);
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
