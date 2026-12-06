//! The `gmail-updates-` states of `updates/states.md`: DS-GM-23 scanned, then the
//! user's statuses, own guides, and hand-overs (GM-16, GM-17, GM-18, GM-27,
//! GM-31, GM-33, GM-34). Each starts from an empty app home with Mara and AI
//! off. Own guides are saved against DS-GM-23's fixture catalog v1; the running
//! app shows the shipped catalog, so the `.test` guides do not show there.
//! Netflix's own guide in `gmail-updates-catalog-v2` is saved over an older
//! copy of the shipped one, and every state checks first that the shipped
//! catalog holds what the states need (`shipped.rs`). Collapsed groups
//! are the screen's own memory, chosen on screen.

pub mod fixtures;
pub mod shipped;

use freeorbit_core::{Core, CoreError, HandoverApproved};
use freeorbit_plugin_api::PluginError;
use freeorbit_uplink::{self as uplink, GuideBody, GuideLink, GuideSection, GuideSource, OwnGuide};

use crate::checklist_mailbox::{self as d23, Profile, LOYALTY_TASK, SPOTIFY};
use crate::local;
use crate::scenarios::gmail_prepare_started;
use crate::takeout;
use crate::testkit::Scenario;
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;
const CE: &str = "change-email";

/// The row keys of the DS-GM-23 services the states touch.
pub const NETFLIX: &str = "netflix.com";
pub const NORTHBANK: &str = "northbank.test";
pub const REVENUE: &str = "revenue-office.test";
pub const CLINIC: &str = "harbour-clinic.test";
pub const ETSY: &str = "etsy.com";
pub const CORNER: &str = "corner-shop.test";
pub const DIGEST: &str = "weekly-digest.test";
pub const GITHUB: &str = "github.com";
pub const ODD: &str = "odd-sender.test";
/// A service added by name that no shipped guide covers.
pub const LUMEN: &str = "Lumen Credit Union";
/// S12's row key, as adding it by name makes it.
#[cfg(test)]
pub const SPOTIFY_ROW: &str = "added:spotify";

/// Uplink's updates scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-updates-fresh",
            about: "DS-GM-23 tiny is scanned and Spotify was added by name: 12 services, all to do, help shown. The app shows the shipped catalog, so the fixture catalog's .test guides do not show.",
            states: &["gmail-updates-fresh"],
            build: fresh,
        },
        Scenario {
            name: "gmail-updates-midway",
            about: "From gmail-updates-fresh: Northbank and Etsy done, Corner Shop skipped, GitHub delete account, Weekly Digest unsubscribe. Collapse Newsletters on screen.",
            states: &["gmail-updates-midway"],
            build: midway,
        },
        Scenario {
            name: "gmail-updates-own-guides",
            about: "From gmail-updates-midway: own guides on Northbank, Harbour Clinic, Odd Sender, and Etsy's added task Close loyalty card, saved against DS-GM-23 catalog v1.",
            states: &["gmail-updates-own-guides"],
            build: own_guides,
        },
        Scenario {
            name: "gmail-updates-catalog-v2",
            about: "As gmail-updates-own-guides, and Netflix's Change email holds own sections saved over our guide as it was on 2025-01-01, one step unlike the shipped one, so the app shows our guide was updated. Read against DS-GM-23 catalog v2, Northbank's Change email shows it too.",
            states: &["gmail-updates-catalog-v2"],
            build: catalog_v2,
        },
        Scenario {
            name: "gmail-updates-downlink-on",
            about: "From gmail-updates-midway, with Downlink installed and on. Nothing sent yet.",
            states: &["gmail-updates-downlink-on"],
            build: downlink_on,
        },
        Scenario {
            name: "gmail-updates-downlink-added",
            about: "From gmail-updates-downlink-on: Lumen Credit Union added by name, with no guide. Nothing sent yet.",
            states: &["gmail-updates-downlink-added"],
            build: downlink_added,
        },
        Scenario {
            name: "gmail-updates-downlink-sent",
            about: "From gmail-updates-downlink-on: Netflix, Northbank, and Revenue Office sent to Downlink once.",
            states: &["gmail-updates-downlink-sent"],
            build: downlink_sent,
        },
        Scenario {
            name: "gmail-updates-typical",
            about: "DS-GM-23 typical is scanned and Spotify added: 180 services, 60 handled across every status. Collapse two groups on screen.",
            states: &["gmail-updates-typical"],
            build: typical,
        },
    ]
}

