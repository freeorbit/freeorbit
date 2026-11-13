use freeorbit_downlink as downlink;

use crate::downlink::shared::{day, request_of, DOWNLINK, TODAY};
use crate::scenarios::build;

#[test]
fn every_assistant_state_opens_with_its_setting() {
    let (_dir, core) = build("downlink-ai-off-no-model");
    assert!(!core.app_state().unwrap().assistant_on);
    let id = request_of(&core, "Quillon Bank").unwrap();
    let view = downlink::request(&core.context(DOWNLINK).unwrap(), id, day(TODAY)).unwrap();
    assert!(view.details.name.contains("DLCANARY-D32-2"));
    for name in [
        "downlink-ai-on-local",
        "downlink-ai-on-cloud",
        "downlink-ai-on-drafted",
    ] {
        let (_dir, core) = build(name);
        assert!(core.app_state().unwrap().assistant_on, "{name}");
    }
    let (_dir, core) = build("downlink-ai-on-drafted");
    let id = request_of(&core, "Bright Kettle").unwrap();
    let view = downlink::request(&core.context(DOWNLINK).unwrap(), id, day(TODAY)).unwrap();
    assert_eq!(view.details.reference, "TEST-REF-DLCANARY-D34-3");
}

#[test]
fn the_assistant_fixtures_hold_their_values() {
    let all = super::fixtures();
    assert_eq!(all.len(), 16);
    let shape = &all
        .iter()
        .find(|f| f.id == "d32-reply-shape")
        .unwrap()
        .values;
    let long = crate::downlink::shared::long_text(
        shape["long"]["head"].as_str().unwrap(),
        shape["long"]["chars"].as_u64().unwrap() as usize,
    );
    assert_eq!(long.chars().count(), 200_000);
    assert!(long.contains("DLCANARY-D32-5"), "R-09");
}
