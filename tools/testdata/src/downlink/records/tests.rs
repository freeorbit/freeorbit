use freeorbit_downlink as downlink;

use crate::downlink::shared::{day, DOWNLINK, TODAY};
use crate::scenarios::build;

#[test]
fn the_long_letters_pass_the_cell_limit_together() {
    let (_dir, core) = build("downlink-rec-long-letters");
    let ctx = core.context(DOWNLINK).unwrap();
    let id = crate::downlink::shared::request_of(&core, "Bright Kettle").unwrap();
    let view = downlink::request(&ctx, id, day(TODAY)).unwrap();
    let follow: usize = view
        .events
        .iter()
        .filter_map(|e| e.letter.as_deref())
        .map(|l| l.chars().count())
        .sum();
    assert_eq!(view.letter.chars().count() + follow, 36_000, "R-DR-40");
}

#[test]
fn the_remove_state_holds_every_remove_canary() {
    let (_dir, core) = build("downlink-rec-remove-canaries");
    let ctx = core.context(DOWNLINK).unwrap();
    let views: Vec<_> = downlink::requests(&ctx, day(TODAY))
        .unwrap()
        .into_iter()
        .filter(|r| r.company.name == "Quillon Bank")
        .filter_map(|r| r.request)
        .map(|id| downlink::request(&ctx, id, day(TODAY)).unwrap())
        .collect();
    assert_eq!(views.len(), 2);
    let held = format!("{views:?}");
    // A canary must not match only as the start of a longer one.
    let has = |canary: &str| {
        held.match_indices(canary)
            .any(|(at, _)| !held[at + canary.len()..].starts_with(|c: char| c.is_ascii_digit()))
    };
    for (n, field) in super::states::REMOVE_CANARIES {
        assert!(has(&format!("DLCANARY-D30-{n}")), "{field}");
    }
    assert_eq!(super::fixtures().len(), 3);
}