fn other(message: &str) -> CoreError {
    PluginError::Other(message.to_owned()).into()
}

/// Pick, read, and scan a DS-GM-23 profile, add S12 by name, and open the checklist.
pub(crate) fn scanned(core: &Core, profile: Profile) -> Result<(), CoreError> {
    scanned_with(core, profile, &[])
}

/// As `scanned`, with `extra` mbox text after the profile's mail, as a
/// dataset that layers its own messages on DS-GM-23 writes it (D-GM-234).
pub(crate) fn scanned_with(core: &Core, profile: Profile, extra: &[u8]) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    let path = core
        .data_dir()
        .join(format!("Takeout-d23-{}.zip", profile.name()));
    let mut built = d23::build(profile, DEFAULT_SEED);
    if let Some((_, mbox)) = built.files.first_mut() {
        mbox.extend_from_slice(extra);
    }
    takeout::write_zip(&built, &path).map_err(|err| CoreError::Io(std::io::Error::other(err)))?;
    core.note_file(UPLINK, uplink::FILE_KEY, &path)?;
    let ctx = core.context(UPLINK)?;
    uplink::read_takeout(&ctx, &mut || false)?;
    crate::read_scan(&ctx, &mut || false)?;
    uplink::add_service(&ctx, SPOTIFY)?;
    core.set_help_hidden(UPLINK, "accounts.checklist", false)?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

pub(crate) fn fresh(core: &Core) -> Result<(), CoreError> {
    shipped::check()?;
    scanned(core, Profile::Tiny)
}

pub(crate) fn midway(core: &Core) -> Result<(), CoreError> {
    fresh(core)?;
    let ctx = core.context(UPLINK)?;
    for (row, status) in [
        (NORTHBANK, "done"),
        (ETSY, "done"),
        (CORNER, "skipped"),
        (GITHUB, "delete-account"),
        (DIGEST, "unsubscribe"),
    ] {
        uplink::set_status(&ctx, row, status)?;
    }
    Ok(())
}

fn link(label: &str, address: &str) -> GuideLink {
    GuideLink {
        label: label.into(),
        address: address.into(),
    }
}

/// S2's own Change email: sections with two link buttons, and the two
/// sources of a saved proposal. The headings mix the persona scripts.
pub fn northbank_own() -> OwnGuide {
    OwnGuide::Sections {
        sections: vec![
            GuideSection {
                heading: "Wo ich es geändert habe".into(),
                body: GuideBody::Paragraph {
                    text: "Profil, dann Kontakt.\u{a0}DLPH-D23-OWN-2-S1".into(),
                },
                links: vec![
                    link(
                        "Kontakt DLPH-D23-OWN-LINK-1",
                        "https://help.northbank.invalid/contact",
                    ),
                    link(
                        "Коды DLPH-D23-OWN-LINK-2",
                        "https://help.northbank.invalid/codes",
                    ),
                ],
            },
            GuideSection {
                heading: "手順".into(),
                body: GuideBody::Steps {
                    steps: vec![
                        "Sign in.".into(),
                        "Open Profile.\u{3000}".into(),
                        "Confirm the code. DLPH-D23-OWN-2-S2".into(),
                    ],
                },
                links: Vec::new(),
            },
        ],
        sources: vec![
            GuideSource {
                label: "Northbank help: contact details".into(),
                address: "https://help.northbank.invalid/DLPH-D23-SOURCE-201/contact".into(),
            },
            GuideSource {
                label: "Northbank help: codes".into(),
                address: "https://help.northbank.invalid/DLPH-D23-SOURCE-202/codes".into(),
            },
        ],
    }
}

