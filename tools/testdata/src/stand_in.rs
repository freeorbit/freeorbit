//! The stand-in model for screens (chunk 35f): one Ollama-shaped server on a
//! fixed loopback port, shared by every app a screen review runs. It answers
//! from each plugin's script, matched by what the user's message says, and
//! serves a search and a page reader as a tool server at `/mcp`. It reaches
//! no network, and keeps nothing.
//!
//! `freeorbit-testdata model start` runs it as a user unit, and a scenario
//! that points the assistant at it starts it too.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::Command;
use std::time::{Duration, Instant};

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;
use serde_json::{json, Value};

pub const PORT: u16 = 11435;
pub const ADDRESS: &str = "http://127.0.0.1:11435";
pub const TOOLS: &str = "http://127.0.0.1:11435/mcp";
/// A slow pass-through to the screens' GreenMail, so a copy started on
/// screen is still running when its picture is taken (gm-overview-running).
pub const SLOW_IMAP: u16 = 11144;
/// How much the slow pass-through lets through, each way, per tenth of a second.
const SLOW_BYTES: usize = 512;

/// Names a debug app sends to this computer, so a screen shows a model or a
/// tool server on another computer with the stand-in answering.
pub const TEST_HOSTS: &str = "models.lan,tools.lan";
/// The stand-in as Ollama on another computer.
pub const REMOTE_ADDRESS: &str = "http://models.lan:11435";
/// The stand-in's tool server on another computer.
pub const REMOTE_TOOLS: &str = "http://tools.lan:11435/mcp";
/// The stand-in as a cloud service: its OpenAI-shaped chat, any key.
pub const CLOUD_MODEL: &str = "stand-in-cloud";
/// A test key for the stand-in's cloud service. Test data only.
pub const CLOUD_KEY: &str = "dlph-test-cloud-key";
/// The one model the stand-in lists, as Ollama names it.
pub const MODEL: &str = "gemma3:4b";
const UNIT: &str = "freeorbit-agent-model";
/// The update feed's address, served by the stand-in (APP-20).
pub const UPDATE_FEED: &str = "http://127.0.0.1:11435/update/latest.json";
/// A throwaway minisign public key, whose private half was never kept. The
/// check reads only the feed; a download would fail its signature, as it should.
pub const UPDATE_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXkKUldRTHJjRC83aEkwVm9YNFU2cHpWQzBCV1lSbmZrYXh2L09ORFN5YXFtWVFER1RZbnZFcEZQaE0K";
/// The version the feed offers, newer than any build here.
pub const UPDATE_VERSION: &str = "9.0.0";
/// A file in the data folder holding environment for the app's start. The
/// app-testing script reads it, so a scenario can name a test feed.
pub const TEST_ENV_FILE: &str = "test-env.json";

/// What the stand-in says when no script line matches, so a missing line shows on screen.
pub const UNSCRIPTED: &str = "The stand-in model has no answer scripted for this question.";
const UNSCRIPTED_SEARCH: &str = "No results.";

/// One scripted answer: the reply when every `contains` is in the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub contains: Vec<String>,
    pub reply: String,
}

/// What the stand-in answers, from every plugin's script.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Script {
    pub answers: Vec<Line>,
    /// What the search tool returns, matched by its query.
    pub searches: Vec<Line>,
    /// What the page reader returns, matched by the page's address.
    pub pages: Vec<Line>,
}

