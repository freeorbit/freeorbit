use freeorbit_downlink as downlink;

use crate::downlink::shared::DOWNLINK;
use crate::scenarios::build;

fn names(name: &str) -> Vec<String> {
    let (_dir, core) = build(name);
    downlink::my_companies(&core.context(DOWNLINK).unwrap())
        .unwrap()
        .into_iter()
        .map(|c| c.name)
        .collect()
}

#[test]
fn every_hand_over_state_opens_and_keeps_no_canary() {
    let (_dir, core) = build("downlink-handover-once");
    let ctx = core.context(DOWNLINK).unwrap();
    let mine = downlink::my_companies(&ctx).unwrap();
    assert!(mine.iter().any(|c| c.name == "Fennimore Games"));
    assert!(!format!("{mine:?}").contains("DLCANARY-D22"), "R-DR-31");
    let last = downlink::last_handover(&ctx).unwrap().unwrap();
    assert_eq!((last.received.as_str(), last.sent), (super::P1_DAY, 8));
    assert!(!names("downlink-handover-removed").contains(&"Fennimore Games".to_owned()));
    assert!(names("downlink-handover-no-uplink").is_empty());
}

#[test]
fn the_payloads_hold_p1_and_p2() {
    let p1 = super::items(&super::p1());
    assert_eq!(p1.len(), 8);
    assert!(p1.iter().all(|s| s
        .get("mail")
        .is_some_and(|v| v[0].starts_with("DLCANARY-D22-"))));
    assert_eq!(super::items(&super::p2()).len(), 10);
    assert_eq!(super::fixtures().len(), 4);
}
