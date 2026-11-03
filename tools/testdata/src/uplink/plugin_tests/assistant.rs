//! D16: what each Gmail tool shows the assistant (GM-05, GM-28, GM-30), with a
//! stub model that echoes nothing and answers a fixed string.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use freeorbit_core::Core;
use freeorbit_plugin_api::{AssistantTopic, JobRun};
use freeorbit_uplink::{self as gmail, DRAFT_ACTION, PROVIDERS_ACTION, SENDER_ACTION};

use crate::uplink::{providers, takeout};

const UPLINK: &str = freeorbit_uplink::ID;
const NEW_ADDRESS: &str = "mara.new@fastmail.example";

/// A Core with the small archive read and scanned, a provider, and an address.
fn ready() -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::scenarios::fresh(&core).unwrap();
    core.install(UPLINK, &[]).unwrap();
    let ctx = core.context(UPLINK).unwrap();
    gmail::start_journey(&ctx).unwrap();
    let path = core.data_dir().join("Takeout.zip");
    let built = takeout::build(takeout::Profile::Small, crate::DEFAULT_SEED);
    takeout::write_zip(&built, &path).unwrap();
    core.note_file(UPLINK, gmail::FILE_KEY, &path).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();
    assert_eq!(
        gmail::read_scan(&ctx, &mut || false).unwrap(),
        JobRun::Finished
    );
    gmail::pick_provider(&ctx, "fastmail").unwrap();
    gmail::use_address(&ctx, NEW_ADDRESS).unwrap();
    (dir, core)
}

/// A stub model that answers `reply` to every question, and keeps each request.
pub(super) fn stub(reply: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = seen.clone();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut bytes = vec![0u8; 64 * 1024];
            let mut read = 0;
            while let Ok(n) = stream.read(&mut bytes[read..]) {
                read += n;
                let text = String::from_utf8_lossy(&bytes[..read]);
                let length = text.lines().find_map(|line| {
                    let line = line.to_ascii_lowercase();
                    line.strip_prefix("content-length:")?
                        .trim()
                        .parse::<usize>()
                        .ok()
                });
                let body = text
                    .split_once("\r\n\r\n")
                    .map_or(0, |(_, body)| body.len());
                if n == 0 || (text.contains("\r\n\r\n") && body >= length.unwrap_or(0)) {
                    break;
                }
            }
            let text = String::from_utf8_lossy(&bytes[..read]).into_owned();
            let body = if text.starts_with("POST") {
                log.lock().unwrap().push(text);
                let chunk = serde_json::json!({ "choices": [{ "delta": { "content": reply } }] });
                format!("data: {chunk}\n\ndata: [DONE]\n\n")
            } else {
                r#"{"models":[{"name":"stub:1b"}]}"#.to_owned()
            };
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(body.as_bytes());
        }
    });
    (address, seen)
}

fn assistant_on(core: &Core, address: &str) {
    core.set_assistant_on(true).unwrap();
    core.set_ollama_address(address).unwrap();
    core.set_default_model("stub:1b").unwrap();
}

pub(super) fn wait_for(mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the stub did not answer"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn first_row(core: &Core) -> gmail::FoundService {
    let ctx = core.context(UPLINK).unwrap();
    gmail::scan_status(&ctx, None).unwrap().services.remove(0)
}

fn sender_topic(core: &Core, row: &gmail::FoundService) -> AssistantTopic {
    let ctx = core.context(UPLINK).unwrap();
    gmail::assistant_topic(&ctx, SENDER_ACTION, &row.organization)
        .unwrap()
        .unwrap()
}

#[test]
fn the_provider_prompt_holds_the_rows_and_the_date_and_not_the_pick() {
    let (_dir, core) = ready();
    let ctx = core.context(UPLINK).unwrap();
    let catalog = providers::base();
    let before = gmail::provider_choice_with(&ctx, &catalog).unwrap();
    let topic = gmail::providers_topic_with(&ctx, &catalog).unwrap();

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
    assert_eq!(gmail::provider_choice_with(&ctx, &catalog).unwrap(), before);
}

