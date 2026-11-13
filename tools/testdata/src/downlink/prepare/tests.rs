use freeorbit_downlink as downlink;

use crate::downlink::shared::{day, DOWNLINK, TODAY};
use crate::scenarios::build;

fn views(name: &str) -> Vec<downlink::RequestView> {
    let (_dir, core) = build(name);
    let ctx = core.context(DOWNLINK).unwrap();
    downlink::requests(&ctx, day(TODAY))
        .unwrap()
        .into_iter()
        .filter_map(|row| row.request)
        .map(|id| downlink::request(&ctx, id, day(TODAY)).unwrap())
        .collect()
}

fn of<'a>(views: &'a [downlink::RequestView], name: &str) -> &'a downlink::RequestView {
    views.iter().find(|v| v.company.name == name).unwrap()
}

#[test]
fn every_prepare_state_opens_with_its_requests() {
    let de = views("downlink-de-by-sent");
    let wurm = of(&de, "Bücherwurm");
    assert_eq!(wurm.law.as_deref(), Some("GDPR"));
    assert_eq!(wurm.sent_on, Some(day("2026-04-20")));
    assert!(of(&de, "Bright Kettle").sent_on.is_none());
    let hand = views("downlink-hand-sent");
    assert!(of(&hand, "Moss & Pike").letter.contains("DLCANARY-D21-1"));
    let mixed = views("downlink-where-mixed-letters");
    assert_eq!(mixed.len(), 3);
    assert!(!of(&mixed, "Larkspur Rail").edited);
    let hollin = of(&mixed, "Hollin & Daughters");
    assert!(hollin.edited && hollin.letter.contains("DLCANARY-D19-2"));
    assert!(of(&mixed, "Bright Kettle").letter.contains("DLCANARY-SH-1"));
}

#[test]
fn the_prepare_fixtures_hold_the_values_the_spec_names() {
    let all = super::fixtures();
    assert_eq!(all.len(), 19);
    let values = |id: &str| all.iter().find(|f| f.id == id).unwrap().values.clone();
    assert_eq!(
        values("pr-01")["each"].as_array().unwrap().len(),
        25,
        "R-63"
    );
    let long = values("pr-07");
    for (field, chars) in [
        ("name_10000", 10_000),
        ("name_200", 200),
        ("name_201", 201),
        ("postal_5000", 5000),
    ] {
        assert_eq!(
            long[field].as_str().unwrap().chars().count(),
            chars,
            "{field}"
        );
    }
    let names = values("pr-10");
    assert_ne!(
        names["names"][2], names["names"][3],
        "NFC and NFD differ in bytes (R-53)"
    );
    for fixture in &all {
        assert!(
            !fixture.expect.is_empty() && !fixture.stories.is_empty(),
            "{}",
            fixture.id
        );
    }
}

#[test]
fn the_d19_countries_are_the_shipped_rows() {
    let data = (super::DATASETS[0].data)();
    let rows = data["countries"].as_array().unwrap();
    let covered = rows.iter().filter(|r| !r["law"].is_null()).count();
    assert_eq!(covered, 31, "27 EU, IS, LI, NO, and GB");
    let de = rows.iter().find(|r| r["code"] == "DE").unwrap();
    assert_eq!(de["states"].as_array().unwrap().len(), 16);
    assert!(rows.iter().any(|r| r["code"] == "CH" && r["law"].is_null()));
}
