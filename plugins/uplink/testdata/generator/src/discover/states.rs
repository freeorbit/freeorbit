//! The `gmail-discover-` states of `discover/states.md` (GM-13, GM-14,
//! GM-15, GM-32): Mara with DS-GM-29 `tiny` and the shipped catalog, from an
//! empty app home, AI off, no model, fixed today 2026-11-13.

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink as uplink;

use super::{files, Profile};
use crate::scenarios::gmail_prepare_started;
use crate::takeout::{write_file, zip_bytes};
use crate::testkit::Scenario;
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;
const SCAN_HELP: &str = "accounts.scan";
const CHECKLIST_HELP: &str = "accounts.checklist";

/// The row keys the states move.
pub const F1: &str = "ledgerline.test";
pub const F7: &str = "quietco.test";
pub const F9: &str = "kindred-savings.test";
pub const F10: &str = "chorus.test";
/// F12's part recorded early; the one with more mail is `mail::F12_FIRST_HOST` (GM-43).
pub const F12_EARLY: &str = "orbitfare.invalid";
/// The records `gmail-discover-parts-recorded` plants on F12's early part,
/// each with its marker (R-GM-240).
pub const F12_EARLY_TASK: &str = "Loyalty points";
pub const F12_EARLY_GUIDE: &str = "DLPH-D29-CANARY-OWN-F12 My steps for the early part.";
/// The names `gmail-discover-added` types, edge blanks and all.
pub const SPOTIFY_TYPED: &str = "  spotify ";
pub const LUMEN: &str = "Lumen Credit Union";

/// Uplink's discover scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-discover-ready",
            about: "DS-GM-29 tiny is read and the summary continued. Accounts is open, not scanned, with the scan explanation shown.",
            states: &["gmail-discover-ready"],
            build: ready,
        },
        Scenario {
            name: "gmail-discover-paused",
            about: "DS-GM-29 large's scan is paused at half, with the rows so far shown.",
            states: &["gmail-discover-paused"],
            build: paused,
        },
        Scenario {
            name: "gmail-discover-scanned",
            about: "DS-GM-29 tiny is scanned with the shipped catalog: 27 rows, S1 to S11 and F1 to F16, F12 one row of two endings, with both explanations shown. The archive is unchanged.",
            states: &["gmail-discover-scanned"],
            build: scanned,
        },
        Scenario {
            name: "gmail-discover-arranged",
            about: "From gmail-discover-scanned: Chorus moved to Social, Quietco to Work, Kindred Savings dragged above Ledgerline, and both explanations hidden.",
            states: &["gmail-discover-arranged"],
            build: arranged,
        },
        Scenario {
            name: "gmail-discover-parts-recorded",
            about: "DS-GM-29 tiny-early is scanned, and F12's orbitfare.invalid row has a record of each kind: Done, moved to Finance, my Change email guide, and the added task Loyalty points.",
            states: &["gmail-discover-parts-recorded"],
            build: parts_recorded,
        },
        Scenario {
            name: "gmail-discover-merged",
            about: "From gmail-discover-parts-recorded, DS-GM-29 tiny is read and scanned: F12 is one row of both endings, showing the orbitfare.test part's to do, Shopping, and no own guide.",
            states: &["gmail-discover-merged"],
            build: merged,
        },
        Scenario {
            name: "gmail-discover-added",
            about: "From gmail-discover-scanned: \"  spotify \" and \"Lumen Credit Union\" added by name.",
            states: &["gmail-discover-added"],
            build: added,
        },
    ]
}

fn other(message: impl ToString) -> CoreError {
    PluginError::Other(message.to_string()).into()
}

/// The DS-GM-29 archive's file name in the app home.
pub fn file_name(profile: Profile) -> String {
    format!("Takeout-d29-{}.zip", profile.name())
}

/// Pick and read DS-GM-29, continue the summary, and open Accounts on the scan.
fn read(core: &Core, profile: Profile) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    read_archive(core, profile)
}

/// Pick and read a DS-GM-29 profile in place of the archive read before.
fn read_archive(core: &Core, profile: Profile) -> Result<(), CoreError> {
    let path = core.data_dir().join(file_name(profile));
    let bytes = zip_bytes(&files(profile, DEFAULT_SEED), DEFAULT_SEED).map_err(other)?;
    write_file(&path, &bytes).map_err(other)?;
    core.note_file(UPLINK, uplink::FILE_KEY, &path)?;
    uplink::read_takeout(&core.context(UPLINK)?, &mut || false)?;
    core.set_help_hidden(UPLINK, SCAN_HELP, false)?;
    core.set_journey_place(UPLINK, "accounts", "scan")?;
    Ok(())
}

