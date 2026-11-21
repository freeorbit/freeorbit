//! Claude in core (APP-44, chunk 37a), against a stand-in for the Messages API
//! on this computer, which a debug build reaches through `FREEORBIT_CLAUDE_ADDRESS`.

use std::io::Read;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use freeorbit_core::ai::tool_uses::ToolPermission;
use freeorbit_core::{Core, MemorySecrets};
use freeorbit_plugin_api::{Plugin, WebTask};
use serde_json::{json, Value};

mod stand_ins;

use stand_ins::{send_reply, serve_connections, Sample};

const KEY: &str = "APPCANARY-key-0003";
const REFUSED: &str = "APPCANARY-wrong-0004";
const LINE: &str = "claude-web";

/// Every body the stand-in was sent, and its key header.
type Seen = Arc<Mutex<Vec<(String, String)>>>;

/// One stand-in for the whole file, as the address is set once per process.
/// Tests take `serial()` so each reads only what it sent.
fn stand_in() -> &'static Seen {
    static SEEN: OnceLock<Seen> = OnceLock::new();
    SEEN.get_or_init(|| {
        let seen: Seen = Arc::default();
        let log = seen.clone();
        let address = serve_connections(move |mut stream| {
            let mut bytes = vec![0u8; 256 * 1024];
            let mut read = 0;
            while let Ok(n) = stream.read(&mut bytes[read..]) {
                read += n;
                let text = String::from_utf8_lossy(&bytes[..read]);
                let complete = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                    let length = head.lines().find_map(|l| {
                        l.to_lowercase().strip_prefix("content-length:")?.trim().parse::<usize>().ok()
                    });
                    body.len() >= length.unwrap_or(0)
                });
                if n == 0 || complete {
                    break;
                }
            }
            let text = String::from_utf8_lossy(&bytes[..read]).into_owned();
            let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
            let key = head
                .lines()
                .find_map(|l| l.to_lowercase().starts_with("x-api-key:").then(|| l[10..].trim().to_owned()))
                .unwrap_or_default();
            log.lock().unwrap().push((body.to_owned(), key.clone()));
            if key.contains("wrong") {
                let error = json!({ "type": "error", "error": { "type": "authentication_error", "message": format!("invalid x-api-key {key}") } });
                return send_reply(&mut stream, "401 Unauthorized", &error.to_string());
            }
            let request: Value = serde_json::from_str(body).unwrap_or_default();
            if body.contains("GARBLE-THIS") {
                // A body that is not JSON reads as no reply, as a timeout does.
                return send_reply(&mut stream, "200 OK", "not json");
            }
            if body.contains("HOLD-THIS") {
                // A round that takes its time, as a web search can (PERF-044).
                std::thread::sleep(std::time::Duration::from_secs(5));
            }
            if body.contains("NO-USAGE-THIS") {
                // An answer whose cost is missing (SEC-107).
                let reply = json!({ "model": request["model"], "stop_reason": "end_turn",
                    "content": [{ "type": "text", "text": "{\"found\":true}" }] });
                return send_reply(&mut stream, "200 OK", &reply.to_string());
            }
            if body.contains("DECLINE-THIS") {
                let reply = json!({ "stop_reason": "refusal", "content": [],
                    "stop_details": { "explanation": "Not this one." },
                    "usage": { "input_tokens": 1000, "output_tokens": 100 } });
                return send_reply(&mut stream, "200 OK", &reply.to_string());
            }
            if request["stream"] == true {
                let events = concat!(
                    "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":500,\"output_tokens\":1}}}\n\n",
                    "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"From Claude\"}}\n\n",
                    "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":30}}\n\n",
                    "data: {\"type\":\"message_stop\"}\n\n",
                );
                return send_reply(&mut stream, "200 OK", events);
            }
            let reply = json!({
                "model": request["model"], "stop_reason": "end_turn",
                "content": [
                    { "type": "web_fetch_tool_result", "content": { "type": "web_fetch_result", "url": "https://help.example.test/a" } },
                    { "type": "text", "text": "{\"found\":true}" }
                ],
                "usage": { "input_tokens": 1000, "output_tokens": 100, "server_tool_use": { "web_search_requests": 1 } },
            });
            send_reply(&mut stream, "200 OK", &reply.to_string());
        });
        std::env::set_var("FREEORBIT_CLAUDE_ADDRESS", address);
        seen
    })
}

fn serial() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    let guard = LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    stand_in().lock().unwrap().clear();
    guard
}

