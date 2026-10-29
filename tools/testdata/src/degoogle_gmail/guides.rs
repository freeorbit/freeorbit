//! D20: service guides, own guides, and a plugin update. The update is a
//! catalog swap from `local::catalog()` (v1) to `local::catalog_v2()`. The
//! stored state does not change, so the after-update state is the
//! before-update state read against v2.

use std::path::Path;

use dealphabet_core::{Core, CoreError};
use dealphabet_degoogle_gmail::{self as gmail, GuideBody, GuideLink, GuideSection, OwnGuide};

use super::local;

const GMAIL: &str = "degoogle-gmail";

pub const FIRST_HARBOR: &str = "first-harbor-bank.test";
pub const GREENLEAF: &str = "greenleaf-clinic.test";
pub const HARBOR_WEEKLY: &str = "harbor-weekly.test";
pub const CITY_PERMITS_DOMAIN: &str = "city-permits.gov.test";

/// The row key for City permits, which the scan groups under its domain.
pub fn city_permits(core: &Core) -> Result<String, CoreError> {
    let status = gmail::scan_status(&core.context(GMAIL)?, None)?;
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
            dealphabet_plugin_api::PluginError::Other("no City permits row".into()).into()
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
    }
}

pub fn greenleaf_own() -> OwnGuide {
    OwnGuide::Sections {
        sections: vec![paragraph(
            "Portal",
            "Contact details, then Save. DLPH-OWN-GUIDE-12-S1",
            vec![],
        )],
    }
}

fn note(text: &str) -> OwnGuide {
    OwnGuide::Note { note: text.into() }
}

/// `gmail-guides-before-update`: D20 steps 4 to 8 on catalog v1. Steps 1 to
/// 3 and 9 are what the user does on screen.
pub fn before_update(core: &Core) -> Result<(), CoreError> {
    super::scenarios::scan_complete(core)?;
    let ctx = core.context(GMAIL)?;
    let v1 = local::with_shipped(&local::catalog());
    let permits = city_permits(core)?;

    gmail::save_guide_with(
        &ctx,
        FIRST_HARBOR,
        first_harbor_own("Enter the new address. DLPH-OWN-GUIDE-11-S2"),
        &v1,
    )?;

    gmail::save_guide_with(&ctx, GREENLEAF, greenleaf_own(), &v1)?;
    gmail::save_guide_with(&ctx, GREENLEAF, note("DLPH-OWN-GUIDE-12-NOTE"), &v1)?;
    gmail::save_guide_with(&ctx, GREENLEAF, greenleaf_own(), &v1)?;

    gmail::set_status(&ctx, HARBOR_WEEKLY, "done")?;
    gmail::save_guide_with(&ctx, HARBOR_WEEKLY, note("DLPH-OWN-GUIDE-13-NOTE"), &v1)?;
    gmail::clear_guide_with(&ctx, HARBOR_WEEKLY, &v1)?;

    gmail::save_guide_with(
        &ctx,
        &permits,
        OwnGuide::Sections {
            sections: vec![paragraph("Mine", "DLPH-OWN-GUIDE-14-S1", vec![])],
        },
        &v1,
    )?;
    gmail::clear_guide_with(&ctx, &permits, &v1)?;

    gmail::set_status(&ctx, FIRST_HARBOR, "done")?;
    gmail::set_status(&ctx, GREENLEAF, "unsubscribe")?;
    gmail::set_status(&ctx, &permits, "skipped")?;
    core.set_journey_place(GMAIL, "accounts", "checklist")?;
    Ok(())
}

const HARBOR_WEEKLY_GUIDE: &str = "\
# Fixture guide-v2-plus-new. Harbor Weekly gains a guide only in v2.

id = \"harbor-weekly\"
name = \"Harbor Weekly\"
category = \"newsletters\"
domains = [\"harbor-weekly.test\"]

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
    write(&dir.join("own-note-long.txt"), long_note().as_bytes())?;
    Ok(())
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

    fn guide(core: &Core, organization: &str, catalog: &gmail::Catalog) -> gmail::ServiceGuide {
        gmail::service_guide_with(&core.context(GMAIL).unwrap(), organization, catalog).unwrap()
    }

    fn text<T: std::fmt::Debug>(value: &T) -> String {
        format!("{value:?}")
    }

    fn status(core: &Core, organization: &str) -> gmail::ServiceStatus {
        gmail::scan_status(&core.context(GMAIL).unwrap(), None)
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
        let ctx = branch_a.context(GMAIL).unwrap();
        let ours = gmail::clear_guide_with(&ctx, FIRST_HARBOR, &v2).unwrap();
        assert!(ours.own.is_none() && !ours.ours_updated);
        assert!(text(&ours.shipped).contains("-v2-1"));

        let (dir, branch_b) = before();
        let ctx = branch_b.context(GMAIL).unwrap();
        let edited = first_harbor_own("Enter it twice. DLPH-OWN-GUIDE-11-S2");
        let saved = gmail::save_guide_with(&ctx, FIRST_HARBOR, edited, &v2).unwrap();
        assert!(!saved.ours_updated);
        drop(branch_b);
        let again = crate::open(dir.path()).unwrap();
        let mine = guide(&again, FIRST_HARBOR, &v2);
        assert!(!mine.ours_updated);
        assert!(text(&mine.own).contains("Enter it twice."));
        assert_eq!(status(&again, FIRST_HARBOR), gmail::ServiceStatus::Done);
    }

    #[test]
    fn the_long_note_keeps_its_marker() {
        let (_dir, core) = before();
        let ctx = core.context(GMAIL).unwrap();
        let note = long_note();
        assert_eq!(note.chars().count(), 100_000);
        let v2 = local::with_shipped(&local::catalog_v2());
        gmail::save_guide_with(&ctx, GREENLEAF, OwnGuide::Note { note: note.clone() }, &v2)
            .unwrap();
        let csv = gmail::export_checklist(&ctx, "csv").unwrap();
        assert!(csv.contains("DLPH-OWN-GUIDE-15-NOTE"));
        assert_eq!(
            guide(&core, GREENLEAF, &v2).own,
            Some(OwnGuide::Note { note })
        );
    }

    #[test]
    fn no_guide_marker_reaches_the_export_without_being_the_users() {
        let (_dir, core) = before();
        let ctx = core.context(GMAIL).unwrap();
        let md = gmail::export_checklist(&ctx, "markdown").unwrap();
        assert!(md.contains("DLPH-OWN-GUIDE-11-S1"));
        assert!(md.contains("DLPH-OWN-GUIDE-12-S1"));
        assert!(!md.contains("12-NOTE") && !md.contains("13-NOTE") && !md.contains("14-S1"));
        assert!(!md.contains("dlph-addr-"));
    }
}
