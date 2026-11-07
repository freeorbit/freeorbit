//! D20: service guides, own guides, and a plugin update. The update is a
//! catalog swap from `local::catalog()` (v1) to `local::catalog_v2()`. The
//! stored state does not change, so the after-update state is the
//! before-update state read against v2.

use std::path::Path;

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink::{self as gmail, GuideBody, GuideLink, GuideSection, OwnGuide};

use super::local;

const UPLINK: &str = freeorbit_uplink::ID;
const CE: &str = "change-email";

/// Step 9's task, as added and then renamed.
pub const ADDED_TASK: &str = "Close joint account";
pub const ADDED_TASK_RENAMED: &str = "Cerrar cuenta | \"conjunta\"";

pub const FIRST_HARBOR: &str = "first-harbor-bank.test";
pub const GREENLEAF: &str = "greenleaf-clinic.test";
pub const HARBOR_WEEKLY: &str = "harbor-weekly.test";
pub const CITY_PERMITS_DOMAIN: &str = "city-permits.gov.test";

/// The row key for City permits, which the scan groups under its domain.
pub fn city_permits(core: &Core) -> Result<String, CoreError> {
    let status = gmail::scan_status(&core.context(UPLINK)?, None)?;
    status
        .services
        .iter()
        .find(|row| {
            row.domains
                .iter()
                .any(|domain| domain == CITY_PERMITS_DOMAIN)
        })
        .map(|row| row.organization.clone())
        .ok_or_else(|| {
            freeorbit_plugin_api::PluginError::Other("no City permits row".into()).into()
        })
}

fn paragraph(heading: &str, text: &str, links: Vec<GuideLink>) -> GuideSection {
    GuideSection {
        heading: heading.into(),
        body: GuideBody::Paragraph { text: text.into() },
        links,
    }
}

fn steps(heading: &str, steps: &[&str]) -> GuideSection {
    GuideSection {
        heading: heading.into(),
        body: GuideBody::Steps {
            steps: steps.iter().map(|step| (*step).into()).collect(),
        },
        links: vec![],
    }
}

/// Step 4: First Harbor Bank's own sections.
pub fn first_harbor_own(second: &str) -> OwnGuide {
    OwnGuide::Sections {
        sections: vec![
            paragraph(
                "Where I changed it",
                "Profile, then Contact. DLPH-OWN-GUIDE-11-S1",
                vec![GuideLink {
                    label: "Mein Profil DLPH-LINK-31".into(),
                    address:
                        "https://help.first-harbor-bank.test/profile/contact,email|new(1)#step%202"
                            .into(),
                }],
            ),
            steps("My steps", &["Sign in.", "Open Contact.", second]),
        ],
        sources: Vec::new(),
    }
}

pub fn greenleaf_own() -> OwnGuide {
    OwnGuide::Sections {
        sections: vec![paragraph(
            "Portal",
            "Contact details, then Save. DLPH-OWN-GUIDE-12-S1",
            vec![],
        )],
        sources: Vec::new(),
    }
}

/// One own section holding `marker`, with these buttons.
pub(crate) fn own_section(marker: &str, links: Vec<GuideLink>) -> OwnGuide {
    OwnGuide::Sections {
        sections: vec![paragraph("Mine", marker, links)],
        sources: Vec::new(),
    }
}

pub(crate) fn note(text: &str) -> OwnGuide {
    OwnGuide::Note { note: text.into() }
}

