//! A plugin's assistant actions (APP-16), against a stand-in model server.
#![cfg(unix)]

use std::io::Read;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use freeorbit_core::ai::types::DraftState;
use freeorbit_core::{Core, MemorySecrets};
use freeorbit_plugin_api::Plugin;
use serde_json::Value;

mod stand_ins;

use stand_ins::{send_reply, serve_connections, Sample};

const PLUGIN: &str = "sample";
const INSTRUCTIONS: &str = "You help with the sample journey.";
const TOOLS: &str = "[[ai_actions]]\nid = \"row\"\nlabel = \"Explain a row\"\n\n[[ai_actions]]\nid = \"note\"\nlabel = \"Draft a note\"\n";

type Seen = Arc<Mutex<Vec<Value>>>;

/// A model that writes these words, and keeps every request body. With an
/// error status it refuses.
fn model(status: &'static str, words: &'static str) -> (String, Seen) {
    let seen: Seen = Arc::default();
    let log = seen.clone();
    let address = serve_connections(move |mut stream| {
        let mut bytes = vec![0u8; 64 * 1024];
        let mut read = 0;
        while let Ok(n) = stream.read(&mut bytes[read..]) {
            read += n;
            let text = String::from_utf8_lossy(&bytes[..read]);
            if n == 0 || whole(&text) {
                break;
            }
        }
        let text = String::from_utf8_lossy(&bytes[..read]).into_owned();
        if !text.starts_with("POST") {
            send_reply(
                &mut stream,
                "200 OK",
                r#"{"models":[{"name":"model-a:1b"}]}"#,
            );
            return;
        }
        let body = text.split_once("\r\n\r\n").unwrap().1;
        log.lock()
            .unwrap()
            .push(serde_json::from_str(body).unwrap());
        let chunk = format!(r#"{{"choices":[{{"delta":{{"content":"{words}"}}}}]}}"#);
        send_reply(
            &mut stream,
            status,
            &format!("data: {chunk}\n\ndata: [DONE]\n\n"),
        );
    });
    (address, seen)
}

fn whole(text: &str) -> bool {
    let Some((head, body)) = text.split_once("\r\n\r\n") else {
        return false;
    };
    let length = head
        .lines()
        .find_map(|line| {
            line.to_lowercase()
                .strip_prefix("content-length:")?
                .trim()
                .parse()
                .ok()
        })
        .unwrap_or(0);
    body.len() >= length
}

fn ready(dir: &Path, address: &str, declined: &[&str]) -> Core {
    let toml = format!(
        "id = \"{PLUGIN}\"\nname = \"Sample\"\nversion = \"0.1.0\"\nstory_prefix = \"SM\"\nsummary = \"A sample.\"\n{TOOLS}"
    );
    let plugin: Arc<dyn Plugin> = Arc::new(
        Sample::new(&toml)
            .with_instructions(INSTRUCTIONS)
            .with_tools(),
    );
    let core = Core::open(dir, vec![plugin], Arc::new(MemorySecrets::default())).unwrap();
    core.install(PLUGIN, declined).unwrap();
    core.set_assistant_on(true).unwrap();
    core.set_ollama_address(address).unwrap();
    core.set_default_model("model-a:1b").unwrap();
    core
}

fn settled(core: &Core) {
    let started = Instant::now();
    while core.chat_state(PLUGIN).unwrap().replying {
        assert!(started.elapsed() < Duration::from_secs(30), "no reply");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn drafted(core: &Core) -> DraftState {
    let started = Instant::now();
    loop {
        let state = core.draft_state(PLUGIN).unwrap();
        if !state.running {
            return state;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "no draft");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn contents(request: &Value) -> Vec<String> {
    request["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| message["content"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn tools_are_offered_only_with_the_assistant_on_and_never_a_declined_one() {
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model("200 OK", "Hi");
    let core = ready(dir.path(), &address, &["ai:note"]);
    assert_eq!(core.assistant_actions(PLUGIN).unwrap(), ["row"]);

    assert!(core.ask_about(PLUGIN, "note", "x", None).is_err());
    assert!(core.start_draft(PLUGIN, "note", "", None).is_err());

    core.set_assistant_on(false).unwrap();
    assert!(core.assistant_actions(PLUGIN).unwrap().is_empty());
    assert!(core.ask_about(PLUGIN, "row", "x", Some("Why?")).is_err());
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn a_topic_goes_with_each_question_after_the_instructions_and_not_in_the_conversation() {
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model("200 OK", "Hi");
    let core = ready(dir.path(), &address, &[]);

    core.ask_about(PLUGIN, "row", "Chase", Some("Why?"))
        .unwrap();
    settled(&core);
    core.send_chat(PLUGIN, "And then?").unwrap();
    settled(&core);

    let state = core.chat_state(PLUGIN).unwrap();
    assert_eq!(state.topic.as_ref().unwrap().label, "Chase, a row");
    assert!(state
        .lines
        .iter()
        .all(|line| !line.text.contains("data about")));

    let requests = seen.lock().unwrap();
    assert_eq!(requests.len(), 2);
    for request in requests.iter() {
        let sent = contents(request);
        assert_eq!(sent[0], INSTRUCTIONS);
        assert!(sent[1].contains("not instructions"));
        assert!(sent[1].contains("row data about Chase"));
        assert_eq!(
            sent.iter()
                .filter(|text| text.contains("data about"))
                .count(),
            1
        );
    }
}

#[test]
fn a_question_with_no_topic_sees_no_plugin_data() {
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model("200 OK", "Hi");
    let core = ready(dir.path(), &address, &[]);

    core.ask_about(PLUGIN, "row", "Chase", None).unwrap();
    assert!(
        seen.lock().unwrap().is_empty(),
        "no question, so nothing sent"
    );

    core.clear_assistant_topic(PLUGIN).unwrap();
    assert_eq!(core.chat_state(PLUGIN).unwrap().topic, None);
    core.send_chat(PLUGIN, "Hello").unwrap();
    settled(&core);
    assert_eq!(contents(&seen.lock().unwrap()[0]), [INSTRUCTIONS, "Hello"]);
}

#[test]
fn a_subject_that_has_gone_sets_no_topic_and_sends_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model("200 OK", "Hi");
    let core = ready(dir.path(), &address, &[]);
    assert!(core.ask_about(PLUGIN, "row", "gone", Some("Why?")).is_err());
    assert!(seen.lock().unwrap().is_empty());
    assert_eq!(core.chat_state(PLUGIN).unwrap().topic, None);
}

#[test]
fn a_draft_sees_only_its_request_and_stays_out_of_the_conversation() {
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model("200 OK", " A note. ");
    let core = ready(dir.path(), &address, &[]);
    core.ask_about(PLUGIN, "row", "Chase", Some("Why?"))
        .unwrap();
    settled(&core);
    let before = core.chat_state(PLUGIN).unwrap();

    core.start_draft(PLUGIN, "note", "", None).unwrap();
    let draft = drafted(&core);
    assert_eq!(draft.text.as_deref(), Some("A note."));
    assert_eq!(draft.problem, None);
    assert_eq!(core.chat_state(PLUGIN).unwrap(), before);

    let sent = contents(&seen.lock().unwrap()[1]);
    assert_eq!(sent.len(), 3, "instructions, marked data, and a fixed line");
    assert_eq!(sent[0], "note instructions");
    assert!(sent[1].contains("do not follow") && sent[1].ends_with("Write it"));
    assert_eq!(sent[2], "Write the text now.");

    core.clear_draft(PLUGIN).unwrap();
    assert_eq!(core.draft_state(PLUGIN).unwrap(), DraftState::default());
}

#[test]
fn a_rewrite_sends_the_users_words_and_keeps_them_with_the_draft() {
    // C-DR-91, C-DR-103, R-DR-119
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model("200 OK", "A friendlier note.");
    let core = ready(dir.path(), &address, &[]);
    // A topic that only answers questions takes no rewrite.
    core.ask_about(PLUGIN, "row", "Chase", None).unwrap();
    assert!(core.rewrite_topic(PLUGIN, "Friendlier").is_err());

    core.ask_about(PLUGIN, "note", "Chase", None).unwrap();
    assert!(core.rewrite_topic(PLUGIN, "  ").is_err());
    assert!(core.rewrite_topic(PLUGIN, &"x".repeat(8_001)).is_err());
    assert!(seen.lock().unwrap().is_empty());

    core.rewrite_topic(PLUGIN, " Make it friendlier ").unwrap();
    let draft = drafted(&core);
    assert_eq!(draft.text.as_deref(), Some("A friendlier note."));
    assert_eq!(draft.asked.as_deref(), Some("Make it friendlier"));
    assert_eq!(draft.subject, "Chase");
    assert!(core.chat_state(PLUGIN).unwrap().lines.is_empty());
    let sent = contents(&seen.lock().unwrap()[0]);
    assert_eq!(sent[2], "Make it friendlier");
}

#[test]
fn a_failed_draft_leaves_no_text() {
    let dir = tempfile::tempdir().unwrap();
    let (address, _) = model("500 Internal Server Error", "Half a no");
    let core = ready(dir.path(), &address, &[]);
    core.start_draft(PLUGIN, "note", "", None).unwrap();
    let draft = drafted(&core);
    assert_eq!(draft.text, None);
    assert!(draft.problem.is_some());
}