/// S5's added task: three sections, so the editor shows closed ones with
/// their step counts (gm-accounts-edit-guide).
fn loyalty_own() -> OwnGuide {
    OwnGuide::Sections {
        sections: vec![
            GuideSection {
                heading: "Karte kündigen".into(),
                body: GuideBody::Steps {
                    steps: vec![
                        "Open Settings, then Rewards.".into(),
                        "Choose Close card. DLPH-D23-CANARY-OWNGUIDE-5".into(),
                    ],
                },
                links: vec![link(
                    "Rewards DLPH-D23-OWN-LINK-3",
                    "https://help.etsy.invalid/rewards",
                )],
            },
            GuideSection {
                heading: "Steps".into(),
                body: GuideBody::Steps {
                    steps: vec![
                        "Sign in on the web.".into(),
                        "Open Rewards, then Card.".into(),
                        "Confirm the closing.".into(),
                    ],
                },
                links: Vec::new(),
            },
            GuideSection {
                heading: "Card alerts to keep".into(),
                body: GuideBody::Steps {
                    steps: vec!["Open Alerts.".into(), "Keep the statement alert.".into()],
                },
                links: Vec::new(),
            },
        ],
        sources: Vec::new(),
    }
}

fn note(text: &str) -> OwnGuide {
    OwnGuide::Note { note: text.into() }
}

/// `gmail-updates-own-guides`: own guides on four services, against v1.
pub(crate) fn own_guides(core: &Core) -> Result<(), CoreError> {
    midway(core)?;
    let ctx = core.context(UPLINK)?;
    let v1 = local::d23_catalog(Profile::Tiny);
    uplink::save_guide_with(&ctx, NORTHBANK, CE, northbank_own(), &v1)?;
    uplink::save_guide_with(
        &ctx,
        CLINIC,
        "unsubscribe",
        note(" Abmelden über das Portal.\tОтписаться — 退会\u{a0}DLPH-D23-CANARY-OWNGUIDE-4"),
        &v1,
    )?;
    uplink::save_guide_with(
        &ctx,
        ODD,
        CE,
        note("ليلى wrote to them once.\u{3000}DLPH-D23-CANARY-OWNGUIDE-11"),
        &v1,
    )?;
    let added = uplink::add_task_with(&ctx, ETSY, LOYALTY_TASK, &v1)?;
    let task = added
        .tabs
        .iter()
        .find(|tab| tab.added && tab.label == LOYALTY_TASK)
        .map(|tab| tab.id.clone())
        .ok_or_else(|| other("Close loyalty card was not added"))?;
    uplink::save_guide_with(&ctx, ETSY, &task, loyalty_own(), &v1)?;
    Ok(())
}

/// The day of the older Netflix guide S1's own guide was saved over.
pub const OLDER_CHECKED: &str = "2025-01-01";

/// The shipped Netflix guide as it was on 2025-01-01: the same sections with
/// one step worded otherwise. While the shipped guide has no steps, its
/// first section's text is the one worded otherwise (see `shipped.rs`).
pub fn older_netflix() -> Result<uplink::Catalog, CoreError> {
    let mut service = uplink::shipped_catalog()
        .get("netflix")
        .cloned()
        .ok_or_else(|| other("the shipped catalog has netflix.toml"))?;
    service.checked = Some(OLDER_CHECKED.to_owned());
    let older = "An older step. DLPH-D23-OLDER-1".to_owned();
    let steps = service
        .sections
        .iter_mut()
        .find_map(|section| match &mut section.body {
            GuideBody::Steps { steps } => steps.last_mut(),
            GuideBody::Paragraph { .. } => None,
        });
    match steps {
        Some(step) => *step = older,
        None => {
            let first = service
                .sections
                .first_mut()
                .ok_or_else(|| other("the shipped Netflix guide has a section"))?;
            first.body = GuideBody::Paragraph { text: older };
        }
    }
    Ok(uplink::Catalog::from_services(vec![service]))
}

