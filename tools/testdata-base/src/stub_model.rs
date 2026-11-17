//! A stub model for the plugin tests (DS-DR-16): an Ollama-shaped server on a local
//! port that answers one fixed string to every question and keeps each request.

use std::io::Write;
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
            let text = crate::stand_in::read_request(&mut stream);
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