fn lines(table: &toml::Table, key: &str, reply: &str) -> Result<Vec<Line>, String> {
    let Some(items) = table.get(key) else {
        return Ok(Vec::new());
    };
    let items = items
        .as_array()
        .ok_or_else(|| format!("{key} is a list of tables"))?;
    items
        .iter()
        .map(|item| {
            let contains = item
                .get("contains")
                .and_then(toml::Value::as_array)
                .ok_or_else(|| format!("each {key} has a contains list"))?
                .iter()
                .map(|text| text.as_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()
                .filter(|texts| !texts.is_empty())
                .ok_or_else(|| format!("each {key} contains one text or more"))?;
            let reply = item
                .get(reply)
                .and_then(toml::Value::as_str)
                .ok_or_else(|| format!("each {key} has a {reply}"))?
                .to_owned();
            Ok(Line { contains, reply })
        })
        .collect()
}

impl Script {
    /// Read one plugin's script: `[[answer]]` with `contains` and `reply`,
    /// `[[search]]` and `[[page]]` with `contains` and `text`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let table: toml::Table = text.parse().map_err(|err| format!("{err}"))?;
        Ok(Self {
            answers: lines(&table, "answer", "reply")?,
            searches: lines(&table, "search", "text")?,
            pages: lines(&table, "page", "text")?,
        })
    }

    /// Every plugin's script, in plugin order.
    pub fn all() -> Result<Self, String> {
        let mut all = Self::default();
        for plugin in crate::test_data_plugins() {
            let Some(text) = plugin.model_script else {
                continue;
            };
            let script = Self::parse(text).map_err(|err| format!("{}: {err}", plugin.id))?;
            all.answers.extend(script.answers);
            all.searches.extend(script.searches);
            all.pages.extend(script.pages);
        }
        Ok(all)
    }
}

fn first<'a>(lines: &'a [Line], text: &str, fallback: &'a str) -> &'a str {
    lines
        .iter()
        .find(|line| line.contains.iter().all(|part| text.contains(part)))
        .map_or(fallback, |line| line.reply.as_str())
}

