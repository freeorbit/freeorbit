//! GM-41's rules for the file Add to shipped catalog writes. Synthetic
//! services on `.test` only (GM-41.7).

use super::*;
use crate::services::catalog::{GuideBody, GuideLink, GuideSource};
use crate::services::checklist::ServiceStatus;
use crate::services::guide::GuideState;

/// A row as the scan left it, with mail-only facts that must never be written.
fn row(name: &str, organization: &str, category: &str) -> FoundService {
    FoundService {
        organization: organization.into(),
        name: name.into(),
        count: 4321,
        earliest: Some("2019-03-04".into()),
        latest: Some("2026-10-30".into()),
        kinds: vec!["APPCANARY-kind-0001".into()],
        category: "Work".into(),
        category_id: category.into(),
        group_position: 0,
        position: 0,
        domains: vec!["mail-only.lumen.test".into()],
        addresses: vec!["APPCANARY-address-0001@mail-only.lumen.test".into()],
        status: ServiceStatus::Todo,
        added: false,
        guide: GuideState::Found,
        suggested: None,
        suggested_label: None,
        status_label: "To do".into(),
    }
}

fn section(heading: &str, step: &str, link: Option<&str>) -> GuideSection {
    GuideSection {
        heading: heading.into(),
        body: GuideBody::Steps {
            steps: vec![step.into()],
        },
        links: link
            .map(|address| GuideLink {
                label: "Settings".into(),
                address: address.into(),
            })
            .into_iter()
            .collect(),
    }
}

fn found(
    task: &str,
    label: &str,
    sections: Vec<GuideSection>,
    checked: Option<&str>,
) -> FoundGuide {
    FoundGuide {
        organization: "lumen".into(),
        task: task.into(),
        label: label.into(),
        guide: StoredGuide::Covered {
            sections,
            sources: vec![GuideSource {
                label: "Help".into(),
                address: "https://help.lumen.test/email-2026".into(),
            }],
        },
        run: 1,
        found: "2026-11-12".into(),
        checked: checked.map(str::to_owned),
    }
}

const LUMEN: &str = r#"# Work. Matched on the sender domain.

id = "lumen"
name = "Lumen"
category = "work"
domains = ["lumen.test"]
checked = "2025-11-04"

[[source]]
label = "Old help"
address = "https://help.lumen.test/email"

[[section]]
heading = "Where to change it"
steps = ["Open Profile."]
"#;

fn repo() -> Vec<(String, String)> {
    vec![("lumen.toml".into(), LUMEN.into())]
}

// GM-41.2, GM-41.5: the file is the service's, with the checked guide; the
// preview shows it beside the file it replaces, keeping the comment on top.
#[test]
fn a_checked_guide_replaces_ours_in_the_services_file() {
    let guide = found(
        "change-email",
        "Change email",
        vec![section("Where to change it", "Open Account › Email.", None)],
        Some("2026-11-13"),
    );
    let shown = preview(&row("Lumen", "lumen", "work"), &[guide], &repo()).unwrap();
    assert_eq!(shown.file_name, "lumen.toml");
    assert_eq!(shown.path, "plugins/uplink/data/services/lumen.toml");
    assert_eq!(shown.before.as_deref(), Some(LUMEN));
    assert!(shown
        .after
        .starts_with("# Work. Matched on the sender domain.\n"));
    assert!(shown.after.contains("Open Account › Email."));
    assert!(shown.after.contains("checked = \"2026-11-13\""));
    assert!(!shown.after.contains("Open Profile."));
    assert_eq!(shown.checked, "2026-11-13");
}

// GM-41.3 (R-GM-238): nothing from the archive is written.
#[test]
fn nothing_from_the_mail_is_written() {
    let guide = found(
        "change-email",
        "Change email",
        vec![section(
            "Steps",
            "Open Account.",
            Some("https://lumen.test/settings"),
        )],
        Some("2026-11-13"),
    );
    for files in [repo(), Vec::new()] {
        let shown = preview(
            &row("Lumen", "lumen", "work"),
            std::slice::from_ref(&guide),
            &files,
        )
        .unwrap();
        for never in ["4321", "2019-03-04", "2026-10-30", "APPCANARY", "mail-only"] {
            assert!(!shown.after.contains(never), "{never} in:\n{}", shown.after);
        }
    }
}

// GM-41.4, GM-41.9: Delete account and the user's own tasks stay here, and the
// preview names them.
#[test]
fn delete_account_and_own_tasks_are_left_out() {
    let guides = [
        found(
            "change-email",
            "Change email",
            vec![section("A", "Do it.", None)],
            Some("2026-11-13"),
        ),
        found(
            "delete-account",
            "Delete account",
            vec![section("B", "Close it.", None)],
            Some("2026-11-13"),
        ),
        found(
            "own-1",
            "Close the shared vault",
            vec![section("C", "Vault it.", None)],
            Some("2026-11-13"),
        ),
    ];
    let shown = preview(&row("Lumen", "lumen", "work"), &guides, &repo()).unwrap();
    assert_eq!(shown.left_out, ["Close the shared vault", "Delete account"]);
    assert!(!shown.after.contains("Close it."));
    assert!(!shown.after.contains("Vault it."));
    assert!(!shown.after.contains("delete-account"));
}

