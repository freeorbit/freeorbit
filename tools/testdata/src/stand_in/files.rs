//! The files the stand-in's model catalog names: its runner archive, and a
//! model served whole or held at 42% (chunk 35j). One table names each file,
//! so the catalog and the server never disagree (MOD-117).

use std::io::Write;
use std::net::TcpStream;
use std::time::Duration;

use freeorbit_core::ai::catalog::{Catalog, CatalogModel, CatalogRunner, PinnedFile};
use freeorbit_core::{Core, CoreError};

use super::{refused, set_test_env, start, use_stand_in, ADDRESS};

/// The model the stand-in's catalog downloads whole.
pub const LOCAL_MODEL: &str = "stand-in-local";
/// The model whose download the stand-in holds at 42%.
pub const HELD_MODEL: &str = "stand-in-held";
/// The data folder file a scenario writes the stand-in's catalog to.
pub const CATALOG_FILE: &str = "test-catalog.json";
const HELD_BYTES: usize = 1_000_000;
const HELD_SENT: usize = 420_000;

/// One file the stand-in serves under `/models/`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Served {
    Runner,
    Local,
    Held,
}

impl Served {
    const ALL: [Served; 3] = [Served::Runner, Served::Local, Served::Held];

    fn name(self) -> &'static str {
        match self {
            Served::Runner => "runner.tar.gz",
            Served::Local => "local.gguf",
            Served::Held => "held.gguf",
        }
    }

    fn bytes(self) -> Vec<u8> {
        match self {
            Served::Runner => runner_bytes(),
            Served::Local => model_bytes(),
            Served::Held => vec![0u8; HELD_BYTES],
        }
    }

    /// The pinned file a catalog lists for it.
    fn pinned(self) -> PinnedFile {
        let bytes = self.bytes();
        PinnedFile {
            url: format!("{ADDRESS}/models/{}", self.name()),
            bytes: bytes.len() as u64,
            sha256: sha256(&bytes),
        }
    }
}

/// The stand-in's model file: the same bytes every time.
fn model_bytes() -> Vec<u8> {
    let mut bytes = b"GGUF stand-in model, test data only.\n".to_vec();
    bytes.extend((0..65_536u32).map(|n| (n % 251) as u8));
    bytes
}

/// A runner archive holding `llama-server`, a script that runs this tool as
/// the stand-in on the port the app gives it.
fn runner_bytes() -> Vec<u8> {
    let exe = std::env::current_exe()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    let script = format!("#!/bin/sh\nexec '{exe}' model runner \"$@\"\n");
    let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let mut archive = tar::Builder::new(gz);
    let mut header = tar::Header::new_gnu();
    header.set_size(script.len() as u64);
    header.set_mode(0o755);
    header.set_mtime(0);
    header.set_cksum();
    archive
        .append_data(&mut header, "llama-server", script.as_bytes())
        .and_then(|()| archive.into_inner())
        .and_then(|gz| gz.finish())
        .unwrap_or_default()
}

fn sha256(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The stand-in's catalog: its runner and one recommended model, served
/// whole, or held at 42% so a screen can show a download under way.
pub fn catalog(held: bool) -> Catalog {
    let (id, served) = match held {
        true => (HELD_MODEL, Served::Held),
        false => (LOCAL_MODEL, Served::Local),
    };
    Catalog {
        runner: Some(CatalogRunner {
            build: "stand-in".into(),
            file: Served::Runner.pinned(),
        }),
        models: vec![CatalogModel {
            id: id.into(),
            label: "Gemma 4 E4B".into(),
            memory_label: "about 8 GB".into(),
            recommended: true,
            file_name: served.name().into(),
            file: served.pinned(),
        }],
    }
}

/// Write the stand-in's catalog to the data folder, name it for the app's start, and use it now.
pub fn use_test_catalog(core: &Core, held: bool) -> Result<(), CoreError> {
    start().map_err(refused)?;
    let catalog = catalog(held);
    let text = serde_json::to_string(&catalog).map_err(|err| refused(err.to_string()))?;
    std::fs::write(core.data_dir().join(CATALOG_FILE), text)?;
    set_test_env(core.data_dir(), "FREEORBIT_TEST_CATALOG", CATALOG_FILE)?;
    use_stand_in(core)?;
    core.use_catalog(catalog)
}

/// Answer a model file request, if it is one. The held file sends 42% and then waits.
pub(super) fn serve_model_file(stream: &mut TcpStream, path: &str) -> bool {
    let Some(served) = Served::ALL
        .into_iter()
        .find(|served| path.strip_prefix("/models/") == Some(served.name()))
    else {
        return false;
    };
    let bytes = served.bytes();
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        bytes.len()
    );
    let _ = stream.write_all(head.as_bytes());
    if served == Served::Held {
        // Sent in slices over about two seconds, so the app is still reading
        // when a pause comes; a reader that has drained the socket waits on
        // the held rest, and a pause cannot reach it (troubleshooting.md).
        for slice in bytes[..HELD_SENT].chunks(HELD_SENT / 42) {
            if stream
                .write_all(slice)
                .and_then(|()| stream.flush())
                .is_err()
            {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        // Hold the rest back until the app gives up or is closed.
        std::thread::sleep(Duration::from_secs(3600));
    } else {
        let _ = stream.write_all(&bytes);
    }
    true
}
