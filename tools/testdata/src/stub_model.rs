//! A stub model for the plugin tests (D16): an Ollama-shaped server on a local
//! port that answers one fixed string to every question and keeps each request.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A stub model that answers `reply` to every question, and keeps each request.
pub fn stub(reply: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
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

/// Wait until `done`, failing the test after 30 seconds.
pub fn wait_for(mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the stub did not answer"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}
