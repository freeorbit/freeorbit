//! Downloading a model (APP-13), with a local file server and a stand-in runner.
#![cfg(unix)]

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use dealphabet_core::ai::models::{Catalog, CatalogModel, CatalogRunner, PinnedFile};
use dealphabet_core::data_folder::location;
use dealphabet_core::{Core, CoreError, MemorySecrets};
use sha2::{Digest, Sha256};

const MODEL_BYTES: usize = 3 * 1024 * 1024;

/// A runner that answers /health on the port it is given.
const GOOD_RUNNER: &str = r#"#!/bin/sh
while [ "$1" != "--port" ]; do shift; done
exec python3 -c '
import http.server,sys
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200);self.send_header("Content-Length","0");self.end_headers()
    def log_message(self,*a):pass
http.server.HTTPServer(("127.0.0.1",int(sys.argv[1])),H).serve_forever()
' "$2"
"#;
const BROKEN_RUNNER: &str = "#!/bin/sh\nexit 1\n";

struct Files {
    address: String,
    /// Bytes of the model the server has sent.
    sent: Arc<AtomicUsize>,
    /// Milliseconds to wait between pieces of the model.
    delay: Arc<AtomicU64>,
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn runner_archive(script: &str) -> Vec<u8> {
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        flate2::Compression::fast(),
    ));
    let mut header = tar::Header::new_gnu();
    header.set_size(script.len() as u64);
    header.set_mode(0o755);
    header.set_cksum();
    tar.append_data(&mut header, "build/bin/llama-server", script.as_bytes())
        .unwrap();
    tar.into_inner().unwrap().finish().unwrap()
}

/// Serve /runner and /model, honouring a Range request.
fn serve(runner: Vec<u8>, model: Vec<u8>) -> Files {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let sent = Arc::new(AtomicUsize::new(0));
    let delay = Arc::new(AtomicU64::new(0));
    let (runner, model) = (Arc::new(runner), Arc::new(model));
    let (count, pause) = (sent.clone(), delay.clone());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let (runner, model, count, pause) =
                (runner.clone(), model.clone(), count.clone(), pause.clone());
            std::thread::spawn(move || {
                let mut request = [0u8; 2048];
                let read = stream.read(&mut request).unwrap_or(0);
                let text = String::from_utf8_lossy(&request[..read]).to_lowercase();
                let is_model = text.starts_with("get /model");
                let body: &[u8] = if is_model { &model } else { &runner };
                let from = text
                    .split("range: bytes=")
                    .nth(1)
                    .and_then(|rest| rest.split('-').next())
                    .and_then(|n| n.trim().parse::<usize>().ok());
                let status = if from.is_some() {
                    "206 Partial Content"
                } else {
                    "200 OK"
                };
                let body = &body[from.unwrap_or(0)..];
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                for piece in body.chunks(64 * 1024) {
                    if stream.write_all(piece).is_err() {
                        return;
                    }
                    if is_model {
                        count.fetch_add(piece.len(), Ordering::SeqCst);
                        std::thread::sleep(Duration::from_millis(pause.load(Ordering::SeqCst)));
                    }
                }
            });
        }
    });
    Files {
        address,
        sent,
        delay,
    }
}

fn model_bytes() -> Vec<u8> {
    (0..MODEL_BYTES).map(|n| (n % 251) as u8).collect()
}

fn catalog(files: &Files, runner: &[u8], model: &[u8], model_sha: String) -> Catalog {
    Catalog {
        runner: Some(CatalogRunner {
            build: "test-build".into(),
            file: PinnedFile {
                url: format!("{}/runner.tar.gz", files.address),
                bytes: runner.len() as u64,
                sha256: sha(runner),
            },
        }),
        models: vec![CatalogModel {
            id: "small".into(),
            label: "Small model".into(),
            memory_label: "about 1 GB".into(),
            recommended: true,
            file_name: "small.gguf".into(),
            file: PinnedFile {
                url: format!("{}/model.gguf", files.address),
                bytes: model.len() as u64,
                sha256: model_sha,
            },
        }],
    }
}