/// S1's own Change email: a paragraph with one link, then two steps with one.
pub fn netflix_own() -> OwnGuide {
    OwnGuide::Sections {
        sections: vec![
            GuideSection {
                heading: "Where you change it".into(),
                body: GuideBody::Paragraph {
                    text: "Account, then Membership. DLPH-D23-OWN-1-S1".into(),
                },
                links: vec![link(
                    "Membership DLPH-D23-OWN-LINK-4",
                    "https://help.netflix.invalid/membership",
                )],
            },
            GuideSection {
                heading: "Your steps".into(),
                body: GuideBody::Steps {
                    steps: vec![
                        "Sign in on the website.".into(),
                        "Open Membership, then Email. DLPH-D23-OWN-1-S2".into(),
                    ],
                },
                links: vec![link(
                    "Email page DLPH-D23-OWN-LINK-5",
                    "https://help.netflix.invalid/email",
                )],
            },
        ],
        sources: Vec::new(),
    }
}

/// S1's added task in `gmail-updates-catalog-v2`.
pub const CARD_ALERTS: &str = "Card alerts";

/// `gmail-updates-catalog-v2`: own guides, S1's saved over an older guide,
/// and S1's added task.
fn catalog_v2(core: &Core) -> Result<(), CoreError> {
    own_guides(core)?;
    let ctx = core.context(UPLINK)?;
    uplink::save_guide_with(&ctx, NETFLIX, CE, netflix_own(), &older_netflix()?)?;
    // S1's added task, a tab beside ours (gm-accounts-own-guide).
    uplink::add_task_with(
        &ctx,
        NETFLIX,
        CARD_ALERTS,
        &local::d23_catalog(Profile::Tiny),
    )?;
    Ok(())
}

fn downlink_on(core: &Core) -> Result<(), CoreError> {
    midway(core)?;
    core.install(freeorbit_downlink::ID, &[])?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

/// Downlink on, and a service added by name that no guide covers (GM-33).
fn downlink_added(core: &Core) -> Result<(), CoreError> {
    downlink_on(core)?;
    uplink::add_service(&core.context(UPLINK)?, LUMEN)?;
    Ok(())
}

/// The offered rows whose keys are in `keys`, as the dialog sends them.
pub(crate) fn approve_only(core: &Core, keys: &[&str]) -> Result<Vec<HandoverApproved>, CoreError> {
    Ok(core
        .handover_offer(UPLINK, freeorbit_downlink::ID, "services")?
        .items
        .into_iter()
        .filter(|item| keys.contains(&item.key.as_str()))
        .map(|item| HandoverApproved {
            key: item.key,
            fields: item.fields,
        })
        .collect())
}

fn downlink_sent(core: &Core) -> Result<(), CoreError> {
    downlink_on(core)?;
    let approved = approve_only(core, &[NETFLIX, NORTHBANK, REVENUE])?;
    if approved.len() != 3 {
        return Err(other("Netflix, Northbank, and Revenue Office are offered"));
    }
    core.handover_send(
        UPLINK,
        freeorbit_downlink::ID,
        "services",
        &approved,
        d23::TODAY,
    )?;
    Ok(())
}

/// `gmail-updates-typical`: 60 rows handled, 15 in each status past to do.
fn typical(core: &Core) -> Result<(), CoreError> {
    scanned(core, Profile::Typical)?;
    let ctx = core.context(UPLINK)?;
    let mut rows: Vec<String> = uplink::scan_status(&ctx, None)?
        .services
        .into_iter()
        .map(|row| row.organization)
        .collect();
    rows.sort();
    let statuses = ["done", "skipped", "delete-account", "unsubscribe"];
    for (i, row) in rows.iter().step_by(3).take(60).enumerate() {
        uplink::set_status(&ctx, row, statuses[i % statuses.len()])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
