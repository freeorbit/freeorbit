//! A plugin's helper (APP-29, APP-30, APP-31), against a stand-in model server
//! and, for a downloaded model, a stand-in runner.
#![cfg(unix)]

use std::fs;
use std::io::Read;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use freeorbit_core::ai::local::catalog::{Catalog, CatalogModel, CatalogRunner, PinnedFile};
use freeorbit_core::ai::types::{ChatState, Speaker};
use freeorbit_core::app::settings;
use freeorbit_core::{storage, Core, CoreError, MemorySecrets};
use freeorbit_plugin_api::Plugin;

mod stand_ins;

use stand_ins::{runner_archive, send_reply, serve_connections, serve_files, sha, Sample};

const INSTRUCTIONS: &str = "You help with the sample journey.";
const CANARY: &str = "DLPH-CANARY-CHAT-1";

fn plugin(id: &str, recommended: Option<&str>) -> Arc<dyn Plugin> {
    let tip = recommended
        .map(|id| format!("[recommended_model]\nid = \"{id}\"\nreason = \"It suits this.\"\n"))
        .unwrap_or_default();
    let toml = format!(
        "id = \"{id}\"\nname = \"Sample {id}\"\nversion = \"0.1.0\"\nstory_prefix = \"SM\"\nsummary = \"A sample.\"\n{tip}"
    );
    Arc::new(Sample::new(&toml).with_instructions(INSTRUCTIONS))
}

/// Requests the stand-in server has received.
type Seen = Arc<Mutex<Vec<String>>>;