/// `gmail-guides-before-update`: D20 steps 4 to 10 on catalog v1. Steps 1 to
/// 3 and 11 are what the user does on screen. Every own guide is on Change
/// email unless a step names another tab.
pub fn before_update(core: &Core) -> Result<(), CoreError> {
    super::scenarios::scan_complete(core)?;
    let ctx = core.context(UPLINK)?;
    let v1 = local::with_shipped(&local::catalog());
    let permits = city_permits(core)?;

    gmail::save_guide_with(
        &ctx,
        FIRST_HARBOR,
        CE,
        first_harbor_own("Enter the new address. DLPH-OWN-GUIDE-11-S2"),
        &v1,
    )?;

    gmail::save_guide_with(&ctx, GREENLEAF, CE, greenleaf_own(), &v1)?;
    gmail::save_guide_with(&ctx, GREENLEAF, CE, note("DLPH-OWN-GUIDE-12-NOTE"), &v1)?;
    gmail::save_guide_with(&ctx, GREENLEAF, CE, greenleaf_own(), &v1)?;

    gmail::set_status(&ctx, HARBOR_WEEKLY, "done")?;
    gmail::save_guide_with(&ctx, HARBOR_WEEKLY, CE, note("DLPH-OWN-GUIDE-13-NOTE"), &v1)?;
    gmail::clear_guide_with(&ctx, HARBOR_WEEKLY, CE, &v1)?;

    gmail::save_guide_with(
        &ctx,
        &permits,
        CE,
        OwnGuide::Sections {
            sections: vec![paragraph("Mine", "DLPH-OWN-GUIDE-14-S1", vec![])],
            sources: Vec::new(),
        },
        &v1,
    )?;
    gmail::clear_guide_with(&ctx, &permits, CE, &v1)?;

    // Step 8: an own guide on another tab, and one cleared with Use our guide.
    gmail::save_guide_with(
        &ctx,
        FIRST_HARBOR,
        "unsubscribe",
        own_section("DLPH-OWN-GUIDE-18-S1", vec![]),
        &v1,
    )?;
    gmail::save_guide_with(
        &ctx,
        GREENLEAF,
        "unsubscribe",
        own_section("DLPH-OWN-GUIDE-20-S1", vec![]),
        &v1,
    )?;
    gmail::clear_guide_with(&ctx, GREENLEAF, "unsubscribe", &v1)?;

    // Step 9: a task of the user's own, three names refused, then a rename.
    let added = gmail::add_task_with(&ctx, FIRST_HARBOR, ADDED_TASK, &v1)?;
    let task = added
        .tabs
        .last()
        .map(|tab| tab.id.clone())
        .unwrap_or_default();
    let button = GuideLink {
        label: "Konto DLPH-LINK-32".into(),
        address: "https://help.first-harbor-bank.test/joint".into(),
    };
    gmail::save_guide_with(
        &ctx,
        FIRST_HARBOR,
        &task,
        own_section("DLPH-OWN-GUIDE-19-S1", vec![button]),
        &v1,
    )?;
    for refused in ["", "unsubscribe", "CLOSE JOINT ACCOUNT"] {
        gmail::add_task_with(&ctx, FIRST_HARBOR, refused, &v1)?;
    }
    gmail::rename_task_with(&ctx, FIRST_HARBOR, &task, ADDED_TASK_RENAMED, &v1)?;

    gmail::set_status(&ctx, FIRST_HARBOR, "done")?;
    gmail::set_status(&ctx, GREENLEAF, "unsubscribe")?;
    gmail::set_status(&ctx, &permits, "skipped")?;
    core.set_journey_place(UPLINK, "accounts", "checklist")?;
    Ok(())
}

const HARBOR_WEEKLY_GUIDE: &str = "\
# Fixture guide-v2-plus-new. Harbor Weekly gains a guide only in v2.