pub(crate) fn ready(core: &Core) -> Result<(), CoreError> {
    read(core, Profile::Tiny)
}

fn paused(core: &Core) -> Result<(), CoreError> {
    read(core, Profile::Large)?;
    let ctx = core.context(UPLINK)?;
    let half = uplink::takeout_summary(&ctx)?
        .ok_or_else(|| other("DS-GM-29 large has a summary"))?
        .messages
        / 2;
    let mut calls = 0;
    crate::read_scan(&ctx, &mut || {
        calls += 1;
        calls > half + 1
    })?;
    core.add_paused_job(
        UPLINK,
        uplink::SCAN_JOB_KIND,
        uplink::SCAN_JOB_TITLE,
        uplink::SCAN_JOB_PART,
    )?;
    Ok(())
}

/// DS-GM-29 tiny read and scanned, the checklist open with its help shown.
pub(crate) fn scanned(core: &Core) -> Result<(), CoreError> {
    read(core, Profile::Tiny)?;
    crate::read_scan(&core.context(UPLINK)?, &mut || false)?;
    core.set_help_hidden(UPLINK, CHECKLIST_HELP, false)?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

/// Move `row` up in its group until it sits just above `above`.
fn drag_above(core: &Core, row: &str, above: &str) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    for _ in 0..64 {
        let status = uplink::scan_status(&ctx, None)?;
        let place = |key: &str| {
            status
                .services
                .iter()
                .find(|s| s.organization == key)
                .map(|s| (s.group_position, s.position))
        };
        let (Some(mine), Some(theirs)) = (place(row), place(above)) else {
            return Err(other(format!("{row} and {above} are rows")));
        };
        if mine.0 != theirs.0 {
            return Err(other(format!("{row} and {above} are in one group")));
        }
        if mine.1 + 1 == theirs.1 {
            return Ok(());
        }
        uplink::move_service(
            &ctx,
            row,
            if mine.1 > theirs.1 {
                "earlier"
            } else {
                "later"
            },
        )?;
    }
    Err(other(format!("{row} did not reach {above}")))
}

fn arranged(core: &Core) -> Result<(), CoreError> {
    scanned(core)?;
    let ctx = core.context(UPLINK)?;
    uplink::set_category(&ctx, F10, "social")?;
    uplink::set_category(&ctx, F7, "work")?;
    drag_above(core, F9, F1)?;
    core.set_help_hidden(UPLINK, SCAN_HELP, true)?;
    core.set_help_hidden(UPLINK, CHECKLIST_HELP, true)?;
    Ok(())
}

/// F12's early part, scanned alone and recorded, each record with its
/// marker (R-GM-240).
fn parts_recorded(core: &Core) -> Result<(), CoreError> {
    read(core, Profile::TinyEarly)?;
    let ctx = core.context(UPLINK)?;
    crate::read_scan(&ctx, &mut || false)?;
    uplink::set_status(&ctx, F12_EARLY, "done")?;
    uplink::set_category(&ctx, F12_EARLY, "finance")?;
    uplink::save_guide(
        &ctx,
        F12_EARLY,
        uplink::TaskId::ChangeEmail.id(),
        uplink::OwnGuide::Sections {
            sections: vec![uplink::GuideSection {
                heading: "My steps".into(),
                body: uplink::GuideBody::Paragraph {
                    text: F12_EARLY_GUIDE.into(),
                },
                links: Vec::new(),
            }],
            sources: Vec::new(),
        },
    )?;
    uplink::add_task(&ctx, F12_EARLY, F12_EARLY_TASK)?;
    core.set_help_hidden(UPLINK, CHECKLIST_HELP, false)?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

/// The full `tiny` read over the recorded part: F12's parts join (GM-43).
fn merged(core: &Core) -> Result<(), CoreError> {
    parts_recorded(core)?;
    // The user forgets the early archive and picks the full one, as Prepare offers.
    core.apply(UPLINK, &uplink::forget_archive_steps())?;
    read_archive(core, Profile::Tiny)?;
    crate::read_scan(&core.context(UPLINK)?, &mut || false)?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

/// Spotify's shipped guide is a need of this state (`updates/shipped.rs`).
fn added(core: &Core) -> Result<(), CoreError> {
    crate::updates::shipped::check()?;
    scanned(core)?;
    let ctx = core.context(UPLINK)?;
    uplink::add_service(&ctx, SPOTIFY_TYPED)?;
    uplink::add_service(&ctx, LUMEN)?;
    Ok(())
}
