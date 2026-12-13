//! The stand-in's HTTP server: chat, the model list, the tool server, the
//! update feed, and the files its catalog names.

use std::io::{Read, Write};
use std::net::TcpListener;

use serde_json::{json, Value};

use super::files::serve_model_file;
use super::script::{first, reply, whole_text, Script, UNSCRIPTED_SEARCH};
use super::slow_imap::serve_slow_imap;
use super::{address, build_id, MODEL, PORT, UPDATE_VERSION};

pub fn read_request(stream: &mut impl Read) -> String {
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
        (false, "/health") => (
            "200 OK",
            "application/json",
            r#"{"status":"ok"}"#.to_owned(),
        ),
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
        (true, "/v1/messages") => {
            if body.contains(super::claude::HELD_TASK) {
                std::thread::sleep(super::claude::HOLD);
            }
            let (status, answer, _) = super::claude::messages(script, head, body);
            (status, "application/json", answer)
        }
        // The app's address: replies at a person's pace, for the screens (37h).
        (true, "/paced/v1/messages") => {
            let (status, answer, pace) = super::claude::messages(script, head, body);
            std::thread::sleep(pace);
            (status, "application/json", answer)
        }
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

/// The stand-in's release notes, as the changelog's template writes them, long
/// enough that Settings › Updates scrolls them (CH-91).
const UPDATE_NOTES: &str =
    "Test notes from the stand-in feed: faster scans, and a clearer Move step.

### Before you update
- Your checklist is kept. A scan you paused starts again from its last folder.

### New
- **Uplink:** Watch a folder for a new Takeout, and scan it when it lands.
  It keeps watching after the computer sleeps.
- **Downlink:** A reply's due date shows beside the request.
- Solid panels, in Settings under Appearance.

### Changed
- The Move step names each folder before it copies it.
- Check now says when it last checked.

### Fixed
- **Uplink:** A long sender name no longer pushes the row's buttons out of view.
- The window keeps its size after a restart.
- In a narrow window, the catalog's list shows whole.

### Known issues
- A Takeout made in a language other than English is read as having no mail.";

/// The update feed: one newer version for every desktop platform, with notes.
fn update_feed() -> String {
    let platform =
        json!({ "signature": "dW5zaWduZWQ=", "url": format!("{}/update/unsigned", address()) });
    json!({
        "version": UPDATE_VERSION,
        "notes": UPDATE_NOTES,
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

/// Serve the stand-in on `PORT`, with the slow pass-through, until killed.
pub fn serve() -> Result<(), String> {
    std::thread::spawn(serve_slow_imap);
    serve_on(PORT)
}

/// Run as the model runner the stand-in's catalog unpacks: the stand-in's chat
/// on the port llama-server is told to use.
pub fn serve_runner(args: &[String]) -> Result<(), String> {
    let port = args
        .iter()
        .position(|arg| arg == "--port")
        .and_then(|at| args.get(at + 1))
        .and_then(|port| port.parse().ok())
        .ok_or("the runner needs --port")?;
    serve_on(port)
}

fn serve_on(port: u16) -> Result<(), String> {
    let script = std::sync::Arc::new(Script::all()?);
    let listener =
        TcpListener::bind(("127.0.0.1", port)).map_err(|err| format!("port {port}: {err}"))?;
    eprintln!("The stand-in model is answering at {}.", address());
    for stream in listener.incoming().flatten() {
        let script = script.clone();
        std::thread::spawn(move || answer(stream, &script));
    }
    Ok(())
}

/// Serve a test binary's own stand-in on its bound listener (37l). Each
/// request reads the scripts of the plugins registered so far, so a test
/// that registers its plugin after the server started still finds them.
pub(super) fn serve_own(listener: TcpListener) {
    for stream in listener.incoming().flatten() {
        std::thread::spawn(move || {
            let script = Script::all().unwrap_or_default();
            answer(stream, &script);
        });
    }
}

/// Answer one request on its stream, and close it.
fn answer(mut stream: std::net::TcpStream, script: &Script) {
    let request = read_request(&mut stream);
    let path = request.split_whitespace().nth(1).unwrap_or("/").to_owned();
    if request.starts_with("GET") && serve_model_file(&mut stream, &path) {
        return;
    }
    let (status, kind, body) = respond(script, &request);
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}