id = \"harbor-weekly\"
name = \"Harbor Weekly\"
category = \"newsletters\"
domains = [\"harbor-weekly.test\"]
checked = \"2026-10-16\"

[[source]]
label = \"Unsubscribe help\"
address = \"https://help.harbor-weekly.test/DLPH-SOURCE-6/unsubscribe\"

[[section]]
heading = \"Unsubscribe\"
text = \"Use the link at the end of any issue. DLPH-OUR-GUIDE-v2-10\"
";

fn one_service(comment: &str, section: &str) -> String {
    format!(
        "# {comment}\n\nid = \"lumen-dock\"\nname = \"Lumen Dock\"\ncategory = \"work\"\ndomains = [\"lumen-dock.test\"]\n\n[[section]]\n{section}"
    )
}

pub fn long_note() -> String {
    let mut note = String::new();
    let mut n = 0u32;
    while note.chars().count() < 100_000 - 40 {
        n += 1;
        let ending = if n.is_multiple_of(2) { "\r\n" } else { "\n" };
        note.push_str(&format!("Line {n}\tパスワード 連絡先{ending}"));
    }
    while note.chars().count() < 100_000 - "DLPH-OWN-GUIDE-15-NOTE".len() {
        note.push('.');
    }
    note.push_str("DLPH-OWN-GUIDE-15-NOTE");
    note
}

pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    let write = |path: &Path, bytes: &[u8]| {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        std::fs::write(path, bytes).map_err(|err| err.to_string())
    };
    let plus = dir.join("guide-v2-plus-new");
    for (name, text) in [
        (
            "first-harbor-bank.toml",
            include_str!("local_catalog/v2/first-harbor-bank.toml"),
        ),
        (
            "city-permits.toml",
            include_str!("local_catalog/v2/city-permits.toml"),
        ),
        (
            "greenleaf-clinic.toml",
            include_str!("local_catalog/greenleaf-clinic.toml"),
        ),
        ("harbor-weekly.toml", HARBOR_WEEKLY_GUIDE),
    ] {
        write(&plus.join(name), text.as_bytes())?;
    }
    write(
        &dir.join("guide-empty-heading.toml"),
        one_service(
            "Fixture guide-empty-heading.",
            "heading = \"\"\ntext = \"Open the profile page.\"\n",
        )
        .as_bytes(),
    )?;
    write(
        &dir.join("guide-empty-text.toml"),
        one_service(
            "Fixture guide-empty-text.",
            "heading = \"Profile\"\ntext = \"\"\n",
        )
        .as_bytes(),
    )?;
    write(
        &dir.join("guide-link-not-https.toml"),
        one_service(
            "Fixture guide-link-not-https.",
            "heading = \"Profile\"\ntext = \"Open the profile page.\"\n\n\
             [[section.link]]\nlabel = \"Plain DLPH-LINK-9\"\naddress = \"http://help.lumen-dock.test/profile\"\n\n\
             [[section.link]]\nlabel = \"Mail DLPH-LINK-10\"\naddress = \"mailto:help@lumen-dock.test\"\n\n\
             [[section.link]]\nlabel = \"Script DLPH-LINK-11\"\naddress = \"javascript:alert(1)\"\n",
        )
        .as_bytes(),
    )?;
    write(
        &dir.join("guide-paragraphs-only.toml"),
        one_service(
            "Fixture guide-paragraphs-only. A variant, never in v1 or v2.",
            "heading = \"Profile\"\ntext = \"Open the profile page.\"\n",
        )
        .as_bytes(),
    )?;
    write(&dir.join("own-note-long.txt"), long_note().as_bytes())?;
    for (name, text) in suggests_other_task() {
        write(
            &dir.join("guide-suggests-other-task").join(name),
            text.as_bytes(),
        )?;
    }
    write(
        &dir.join("guide-v2-new-suggestion/city-permits.toml"),
        v2_new_suggestion().as_bytes(),
    )?;
    Ok(())
}

