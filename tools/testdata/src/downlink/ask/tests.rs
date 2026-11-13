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

#[test]
fn every_ask_state_opens_with_its_letters() {
    let drafted = views("downlink-ask-four-drafted");
    assert_eq!(drafted.len(), 5);
    assert!(drafted
        .iter()
        .all(|v| v.sent_on.is_none() && v.details.name == "Rhea Marlow"));
    let kept = views("downlink-ask-details-kept");
    let larkspur = kept
        .iter()
        .find(|v| v.company.name == "Larkspur Rail")
        .unwrap();
    assert!(larkspur.details.name.is_empty(), "R-68: blank until I pick");
    let bright = kept
        .iter()
        .find(|v| v.company.name == "Bright Kettle")
        .unwrap();
    assert_eq!(bright.details.reference, "TEST-RM-0417");
    let moved = views("downlink-ask-moved-de-by");
    let larkspur = moved
        .iter()
        .find(|v| v.company.name == "Larkspur Rail")
        .unwrap();
    assert!(larkspur.letter.contains("DLCANARY-D23-5"));
    let bright = moved
        .iter()
        .find(|v| v.company.name == "Bright Kettle")
        .unwrap();
    assert_eq!(
        bright.law.as_deref(),
        Some("UK GDPR"),
        "the sent one keeps its law"
    );
}

#[test]
fn the_draft_limit_fixtures_sit_at_1800_and_1801() {
    let all = super::fixtures();
    assert_eq!(all.len(), 14);
    let limit = &all
        .iter()
        .find(|f| f.id == "d24-draft-limit")
        .unwrap()
        .values;
    for (key, length) in [
        ("ascii_1800", 1800),
        ("ascii_1801", 1801),
        ("names_1800", 1800),
        ("names_1801", 1801),
    ] {
        assert_eq!(limit[key]["uri_chars"], length, "{key}");
        let body = limit[key]["body"].as_str().unwrap();
        assert_eq!(super::mailto(body).len(), length, "{key}");
    }
    let names = limit["names_1800"]["body"].as_str().unwrap();
    assert!(
        names.chars().count() < 1800 / 2,
        "encoded and typed lengths differ (R-69)"
    );
}

#[test]
fn the_hand_edited_letter_asks_for_a_copy_and_a_correction_and_keeps_its_edit() {
    let edited = views("downlink-ask-hand-edited");
    let bright = edited
        .iter()
        .find(|v| v.company.name == "Bright Kettle")
        .unwrap();
    assert_eq!(
        bright.rights,
        [downlink::RightId::Access, downlink::RightId::Correction]
    );
    assert_eq!(bright.correction, "SYNTHETIC: DLCANARY-D23-7");
    assert!(bright.edited && bright.letter.contains("DLCANARY-D23-8"));
    assert!(bright.sent_on.is_none() && bright.details.name == "Rhea Marlow");
    assert_eq!(edited.len(), 5, "the other four as in four-drafted");
}
