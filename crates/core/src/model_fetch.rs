//! The work of a download: fetching a pinned file, unpacking the runner, and
//! seeing the runner answer. `models` decides what to fetch and when.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use flate2::read::GzDecoder;
use reqwest::blocking::Client;
use reqwest::header::RANGE;
use reqwest::redirect::Policy;
use reqwest::StatusCode;
use sha2::{Digest, Sha256};

use crate::assistant::tls_config;
use crate::models::{DownloadControl, PinnedFile};

const CHUNK: usize = 1024 * 1024;
/// A stalled transfer ends here, and the next try carries on from the part.
const DOWNLOAD_LIMIT: Duration = Duration::from_secs(6 * 60 * 60);
/// A big model can take minutes to load before the runner answers.
const START_WAIT: Duration = Duration::from_secs(300);

/// Why a fetch ended early.
pub(crate) enum Stop {
    Asked,
    Failed(String),
}

impl From<io::Error> for Stop {
    fn from(error: io::Error) -> Self {
        Stop::Failed(format!("The file could not be saved: {error}"))
    }
}

/// Follows a few redirects, and never from https down to plain http.
pub(crate) fn download_client() -> Result<Client, Stop> {
    let policy = Policy::custom(|attempt| {
        let dropped = attempt.previous().iter().any(|url| url.scheme() == "https")
            && attempt.url().scheme() != "https";
        if dropped || attempt.previous().len() > 5 {
            attempt.stop()
        } else {
            attempt.follow()
        }
    });
    let tls = tls_config().map_err(|e| Stop::Failed(e.to_string()))?;
    Client::builder()
        .tls_backend_preconfigured(tls)
        .redirect(policy)
        .connect_timeout(Duration::from_secs(20))
        .timeout(DOWNLOAD_LIMIT)
        .build()
        .map_err(|e| Stop::Failed(e.to_string()))
}

fn file_sha256(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; CHUNK];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// Fetch one pinned file to `dest`, carrying on from a part already on disk.
/// `report` gets the bytes this file has so far.
pub(crate) fn fetch(
    client: &Client,
    pin: &PinnedFile,
    dest: &Path,
    control: &DownloadControl,
    report: &dyn Fn(u64),
) -> Result<(), Stop> {
    let part = dest.with_extension("part");
    fs::create_dir_all(dest.parent().unwrap_or(Path::new(".")))?;
    let mut have = fs::metadata(&part).map_or(0, |meta| meta.len());
    if have < pin.bytes {
        let mut request = client.get(&pin.url);
        if have > 0 {
            request = request.header(RANGE, format!("bytes={have}-"));
        }
        let offline = |_| Stop::Failed("The download could not reach its server.".into());
        let mut reply = request.send().map_err(offline)?;
        let appending = match reply.status() {
            StatusCode::PARTIAL_CONTENT => true,
            StatusCode::OK => false,
            status => {
                return Err(Stop::Failed(format!(
                    "The server refused the download ({status})."
                )))
            }
        };
        if !appending {
            have = 0;
        }
        let mut out = OpenOptions::new()
            .create(true)
            .write(true)
            .append(appending)
            .truncate(!appending)
            .open(&part)?;
        let mut buffer = vec![0u8; CHUNK];
        loop {
            if control.should_stop() {
                return Err(Stop::Asked);
            }
            let read = reply
                .read(&mut buffer)
                .map_err(|_| Stop::Failed("The download stopped. Try again.".into()))?;
            if read == 0 {
                break;
            }
            have += read as u64;
            if have > pin.bytes {
                fs::remove_file(&part)?;
                return Err(Stop::Failed(
                    "The file was bigger than expected, so it was refused.".into(),
                ));
            }
            out.write_all(&buffer[..read])?;
            report(have);
        }
        out.sync_all()?;
    }
    if have != pin.bytes {
        return Err(Stop::Failed(
            "The download stopped early. Try again.".into(),
        ));
    }
    if file_sha256(&part)? != pin.sha256 {
        fs::remove_file(&part)?;
        return Err(Stop::Failed(
            "The file did not match what the app expects, so it was refused.".into(),
        ));
    }
    fs::rename(&part, dest)?;
    Ok(())
}