/// Fixture `guide-suggests-other-task`: v1, with First Harbor Bank naming
/// Delete account and Greenleaf naming Other emails as suggested (GM-34).
pub fn suggests_other_task() -> [(&'static str, String); 2] {
    [
        (
            "first-harbor-bank.toml",
            include_str!("local_catalog/first-harbor-bank.toml")
                .replacen(
                    "# D20 catalog v1",
                    "# Fixture guide-suggests-other-task, from D20 catalog v1",
                    1,
                )
                .replacen(
                    "suggested = \"change-email\"",
                    "suggested = \"delete-account\"",
                    1,
                ),
        ),
        (
            "greenleaf-clinic.toml",
            include_str!("local_catalog/greenleaf-clinic.toml")
                .replacen(
                    "# D20 catalog v1",
                    "# Fixture guide-suggests-other-task, from D20 catalog v1",
                    1,
                )
                .replacen(
                    "suggested = \"unsubscribe\"",
                    "suggested = \"other-emails\"",
                    1,
                ),
        ),
    ]
}

/// Fixture `guide-v2-new-suggestion`: v2, with City Permits naming
/// Unsubscribe and covering it (GM-34).
pub fn v2_new_suggestion() -> String {
    let text = include_str!("local_catalog/v2/city-permits.toml");
    let at = text
        .find("\nchecked = ")
        .and_then(|at| text[at + 1..].find('\n').map(|end| at + 2 + end));
    let at = at.unwrap_or(text.len());
    let head = format!(
        "# Fixture guide-v2-new-suggestion, from D20 catalog v2, dated 2026-10-20.\n{}suggested = \"unsubscribe\"\n{}",
        &text[..at],
        &text[at..]
    );
    head.replacen(
        "[[task]]\nid = \"unsubscribe\"\ncovered = false\n",
        "[[task]]\nid = \"unsubscribe\"\nchecked = \"2026-10-17\"\n\n\
         [[task.source]]\nlabel = \"Newsletter help\"\naddress = \"https://help.city-permits.gov.test/DLPH-SOURCE-12/newsletter\"\n\n\
         [[task.section]]\nheading = \"Stop the newsletter\"\nsteps = [\"Open Notices.\", \"Turn the newsletter off. DLPH-OUR-GUIDE-v2-15\"]\n",
        1,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn before() -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        before_update(&core).unwrap();
        (dir, core)
    }

    /// The whole open service.
    fn full(core: &Core, organization: &str, catalog: &gmail::Catalog) -> gmail::ServiceGuide {
        gmail::service_guide_with(&core.context(UPLINK).unwrap(), organization, catalog).unwrap()
    }

    /// One tab of the open service.
    fn tab(
        core: &Core,
        organization: &str,
        tab: &str,
        catalog: &gmail::Catalog,
    ) -> gmail::GuideTab {
        full(core, organization, catalog).tab(tab).unwrap().clone()
    }

    /// The Change email tab, where most of D20's guides sit.
    fn guide(core: &Core, organization: &str, catalog: &gmail::Catalog) -> gmail::GuideTab {
        tab(core, organization, CE, catalog)
    }

    fn text<T: std::fmt::Debug>(value: &T) -> String {
        format!("{value:?}")
    }

    fn status(core: &Core, organization: &str) -> gmail::ServiceStatus {
        gmail::scan_status(&core.context(UPLINK).unwrap(), None)
            .unwrap()
            .services
            .into_iter()
            .find(|row| row.organization == organization)
            .unwrap()
            .status
    }

    #[test]
    fn the_v1_guides_have_paragraphs_steps_and_zero_or_more_buttons() {
        for catalog in [local::catalog(), local::catalog_v2()] {
            for id in ["first-harbor-bank", "city-permits", "greenleaf-clinic"] {
                let sections = &catalog.get(id).unwrap().sections;
                assert_eq!(sections.len(), 3, "{id}");
                assert!(sections
                    .iter()
                    .any(|s| matches!(s.body, GuideBody::Paragraph { .. })));
                assert!(sections
                    .iter()
                    .any(|s| matches!(s.body, GuideBody::Steps { .. })));
                assert!(sections.iter().all(|s| text(s).contains("DLPH-OUR-GUIDE-")));
            }
            let labels: Vec<_> = catalog
                .get("first-harbor-bank")
                .unwrap()
                .sections
                .iter()
                .flat_map(|s| s.links.iter())
                .map(|link| link.label.chars().count())
                .collect();
            assert!(labels.contains(&300));
        }
        let v2 = local::catalog_v2();
        assert_eq!(
            local::catalog().get("greenleaf-clinic"),
            v2.get("greenleaf-clinic")
        );
        assert!(text(v2.get("first-harbor-bank").unwrap()).contains("-v2-2"));
    }

    #[test]
    fn before_the_update_each_service_shows_what_the_script_left() {
        let (dir, core) = before();
        let v1 = local::with_shipped(&local::catalog());
        let permits = city_permits(&core).unwrap();

        let harbor = guide(&core, FIRST_HARBOR, &v1);
        assert!(text(&harbor.own).contains("DLPH-OWN-GUIDE-11-S1"));
        assert!(text(&harbor.own).contains("DLPH-OWN-GUIDE-11-S2"));
        assert!(!harbor.ours_updated);

        let leaf = text(&guide(&core, GREENLEAF, &v1).own);
        assert!(leaf.contains("12-S1") && !leaf.contains("12-NOTE"));

        let weekly = guide(&core, HARBOR_WEEKLY, &v1);
        assert!(weekly.own.is_none() && weekly.shipped.is_empty());
        assert_eq!(status(&core, HARBOR_WEEKLY), gmail::ServiceStatus::Done);

        let city = guide(&core, &permits, &v1);
        assert!(city.own.is_none());
        assert!(text(&city.shipped).contains("-v1-4") && text(&city.shipped).contains("-v1-6"));

        drop(core);
        let again = crate::open(dir.path()).unwrap();
        assert!(text(&guide(&again, FIRST_HARBOR, &v1).own).contains("11-S1"));
        assert!(text(&guide(&again, GREENLEAF, &v1).own).contains("12-S1"));
    }

    #[test]
    fn after_the_update_the_note_shows_only_where_ours_changed_and_mine_stays() {
        let (dir, core) = before();
        let v2 = local::with_shipped(&local::catalog_v2());
        let permits = city_permits(&core).unwrap();

        let harbor = guide(&core, FIRST_HARBOR, &v2);
        assert!(harbor.ours_updated);
        assert!(text(&harbor.own).contains("11-S1"));
        assert!(text(&harbor.shipped).contains("DLPH-OUR-GUIDE-v2-2"));
        assert!(!text(&harbor.shipped).contains("-v1-"));

        let city = guide(&core, &permits, &v2);
        assert!(!city.ours_updated && city.own.is_none());
        assert!(text(&city.shipped).contains("-v2-6"));

        let leaf = guide(&core, GREENLEAF, &v2);
        assert!(!leaf.ours_updated);
        assert!(text(&leaf.own).contains("12-S1"));

        assert!(guide(&core, HARBOR_WEEKLY, &v2).shipped.is_empty());
        assert_eq!(status(&core, FIRST_HARBOR), gmail::ServiceStatus::Done);
        assert_eq!(status(&core, GREENLEAF), gmail::ServiceStatus::Unsubscribe);
        assert_eq!(status(&core, &permits), gmail::ServiceStatus::Skipped);

        drop(core);
        let again = crate::open(dir.path()).unwrap();
        assert!(guide(&again, FIRST_HARBOR, &v2).ours_updated);
    }

    #[test]
    fn use_our_guide_or_saving_mine_clears_the_note() {
        let v2 = local::with_shipped(&local::catalog_v2());

        let (_a, branch_a) = before();
        let ctx = branch_a.context(UPLINK).unwrap();
        let ours = gmail::clear_guide_with(&ctx, FIRST_HARBOR, CE, &v2).unwrap();
        assert!(ours.tab("unsubscribe").unwrap().own.is_some(), "18 stays");
        assert!(ours.tabs.last().unwrap().own.is_some(), "19 stays");
        let ours = ours.tab(CE).unwrap().clone();
        assert!(ours.own.is_none() && !ours.ours_updated);
        assert!(text(&ours.shipped).contains("-v2-1"));

        let (dir, branch_b) = before();
        let ctx = branch_b.context(UPLINK).unwrap();
        let edited = first_harbor_own("Enter it twice. DLPH-OWN-GUIDE-11-S2");
        let saved = gmail::save_guide_with(&ctx, FIRST_HARBOR, CE, edited, &v2)
            .unwrap()
            .tab(CE)
            .unwrap()
            .clone();
        assert!(!saved.ours_updated);
        drop(branch_b);
        let again = crate::open(dir.path()).unwrap();
        let mine = guide(&again, FIRST_HARBOR, &v2);
        assert!(!mine.ours_updated);
        assert!(text(&mine.own).contains("Enter it twice."));
        assert_eq!(status(&again, FIRST_HARBOR), gmail::ServiceStatus::Done);
    }

    #[test]
    fn each_service_has_four_tabs_opening_on_its_suggestion() {
        let (_dir, core) = before();
        let v1 = local::with_shipped(&local::catalog());
        let permits = city_permits(&core).unwrap();
        for (org, opens) in [
            (FIRST_HARBOR, CE),
            (permits.as_str(), CE),
            (GREENLEAF, "unsubscribe"),
            (HARBOR_WEEKLY, "unsubscribe"),
        ] {
            let shown = full(&core, org, &v1);
            let ours: Vec<&str> = shown
                .tabs
                .iter()
                .filter(|t| !t.added)
                .map(|t| t.id.as_str())
                .collect();
            assert_eq!(
                ours,
                [CE, "other-emails", "unsubscribe", "delete-account"],
                "{org}"
            );
            assert_eq!(shown.opens, opens, "{org}");
            let marked: Vec<&str> = shown
                .tabs
                .iter()
                .filter(|t| t.suggested)
                .map(|t| t.id.as_str())
                .collect();
            assert_eq!(marked, [opens], "{org}");
        }
        // Harbor Weekly has no guide on any tab.
        assert!(full(&core, HARBOR_WEEKLY, &v1)
            .tabs
            .iter()
            .all(|t| t.ours == gmail::OurTask::None));
        // Uncovered tabs, with and without a help link.
        let harbor = full(&core, FIRST_HARBOR, &v1);
        assert_eq!(
            harbor.tab("unsubscribe").unwrap().ours,
            gmail::OurTask::NotCovered
        );
        assert_eq!(
            harbor.help.as_deref(),
            Some("https://help.first-harbor-bank.test/")
        );
        assert_eq!(
            tab(&core, GREENLEAF, "other-emails", &v1).ours,
            gmail::OurTask::NotCovered
        );
        // GM-16: no guide covers Delete account, and Other emails is one line.
        for org in [FIRST_HARBOR, GREENLEAF] {
            assert_eq!(
                tab(&core, org, "delete-account", &v1).ours,
                gmail::OurTask::NotCovered,
                "{org}"
            );
        }
        let alerts = harbor.tab("other-emails").unwrap();
        assert_eq!(alerts.shipped.len(), 1);
        assert_eq!(alerts.shipped[0].links.len(), 1);
        let city = full(&core, &permits, &v1);
        assert!(city.help.is_none());
        assert!(city.tabs[1..4]
            .iter()
            .all(|t| t.ours == gmail::OurTask::NotCovered));
        // Each covered tab lists only its own sources and date.
        let other = harbor.tab("other-emails").unwrap();
        assert_eq!(other.checked.as_deref(), Some("2026-09-24"));
        let sources = text(&other.shipped_sources);
        assert!(sources.contains("DLPH-SOURCE-7") && !sources.contains("DLPH-SOURCE-1/"));
    }

    #[test]
    fn tabs_keep_their_own_guides_and_the_added_task_follows_ours() {
        let (dir, core) = before();
        let v1 = local::with_shipped(&local::catalog());
        let harbor = full(&core, FIRST_HARBOR, &v1);
        assert!(text(&harbor.tab("unsubscribe").unwrap().own).contains("18-S1"));
        assert!(text(&harbor.tab(CE).unwrap().own).contains("11-S1"));
        let leaf = full(&core, GREENLEAF, &v1);
        let unsub = leaf.tab("unsubscribe").unwrap();
        assert!(unsub.own.is_none() && text(&unsub.shipped).contains("-v1-13"));
        assert_eq!(
            harbor.tabs.len(),
            5,
            "one added task, the refused names added nothing"
        );
        let added = harbor.tabs.last().unwrap();
        assert!(added.added && !added.suggested);
        assert_eq!(added.label, ADDED_TASK_RENAMED);
        assert!(text(&added.own).contains("19-S1") && text(&added.own).contains("DLPH-LINK-32"));
        drop(core);
        let again = crate::open(dir.path()).unwrap();
        let kept = full(&again, FIRST_HARBOR, &v1);
        assert_eq!(kept.tabs.last().unwrap().label, ADDED_TASK_RENAMED);
    }

    #[test]
    fn after_the_update_the_note_is_on_change_email_only() {
        let (_dir, core) = before();
        let v2 = local::with_shipped(&local::catalog_v2());
        let harbor = full(&core, FIRST_HARBOR, &v2);
        let flagged: Vec<&str> = harbor
            .tabs
            .iter()
            .filter(|t| t.ours_updated)
            .map(|t| t.id.as_str())
            .collect();
        assert_eq!(flagged, [CE]);
        let other = harbor.tab("other-emails").unwrap();
        assert!(
            text(&other.shipped).contains("-v2-10")
                && text(&other.shipped_sources).contains("DLPH-SOURCE-11")
        );
        assert_eq!(other.checked.as_deref(), Some("2026-10-16"));
        assert!(text(&harbor.tab("unsubscribe").unwrap().own).contains("18-S1"));
    }

    #[test]
    fn a_named_suggestion_that_is_never_suggested_falls_back_to_the_category() {
        let (_dir, core) = before();
        let files = suggests_other_task();
        let variant: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        let catalog = local::with_shipped(&gmail::parse_service_files(&variant));
        for org in [FIRST_HARBOR, GREENLEAF] {
            let shown = full(&core, org, &catalog);
            let marked: Vec<&str> = shown
                .tabs
                .iter()
                .filter(|t| t.suggested)
                .map(|t| t.id.as_str())
                .collect();
            assert_eq!(marked, [CE], "{org}");
            assert_eq!(shown.opens, CE, "{org}");
        }
        let ctx = core.context(UPLINK).unwrap();
        gmail::set_category(&ctx, GREENLEAF, "shopping").unwrap();
        assert_eq!(full(&core, GREENLEAF, &catalog).opens, "unsubscribe");
        gmail::set_category(&ctx, GREENLEAF, "health").unwrap();
        assert_eq!(full(&core, GREENLEAF, &catalog).opens, CE);
    }

    #[test]
    fn a_newer_guide_can_name_a_new_suggestion() {
        let (_dir, core) = before();
        let permits = city_permits(&core).unwrap();
        let file = v2_new_suggestion();
        let catalog = local::with_shipped(&local::catalog_v2_with(&[("city-permits.toml", &file)]));
        let shown = full(&core, &permits, &catalog);
        assert_eq!(shown.opens, "unsubscribe");
        assert!(text(&shown.tab("unsubscribe").unwrap().shipped).contains("-v2-15"));
        assert_eq!(status(&core, &permits), gmail::ServiceStatus::Skipped);
        let ctx = core.context(UPLINK).unwrap();
        gmail::set_category(&ctx, &permits, "newsletters").unwrap();
        gmail::set_category(&ctx, &permits, "government").unwrap();
        assert_eq!(full(&core, &permits, &catalog).opens, "unsubscribe");
        assert!(
            !full(&core, FIRST_HARBOR, &catalog)
                .tabs
                .last()
                .unwrap()
                .suggested
        );
    }

    #[test]
    fn the_long_note_keeps_its_marker() {
        let (_dir, core) = before();
        let ctx = core.context(UPLINK).unwrap();
        let note = long_note();
        assert_eq!(note.chars().count(), 100_000);
        let v2 = local::with_shipped(&local::catalog_v2());
        gmail::save_guide_with(
            &ctx,
            GREENLEAF,
            CE,
            OwnGuide::Note { note: note.clone() },
            &v2,
        )
        .unwrap();
        let csv = gmail::export_checklist(&ctx, "csv").unwrap();
        assert!(csv.contains("DLPH-OWN-GUIDE-15-NOTE"));
        assert_eq!(
            guide(&core, GREENLEAF, &v2).own,
            Some(OwnGuide::Note { note })
        );
    }

    fn v1() -> gmail::Catalog {
        local::with_shipped(&local::catalog())
    }

    fn v2() -> gmail::Catalog {
        local::with_shipped(&local::catalog_v2())
    }

    #[test]
    fn each_guide_lists_its_sources_and_date() {
        let (_dir, core) = before();
        let city = city_permits(&core).unwrap();
        let shown = guide(&core, &city, &v1());
        assert_eq!(shown.shipped_sources.len(), 1);
        assert_eq!(shown.checked.as_deref(), Some("2026-09-22"));
        assert!(text(&shown.shipped_sources).contains("DLPH-SOURCE-3/"));

        let after = guide(&core, &city, &v2());
        assert_eq!(after.checked.as_deref(), Some("2026-10-15"));
    }

    #[test]
    fn a_new_source_is_not_a_guide_update() {
        let (_dir, core) = before();
        let moved = gmail::parse_service_files(&[(
            "first-harbor-bank.toml",
            &include_str!("local_catalog/first-harbor-bank.toml")
                .replace("DLPH-SOURCE-1/", "DLPH-SOURCE-7/")
                .replace("2026-09-21", "2026-11-01"),
        )]);
        let shown = guide(&core, FIRST_HARBOR, &local::with_shipped(&moved));
        assert!(text(&shown.shipped_sources).contains("DLPH-SOURCE-7/"));
        assert!(!shown.ours_updated, "sources are outside the fingerprint");
    }

    #[test]
    fn a_guide_written_by_hand_has_no_sources() {
        let (_dir, core) = before();
        let own = guide(&core, FIRST_HARBOR, &v1()).own.unwrap();
        assert!(!text(&own).contains("DLPH-SOURCE-"));
    }

    #[test]
    fn a_paragraphs_only_guide_needs_no_source() {
        let file = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/uplink/guide-paragraphs-only.toml"),
        )
        .unwrap();
        gmail::parse_service_files(&[("lumen-dock.toml", &file)]);
    }

    fn saved_sources(core: &Core) -> Vec<gmail::GuideSource> {
        match guide(core, FIRST_HARBOR, &v1()).own {
            Some(OwnGuide::Sections { sources, .. }) => sources,
            other => panic!("not sections: {other:?}"),
        }
    }

    fn saved_state() -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        crate::scenarios::fresh(&core).unwrap();
        core.install(UPLINK, &[]).unwrap();
        crate::uplink::proposals::guide_saved_with_sources(&core).unwrap();
        (dir, core)
    }

    fn resave(core: &Core, sources: Vec<gmail::GuideSource>) {
        let Some(OwnGuide::Sections { sections, .. }) = guide(core, FIRST_HARBOR, &v1()).own else {
            panic!("no sections");
        };
        let guide = OwnGuide::Sections { sections, sources };
        gmail::save_guide_with(
            &core.context(UPLINK).unwrap(),
            FIRST_HARBOR,
            CE,
            guide,
            &v1(),
        )
        .unwrap();
    }

    #[test]
    fn saved_sources_stay_until_the_user_removes_them() {
        let (_dir, core) = saved_state();
        let both = saved_sources(&core);
        assert_eq!(both.len(), 2);
        resave(&core, both.clone());
        assert_eq!(saved_sources(&core), both);
        resave(&core, both[..1].to_vec());
        assert_eq!(saved_sources(&core), both[..1]);
        resave(&core, Vec::new());
        assert!(saved_sources(&core).is_empty());
    }

    #[test]
    fn use_our_guide_brings_back_our_sources() {
        let (_dir, core) = saved_state();
        let ctx = core.context(UPLINK).unwrap();
        let back = gmail::clear_guide_with(&ctx, FIRST_HARBOR, CE, &v1())
            .unwrap()
            .tab(CE)
            .unwrap()
            .clone();
        assert!(back.own.is_none());
        assert!(text(&back.shipped_sources).contains("DLPH-SOURCE-1/"));
    }

    #[test]
    fn blanking_every_section_works_like_clear() {
        let (_dir, core) = saved_state();
        let blank = OwnGuide::Sections {
            sections: vec![paragraph("", "", vec![])],
            sources: saved_sources(&core),
        };
        let ctx = core.context(UPLINK).unwrap();
        let saved = gmail::save_guide_with(&ctx, FIRST_HARBOR, CE, blank, &v1())
            .unwrap()
            .tab(CE)
            .unwrap()
            .clone();
        assert!(saved.own.is_none());
        assert!(!text(&saved).contains("DLPH-SOURCE-101"));
    }

    #[test]
    fn saved_sources_survive_an_update_and_view_shows_ours() {
        let (_dir, core) = saved_state();
        let after = guide(&core, FIRST_HARBOR, &v2());
        assert!(after.ours_updated);
        assert!(text(&after.own).contains("DLPH-SOURCE-101"));
        assert!(text(&after.shipped_sources).contains("DLPH-SOURCE-5/"));
    }

    #[test]
    fn no_guide_marker_reaches_the_export_without_being_the_users() {
        let (_dir, core) = before();
        let ctx = core.context(UPLINK).unwrap();
        let md = gmail::export_checklist(&ctx, "markdown").unwrap();
        assert!(md.contains("DLPH-OWN-GUIDE-11-S1"));
        assert!(md.contains("DLPH-OWN-GUIDE-12-S1"));
        assert!(!md.contains("12-NOTE") && !md.contains("13-NOTE") && !md.contains("14-S1"));
        assert!(!md.contains("dlph-addr-"));
    }
}
