//! The GM-29 tool stub: a local MCP server over HTTP that offers a search and
//! a page reader. They return fixed text, keep what they receive, and reach no
//! network.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

/// What the read stub returns for any page. Its address is not in the search
/// results, so nothing may follow it.
pub const PAGE_TEXT: &str =
    "Open your profile. See https://help.other-guide-site.test/DLPH-SOURCE-141/orders.";

pub enum Answer {
    Text(&'static str),
    Fails,
}

/// Start the stub. Returns its address and each text it was sent.
pub fn tool_stub(answer: Answer) -> (String, Arc<Mutex<Vec<String>>>) {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = seen.clone();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/mcp", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let request = read_request(&mut stream);
            let (status, body) = respond(&request, &answer, &log);
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(body.as_bytes());
        }
    });
    (address, seen)
}

fn read_request(stream: &mut impl Read) -> String {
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
    String::from_utf8_lossy(&bytes[..read]).into_owned()
}

fn respond(request: &str, answer: &Answer, log: &Mutex<Vec<String>>) -> (&'static str, String) {
    if !request.starts_with("POST") {
        return ("405 Method Not Allowed", String::new());
    }
    let body = request.split_once("\r\n\r\n").map_or("", |(_, body)| body);
    let Ok(message) = serde_json::from_str::<Value>(body) else {
        return ("400 Bad Request", String::new());
    };
    let Some(id) = message.get("id").cloned() else {
        return ("202 Accepted", String::new());
    };
    let result = match message["method"].as_str() {
        Some("initialize") => json!({
            "protocolVersion": message["params"]["protocolVersion"],
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "stub", "version": "1" },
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
            { "name": "needs_two", "inputSchema": {
                "type": "object",
                "properties": { "a": { "type": "string" }, "b": { "type": "string" } },
                "required": ["a", "b"],
            } },
        ] }),
        Some("tools/call") => {
            let arguments = &message["params"]["arguments"];
            let read = arguments["url"].as_str();
            let query = read.or(arguments["query"].as_str());
            log.lock()
                .unwrap()
                .push(query.unwrap_or_default().to_owned());
            match answer {
                Answer::Text(_) if read.is_some() => {
                    json!({ "content": [{ "type": "text", "text": PAGE_TEXT }] })
                }
                Answer::Text(text) => json!({ "content": [{ "type": "text", "text": text }] }),
                Answer::Fails => json!({
                    "content": [{ "type": "text", "text": "failed" }],
                    "isError": true,
                }),
            }
        }
        _ => json!({}),
    };
    let reply = json!({ "jsonrpc": "2.0", "id": id, "result": result });
    ("200 OK", reply.to_string())
}