/// Unpack a runner archive. Only plain files and folders, inside `dest`.
pub(crate) fn unpack_runner(archive: &Path, dest: &Path) -> Result<(), Stop> {
    let bad = || Stop::Failed("The runner archive could not be unpacked.".to_owned());
    fs::create_dir_all(dest)?;
    if archive.extension().is_some_and(|ext| ext == "zip") {
        let mut zip = zip::ZipArchive::new(File::open(archive)?).map_err(|_| bad())?;
        return zip.extract(dest).map_err(|_| bad());
    }
    let mut tar = tar::Archive::new(GzDecoder::new(File::open(archive)?));
    for entry in tar.entries().map_err(|_| bad())? {
        let mut entry = entry.map_err(|_| bad())?;
        let kind = entry.header().entry_type();
        // The archive links its versioned libraries, which is expected of it.
        if kind.is_symlink() {
            let link = entry.link_name().ok().flatten().ok_or_else(bad)?;
            if link.components().count() != 1 {
                return Err(bad());
            }
        } else if !(kind.is_file() || kind.is_dir()) {
            return Err(bad());
        }
        if !entry.unpack_in(dest).map_err(|_| bad())? {
            return Err(bad());
        }
    }
    Ok(())
}

/// The llama-server program somewhere under `folder`.
pub(crate) fn find_server(folder: &Path) -> Option<PathBuf> {
    let name = if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    };
    for entry in fs::read_dir(folder).ok()?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_server(&path) {
                return Some(found);
            }
        } else if entry.file_name() == name {
            return Some(path);
        }
    }
    None
}

/// Stop the runner when this goes out of scope, however the check ends.
struct RunningServer(Child);

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start_server(
    server: &Path,
    model: &Path,
    port: u16,
    gpu_layers: &str,
) -> io::Result<RunningServer> {
    let folder = server.parent().unwrap_or(Path::new("."));
    Command::new(server)
        .args(["--host", "127.0.0.1", "--port", &port.to_string()])
        .args(["-ngl", gpu_layers, "-c", "512"])
        .arg("-m")
        .arg(model)
        .current_dir(folder)
        .env("LD_LIBRARY_PATH", folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(RunningServer)
}

/// Wait until the runner reports healthy. False when it exits or takes too long.
fn answers(server: &mut RunningServer, port: u16, control: &DownloadControl) -> bool {
    let Ok(tls) = tls_config() else {
        return false;
    };
    let client = Client::builder()
        .tls_backend_preconfigured(tls)
        .timeout(Duration::from_secs(5))
        .build();
    let Ok(client) = client else {
        return false;
    };
    let url = format!("http://127.0.0.1:{port}/health");
    let started = Instant::now();
    while started.elapsed() < START_WAIT && !control.should_stop() {
        if !matches!(server.0.try_wait(), Ok(None)) {
            return false;
        }
        if client
            .get(&url)
            .send()
            .is_ok_and(|reply| reply.status().is_success())
        {
            return true;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    false
}

/// Start the runner on the model and see it answer, on the graphics card if it
/// can and on the processor if it cannot. It stops again here: chat starts it
/// when it needs it, so the check does not hold the memory.
pub(crate) fn check_model(
    server: &Path,
    model: &Path,
    control: &DownloadControl,
) -> Result<(), Stop> {
    for gpu_layers in ["99", "0"] {
        let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
        let mut running = start_server(server, model, port, gpu_layers)?;
        if answers(&mut running, port, control) {
            return Ok(());
        }
        if control.should_stop() {
            return Err(Stop::Asked);
        }
    }
    Err(Stop::Failed(
        "The model downloaded, but it would not start here. This computer may not have enough memory."
            .into(),
    ))
}
