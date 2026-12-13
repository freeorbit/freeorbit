//! The stand-in model for screens (chunk 35f): one Ollama-shaped server on a
//! fixed loopback port, shared by every app a screen review runs. It answers
//! from each plugin's script, matched by what the user's message says, and
//! serves a search and a page reader as a tool server at `/mcp`. It reaches
//! no network, and keeps nothing.
//!
//! `freeorbit-testdata model start` runs it as a user unit, and a scenario
//! that points the assistant at it starts it too. A test binary serves its
//! own on a free port instead (37l), so binaries run side by side keep apart:
//! each serves its own plugins' scripts and its own runner file.

pub mod claude;
mod files;
pub mod mailbox;
mod script;
mod server;
mod slow_imap;

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use serde_json::Value;

pub use claude::{NO_CREDIT_KEY_MARK, REFUSED_KEY_MARK};
pub use files::{catalog, use_test_catalog, CATALOG_FILE, HELD_MODEL, LOCAL_MODEL};
pub use script::{last_user_text, reply, Line, Script, UNSCRIPTED};
pub use server::{read_request, respond, serve, serve_runner};
pub use slow_imap::SLOW_IMAP;

/// The tool's fixed port, which the app and screens reach. A test binary's
/// own stand-in is on `port()` instead.
pub const PORT: u16 = 11435;

/// The stand-in's port in this process: `PORT` for the tool, and for a test
/// binary the free port its own stand-in serves on, started on first use.
pub fn port() -> u16 {
    if is_cli() {
        PORT
    } else {
        own_server().unwrap_or(PORT)
    }
}

/// The stand-in's root address, as Ollama and the cloud service are reached.
pub fn address() -> String {
    format!("http://127.0.0.1:{}", port())
}

/// The stand-in Claude as the app reaches it: the same server, with replies
/// at a person's pace (37h).
pub fn paced_claude() -> String {
    format!("{}/paced", address())
}

/// The stand-in's tool server.
pub fn tools() -> String {
    format!("{}/mcp", address())
}

/// Names a debug app sends to this computer, so a screen shows a model or a
/// tool server on another computer with the stand-in answering.
pub const TEST_HOSTS: &str = "models.lan,tools.lan";
/// The stand-in as Ollama on another computer.
pub fn remote_address() -> String {
    format!("http://models.lan:{}", port())
}

/// The stand-in's tool server on another computer.
pub fn remote_tools() -> String {
    format!("http://tools.lan:{}/mcp", port())
}
/// The stand-in as a cloud service: its OpenAI-shaped chat, any key.
pub const CLOUD_MODEL: &str = "stand-in-cloud";
/// A test key for the stand-in's cloud service. Test data only.
pub const CLOUD_KEY: &str = "dlph-test-cloud-key";
/// The one model the stand-in lists, as Ollama names it.
pub const MODEL: &str = "gemma3:4b";
const UNIT: &str = "freeorbit-agent-model";
/// The update feed's address, served by the stand-in (APP-20).
pub fn update_feed() -> String {
    format!("{}/update/latest.json", address())
}
/// A throwaway minisign public key, whose private half was never kept. The
/// check reads only the feed; a download would fail its signature, as it should.
pub const UPDATE_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXkKUldRTHJjRC83aEkwVm9YNFU2cHpWQzBCV1lSbmZrYXh2L09ORFN5YXFtWVFER1RZbnZFcEZQaE0K";
/// The version the feed offers, newer than any build here.
pub const UPDATE_VERSION: &str = "9.0.0";
/// A file in the data folder holding environment for the app's start. The
/// app-testing script reads it, so a scenario can name a test feed.
pub const TEST_ENV_FILE: &str = "test-env.json";

/// Have the app check the stand-in's update feed: start it, and name the feed
/// and key in the data folder for the app's start.
pub fn use_update_feed(core: &Core) -> Result<(), CoreError> {
    start().map_err(refused)?;
    set_test_env(core.data_dir(), "FREEORBIT_UPDATE_ADDRESS", &update_feed())?;
    set_test_env(core.data_dir(), "FREEORBIT_UPDATE_PUBLIC_KEY", UPDATE_KEY)?;
    use_stand_in(core)
}