// GM-41.6, GM-41.10: a guide that matches ours after trimming spaces changes
// only the date and sources; case counts.
#[test]
fn a_matching_guide_changes_only_the_date_and_sources() {
    let same = found(
        "change-email",
        "Change email",
        vec![section("  Where to change it ", " Open Profile.  ", None)],
        Some("2026-11-13"),
    );
    let shown = preview(&row("Lumen", "lumen", "work"), &[same], &repo()).unwrap();
    assert!(
        shown.after.contains("steps = [\"Open Profile.\"]"),
        "{}",
        shown.after
    );
    assert!(shown.after.contains("checked = \"2026-11-13\""));
    assert!(shown.after.contains("https://help.lumen.test/email-2026"));
    let cased = found(
        "change-email",
        "Change email",
        vec![section("Where to change it", "open profile.", None)],
        Some("2026-11-13"),
    );
    let shown = preview(&row("Lumen", "lumen", "work"), &[cased], &repo()).unwrap();
    assert!(shown.after.contains("open profile."), "case counts");
}

// GM-41.8: a service the catalog has keeps the catalog's category.
#[test]
fn the_catalogs_category_wins() {
    let guide = found(
        "other-emails",
        "Other emails",
        vec![section("A", "Mute it.", None)],
        Some("2026-11-13"),
    );
    let shown = preview(&row("Lumen", "lumen", "finance"), &[guide], &repo()).unwrap();
    assert!(shown.after.contains("category = \"work\""));
    assert!(shown.after.contains("id = \"other-emails\""));
}

// GM-41.11: a service the catalog lacks takes the user's category and only
// the domains of the guide's own links and sources.
#[test]
fn a_new_service_takes_domains_only_from_its_guide() {
    let guide = found(
        "change-email",
        "Change email",
        vec![section(
            "Steps",
            "Open it.",
            Some("https://www.lumen.test/settings"),
        )],
        Some("2026-11-13"),
    );
    let shown = preview(&row("Lumen Dock", "lumen", "work"), &[guide], &[]).unwrap();
    assert_eq!(shown.file_name, "lumen-dock.toml");
    assert_eq!(shown.before, None);
    assert!(
        shown
            .after
            .contains("domains = [\"help.lumen.test\", \"lumen.test\"]"),
        "{}",
        shown.after
    );
    let unsorted = found(
        "change-email",
        "Change email",
        vec![section("S", "Go.", None)],
        Some("2026-11-13"),
    );
    let err = preview(&row("Lumen Dock", "lumen", "unsorted"), &[unsorted], &[]).unwrap_err();
    assert!(err.to_string().contains("category"), "{err}");
}

// GM-41.1, GM-41.2: only checked guides are written; with none, nothing is.
#[test]
fn an_unchecked_guide_is_not_written() {
    let guide = found(
        "change-email",
        "Change email",
        vec![section("A", "New.", None)],
        None,
    );
    let err = preview(&row("Lumen", "lumen", "work"), &[guide], &repo()).unwrap_err();
    assert!(err.to_string().contains("no checked found guide"), "{err}");
}

// A file that would clash with another service's domain is refused before
// anything is written.
#[test]
fn a_clash_with_another_file_is_refused() {
    let guide = found(
        "change-email",
        "Change email",
        vec![section(
            "Steps",
            "Open it.",
            Some("https://lumen.test/settings"),
        )],
        Some("2026-11-13"),
    );
    let other =
        "id = \"other\"\nname = \"Other\"\ncategory = \"work\"\ndomains = [\"help.lumen.test\"]\n";
    let files = vec![("other.toml".to_owned(), other.to_owned())];
    let err = preview(&row("Lumen Dock", "lumen", "work"), &[guide], &files).unwrap_err();
    assert!(err.to_string().contains("do not load"), "{err}");
}

// G-GM-12 (D-GM-138): what the found guides do not touch stays in the file.
#[test]
fn what_the_guides_do_not_touch_stays() {
    let ours = format!("{LUMEN}\n[[task]]\nid = \"unsubscribe\"\ncovered = false\n");
    let files = vec![("lumen.toml".to_owned(), ours)];
    let guide = found(
        "change-email",
        "Change email",
        vec![section("Where to change it", "Open Account › Email.", None)],
        Some("2026-11-13"),
    );
    let shown = preview(&row("Lumen", "lumen", "work"), &[guide], &files).unwrap();
    assert!(
        shown.after.contains("domains = [\"lumen.test\"]"),
        "{}",
        shown.after
    );
    assert!(
        shown.after.contains("id = \"unsubscribe\""),
        "{}",
        shown.after
    );
}

// GM-41.13 (R-GM-239): the preview writes nothing, and Write replaces only that
// service's file in the picked folder.
#[test]
fn write_changes_only_that_services_file() {
    let (dir, core) = crate::installed();
    let ctx = core.context(crate::ID).unwrap();
    let folder = dir.path().join("services");
    std::fs::create_dir(&folder).unwrap();
    let other =
        "id = \"other\"\nname = \"Other\"\ncategory = \"work\"\ndomains = [\"other.test\"]\n";
    std::fs::write(folder.join("lumen.toml"), LUMEN).unwrap();
    std::fs::write(folder.join("other.toml"), other).unwrap();
    core.note_save_target(crate::ID, SHIP_TARGET, &folder, true)
        .unwrap();
    let mut files = repo();
    files.push(("other.toml".into(), other.into()));
    let guide = found(
        "change-email",
        "Change email",
        vec![section("Where to change it", "Open Account › Email.", None)],
        Some("2026-11-13"),
    );
    let shown = preview(&row("Lumen", "lumen", "work"), &[guide], &files).unwrap();
    assert_eq!(
        std::fs::read_to_string(folder.join("lumen.toml")).unwrap(),
        LUMEN
    );
    write(&ctx, &shown).unwrap();
    assert_eq!(
        std::fs::read_to_string(folder.join("lumen.toml")).unwrap(),
        shown.after
    );
    assert_eq!(
        std::fs::read_to_string(folder.join("other.toml")).unwrap(),
        other
    );
    let mut names: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["lumen.toml", "other.toml"]);
}
