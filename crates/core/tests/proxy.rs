//! A request to this computer never goes through a proxy (SEC-033). It is a
//! file of its own, because the proxy setting belongs to the whole process.
#![cfg(unix)]

use std::sync::Arc;

use dealphabet_core::{Core, MemorySecrets};

mod stand_ins;

use stand_ins::{send_reply, serve_connections};

#[test]
fn a_local_model_server_is_reached_with_a_proxy_set() {
    let address = serve_connections(|mut stream| {
        let mut buffer = [0u8; 2048];
        let _ = std::io::Read::read(&mut stream, &mut buffer);
        send_reply(
            &mut stream,
            "200 OK",
            r#"{"models":[{"name":"model-a:1b"}]}"#,
        );
    });
    std::env::set_var("HTTP_PROXY", "http://127.0.0.1:9");
    std::env::set_var("http_proxy", "http://127.0.0.1:9");
    let dir = tempfile::tempdir().unwrap();
    let core = Core::open(dir.path(), Vec::new(), Arc::new(MemorySecrets::default())).unwrap();
    core.set_assistant_on(true).unwrap();
    core.set_ollama_address(&address).unwrap();
    let found = core.find_models().unwrap();
    assert!(found.choices.iter().any(|choice| choice.id == "model-a:1b"));
}