/// Add one setting to the data folder's `test-env.json`, keeping the others.
pub fn set_test_env(data_dir: &std::path::Path, key: &str, value: &str) -> Result<(), CoreError> {
    let path = data_dir.join(TEST_ENV_FILE);
    let mut env: serde_json::Map<String, Value> = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    env.insert(key.to_owned(), Value::String(value.to_owned()));
    std::fs::write(&path, Value::Object(env).to_string())?;
    Ok(())
}

/// Copy one way, at most `SLOW_BYTES` each tenth of a second, until either side closes.
fn answering() -> bool {
    let address = SocketAddr::from(([127, 0, 0, 1], PORT));
    TcpStream::connect_timeout(&address, Duration::from_millis(200)).is_ok()
}

/// Which build of this tool is running: its size and time, so a stand-in
/// left running from before a rebuild is told apart.
pub(super) fn build_id() -> String {
    std::env::current_exe()
        .and_then(std::fs::metadata)
        .map(|meta| {
            let at = meta
                .modified()
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |since| since.as_secs());
            format!("{}-{at}", meta.len())
        })
        .unwrap_or_default()
}

/// The build id the running stand-in answers with, if it answers.
fn running_build() -> Option<String> {
    let address = SocketAddr::from(([127, 0, 0, 1], PORT));
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_millis(200)).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    stream
        .write_all(b"GET /stand-in/build HTTP/1.1\r\nConnection: close\r\n\r\n")
        .ok()?;
    let mut text = String::new();
    stream.read_to_string(&mut text).ok()?;
    Some(text.split_once("\r\n\r\n")?.1.to_owned())
}

/// True in the `freeorbit-testdata` tool, false in a test binary.
fn is_cli() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.file_stem().map(|stem| stem == "freeorbit-testdata"))
        .unwrap_or(false)
}

/// A test binary's own stand-in: bound to a free port on first use and
/// served for as long as the tests run. Its port, or why it could not bind.
fn own_server() -> Result<u16, String> {
    static OWN: OnceLock<Result<u16, String>> = OnceLock::new();
    OWN.get_or_init(|| {
        let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|err| err.to_string())?;
        let port = listener.local_addr().map_err(|err| err.to_string())?.port();
        std::thread::spawn(move || server::serve_own(listener));
        Ok(port)
    })
    .clone()
}