fn sample() -> Arc<dyn Plugin> {
    let toml = format!(
        "id = \"sample\"\nname = \"Sample\"\nversion = \"0.1.0\"\nstory_prefix = \"SM\"\nsummary = \"A sample.\"\n\n\
         [[tool_uses]]\nid = \"{LINE}\"\nkind = \"claude-web\"\nlabel = \"Search with Claude\"\nsends = \"A service name.\"\n"
    );
    Arc::new(Sample::new(&toml))
}

fn open(dir: &Path) -> Core {
    let core = Core::open(dir, vec![sample()], Arc::new(MemorySecrets::default())).unwrap();
    core.install("sample", &[]).unwrap();
    core
}

fn task() -> WebTask {
    WebTask {
        tool_use: LINE.into(),
        system: "Find the help page.".into(),
        data: "service: APPMARK-sample-0001".into(),
        schema: r#"{"type":"object"}"#.into(),
        max_searches: 2,
        max_fetches: 2,
        fetch_domains: vec!["help.example.test".into()],
        max_cost_micros: std::num::NonZeroU64::new(500_000).unwrap(),
    }
}

#[test]
fn a_refused_key_is_not_kept_and_its_words_hold_no_part_of_it() {
    // APP-44.3, APP-44.4, APP-44.14, R-APP-04, R-GM-59: the stand-in echoes the key.
    let _serial = serial();
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    let said = core.connect_claude(REFUSED).unwrap_err().to_string();
    assert!(said.starts_with("Claude refused the key"), "{said}");
    let chars: Vec<char> = REFUSED.chars().collect();
    for run in chars.windows(4) {
        assert!(!said.contains(&run.iter().collect::<String>()), "{said}");
    }
    assert!(!core.claude().unwrap().connected);
    assert!(core
        .context("sample")
        .unwrap()
        .web_task(&task(), &AtomicBool::new(false))
        .is_err());
}

#[test]
fn connect_sends_only_the_test_message_and_keeps_the_key() {
    // APP-44.3: one fixed test message, nothing the user asked.
    let _serial = serial();
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    let state = core.connect_claude(KEY).unwrap();
    assert!(state.connected);
    assert_eq!(state.model, "claude-sonnet-5-5");
    let seen = stand_in().lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].0.contains("Reply with the word OK."));
    assert!(!seen[0].0.contains("tools"));
}