fn open(dir: &Path) -> Core {
    Core::open(dir, Vec::new(), Arc::new(MemorySecrets::default())).unwrap()
}

/// A Core with the assistant on, and a working download ready to start.
fn ready(dir: &Path, script: &str) -> (Core, Files, Catalog) {
    let (runner, model) = (runner_archive(script), model_bytes());
    let files = serve(runner.clone(), model.clone());
    let list = catalog(&files, &runner, &model, sha(&model));
    let core = open(dir);
    core.use_catalog(list.clone()).unwrap();
    core.set_assistant_on(true).unwrap();
    (core, files, list)
}

/// Wait until no download is shown as under way, or it has failed.
fn settle(core: &Core) -> Option<String> {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(30) {
        match core.model_status().unwrap().download {
            None => return None,
            Some(state) if state.failed => return Some(state.message),
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    panic!("the download did not settle");
}

fn model_file(dir: &Path) -> std::path::PathBuf {
    dir.join("models/small/small.gguf")
}

#[test]
fn a_download_lands_is_checked_and_becomes_the_default() {
    let dir = tempfile::tempdir().unwrap();
    let (core, _files, _) = ready(dir.path(), GOOD_RUNNER);
    assert!(!core.model_status().unwrap().options[0].downloaded);
    core.start_model_download("small").unwrap();
    assert_eq!(settle(&core), None);

    assert!(core.model_status().unwrap().options[0].downloaded);
    assert_eq!(fs::read(model_file(dir.path())).unwrap(), model_bytes());
    assert!(!model_file(dir.path()).with_extension("part").exists());
    assert!(!dir.path().join("models/runner/runner.tar.gz").exists());

    let found = core.find_models().unwrap();
    assert_eq!(found.choices[0].label, "Small model");
    assert!(found.choices[0].downloaded);
    assert_eq!(
        core.assistant_settings().unwrap().default_model.as_deref(),
        Some("small")
    );
    assert!(core.app_state().unwrap().assistant_ready);
}

#[test]
fn a_file_that_does_not_match_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (runner, model) = (runner_archive(GOOD_RUNNER), model_bytes());
    let files = serve(runner.clone(), model.clone());
    let core = open(dir.path());
    core.use_catalog(catalog(&files, &runner, &model, sha(b"something else")))
        .unwrap();
    core.set_assistant_on(true).unwrap();
    core.start_model_download("small").unwrap();

    assert!(settle(&core).unwrap().contains("did not match"));
    assert!(!model_file(dir.path()).exists());
    assert!(!model_file(dir.path()).with_extension("part").exists());
    assert!(!core.model_status().unwrap().options[0].downloaded);
}

#[test]
fn a_part_on_disk_is_carried_on_from() {
    let dir = tempfile::tempdir().unwrap();
    let (core, files, _) = ready(dir.path(), GOOD_RUNNER);
    let part = model_file(dir.path()).with_extension("part");
    fs::create_dir_all(part.parent().unwrap()).unwrap();
    fs::write(&part, &model_bytes()[..MODEL_BYTES / 2]).unwrap();

    core.start_model_download("small").unwrap();
    assert_eq!(settle(&core), None);
    assert_eq!(fs::read(model_file(dir.path())).unwrap(), model_bytes());
    assert_eq!(files.sent.load(Ordering::SeqCst), MODEL_BYTES / 2);
}

#[test]
fn cancel_stops_it_and_removes_the_part() {
    let dir = tempfile::tempdir().unwrap();
    let (core, files, _) = ready(dir.path(), GOOD_RUNNER);
    files.delay.store(100, Ordering::SeqCst);
    core.start_model_download("small").unwrap();
    while files.sent.load(Ordering::SeqCst) == 0 {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(core.model_status().unwrap().download.is_some());
    core.cancel_model_download().unwrap();
    assert_eq!(settle(&core), None);

    assert!(!model_file(dir.path()).exists());
    assert!(!model_file(dir.path()).with_extension("part").exists());
    assert!(core.find_models().unwrap().choices.is_empty());
}

#[test]
fn a_quit_keeps_the_part_and_the_next_launch_carries_on() {
    let dir = tempfile::tempdir().unwrap();
    let (core, files, list) = ready(dir.path(), GOOD_RUNNER);
    files.delay.store(40, Ordering::SeqCst);
    core.start_model_download("small").unwrap();
    while files.sent.load(Ordering::SeqCst) < MODEL_BYTES / 4 {
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(core);
    std::thread::sleep(Duration::from_millis(400));
    assert!(model_file(dir.path()).with_extension("part").exists());
    files.delay.store(0, Ordering::SeqCst);

    // A launch reads the shipped list, which does not hold this test model.
    let core = open(dir.path());
    core.cancel_model_download().unwrap();
    core.use_catalog(list).unwrap();
    assert_eq!(settle(&core), None);

    let part = model_file(dir.path()).with_extension("part");
    fs::write(&part, &model_bytes()[..MODEL_BYTES / 4]).unwrap();
    core.start_model_download("small").unwrap();
    assert_eq!(settle(&core), None);
    assert_eq!(fs::read(model_file(dir.path())).unwrap(), model_bytes());
}

#[test]
fn a_model_that_will_not_start_says_so_and_is_not_offered() {
    let dir = tempfile::tempdir().unwrap();
    let (core, _files, _) = ready(dir.path(), BROKEN_RUNNER);
    core.start_model_download("small").unwrap();

    assert!(settle(&core).unwrap().contains("would not start"));
    assert!(
        model_file(dir.path()).exists(),
        "no need to download it twice"
    );
    assert!(core.find_models().unwrap().choices.is_empty());
    assert!(!core.app_state().unwrap().assistant_ready);
}

#[test]
fn it_needs_the_assistant_on_and_a_listed_model() {
    let dir = tempfile::tempdir().unwrap();
    let (core, _files, _) = ready(dir.path(), GOOD_RUNNER);
    assert!(matches!(
        core.start_model_download("anything-else"),
        Err(CoreError::Refused(_))
    ));
    core.set_assistant_on(false).unwrap();
    assert!(matches!(
        core.start_model_download("small"),
        Err(CoreError::Refused(_))
    ));
}

#[test]
fn removing_a_model_frees_it_and_clears_the_choice() {
    let dir = tempfile::tempdir().unwrap();
    let (core, _files, _) = ready(dir.path(), GOOD_RUNNER);
    core.start_model_download("small").unwrap();
    assert_eq!(settle(&core), None);

    let state = core.remove_model("small").unwrap();
    assert!(!state.assistant_ready);
    assert!(!model_file(dir.path()).exists());
    assert!(core.find_models().unwrap().choices.is_empty());
    assert_eq!(core.assistant_settings().unwrap().default_model, None);
}

#[test]
fn a_backup_leaves_models_out_a_restore_keeps_them_and_a_move_takes_them() {
    let home = tempfile::tempdir().unwrap();
    let default_dir = home.path().join("default");
    let target = home.path().join("disk");
    let backup = home.path().join("backup.age");
    let (core, _files, list) = ready(&default_dir, GOOD_RUNNER);
    core.start_model_download("small").unwrap();
    assert_eq!(settle(&core), None);

    core.back_up("a passphrase", &backup).unwrap();
    assert!(
        fs::metadata(&backup).unwrap().len() < (MODEL_BYTES / 2) as u64,
        "the model is not in the backup"
    );

    core.stage_restore(&backup, "a passphrase").unwrap();
    drop(core);
    location::locate(&default_dir).unwrap();
    assert!(model_file(&default_dir).exists(), "a restore keeps a model");

    let core = open(&default_dir);
    core.use_catalog(list).unwrap();
    assert!(core.model_status().unwrap().options[0].downloaded);
    core.move_folder(&default_dir, &target).unwrap();
    drop(core);
    location::locate(&default_dir).unwrap();
    assert_eq!(fs::read(model_file(&target)).unwrap(), model_bytes());
    assert!(!default_dir.join("models").exists());
}