/// Start the stand-in: a test binary's own, or the tool's as a user unit,
/// unless this build already answers.
pub fn start() -> Result<(), String> {
    if !is_cli() {
        return own_server().map(|_| ());
    }
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    if answering() {
        if running_build().as_deref() == Some(build_id().as_str()) {
            return Ok(());
        }
        // One from before a rebuild serves the old scripts, so it goes.
        stop()?;
        let started = Instant::now();
        while answering() && started.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    // A second start while the first comes up fails on the unit name; the wait below covers it.
    let _ = Command::new("systemd-run")
        .args(["--user", "--quiet", "--collect", "--unit", UNIT])
        .args(["-p", "MemoryMax=200M", "-p", "RuntimeMaxSec=3600"])
        .arg(exe)
        .args(["model", "serve"])
        .status();
    let started = Instant::now();
    while !answering() {
        if started.elapsed() > Duration::from_secs(5) {
            return Err(format!(
                "The stand-in model did not answer at {}. See journalctl --user -u {UNIT}.",
                address()
            ));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

/// Stop the stand-in's unit, if it runs.
pub fn stop() -> Result<(), String> {
    let _ = Command::new("systemctl")
        .args(["--user", "stop", UNIT])
        .status();
    Ok(())
}

pub(super) fn refused(message: String) -> CoreError {
    PluginError::Other(message).into()
}

/// Point the assistant at the stand-in, and start it.
pub fn point_at(core: &Core) -> Result<(), CoreError> {
    start().map_err(refused)?;
    core.set_assistant_on(true)?;
    core.set_ollama_address(&address())?;
    core.set_default_model(MODEL)?;
    use_stand_in(core)
}

/// Have the app's start bring the stand-in up, from a cached copy too (MOD-113).
pub fn use_stand_in(core: &Core) -> Result<(), CoreError> {
    set_test_env(core.data_dir(), "FREEORBIT_TEST_STAND_IN", "1")
}

/// Send Claude's requests to the stand-in, in this process and at the app's
/// start. Only a debug build reads the address, so a release build refuses
/// here rather than send a test key to Anthropic.
pub fn use_claude(core: &Core) -> Result<(), CoreError> {
    if !cfg!(debug_assertions) {
        return Err(refused("Claude's stand-in needs a debug build.".into()));
    }
    start().map_err(refused)?;
    // Tests in this process get replies at once; the app opened on the state
    // gets them at a person's pace, so a screen catches a run in flight (37h).
    std::env::set_var("FREEORBIT_CLAUDE_ADDRESS", address());
    set_test_env(core.data_dir(), "FREEORBIT_CLAUDE_ADDRESS", &paced_claude())?;
    use_stand_in(core)
}

/// Name the test hosts for the app's start, so it reaches the stand-in by them.
pub fn use_test_hosts(core: &Core) -> Result<(), CoreError> {
    set_test_env(core.data_dir(), "FREEORBIT_TEST_HOSTS", TEST_HOSTS)?;
    use_stand_in(core)
}

/// Connect the stand-in's tool server as well.
pub fn connect_tools(core: &Core) -> Result<(), CoreError> {
    start().map_err(refused)?;
    core.connect_tool_server(&tools())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SCRIPT: &str = r#"
[[answer]]
contains = ["Compare", "Proton"]
reply = "A table."

[[answer]]
contains = ["Compare"]
reply = "Something else."

[[search]]
contains = ["Lumen Ferry"]
text = "https://help.lumen-ferry.test/email"
"#;

    fn chat(text: &str) -> Value {
        json!({ "messages": [
            { "role": "system", "content": "Compare nothing." },
            { "role": "user", "content": text },
        ] })
    }

    #[test]
    fn the_first_line_whose_texts_are_all_in_the_message_answers() {
        let script = Script::parse(SCRIPT).unwrap();
        assert_eq!(reply(&script, &chat("Compare Proton and Tuta")), "A table.");
        assert_eq!(reply(&script, &chat("Compare two")), "Something else.");
        assert_eq!(reply(&script, &chat("Hello")), "Something else.");
        let bare = json!({ "messages": [{ "role": "user", "content": "Hello" }] });
        assert_eq!(reply(&script, &bare), UNSCRIPTED);
    }

    #[test]
    fn a_message_in_parts_is_read_whole() {
        let request = json!({ "messages": [{ "role": "user", "content": [
            { "type": "text", "text": "Compare" }, { "type": "text", "text": "Proton" },
        ] }] });
        assert_eq!(reply(&Script::parse(SCRIPT).unwrap(), &request), "A table.");
    }

    #[test]
    fn a_line_with_no_texts_is_refused() {
        assert!(Script::parse("[[answer]]\ncontains = []\nreply = \"x\"").is_err());
        assert!(Script::parse("[[answer]]\nreply = \"x\"").is_err());
    }

    #[test]
    fn every_plugin_script_reads() {
        Script::all().unwrap();
    }

    #[test]
    fn the_update_feed_offers_a_newer_version_for_linux() {
        let body = respond(
            &Script::default(),
            "GET /update/latest.json HTTP/1.1\r\n\r\n",
        )
        .2;
        let feed: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(feed["version"], UPDATE_VERSION);
        assert!(feed["platforms"]["linux-x86_64"]["url"].is_string());
    }

    #[test]
    fn a_chat_streams_one_chunk_and_the_end() {
        let script = Script::parse(SCRIPT).unwrap();
        let request = format!(
            "POST /v1/chat/completions HTTP/1.1\r\n\r\n{}",
            chat("Compare Proton")
        );
        let (status, kind, body) = respond(&script, &request);
        assert_eq!((status, kind), ("200 OK", "text/event-stream"));
        assert!(body.contains("A table.") && body.ends_with("data: [DONE]\n\n"));
        let tags = respond(&script, "GET /api/tags HTTP/1.1\r\n\r\n").2;
        assert!(tags.contains(MODEL));
    }
}