#[test]
fn a_task_follows_its_line_and_its_spend_outlives_the_key() {
    let _serial = serial();
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.set_assistant_on(true).unwrap();
    core.connect_claude(KEY).unwrap();
    let ctx = core.context("sample").unwrap();

    // Ask each time (the default): refused until the user says yes, once.
    assert!(ctx.web_task(&task(), &AtomicBool::new(false)).is_err());
    core.allow_claude_tasks("sample", LINE, 1).unwrap();
    let reply = ctx.web_task(&task(), &AtomicBool::new(false)).unwrap();
    assert_eq!(reply.reply, r#"{"found":true}"#);
    assert_eq!(reply.fetched, ["https://help.example.test/a"]);
    assert_eq!(reply.searches, 1);
    assert!(
        ctx.web_task(&task(), &AtomicBool::new(false)).is_err(),
        "a yes covers one task"
    );

    // Off: refused, and nothing is sent.
    core.set_tool_use("sample", LINE, ToolPermission::Off, None)
        .unwrap();
    let sent = stand_in().lock().unwrap().len();
    assert!(ctx.web_task(&task(), &AtomicBool::new(false)).is_err());
    assert_eq!(stand_in().lock().unwrap().len(), sent);

    // The task went with its data marked, the web tools within its limits.
    let seen = stand_in().lock().unwrap();
    let body: Value = serde_json::from_str(&seen[1].0).unwrap();
    assert!(body["messages"][0]["content"]
        .as_str()
        .unwrap()
        .contains("APPMARK-sample-0001"));
    assert_eq!(
        body["tools"][1]["allowed_domains"],
        json!(["help.example.test"])
    );
    drop(seen);

    // APP-44.6, APP-44.12, APP-44.16: spend by month from the replies outlives
    // the key; a task then says Claude is not connected.
    let before = core.claude().unwrap().spend;
    assert!(!before.is_empty() && before[0].cents > 0);
    let after = core.remove_claude_key().unwrap();
    assert!(!after.connected);
    assert_eq!(after.spend, before);
    core.set_tool_use("sample", LINE, ToolPermission::Allow, None)
        .unwrap();
    let said = ctx
        .web_task(&task(), &AtomicBool::new(false))
        .unwrap_err()
        .error
        .to_string();
    assert!(said.contains("not connected"), "{said}");
}

#[test]
fn claude_answers_in_the_panel_once_connected_and_leaves_with_its_key() {
    // APP-44.7: Claude can be the model in the panel, with no web tools; the chat
    // goes with the plugin's instructions as system text.
    let _serial = serial();
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.set_assistant_on(true).unwrap();
    assert!(
        core.set_plugin_model("sample", "claude").is_err(),
        "not connected yet"
    );
    core.connect_claude(KEY).unwrap();
    assert!(core
        .find_models()
        .unwrap()
        .choices
        .iter()
        .any(|c| c.id == "claude" && c.cloud));
    core.set_plugin_model("sample", "claude").unwrap();

    core.send_chat("sample", "APPCANARY-question-0001 Which page?")
        .unwrap();
    let started = std::time::Instant::now();
    let state = loop {
        let state = core.chat_state("sample").unwrap();
        if !state.replying || started.elapsed().as_secs() > 30 {
            break state;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    assert_eq!(state.lines.last().unwrap().text, "From Claude");
    let seen = stand_in().lock().unwrap();
    let body: Value = serde_json::from_str(&seen.last().unwrap().0).unwrap();
    assert!(body.get("tools").is_none());
    assert_eq!(body["messages"][0]["role"], "user");
    drop(seen);

    // APP-44.9: removing the key takes Claude off the plugin; its data stays.
    core.remove_claude_key().unwrap();
    assert_ne!(
        core.plugin_model("sample").unwrap().as_deref(),
        Some("claude")
    );
    assert!(!core
        .find_models()
        .unwrap()
        .choices
        .iter()
        .any(|c| c.id == "claude"));
}

#[test]
fn a_task_that_fails_after_a_paid_round_reports_its_cost() {
    // SEC-097: the run's cap counts what a failed task already cost.
    let _serial = serial();
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.set_assistant_on(true).unwrap();
    core.connect_claude(KEY).unwrap();
    core.set_tool_use("sample", LINE, ToolPermission::Allow, None)
        .unwrap();
    let mut declined = task();
    declined.data = "DECLINE-THIS".into();
    let failed = core
        .context("sample")
        .unwrap()
        .web_task(&declined, &AtomicBool::new(false))
        .unwrap_err();
    assert!(failed.cost_micros > 0);
    assert!(failed.error.to_string().contains("Not this one."));
}

#[test]
fn a_task_with_no_reply_counts_its_whole_share() {
    // SEC-104: with no usage back, the run counts all that was left of the
    // task's share, so the pages it may have read never pass the cap.
    let _serial = serial();
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.set_assistant_on(true).unwrap();
    core.connect_claude(KEY).unwrap();
    core.set_tool_use("sample", LINE, ToolPermission::Allow, None)
        .unwrap();
    let mut silent = task();
    silent.data = "GARBLE-THIS".into();
    let failed = core
        .context("sample")
        .unwrap()
        .web_task(&silent, &AtomicBool::new(false))
        .unwrap_err();
    assert_eq!(failed.cost_micros, silent.max_cost_micros.get());
}

#[test]
fn a_reply_with_no_usage_counts_its_whole_share_and_stops() {
    // SEC-107: a reply whose cost cannot be read is not free: the run counts
    // all that was left of the task's share, as with no reply, and the task
    // stops rather than use the reply.
    let _serial = serial();
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.set_assistant_on(true).unwrap();
    core.connect_claude(KEY).unwrap();
    core.set_tool_use("sample", LINE, ToolPermission::Allow, None)
        .unwrap();
    let mut unpriced = task();
    unpriced.data = "NO-USAGE-THIS".into();
    let failed = core
        .context("sample")
        .unwrap()
        .web_task(&unpriced, &AtomicBool::new(false))
        .unwrap_err();
    assert_eq!(failed.cost_micros, unpriced.max_cost_micros.get());
    assert!(failed
        .error
        .to_string()
        .contains("did not say what it cost"));
}

#[test]
fn a_stop_ends_a_running_task_at_once_and_counts_its_share() {
    // PERF-044: a job's pause sets the stop; the task running ends within a
    // poll, not after its round, and counts all that was left of its share,
    // as one with no reply does (SEC-104).
    let _serial = serial();
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.set_assistant_on(true).unwrap();
    core.connect_claude(KEY).unwrap();
    core.set_tool_use("sample", LINE, ToolPermission::Allow, None)
        .unwrap();
    let mut held = task();
    held.data = "HOLD-THIS".into();
    let stop = std::sync::atomic::AtomicBool::new(false);
    let ctx = core.context("sample").unwrap();
    let started = std::time::Instant::now();
    let failed = std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(300));
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
        });
        ctx.web_task(&held, &stop).unwrap_err()
    });
    assert!(
        started.elapsed() < std::time::Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(failed.cost_micros, held.max_cost_micros.get());
    assert!(failed
        .error
        .to_string()
        .contains("Stopped before it finished"));
}