/// A server that lists one model and streams the given words for any question.
fn model_server(status: &'static str, words: &'static [&'static str]) -> (String, Seen) {
    let seen: Seen = Arc::default();
    let log = seen.clone();
    let address = serve_connections(move |mut stream| {
        let mut request = vec![0u8; 256 * 1024];
        let mut read = 0;
        while let Ok(n) = stream.read(&mut request[read..]) {
            read += n;
            let text = String::from_utf8_lossy(&request[..read]);
            if n == 0 || body_complete(&text) {
                break;
            }
        }
        let text = String::from_utf8_lossy(&request[..read]).into_owned();
        let is_chat = text.starts_with("POST");
        if is_chat {
            log.lock().unwrap().push(text);
        }
        let mut body = String::new();
        if !is_chat {
            body.push_str(r#"{"models":[{"name":"model-a:1b"},{"name":"model-b:4b"}]}"#);
        } else {
            for word in words {
                let chunk = format!(r#"{{"choices":[{{"delta":{{"content":"{word}"}}}}]}}"#);
                body.push_str(&format!("data: {chunk}\n\n"));
            }
            body.push_str("data: [DONE]\n\n");
        }
        send_reply(&mut stream, status, &body);
    });
    (address, seen)
}

fn body_complete(text: &str) -> bool {
    let Some((head, body)) = text.split_once("\r\n\r\n") else {
        return false;
    };
    let length = head
        .lines()
        .find_map(|line| {
            line.to_lowercase()
                .strip_prefix("content-length:")
                .map(|n| n.trim().to_owned())
        })
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(0);
    body.len() >= length
}

fn open(dir: &Path, plugins: Vec<Arc<dyn Plugin>>) -> Core {
    Core::open(dir, plugins, Arc::new(MemorySecrets::default())).unwrap()
}

/// A Core with the plugin on, the assistant on, and a model at this address.
fn ready(dir: &Path, address: &str) -> Core {
    let core = open(dir, vec![plugin("sample", None), plugin("other", None)]);
    core.install("sample", &[]).unwrap();
    core.install("other", &[]).unwrap();
    core.set_assistant_on(true).unwrap();
    core.set_ollama_address(address).unwrap();
    core.set_default_model("model-a:1b").unwrap();
    core
}

fn settled(core: &Core, plugin_id: &str) -> ChatState {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(30) {
        let state = core.chat_state(plugin_id).unwrap();
        if !state.replying {
            return state;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("the reply did not finish");
}

#[test]
fn a_reply_streams_in_and_the_plugin_instructions_go_first() {
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model_server("200 OK", &["Hello", " there"]);
    let core = ready(dir.path(), &address);

    core.send_chat("sample", "First question").unwrap();
    let state = settled(&core, "sample");
    assert_eq!(state.lines.len(), 2);
    assert_eq!(state.lines[0].speaker, Speaker::You);
    assert_eq!(state.lines[1].speaker, Speaker::Assistant);
    assert_eq!(state.lines[1].text, "Hello there");
    assert_eq!(state.problem, None);

    core.send_chat("sample", "Second question").unwrap();
    settled(&core, "sample");
    let requests = seen.lock().unwrap();
    let body = requests[1].split("\r\n\r\n").nth(1).unwrap();
    let sent: serde_json::Value = serde_json::from_str(body).unwrap();
    let messages = sent["messages"].as_array().unwrap();
    assert_eq!(sent["model"], "model-a:1b");
    assert_eq!(sent["stream"], true);
    assert_eq!(messages[0]["role"], "system");
    assert_eq!(messages[0]["content"], INSTRUCTIONS);
    assert_eq!(messages[1]["content"], "First question");
    assert_eq!(messages[2]["content"], "Hello there");
    assert_eq!(messages[3]["content"], "Second question");
    assert_eq!(messages.len(), 4, "the empty reply on its way is not sent");
}

#[test]
fn a_conversation_belongs_to_its_plugin() {
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model_server("200 OK", &["Hi"]);
    let core = ready(dir.path(), &address);

    core.send_chat("sample", CANARY).unwrap();
    settled(&core, "sample");
    assert!(core.chat_state("other").unwrap().lines.is_empty());

    core.send_chat("other", "Something else").unwrap();
    settled(&core, "other");
    assert!(!seen.lock().unwrap()[1].contains(CANARY));
}

fn contains(folder: &Path, needle: &[u8]) -> bool {
    fs::read_dir(folder).unwrap().flatten().any(|entry| {
        let path = entry.path();
        if path.is_dir() {
            contains(&path, needle)
        } else {
            fs::read(path).is_ok_and(|bytes| bytes.windows(needle.len()).any(|part| part == needle))
        }
    })
}

#[test]
fn a_conversation_is_never_written_to_disk_and_ends_with_the_app() {
    // R-DR-120: after a restart nothing of the conversation is anywhere in the
    // data folder; the app writes no crash reports to scan.
    let dir = tempfile::tempdir().unwrap();
    let (address, _) = model_server("200 OK", &["Hi"]);
    let core = ready(dir.path(), &address);
    core.send_chat("sample", CANARY).unwrap();
    settled(&core, "sample");
    core.back_up("a passphrase", &dir.path().join("backup.age"))
        .unwrap();
    assert!(!contains(dir.path(), CANARY.as_bytes()));
    drop(core);

    let core = open(
        dir.path(),
        vec![plugin("sample", None), plugin("other", None)],
    );
    assert!(core.chat_state("sample").unwrap().lines.is_empty());
}

#[test]
fn deleting_a_plugins_data_ends_its_conversation() {
    let dir = tempfile::tempdir().unwrap();
    let (address, _) = model_server("200 OK", &["Hi"]);
    let core = ready(dir.path(), &address);
    core.send_chat("sample", "Hello").unwrap();
    settled(&core, "sample");

    core.delete_data("sample").unwrap();
    assert!(core.chat_state("sample").unwrap().lines.is_empty());
}

#[test]
fn it_needs_the_assistant_on_a_model_and_a_question() {
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model_server("200 OK", &["Hi"]);
    let core = ready(dir.path(), &address);
    let refused = |result: Result<(), CoreError>| match result {
        Err(CoreError::Refused(text)) => text,
        other => panic!("expected a refusal, got {other:?}"),
    };

    assert!(refused(core.send_chat("sample", "   ")).contains("question"));
    core.set_assistant_on(false).unwrap();
    assert!(refused(core.send_chat("sample", "Hello")).contains("assistant"));
    core.set_assistant_on(true).unwrap();
    core.set_ollama_address("http://127.0.0.1:1").unwrap();
    assert!(refused(core.send_chat("sample", "Hello")).contains("model"));
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn a_server_that_fails_says_so_and_leaves_no_empty_line() {
    // R-DR-121: a failed answer says so, and leaves nothing from it.
    let dir = tempfile::tempdir().unwrap();
    let (address, _) = model_server("500 Oops", &[]);
    let core = ready(dir.path(), &address);

    core.send_chat("sample", "Hello").unwrap();
    let state = settled(&core, "sample");
    assert_eq!(state.lines.len(), 1, "the question stays");
    assert!(state.problem.unwrap().contains("did not answer"));
}

#[test]
fn an_answer_still_coming_when_the_assistant_is_turned_off_shows_nowhere() {
    // R-DR-122, APP-12: turning the assistant off drops a pending answer; one
    // that arrives later is not added when it is turned on again.
    let dir = tempfile::tempdir().unwrap();
    let asked = Arc::new(Mutex::new(false));
    let (release, held) = std::sync::mpsc::channel::<()>();
    let held = Mutex::new(held);
    let flag = asked.clone();
    let address = serve_connections(move |mut stream| {
        let mut request = vec![0u8; 64 * 1024];
        let read = stream.read(&mut request).unwrap_or(0);
        let text = String::from_utf8_lossy(&request[..read]).into_owned();
        if !text.starts_with("POST") {
            let models = r#"{"models":[{"name":"model-a:1b"}]}"#;
            return send_reply(&mut stream, "200 OK", models);
        }
        *flag.lock().unwrap() = true;
        let _ = held.lock().unwrap().recv_timeout(Duration::from_secs(10));
        let chunk = r#"{"choices":[{"delta":{"content":"Late words"}}]}"#;
        send_reply(
            &mut stream,
            "200 OK",
            &format!("data: {chunk}\n\ndata: [DONE]\n\n"),
        );
    });
    let core = ready(dir.path(), &address);
    core.send_chat("sample", "Hello").unwrap();
    let started = Instant::now();
    while !*asked.lock().unwrap() {
        assert!(started.elapsed() < Duration::from_secs(10), "never asked");
        std::thread::sleep(Duration::from_millis(20));
    }

    core.set_assistant_on(false).unwrap();
    let off = core.chat_state("sample").unwrap();
    assert!(!off.replying);
    assert_eq!(off.lines.len(), 1, "the pending answer's line is gone");
    release.send(()).unwrap();
    std::thread::sleep(Duration::from_millis(300));

    core.set_assistant_on(true).unwrap();
    let on = core.chat_state("sample").unwrap();
    assert_eq!(on.lines.len(), 1, "the late answer shows nowhere");
    assert!(on
        .lines
        .iter()
        .all(|line| !line.text.contains("Late words")));
    assert_eq!(on.problem, None);
}

#[test]
fn switching_a_model_applies_to_that_plugin_and_keeps_the_conversation() {
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model_server("200 OK", &["Hi"]);
    let core = ready(dir.path(), &address);
    core.send_chat("sample", "Hello").unwrap();
    settled(&core, "sample");

    core.set_plugin_model("sample", "model-b:4b").unwrap();
    assert_eq!(
        core.plugin_model("sample").unwrap().as_deref(),
        Some("model-b:4b")
    );
    assert_eq!(
        core.plugin_model("other").unwrap().as_deref(),
        Some("model-a:1b")
    );
    assert_eq!(core.chat_state("sample").unwrap().lines.len(), 2);

    core.send_chat("sample", "Again").unwrap();
    settled(&core, "sample");
    assert!(seen.lock().unwrap()[1].contains("model-b:4b"));
}

#[test]
fn the_panel_shows_the_instructions_and_says_where_text_goes() {
    let dir = tempfile::tempdir().unwrap();
    let (address, _) = model_server("200 OK", &["Hi"]);
    let core = ready(dir.path(), &address);

    let panel = core.assistant_panel("sample").unwrap();
    assert_eq!(panel.instructions.as_deref(), Some(INSTRUCTIONS));
    assert_eq!(panel.choices.len(), 2);
    assert_eq!(panel.model.as_deref(), Some("model-a:1b"));
    assert!(panel.on_this_computer);
    assert_eq!(panel.server, None);

    // A computer on the home network (RFC 8375) that is not there: the
    // panel asks it for models, and a LAN address waited ~3 s for no answer.
    core.set_ollama_address("http://models.home.arpa:11434")
        .unwrap();
    let panel = core.assistant_panel("sample").unwrap();
    assert!(!panel.on_this_computer);
    assert_eq!(panel.server.as_deref(), Some("models.home.arpa"));
    assert!(
        !panel.encrypted,
        "the panel says when text is not encrypted"
    );
}

#[test]
fn a_reply_past_the_limit_stops_early_and_keeps_what_came() {
    let dir = tempfile::tempdir().unwrap();
    let word: &'static str = "x".repeat(64 * 1024).leak();
    let words: &'static [&'static str] = vec![word; 8].leak();
    let (address, _) = model_server("200 OK", words);
    let core = ready(dir.path(), &address);

    core.send_chat("sample", "Hello").unwrap();
    let state = settled(&core, "sample");
    assert_eq!(state.lines[1].text.len(), 4 * 64 * 1024);
    assert_eq!(state.problem.as_deref(), Some("The reply stopped early."));
}

#[test]
fn a_stored_address_is_checked_before_anything_is_sent() {
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model_server("200 OK", &["Hi"]);
    let core = ready(dir.path(), &address);
    let db = rusqlite::Connection::open(storage::paths::app_db_path(dir.path())).unwrap();
    db.execute(
        "UPDATE settings SET value = 'http://example.test:11434' WHERE key = ?1",
        [settings::OLLAMA_ADDRESS],
    )
    .unwrap();

    let refused = core.send_chat("sample", "Hello").unwrap_err();
    assert!(matches!(refused, CoreError::Refused(_)));
    assert!(seen.lock().unwrap().is_empty());
    assert!(core.chat_state("sample").unwrap().lines.is_empty());
}

#[test]
fn a_plugin_that_is_off_has_no_helper() {
    let dir = tempfile::tempdir().unwrap();
    let (address, _) = model_server("200 OK", &["Hi"]);
    let core = ready(dir.path(), &address);
    core.set_enabled("sample", false).unwrap();

    assert!(core.chat_state("sample").is_err());
    assert!(core.set_plugin_model("sample", "model-a:1b").is_err());
    assert!(core.dismiss_model_tip("sample").is_err());
}

/// A runner that answers /health and streams one reply.
const RUNNER: &str = r#"#!/bin/sh
while [ "$1" != "--port" ]; do shift; done
exec python3 -c '
import http.server,os,sys
class H(http.server.BaseHTTPRequestHandler):
    def reply(self,body):
        self.send_response(200);self.send_header("Content-Length",str(len(body)));self.end_headers();self.wfile.write(body)
    def do_GET(self):
        self.reply(b"")
    def do_POST(self):
        self.rfile.read(int(self.headers["Content-Length"]))
        if self.headers.get("Authorization") != "Bearer " + os.environ["LLAMA_API_KEY"]:
            self.send_response(401);self.send_header("Content-Length","0");self.end_headers();return
        self.reply(b"data: {\"choices\":[{\"delta\":{\"content\":\"From the runner\"}}]}\n\ndata: [DONE]\n\n")
    def log_message(self,*a):pass
http.server.HTTPServer(("127.0.0.1",int(sys.argv[1])),H).serve_forever()
' "$2"
"#;

fn catalog(address: &str, runner: &[u8], model: &[u8]) -> Catalog {
    Catalog {
        runner: Some(CatalogRunner {
            build: "test-build".into(),
            file: PinnedFile {
                url: format!("{address}/runner.tar.gz"),
                bytes: runner.len() as u64,
                sha256: sha(runner),
            },
        }),
        models: vec![CatalogModel {
            id: "listed".into(),
            label: "Listed model".into(),
            memory_label: "about 1 GB".into(),
            recommended: true,
            file_name: "listed.gguf".into(),
            file: PinnedFile {
                url: format!("{address}/model.gguf"),
                bytes: model.len() as u64,
                sha256: sha(model),
            },
        }],
    }
}

fn with_catalog(dir: &Path, plugins: Vec<Arc<dyn Plugin>>) -> Core {
    let (runner, model) = (runner_archive(RUNNER), b"a tiny model".to_vec());
    let address = serve_files(runner.clone(), model.clone()).address;
    let core = open(dir, plugins);
    core.use_catalog(catalog(&address, &runner, &model))
        .unwrap();
    core.install("sample", &[]).unwrap();
    core.set_assistant_on(true).unwrap();
    core.set_ollama_address("http://127.0.0.1:1").unwrap();
    core
}

fn download(core: &Core) {
    core.start_model_download("listed").unwrap();
    let started = Instant::now();
    while core.model_status().unwrap().download.is_some() {
        assert!(started.elapsed() < Duration::from_secs(30));
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_downloaded_model_starts_on_the_first_question_and_stops_when_idle() {
    let dir = tempfile::tempdir().unwrap();
    let core = with_catalog(dir.path(), vec![plugin("sample", None)]);
    download(&core);
    assert!(
        !core.model_runner_running(),
        "the check leaves nothing running"
    );

    core.send_chat("sample", "Hello").unwrap();
    let state = settled(&core, "sample");
    assert_eq!(state.lines[1].text, "From the runner");
    assert!(core.model_runner_running());

    core.tick(Instant::now() + Duration::from_secs(9 * 60));
    assert!(
        core.model_runner_running(),
        "nine idle minutes is not enough"
    );

    core.tick(Instant::now() + Duration::from_secs(11 * 60));
    assert!(!core.model_runner_running());
    assert_eq!(
        core.chat_state("sample").unwrap().lines.len(),
        2,
        "the chat stays"
    );

    core.send_chat("sample", "Again").unwrap();
    assert_eq!(settled(&core, "sample").lines[3].text, "From the runner");
    assert!(core.model_runner_running());
    core.stop_model_runner();
    assert!(!core.model_runner_running());
}

#[test]
fn a_listed_model_with_no_runner_refuses_and_never_reaches_ollama() {
    let dir = tempfile::tempdir().unwrap();
    let core = with_catalog(dir.path(), vec![plugin("sample", None)]);
    download(&core);
    let (address, seen) = model_server("200 OK", &["Hi"]);
    core.set_ollama_address(&address).unwrap();
    core.set_plugin_model("sample", "listed").unwrap();
    fs::remove_dir_all(dir.path().join("models").join("runner")).unwrap();

    let refused = core.send_chat("sample", "Hello").unwrap_err();
    assert!(matches!(refused, CoreError::Refused(_)));
    assert!(seen.lock().unwrap().is_empty());
    assert!(core.assistant_panel("sample").unwrap().on_this_computer);
}

#[test]
fn a_plugin_recommends_only_a_listed_model_and_the_card_can_be_dismissed() {
    let dir = tempfile::tempdir().unwrap();
    let plugins = vec![
        plugin("sample", Some("listed")),
        plugin("other", Some("not-on-the-list")),
    ];
    let core = with_catalog(dir.path(), plugins);
    core.install("other", &[]).unwrap();

    let tip = core.assistant_panel("sample").unwrap().tip.unwrap();
    assert_eq!(tip.model.id, "listed");
    assert_eq!(tip.reason, "It suits this.");
    assert!(core.assistant_panel("other").unwrap().tip.is_none());

    core.dismiss_model_tip("sample").unwrap();
    assert!(core.assistant_panel("sample").unwrap().tip.is_none());
}

#[test]
fn the_card_goes_once_the_model_is_downloaded() {
    let dir = tempfile::tempdir().unwrap();
    let core = with_catalog(dir.path(), vec![plugin("sample", Some("listed"))]);
    assert!(core.assistant_panel("sample").unwrap().tip.is_some());
    download(&core);
    let panel = core.assistant_panel("sample").unwrap();
    assert!(panel.tip.is_none());
    assert!(panel.on_this_computer, "a downloaded model runs here");
}

#[test]
fn the_card_goes_once_a_model_from_ollama_is_picked() {
    let dir = tempfile::tempdir().unwrap();
    let core = with_catalog(dir.path(), vec![plugin("sample", Some("listed"))]);
    assert!(core.assistant_panel("sample").unwrap().tip.is_some());
    let (address, _seen) = model_server("200 OK", &[]);
    core.set_ollama_address(&address).unwrap();
    core.set_plugin_model("sample", "model-a:1b").unwrap();
    assert!(core.assistant_panel("sample").unwrap().tip.is_none());
}

#[test]
fn removing_a_model_clears_a_plugins_choice_of_it() {
    let dir = tempfile::tempdir().unwrap();
    let core = with_catalog(dir.path(), vec![plugin("sample", None)]);
    download(&core);
    core.set_plugin_model("sample", "listed").unwrap();
    core.send_chat("sample", "Hello").unwrap();
    settled(&core, "sample");
    assert!(core.model_runner_running());

    core.remove_model("listed").unwrap();
    assert!(
        !core.model_runner_running(),
        "the runner cannot hold a removed file"
    );
    assert_eq!(core.plugin_model("sample").unwrap(), None);
}

const CLOUD_KEY: &str = "DLPH-CANARY-KEY-1";
const CLOUD_MODEL: &str = "cloud:big-model";

/// A Core with a local model, and a cloud service connected beside it.
fn with_cloud(dir: &Path, local: &str, cloud: &str) -> Core {
    let core = ready(dir, local);
    core.connect_cloud(cloud, "big-model", CLOUD_KEY).unwrap();
    core
}

#[test]
fn connecting_a_cloud_service_changes_no_model_and_sends_no_question() {
    // APP-14.1: cloud is never picked for the user.
    let dir = tempfile::tempdir().unwrap();
    let (local, _) = model_server("200 OK", &["Local"]);
    let (cloud, seen) = model_server("200 OK", &["Cloud"]);
    let core = with_cloud(dir.path(), &local, &cloud);

    let found = core.find_models().unwrap();
    assert!(found.choices.iter().any(|c| c.id == CLOUD_MODEL && c.cloud));
    assert!(found.choices.iter().any(|c| c.id == "model-a:1b"));
    assert_eq!(
        core.plugin_model("sample").unwrap().as_deref(),
        Some("model-a:1b")
    );
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1, "only the fixed test message");
    assert!(seen[0].contains("Reply with the word OK."));
}

#[test]
fn a_cloud_model_needs_the_confirmation_for_its_address() {
    // APP-14.1
    let dir = tempfile::tempdir().unwrap();
    let (local, _) = model_server("200 OK", &["Local"]);
    let (cloud, _) = model_server("200 OK", &["Cloud"]);
    let (other, _) = model_server("200 OK", &["Other"]);
    let core = with_cloud(dir.path(), &local, &cloud);

    assert!(core.set_default_model(CLOUD_MODEL).is_err());
    assert!(core.set_plugin_model("sample", CLOUD_MODEL).is_err());
    core.confirm_cloud().unwrap();
    core.set_plugin_model("sample", CLOUD_MODEL).unwrap();

    core.connect_cloud(&other, "big-model", CLOUD_KEY).unwrap();
    assert!(!core.cloud_service().unwrap().confirmed);
    assert_eq!(
        core.plugin_model("sample").unwrap().as_deref(),
        Some("model-a:1b"),
        "a model at the old address stops being chosen",
    );
    assert!(core.set_plugin_model("sample", CLOUD_MODEL).is_err());
}

#[test]
fn one_plugin_can_stay_local_while_another_uses_the_cloud() {
    let dir = tempfile::tempdir().unwrap();
    let (local, local_seen) = model_server("200 OK", &["Local"]);
    let (cloud, cloud_seen) = model_server("200 OK", &["Cloud"]);
    let core = with_cloud(dir.path(), &local, &cloud);
    core.confirm_cloud().unwrap();
    core.set_plugin_model("other", CLOUD_MODEL).unwrap();

    core.send_chat("sample", "For the local model").unwrap();
    core.send_chat("other", "For the cloud model").unwrap();
    settled(&core, "sample");
    settled(&core, "other");

    let (local_seen, cloud_seen) = (local_seen.lock().unwrap(), cloud_seen.lock().unwrap());
    assert!(local_seen[0].contains("For the local model"));
    assert!(!local_seen[0].contains(CLOUD_KEY));
    assert!(cloud_seen[1].contains("For the cloud model"));
    assert!(cloud_seen[1].contains("\"model\":\"big-model\""));
    assert!(cloud_seen[1]
        .to_lowercase()
        .contains(&format!("bearer {}", CLOUD_KEY.to_lowercase())));
    let panel = core.assistant_panel("other").unwrap();
    assert!(panel.cloud && !panel.on_this_computer);
}

#[test]
fn a_chat_moved_to_the_cloud_starts_fresh() {
    let dir = tempfile::tempdir().unwrap();
    let (local, _) = model_server("200 OK", &["Local"]);
    let (cloud, seen) = model_server("200 OK", &["Cloud"]);
    let core = with_cloud(dir.path(), &local, &cloud);
    core.send_chat("sample", CANARY).unwrap();
    settled(&core, "sample");

    core.confirm_cloud().unwrap();
    core.set_plugin_model("sample", CLOUD_MODEL).unwrap();
    assert_eq!(core.chat_state("sample").unwrap().fresh_from, Some(2));
    core.send_chat("sample", "A new question").unwrap();
    let state = settled(&core, "sample");

    assert_eq!(state.lines.len(), 4, "earlier lines stay on screen");
    let requests = seen.lock().unwrap();
    assert!(requests[1].contains("A new question"));
    assert!(!requests[1].contains(CANARY));

    drop(requests);
    core.send_chat("sample", "A follow-up").unwrap();
    settled(&core, "sample");
    assert!(
        seen.lock().unwrap()[1].contains("A new question"),
        "the same address keeps its own chat"
    );
}

#[test]
fn a_move_back_to_a_cloud_service_keeps_local_lines_from_it() {
    let dir = tempfile::tempdir().unwrap();
    let (local, _) = model_server("200 OK", &["Local"]);
    let (first, seen) = model_server("200 OK", &["First"]);
    let (second, _) = model_server("200 OK", &["Second"]);
    let core = with_cloud(dir.path(), &local, &first);
    core.send_chat("sample", CANARY).unwrap();
    settled(&core, "sample");
    core.confirm_cloud().unwrap();
    core.set_plugin_model("sample", CLOUD_MODEL).unwrap();
    core.send_chat("sample", "To the first service").unwrap();
    settled(&core, "sample");

    core.connect_cloud(&second, "other-model", CLOUD_KEY)
        .unwrap();
    core.confirm_cloud().unwrap();
    core.set_plugin_model("sample", "cloud:other-model")
        .unwrap();
    core.chat_state("sample").unwrap();
    core.connect_cloud(&first, "big-model", CLOUD_KEY).unwrap();
    core.chat_state("sample").unwrap();
    core.set_plugin_model("sample", CLOUD_MODEL).unwrap();
    core.send_chat("sample", "Back to the first").unwrap();
    settled(&core, "sample");

    let requests = seen.lock().unwrap();
    assert!(!requests.last().unwrap().contains(CANARY));
}

#[test]
fn a_question_past_the_limit_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (address, seen) = model_server("200 OK", &["Local"]);
    let core = ready(dir.path(), &address);
    let long = "a".repeat(8_001);
    assert!(core.send_chat("sample", &long).is_err());
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn a_restored_address_never_gets_the_key() {
    let dir = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let backup = files.path().join("backup.age");
    let secrets = Arc::new(MemorySecrets::default());
    let (first, seen) = model_server("200 OK", &["First"]);
    let (second, _) = model_server("200 OK", &["Second"]);
    let open = || Core::open(dir.path(), vec![plugin("sample", None)], secrets.clone()).unwrap();
    let core = open();
    core.set_assistant_on(true).unwrap();
    core.install("sample", &[]).unwrap();
    core.connect_cloud(&first, "big-model", CLOUD_KEY).unwrap();
    core.confirm_cloud().unwrap();
    core.set_plugin_model("sample", CLOUD_MODEL).unwrap();
    core.back_up("a long test passphrase", &backup).unwrap();
    core.connect_cloud(&second, "big-model", CLOUD_KEY).unwrap();
    let asked = seen.lock().unwrap().len();

    core.stage_restore(&backup, "a long test passphrase")
        .unwrap();
    drop(core);
    freeorbit_core::data_folder::location::locate(dir.path()).unwrap();
    let core = open();

    let service = core.cloud_service().unwrap();
    assert_eq!(
        service.address.as_deref(),
        Some(first.trim_end_matches('/'))
    );
    assert!(!service.connected, "the key was saved for another address");
    assert!(core.send_chat("sample", CANARY).is_err());
    assert!(core.check_cloud().is_err());
    assert_eq!(seen.lock().unwrap().len(), asked, "nothing reached it");
}

#[test]
fn a_key_is_never_sent_over_http_on_the_network() {
    let dir = tempfile::tempdir().unwrap();
    let (local, _) = model_server("200 OK", &["Local"]);
    let core = ready(dir.path(), &local);

    let refused = core.connect_cloud("http://192.168.1.20:8080", "big-model", CLOUD_KEY);
    assert!(matches!(refused, Err(CoreError::Refused(text)) if text.contains("https")));
}

#[test]
fn a_cloud_chat_names_the_app_and_keeps_one_session() {
    let dir = tempfile::tempdir().unwrap();
    let (local, _) = model_server("200 OK", &["Local"]);
    let (cloud, seen) = model_server("200 OK", &["Cloud"]);
    let core = with_cloud(dir.path(), &local, &cloud);
    core.confirm_cloud().unwrap();
    core.set_plugin_model("sample", CLOUD_MODEL).unwrap();

    core.send_chat("sample", "One").unwrap();
    settled(&core, "sample");
    core.send_chat("sample", "Two").unwrap();
    settled(&core, "sample");

    let seen = seen.lock().unwrap();
    let session = |text: &str| {
        let line = text
            .lines()
            .find(|line| line.to_lowercase().starts_with("x-opencode-session"));
        line.unwrap().to_owned()
    };
    assert_eq!(session(&seen[1]), session(&seen[2]));
    assert!(seen[1].to_lowercase().contains("user-agent: freeorbit/"));
}

/// A service that refuses every message, in its own words.
fn refusing_service(words: &'static str) -> String {
    serve_connections(move |mut stream| {
        let mut request = [0u8; 8192];
        let _ = stream.read(&mut request);
        send_reply(&mut stream, "400 Bad Request", words);
    })
}

#[test]
fn connect_shows_what_the_service_said_without_the_key() {
    // APP-14.7, R-APP-04
    let dir = tempfile::tempdir().unwrap();
    let (local, _) = model_server("200 OK", &["Local"]);
    let core = ready(dir.path(), &local);
    let cloud =
        refusing_service(r#"{"error":{"message":"No model big-model for DLPH-CANARY-KEY-1"}}"#);

    let refused = core.connect_cloud(&cloud, "big-model", CLOUD_KEY);

    let Err(CoreError::Refused(text)) = refused else {
        panic!("expected a refusal");
    };
    assert!(text.contains("No model big-model"));
    assert!(!text.contains(CLOUD_KEY));
    assert!(!core.cloud_service().unwrap().connected);
}

#[test]
fn a_refused_key_is_not_saved() {
    let dir = tempfile::tempdir().unwrap();
    let (local, _) = model_server("200 OK", &["Local"]);
    let (cloud, _) = model_server("401 Unauthorized", &[]);
    let core = ready(dir.path(), &local);

    assert!(core.connect_cloud(&cloud, "big-model", CLOUD_KEY).is_err());
    assert!(!core.cloud_service().unwrap().connected);
}

#[test]
fn the_key_is_kept_out_of_the_data_folder() {
    // APP-14.5, R-APP-02
    let dir = tempfile::tempdir().unwrap();
    let (local, _) = model_server("200 OK", &["Local"]);
    let (cloud, _) = model_server("200 OK", &["Cloud"]);
    let core = with_cloud(dir.path(), &local, &cloud);
    // Never shown again: nothing the screen reads holds it.
    let shown = format!(
        "{:?}{:?}",
        core.cloud_service().unwrap(),
        core.find_models().unwrap()
    );
    assert!(!shown.contains(CLOUD_KEY));
    assert!(
        core.cloud_service().unwrap().connected,
        "it is kept, in the keychain"
    );
    drop(core);

    for entry in walkdir(dir.path()) {
        let bytes = fs::read(&entry).unwrap();
        assert!(
            !String::from_utf8_lossy(&bytes).contains(CLOUD_KEY),
            "{entry:?}"
        );
    }
}

/// Every file under a folder.
fn walkdir(dir: &Path) -> Vec<std::path::PathBuf> {
    fs::read_dir(dir)
        .unwrap()
        .flatten()
        .flat_map(|entry| match entry.path().is_dir() {
            true => walkdir(&entry.path()),
            false => vec![entry.path()],
        })
        .collect()
}

#[test]
fn removing_the_key_goes_back_to_a_local_model() {
    // APP-14.5: I can remove the key.
    let dir = tempfile::tempdir().unwrap();
    let (local, _) = model_server("200 OK", &["Local"]);
    let (cloud, _) = model_server("200 OK", &["Cloud"]);
    let core = with_cloud(dir.path(), &local, &cloud);
    core.confirm_cloud().unwrap();
    core.set_default_model(CLOUD_MODEL).unwrap();
    core.set_plugin_model("other", CLOUD_MODEL).unwrap();

    let service = core.remove_cloud_key().unwrap();

    assert!(!service.connected);
    assert_eq!(service.model.as_deref(), Some("big-model"));
    assert_eq!(
        core.plugin_model("other").unwrap().as_deref(),
        Some("model-a:1b")
    );
    assert!(core.find_models().unwrap().choices.iter().all(|c| !c.cloud));
}