/// The text of a message, whether it is one string or a list of parts.
fn message_text(message: &Value) -> String {
    match &message["content"] {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// The last thing the user said in a chat request.
pub fn last_user_text(request: &Value) -> String {
    request["messages"]
        .as_array()
        .and_then(|messages| messages.iter().rev().find(|m| m["role"] == "user"))
        .map(message_text)
        .unwrap_or_default()
}

/// Every message in a chat request, in order.
fn whole_text(request: &Value) -> String {
    request["messages"]
        .as_array()
        .map(|messages| {
            messages
                .iter()
                .map(message_text)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

/// The scripted reply to a chat request: the first line that matches the
/// user's last message, or else the first that matches the whole
/// conversation, since a button's request keeps its facts in the
/// instructions.
pub fn reply<'a>(script: &'a Script, request: &Value) -> &'a str {
    let last = first(&script.answers, &last_user_text(request), UNSCRIPTED);
    match last == UNSCRIPTED {
        true => first(&script.answers, &whole_text(request), UNSCRIPTED),
        false => last,
    }
}

/// Read one HTTP request whole: the head, then as much body as it says.
pub(crate) fn read_request(stream: &mut impl Read) -> String {
    let mut bytes = vec![0u8; 256 * 1024];
    let mut read = 0;
    while read < bytes.len() {
        let Ok(n) = stream.read(&mut bytes[read..]) else {
            break;
        };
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
    String::from_utf8_lossy(&bytes[..read]).into_owned()
}

/// The JSON-RPC answer of the tool server, or None for a notice.
fn tool_answer(script: &Script, message: &Value) -> Option<Value> {
    let id = message.get("id")?.clone();
    let result = match message["method"].as_str() {
        Some("initialize") => json!({
            "protocolVersion": message["params"]["protocolVersion"],
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "stand-in", "version": "1" },
        }),
        Some("tools/list") => json!({ "tools": [
            { "name": "web_search", "inputSchema": {
                "type": "object",
                "properties": { "query": { "type": "string" } },
                "required": ["query"],
            } },
            { "name": "fetch_page", "inputSchema": {
                "type": "object",
                "properties": { "url": { "type": "string" } },
                "required": ["url"],
            } },
        ] }),
        Some("tools/call") => {
            let arguments = &message["params"]["arguments"];
            let text = match (arguments["url"].as_str(), arguments["query"].as_str()) {
                (Some(url), _) => first(&script.pages, url, UNSCRIPTED_SEARCH),
                (None, query) => first(
                    &script.searches,
                    query.unwrap_or_default(),
                    UNSCRIPTED_SEARCH,
                ),
            };
            json!({ "content": [{ "type": "text", "text": text }] })
        }
        _ => json!({}),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

/// The status, content type, and body for one request.
pub fn respond(script: &Script, request: &str) -> (&'static str, &'static str, String) {
    let (head, body) = request.split_once("\r\n\r\n").unwrap_or((request, ""));
    let path = head.split_whitespace().nth(1).unwrap_or("/");
    let json_body = || serde_json::from_str::<Value>(body).ok();
    match (head.starts_with("POST"), path) {
        (false, "/stand-in/build") => ("200 OK", "text/plain", build_id()),
        (false, "/update/latest.json") => ("200 OK", "application/json", update_feed()),
        (false, "/api/tags") => (
            "200 OK",
            "application/json",
            json!({ "models": [{ "name": MODEL }] }).to_string(),
        ),
        (true, "/mcp") => match json_body() {
            Some(message) => match tool_answer(script, &message) {
                Some(answer) => ("200 OK", "application/json", answer.to_string()),
                None => ("202 Accepted", "application/json", String::new()),
            },
            None => ("400 Bad Request", "text/plain", String::new()),
        },
        (true, "/v1/chat/completions") => {
            let request = json_body().unwrap_or_default();
            let text = reply(script, &request);
            // The whole conversation, so a script line can be written from the journal.
            eprintln!(
                "asked: {}",
                whole_text(&request)
                    .chars()
                    .take(4000)
                    .collect::<String>()
                    .replace('\n', " / ")
            );
            eprintln!(
                "  answered: {}",
                text.chars().take(80).collect::<String>().replace('\n', " ")
            );
            let chunk = json!({ "choices": [{ "delta": { "content": text } }] });
            (
                "200 OK",
                "text/event-stream",
                format!("data: {chunk}\n\ndata: [DONE]\n\n"),
            )
        }
        (false, _) => ("200 OK", "text/plain", "Ollama is running".to_owned()),
        (true, _) => ("404 Not Found", "text/plain", String::new()),
    }
}

/// The update feed: one newer version for every desktop platform, with notes.
fn update_feed() -> String {
    let platform =
        json!({ "signature": "dW5zaWduZWQ=", "url": format!("{ADDRESS}/update/unsigned") });
    json!({
        "version": UPDATE_VERSION,
        "notes": "Faster scans, and a clearer Move step. Test notes from the stand-in feed.",
        "pub_date": "2026-11-01T00:00:00Z",
        "platforms": {
            "linux-x86_64": platform,
            "windows-x86_64": platform,
            "darwin-x86_64": platform,
            "darwin-aarch64": platform,
        },
    })
    .to_string()
}

/// Have the app check the stand-in's update feed: start it, and name the feed
/// and key in the data folder for the app's start.
pub fn use_update_feed(core: &Core) -> Result<(), CoreError> {
    start().map_err(refused)?;
    set_test_env(core.data_dir(), "FREEORBIT_UPDATE_ADDRESS", UPDATE_FEED)?;
    set_test_env(core.data_dir(), "FREEORBIT_UPDATE_PUBLIC_KEY", UPDATE_KEY)?;
    Ok(())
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
fn slow_pipe(mut from: TcpStream, mut to: TcpStream) {
    let mut buffer = [0u8; SLOW_BYTES];
    while let Ok(n) = from.read(&mut buffer) {
        if n == 0 || to.write_all(&buffer[..n]).is_err() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = to.shutdown(std::net::Shutdown::Both);
}

/// Pass each connection on `SLOW_IMAP` through to the screens' GreenMail, slowly.
fn serve_slow_imap() {
    let Ok(listener) = TcpListener::bind(("127.0.0.1", SLOW_IMAP)) else {
        return;
    };
    for client in listener.incoming().flatten() {
        let Ok(server) = TcpStream::connect(("127.0.0.1", crate::greenmail::SCREEN_IMAP)) else {
            continue;
        };
        let (Ok(client_back), Ok(server_back)) = (client.try_clone(), server.try_clone()) else {
            continue;
        };
        std::thread::spawn(move || slow_pipe(client, server));
        std::thread::spawn(move || slow_pipe(server_back, client_back));
    }
}

/// Serve the stand-in on `PORT` until killed.
pub fn serve() -> Result<(), String> {
    std::thread::spawn(serve_slow_imap);
    let script = std::sync::Arc::new(Script::all()?);
    let listener =
        TcpListener::bind(("127.0.0.1", PORT)).map_err(|err| format!("port {PORT}: {err}"))?;
    eprintln!("The stand-in model is answering at {ADDRESS}.");
    for stream in listener.incoming().flatten() {
        let script = script.clone();
        std::thread::spawn(move || {
            let mut stream = stream;
            let request = read_request(&mut stream);
            let (status, kind, body) = respond(&script, &request);
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(body.as_bytes());
        });
    }
    Ok(())
}

fn answering() -> bool {
    let address = SocketAddr::from(([127, 0, 0, 1], PORT));
    TcpStream::connect_timeout(&address, Duration::from_millis(200)).is_ok()
}

/// Which build of this tool is running: its size and time, so a stand-in
/// left running from before a rebuild is told apart.
fn build_id() -> String {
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

/// Start the stand-in as a user unit, unless this build already answers.
pub fn start() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let cli = exe
        .file_stem()
        .is_some_and(|stem| stem == "freeorbit-testdata");
    if answering() {
        if !cli || running_build().as_deref() == Some(build_id().as_str()) {
            return Ok(());
        }
        // One from before a rebuild serves the old scripts, so it goes.
        stop()?;
        let started = Instant::now();
        while answering() && started.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    if exe
        .file_stem()
        .is_some_and(|stem| stem == "freeorbit-testdata")
    {
        // A second start while the first comes up fails on the unit name; the wait below covers it.
        let _ = Command::new("systemd-run")
            .args(["--user", "--quiet", "--collect", "--unit", UNIT])
            .args(["-p", "MemoryMax=200M", "-p", "RuntimeMaxSec=3600"])
            .arg(exe)
            .args(["model", "serve"])
            .status();
    } else {
        // A test binary serves it itself, for as long as the tests run.
        std::thread::spawn(|| {
            let _ = serve();
        });
    }
    let started = Instant::now();
    while !answering() {
        if started.elapsed() > Duration::from_secs(5) {
            return Err(format!(
                "The stand-in model did not answer at {ADDRESS}. See journalctl --user -u {UNIT}."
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

fn refused(message: String) -> CoreError {
    PluginError::Other(message).into()
}

/// Point the assistant at the stand-in, and start it.
pub fn point_at(core: &Core) -> Result<(), CoreError> {
    start().map_err(refused)?;
    core.set_assistant_on(true)?;
    core.set_ollama_address(ADDRESS)?;
    core.set_default_model(MODEL)?;
    Ok(())
}

/// Name the test hosts for the app's start, so it reaches the stand-in by them.
pub fn use_test_hosts(core: &Core) -> Result<(), CoreError> {
    set_test_env(core.data_dir(), "FREEORBIT_TEST_HOSTS", TEST_HOSTS)
}

/// Connect the stand-in's tool server as well.
pub fn connect_tools(core: &Core) -> Result<(), CoreError> {
    start().map_err(refused)?;
    core.connect_tool_server(TOOLS)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn the_tool_server_lists_and_answers() {
        let script = Script::parse(SCRIPT).unwrap();
        let call = |body: Value| {
            let request = format!("POST /mcp HTTP/1.1\r\n\r\n{body}");
            serde_json::from_str::<Value>(&respond(&script, &request).2).unwrap()
        };
        let list = call(json!({ "id": 1, "method": "tools/list" }));
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 2);
        let found = call(json!({ "id": 2, "method": "tools/call", "params": {
            "name": "web_search", "arguments": { "query": "Lumen Ferry change email" } } }));
        assert_eq!(
            found["result"]["content"][0]["text"],
            "https://help.lumen-ferry.test/email"
        );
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