#[test]
fn the_sender_prompt_is_the_visible_row_with_no_address_or_canary() {
    let (_dir, core) = ready();
    let row = first_row(&core);
    let topic = sender_topic(&core, &row);

    for fact in [&row.name, &row.category, &row.count.to_string()] {
        assert!(topic.context.contains(fact.as_str()), "{fact}");
    }
    assert!(!topic.context.contains('@'));
    assert!(!topic.context.contains("DLPH-CANARY-"));
    for domain in &row.domains {
        if !row.name.to_lowercase().contains(&domain.to_lowercase()) {
            assert!(!topic.context.contains(domain.as_str()), "{domain}");
        }
    }
}

#[test]
fn an_answer_naming_another_category_changes_nothing() {
    let (_dir, core) = ready();
    let (address, seen) = stub("This should be Newsletters.");
    assistant_on(&core, &address);
    let row = first_row(&core);

    core.ask_about(
        UPLINK,
        SENDER_ACTION,
        &row.organization,
        Some("Explain why it was flagged"),
    )
    .unwrap();
    wait_for(|| !core.chat_state(UPLINK).unwrap().replying);

    let chat = core.chat_state(UPLINK).unwrap();
    assert_eq!(chat.lines[1].text, "This should be Newsletters.");
    assert_eq!(first_row(&core), row);
    assert!(!seen.lock().unwrap()[0].contains("DLPH-CANARY-"));

    core.set_assistant_on(false).unwrap();
    assert_eq!(first_row(&core), row);
}

#[test]
fn a_draft_sees_the_addresses_and_the_message_and_can_be_discarded() {
    let (_dir, core) = ready();
    let (address, seen) = stub("A draft note.");
    assistant_on(&core, &address);
    let ctx = core.context(UPLINK).unwrap();
    let template = gmail::tell_state(&ctx, &[]).unwrap();
    assert!(!template.drafted);

    core.start_draft(UPLINK, DRAFT_ACTION).unwrap();
    wait_for(|| !core.draft_state(UPLINK).unwrap().running);
    let text = core.draft_state(UPLINK).unwrap().text.unwrap();

    let sent = seen.lock().unwrap()[0].clone();
    assert!(sent.contains(NEW_ADDRESS));
    assert!(sent.contains(template.old_address.as_deref().unwrap()));
    assert!(!sent.contains("DLPH-CANARY-"));
    for person in template.people.iter().filter_map(|p| p.email.as_deref()) {
        assert!(!sent.contains(person), "a contact reached the model");
    }
    assert!(core.chat_state(UPLINK).unwrap().lines.is_empty());
    assert_eq!(
        gmail::tell_state(&ctx, &[]).unwrap().body,
        template.body,
        "only after the user takes it"
    );

    gmail::tell_use_draft(&ctx, &text).unwrap();
    let drafted = gmail::tell_state(&ctx, &[]).unwrap();
    assert_eq!(drafted.body, "A draft note.");
    assert_eq!(drafted.subject, template.subject);
    assert!(drafted.drafted);

    gmail::tell_set_message(&ctx, &drafted.subject, "My edit of the draft").unwrap();
    core.set_assistant_on(false).unwrap();
    assert_eq!(
        gmail::tell_state(&ctx, &[]).unwrap().body,
        "My edit of the draft"
    );

    gmail::tell_use_template(&ctx).unwrap();
    let back = gmail::tell_state(&ctx, &[]).unwrap();
    assert_eq!(back.body, template.body);
    assert!(!back.drafted);
}

#[test]
fn every_tool_this_chunk_starts_is_in_the_manifest() {
    let (_dir, core) = ready();
    let (address, _) = stub("Hi");
    assistant_on(&core, &address);
    let tools = core.assistant_actions(UPLINK).unwrap();
    for tool in [PROVIDERS_ACTION, SENDER_ACTION, DRAFT_ACTION] {
        assert!(tools.iter().any(|id| id == tool), "{tool}");
    }
}
