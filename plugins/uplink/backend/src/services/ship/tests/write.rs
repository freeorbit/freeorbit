//! GM-41's rules for writing into the picked folder: one service, several,
//! and the Save stamp a side-panel guide keeps (R-GM-239, D-GM-159,
//! D-GM-177, D-GM-178).

use super::*;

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
    let shown = preview(&row("Lumen", "lumen", "work"), &[guide], &[], &files).unwrap();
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

/// A scanned Lumen and Lumen Dock, each with a side-panel guide saved, and
/// the picked folder holding Lumen's file and one other.
fn shipping() -> (tempfile::TempDir, freeorbit_core::Core, std::path::PathBuf) {
    let (dir, core) = crate::installed();
    let ctx = core.context(crate::ID).unwrap();
    ctx.with_db(|conn| {
        for (name, org) in [("Lumen", "lumen.test"), ("Lumen Dock", "lumen-dock.test")] {
            let scanned = crate::services::store::test_org(name, 3, "invoice", org, "");
            crate::services::store::seed_scanned(conn, org, &scanned)?;
            crate::services::store::set_category(conn, org, "work")?;
        }
        Ok(())
    })
    .unwrap();
    let catalog = crate::services::catalog::parse_files(&[("lumen.toml", LUMEN)]);
    for (org, host) in [
        ("lumen.test", "help.lumen.test"),
        ("lumen-dock.test", "lumen-dock.test"),
    ] {
        let link = format!("https://{host}/email");
        let source = format!("https://{host}/source");
        let PanelPick { guide, .. } = panel(&link, &[&source], "", false);
        crate::services::guide::save_guide_from(&ctx, org, "change-email", guide, &catalog, true)
            .unwrap();
    }
    let folder = dir.path().join("services");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("lumen.toml"), LUMEN).unwrap();
    std::fs::write(folder.join("other.toml"), OTHER).unwrap();
    core.note_save_target(crate::ID, SHIP_TARGET, &folder, true)
        .unwrap();
    (dir, core, folder)
}

const OTHER: &str =
    "id = \"other\"\nname = \"Other\"\ncategory = \"work\"\ndomains = [\"other.test\"]\n";

fn folder_files() -> Vec<(String, String)> {
    vec![
        ("lumen.toml".into(), LUMEN.into()),
        ("other.toml".into(), OTHER.into()),
    ]
}

fn names(folder: &std::path::Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

// GM-41.14, GM-41.22: the Shipping list holds side-panel guides, each with
// where it came from.
#[test]
fn the_shipping_list_holds_side_panel_guides() {
    let (_dir, core, _folder) = shipping();
    let ctx = core.context(crate::ID).unwrap();
    let list = ship_list(&ctx, &folder_files()).unwrap();
    let orgs: Vec<_> = list.iter().map(|row| row.organization.as_str()).collect();
    assert_eq!(orgs, ["lumen.test", "lumen-dock.test"]);
    for row in &list {
        let shown = row.preview.as_ref().expect("a preview");
        assert_eq!(shown.source, ShipSource::Panel);
        assert!(!shown.edited);
    }
}

// GM-41.17, GM-41.18, GM-41.23 (R-GM-239, D-GM-159, D-GM-177): every file is checked
// first; one changed since its preview, or read-only, is named and left as
// it was, and the rest are written whole.
#[test]
fn a_file_failing_its_check_holds_back_no_other() {
    let (_dir, core, folder) = shipping();
    let ctx = core.context(crate::ID).unwrap();
    let files = folder_files();
    let shown = |org: &str, before: Option<&str>| ShipShown {
        organization: org.into(),
        before: before.map(str::to_owned),
    };
    let stale = [
        shown("lumen.test", Some("an older lumen.toml")),
        shown("lumen-dock.test", None),
    ];
    let done = ship_write(&ctx, &stale, &files, &BTreeSet::new()).unwrap();
    assert!(done[0]
        .problem
        .as_deref()
        .unwrap()
        .contains("changed in your copy"));
    assert_eq!(done[1].file_name.as_deref(), Some("lumen-dock.toml"));
    assert_eq!(
        std::fs::read_to_string(folder.join("lumen.toml")).unwrap(),
        LUMEN
    );
    assert_eq!(
        std::fs::read_to_string(folder.join("other.toml")).unwrap(),
        OTHER
    );
    assert_eq!(
        names(&folder),
        ["lumen-dock.toml", "lumen.toml", "other.toml"]
    );

    let locked = BTreeSet::from(["lumen.toml".to_owned()]);
    let done = ship_write(&ctx, &[shown("lumen.test", Some(LUMEN))], &files, &locked).unwrap();
    assert!(done[0].problem.as_deref().unwrap().contains("read-only"));
    assert_eq!(
        std::fs::read_to_string(folder.join("lumen.toml")).unwrap(),
        LUMEN
    );

    let done = ship_write(
        &ctx,
        &[shown("lumen.test", Some(LUMEN))],
        &files,
        &BTreeSet::new(),
    )
    .unwrap();
    assert_eq!(done[0].problem, None);
    let alone = ship_preview(&ctx, "lumen.test", &files).unwrap();
    assert_eq!(
        std::fs::read_to_string(folder.join("lumen.toml")).unwrap(),
        alone.after
    );
}

// D-GM-178: a proposal's Save stamps the guide; an edit keeps the stamp and
// shows as edited since.
#[test]
fn an_edit_after_save_keeps_the_stamp() {
    let (_dir, core, _folder) = shipping();
    let ctx = core.context(crate::ID).unwrap();
    let panel_of = |ctx: &PluginContext| ctx.with_db(|conn| Ok(panel_guides(conn)?)).unwrap();
    assert!(panel_of(&ctx).iter().all(|guide| !guide.is_edited));
    ctx.with_db(|conn| {
        conn.execute(
            "UPDATE own_guide SET proposal_saved_at = '2026-11-11T01:00:00Z'",
            [],
        )?;
        Ok(())
    })
    .unwrap();
    let catalog = crate::services::catalog::parse_files(&[("lumen.toml", LUMEN)]);
    let PanelPick { guide, .. } = panel(
        "https://help.lumen.test/edited",
        &["https://help.lumen.test/source"],
        "",
        false,
    );
    crate::services::guide::save_guide_with(&ctx, "lumen.test", "change-email", guide, &catalog)
        .unwrap();
    let lumen = panel_of(&ctx)
        .into_iter()
        .find(|g| g.organization == "lumen.test")
        .unwrap();
    assert_eq!(lumen.saved_at, "2026-11-11T01:00:00Z");
    assert!(lumen.is_edited);
}
