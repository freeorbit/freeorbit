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
    // DR-07.3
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
    assert!(
        larkspur.details.name.is_empty(),
        "R-DR-68: blank until I pick"
    );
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
    // DR-02.7: my edit stays under the new law, with a note to check it.
    assert_eq!(larkspur.law.as_deref(), Some("GDPR"));
    let note = larkspur.move_note.as_ref().unwrap();
    assert_eq!(
        (note.country.as_str(), note.from_law.as_deref()),
        ("Germany", Some("UK GDPR"))
    );
    // DR-07.8: an unedited, unsent letter is drafted again under the new law.
    let hollin = moved
        .iter()
        .find(|v| v.company.name == "Hollin & Daughters")
        .unwrap();
    assert!(!hollin.edited && hollin.move_note.is_none());
    assert!(hollin.letter.contains("article 15 of the GDPR"));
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
    // R-DR-04: invented sensitive text starts with SYNTHETIC:.
    assert_eq!(bright.correction, "SYNTHETIC: DLCANARY-D23-7");
    assert!(bright.edited && bright.letter.contains("DLCANARY-D23-8"));
    assert!(bright.sent_on.is_none() && bright.details.name == "Rhea Marlow");
    assert_eq!(edited.len(), 5, "the other four as in four-drafted");
}
