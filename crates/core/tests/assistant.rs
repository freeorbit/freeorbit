//! The assistant setting and the link to Ollama (APP-12, APP-17), against a
//! small stand-in server on a local port.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use dealphabet_core::{Core, CoreError, MemorySecrets};

fn open(dir: &std::path::Path) -> Core {
    Core::open(dir, Vec::new(), Arc::new(MemorySecrets::default())).unwrap()
}

/// Answer every request with this status line and body. Returns the address
/// and a count of the requests it has served.
fn stand_in(status: &'static str, body: String) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let served = Arc::new(AtomicUsize::new(0));
    let count = served.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut request = [0u8; 1024];
            let _ = stream.read(&mut request);
            count.fetch_add(1, Ordering::SeqCst);
            let reply = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (address, served)
}

fn models_reply() -> String {
    r#"{"models":[{"name":"model-a:1b"},{"name":"model-b:4b"}]}"#.to_owned()
}

fn refused(result: Result<dealphabet_core::AppState, CoreError>) -> String {
    match result {
        Err(CoreError::Refused(text)) => text,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn the_assistant_is_off_and_local_until_changed() {
    let dir = tempfile::tempdir().unwrap();
    let settings = open(dir.path()).assistant_settings().unwrap();
    assert!(!settings.on);
    assert!(settings.on_this_computer);
    assert_eq!(settings.address, "http://127.0.0.1:11434");
    assert_eq!(settings.default_model, None);
}

#[test]
fn with_the_assistant_off_no_runner_is_looked_for() {
    let dir = tempfile::tempdir().unwrap();
    let (address, served) = stand_in("200 OK", models_reply());
    let core = open(dir.path());
    core.set_ollama_address(&address).unwrap();

    assert!(!core.find_models().unwrap().ollama_answering);
    assert_eq!(served.load(Ordering::SeqCst), 0);

    core.set_assistant_on(true).unwrap();
    assert!(core.find_models().unwrap().ollama_answering);
    assert_eq!(served.load(Ordering::SeqCst), 1);
}

#[test]
fn the_models_come_from_the_server_and_the_choice_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let (address, _) = stand_in("200 OK", models_reply());
    let core = open(dir.path());
    core.set_ollama_address(&address).unwrap();
    assert!(!core.set_assistant_on(true).unwrap().assistant_ready);

    let names: Vec<String> = core
        .find_models()
        .unwrap()
        .choices
        .into_iter()
        .map(|choice| choice.id)
        .collect();
    assert_eq!(names, ["model-a:1b", "model-b:4b"]);
    assert!(
        core.set_default_model("model-b:4b")
            .unwrap()
            .assistant_ready
    );
    drop(core);

    let core = open(dir.path());
    assert_eq!(
        core.assistant_settings().unwrap().default_model.as_deref(),
        Some("model-b:4b")
    );
    assert!(core.app_state().unwrap().assistant_ready);
    assert!(!core.set_assistant_on(false).unwrap().assistant_ready);
    assert_eq!(
        core.assistant_settings().unwrap().default_model.as_deref(),
        Some("model-b:4b"),
        "turning it off keeps the choice",
    );
}

#[test]
fn a_new_address_clears_the_model_and_the_same_one_does_not() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.set_ollama_address("http://192.168.1.20:11434/")
        .unwrap();
    core.set_default_model("model-a:1b").unwrap();

    core.set_ollama_address("http://192.168.1.20:11434")
        .unwrap();
    assert!(core.assistant_settings().unwrap().default_model.is_some());

    core.set_ollama_address("http://192.168.1.21:11434")
        .unwrap();
    assert_eq!(core.assistant_settings().unwrap().default_model, None);
}

#[test]
fn a_server_that_does_not_answer_properly_finds_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.set_assistant_on(true).unwrap();

    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = closed.local_addr().unwrap().port();
    drop(closed);
    core.set_ollama_address(&format!("http://127.0.0.1:{port}"))
        .unwrap();
    assert!(!core.find_models().unwrap().ollama_answering);

    for (status, body) in [
        ("500 Oops", String::new()),
        ("200 OK", "not a model list".to_owned()),
        ("200 OK", "x".repeat(2 * 1024 * 1024)),
    ] {
        let (address, _) = stand_in(status, body);
        core.set_ollama_address(&address).unwrap();
        assert!(!core.find_models().unwrap().ollama_answering);
    }
}

#[test]
fn a_redirect_is_not_followed() {
    let dir = tempfile::tempdir().unwrap();
    let (target, served) = stand_in("200 OK", models_reply());
    let body = String::new();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let location = target.clone();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0u8; 1024];
        let _ = stream.read(&mut request);
        let reply = format!(
            "HTTP/1.1 302 Found\r\nLocation: {location}/api/tags\r\nContent-Length: 0\r\n\r\n{body}"
        );
        let _ = stream.write_all(reply.as_bytes());
    });

    let core = open(dir.path());
    core.set_assistant_on(true).unwrap();
    core.set_ollama_address(&address).unwrap();
    assert!(!core.find_models().unwrap().ollama_answering);
    assert_eq!(served.load(Ordering::SeqCst), 0);
}

#[test]
fn plain_http_is_only_for_this_computer_and_the_users_network() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    for good in [
        "http://127.0.0.1:11434",
        "http://localhost:11434",
        "http://[::1]:11434",
        "http://192.168.1.20:11434",
        "http://10.0.0.5:11434",
        "http://172.16.0.9:11434",
        "http://[fd00::1]:11434",
        "http://gpu-box:11434",
        "http://gpu-box.local:11434",
        "https://ollama.example.test",
    ] {
        assert!(core.set_ollama_address(good).is_ok(), "{good}");
    }
    for bad in [
        "http://8.8.8.8:11434",
        "http://172.32.0.1:11434",
        "http://ollama.example.test",
        "http://[2001:db8::1]:11434",
    ] {
        assert!(
            refused(core.set_ollama_address(bad)).contains("https"),
            "{bad}"
        );
    }
    for bad in [
        "192.168.1.20:11434",
        "ftp://192.168.1.20",
        "not an address",
        "http://user:secret@192.168.1.20:11434",
    ] {
        refused(core.set_ollama_address(bad));
    }
}

#[test]
fn the_screen_knows_when_text_leaves_this_computer() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.set_ollama_address("http://localhost:11434").unwrap();
    assert!(core.assistant_settings().unwrap().on_this_computer);
    core.set_ollama_address("http://192.168.1.20:11434")
        .unwrap();
    assert!(!core.assistant_settings().unwrap().on_this_computer);
}

#[test]
fn turning_the_assistant_on_changes_no_other_setting() {
    let dir = tempfile::tempdir().unwrap();
    let core = open(dir.path());
    core.accept_privacy().unwrap();
    let before = core.app_state().unwrap();
    let after = core.set_assistant_on(true).unwrap();
    assert!(after.assistant_on);
    assert_eq!(after.privacy_accepted, before.privacy_accepted);
    assert_eq!(after.look, before.look);
}
