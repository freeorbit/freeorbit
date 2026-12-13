//! What each Gmail tool shows the assistant (GM-05, GM-28, GM-30), with a
//! stub model that echoes nothing and answers a fixed string. Each starts
//! from the AI-off state its DS-GM-24 state is built on: `gmail-provider-file-picked`,
//! `gmail-discover-scanned`, or `gmail-notify-ready`.

use freeorbit_core::Core;
use freeorbit_plugin_api::AssistantTopic;
use freeorbit_uplink::{self as uplink, DRAFT_ACTION, PROVIDERS_ACTION, SENDER_ACTION};

pub(super) use freeorbit_testdata_base::stub_model::{stub, wait_for};

const UPLINK: &str = freeorbit_uplink::ID;

/// The scenario `name`, built in a new folder.
fn ready(name: &str) -> (tempfile::TempDir, Core) {
    freeorbit_testdata_uplink::testkit::build(name)
}

fn assistant_on(core: &Core, address: &str) {
    core.set_assistant_on(true).unwrap();
    core.set_ollama_address(address).unwrap();
    core.set_default_model("stub:1b").unwrap();
}

/// DS-GM-29 F5 Mixed Signals, the row `asst-why` is asked on.
fn first_row(core: &Core) -> uplink::FoundService {
    let ctx = core.context(UPLINK).unwrap();
    uplink::scan_status(&ctx, None)
        .unwrap()
        .services
        .into_iter()
        .find(|row| row.organization == "mixed-signals.test")
        .unwrap()
}

fn sender_topic(core: &Core, row: &uplink::FoundService) -> AssistantTopic {
    let ctx = core.context(UPLINK).unwrap();
    uplink::assistant_topic(&ctx, SENDER_ACTION, &row.organization)
        .unwrap()
        .unwrap()
}

#[test]
fn the_provider_prompt_holds_the_rows_and_the_date_and_not_the_pick() {
    let (_dir, core) = ready("gmail-provider-file-picked");
    let ctx = core.context(UPLINK).unwrap();
    let catalog = freeorbit_testdata_uplink::provider::list(1);
    let before = uplink::provider_choice_with(&ctx, &catalog).unwrap();
    let topic = uplink::providers_topic_with(&ctx, &catalog).unwrap();

    assert!(topic.context.contains(&before.snapshot));
    for row in &before.providers {
        for fact in [
            &row.name,
            &row.privacy,
            &row.price,
            &row.domain,
            &row.encryption,
            &row.storage,
        ] {
            assert!(topic.context.contains(fact.as_str()), "{fact}");
        }
    }
    assert!(!topic.context.contains('@'));
    assert!(!topic.context.to_lowercase().contains("picked"));
    assert_eq!(topic.context.lines().count(), before.providers.len() + 1);

    let compare = format!(
        "Compare {} and {}",
        before.providers[0].name, before.providers[1].name
    );
    assert_eq!(topic.prompts[0], compare);
    assert_eq!(topic.prompts.len(), 3);
    assert_eq!(
        uplink::provider_choice_with(&ctx, &catalog).unwrap(),
        before
    );
}

#[test]
fn the_sender_prompt_is_the_visible_row_with_no_address_or_canary() {
    // R-GM-78, GM-28.5
    let (_dir, core) = ready("gmail-discover-scanned");
    let row = first_row(&core);
    let topic = sender_topic(&core, &row);

    for fact in [&row.name, &row.category] {
        assert!(topic.context.contains(fact.as_str()), "{fact}");
    }
    for kind in &row.kinds {
        assert!(topic.context.contains(kind.as_str()), "{kind}");
    }
    // Never counts, years, or status: no digit at all past the name.
    let after_name = topic.context.replacen(row.name.as_str(), "", 1);
    assert!(
        !after_name.chars().any(|c| c.is_ascii_digit()),
        "no count or year: {after_name}"
    );
    assert!(!topic.context.contains("Status"));
    assert!(!topic.context.contains('@'));
    assert!(!topic.context.contains("-CANARY-"), "R-GM-21");
    for domain in &row.domains {
        if !row.name.to_lowercase().contains(&domain.to_lowercase()) {
            assert!(!topic.context.contains(domain.as_str()), "{domain}");
        }
    }
}

