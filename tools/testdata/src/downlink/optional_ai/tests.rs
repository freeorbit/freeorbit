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
    assert_eq!(view.details.reference, "TEST-REF-DLCANARY-D32-203");
}

#[test]
fn the_assistant_fixtures_are_the_flows_alone() {
    let ids: Vec<&str> = super::fixtures().iter().map(|f| f.id).collect();
    assert_eq!(
        ids,
        [
            "d32-then-tick",
            "d32-steps",
            "d32-sequence",
            "ai-session-end",
            "ai-off-midway"
        ]
    );
}

fn view_of(core: &freeorbit_core::Core, company: &str) -> downlink::RequestView {
    let id = request_of(core, company).unwrap();
    downlink::request(&core.context(DOWNLINK).unwrap(), id, day(TODAY)).unwrap()
}

#[test]
fn the_named_assistant_states_hold_their_letters_and_settings() {
    let (_dir, core) = build("downlink-ai-on-local-edited");
    assert!(core.app_state().unwrap().assistant_on);
    let bright = view_of(&core, "Bright Kettle");
    assert_eq!(
        bright.rights,
        [downlink::RightId::Access, downlink::RightId::Correction]
    );
    assert!(bright.correction.contains("DLCANARY-D32-221"));
    assert!(bright.edited && bright.letter.contains("DLCANARY-D32-222"));
    assert_eq!(
        (
            bright.details.name.as_str(),
            bright.details.reference.as_str()
        ),
        ("Rhea Marlow", "TEST-RM-0417")
    );
    assert!(bright.sent_on.is_none());

    let (_dir, core) = build("downlink-ai-on-local-form-acked");
    assert!(core.app_state().unwrap().assistant_on);
    let larkspur = view_of(&core, "Larkspur Rail");
    assert_eq!(larkspur.details.name, "Rhea Marlow");
    assert_eq!(larkspur.details.reference, "TEST-RM-0417");
    assert!(!larkspur.details.account.contains("DLCANARY"));
    assert_eq!(larkspur.status, downlink::Status::Acknowledged);

    let (_dir, core) = build("downlink-ai-on-no-model");
    assert!(core.app_state().unwrap().assistant_on);
    assert!(
        !std::fs::read_to_string(core.data_dir().join(crate::stand_in::TEST_ENV_FILE))
            .unwrap_or_default()
            .contains("STAND_IN"),
        "no stand-in"
    );
    assert_eq!(
        view_of(&core, "Quillon Bank").status,
        downlink::Status::AnsweredInPart
    );
    let netflix = view_of(&core, "Netflix");
    assert!(netflix.sent_on.is_none() && netflix.details.name == "Rhea Marlow");
}
