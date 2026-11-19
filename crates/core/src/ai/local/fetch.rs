//! The work of a download: fetching a pinned file and unpacking the runner.
//! `models` decides what to fetch and when.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use flate2::read::GzDecoder;
use reqwest::blocking::Client;
use reqwest::header::RANGE;
use reqwest::redirect::Policy;
use reqwest::StatusCode;
use sha2::{Digest, Sha256};

use crate::ai::local::catalog::PinnedFile;
use crate::ai::local::models::DownloadControl;
use crate::net::tls_config;

const CHUNK: usize = 1024 * 1024;
/// A stalled transfer ends here, and the next try carries on from the part.
const DOWNLOAD_LIMIT: Duration = Duration::from_secs(6 * 60 * 60);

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

/// Follows a few redirects, and never from https down to plain http. It may
/// reach another https host, which SEC-NET allows only because every file is
/// pinned by size and SHA-256 and the request carries no user data (SEC-058).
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

/// The SHA-256 of a file, as hex.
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