#[test]
fn an_answer_naming_another_category_changes_nothing() {
    let (_dir, core) = ready("gmail-discover-scanned");
    let (address, seen) =
        stub("Mixed Signals matched the kinds invoice and order. This should be Finance.");
    assistant_on(&core, &address);
    let row = first_row(&core);

    core.ask_about(
        UPLINK,
        SENDER_ACTION,
        &row.organization,
        Some("Why is Mixed Signals here?"),
    )
    .unwrap();
    wait_for(|| !core.chat_state(UPLINK).unwrap().replying);

    let chat = core.chat_state(UPLINK).unwrap();
    assert_eq!(
        chat.lines[1].text,
        "Mixed Signals matched the kinds invoice and order. This should be Finance."
    );
    assert_eq!(first_row(&core), row);
    assert!(!seen.lock().unwrap()[0].contains("-CANARY-"), "R-GM-21");

    core.set_assistant_on(false).unwrap();
    assert_eq!(first_row(&core), row);
}

#[test]
fn a_draft_sees_the_addresses_and_the_message_and_can_be_discarded() {
    // GM-30.2, R-GM-78
    let (_dir, core) = ready("gmail-notify-ready");
    let (address, seen) = stub("A draft note.");
    assistant_on(&core, &address);
    let ctx = core.context(UPLINK).unwrap();
    let template = uplink::tell_state(&ctx, &[]).unwrap();
    assert!(!template.drafted);

    core.start_draft(UPLINK, DRAFT_ACTION, "", None).unwrap();
    wait_for(|| !core.draft_state(UPLINK).unwrap().running);
    let text = core.draft_state(UPLINK).unwrap().text.unwrap();

    let sent = seen.lock().unwrap()[0].clone();
    assert!(sent.contains(template.new_address.as_deref().unwrap()));
    assert!(sent.contains(template.old_address.as_deref().unwrap()));
    assert!(!sent.contains("DLPH-CANARY-"));
    // DS-GM-36's C10 is Mara's own card, at the old address the note names.
    for person in template
        .people
        .iter()
        .filter_map(|p| p.email.as_deref())
        .filter(|email| Some(*email) != template.old_address.as_deref())
    {
        assert!(!sent.contains(person), "a contact reached the model");
    }
    assert!(core.chat_state(UPLINK).unwrap().lines.is_empty());
    assert_eq!(
        uplink::tell_state(&ctx, &[]).unwrap().body,
        template.body,
        "only after the user takes it"
    );

    uplink::tell_use_draft(&ctx, &text).unwrap();
    let drafted = uplink::tell_state(&ctx, &[]).unwrap();
    assert_eq!(drafted.body, "A draft note.");
    assert_eq!(drafted.subject, template.subject);
    assert!(drafted.drafted);

    uplink::tell_set_message(&ctx, &drafted.subject, "My edit of the draft").unwrap();
    core.set_assistant_on(false).unwrap();
    assert_eq!(
        uplink::tell_state(&ctx, &[]).unwrap().body,
        "My edit of the draft"
    );

    uplink::tell_use_template(&ctx).unwrap();
    let back = uplink::tell_state(&ctx, &[]).unwrap();
    assert_eq!(back.body, template.body);
    assert!(!back.drafted);
}

#[test]
fn every_tool_this_chunk_starts_is_in_the_manifest() {
    let (_dir, core) = ready("gmail-provider-file-picked");
    let (address, _) = stub("Hi");
    assistant_on(&core, &address);
    let tools = core.assistant_actions(UPLINK).unwrap();
    for tool in [PROVIDERS_ACTION, SENDER_ACTION, DRAFT_ACTION] {
        assert!(tools.iter().any(|id| id == tool), "{tool}");
    }
}
