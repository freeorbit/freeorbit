//! The stored edge fixtures of `assess/read.md` and `assess/imap.md`
//! (GM-01, GM-13, GM-26). Each is a set of steps over DS-GM-27 or DS-GM-28 itself;
//! the archive, mbox, message, and IMAP input classes of `formats.md` are
//! restated in the tests at their rule's owner and never stored (R-GM-180).
//! What is too big to commit is written on demand: `arc-stop`'s `large` is
//! `generate uplink d27-large`, and the 4 GiB boundary is `d27-zip64`.

use std::io::Write;
use std::path::Path;

use zip::ZipWriter;

use super::{build, Profile, MBOX};
use crate::uplink::takeout::{write_file, zip_options};
use crate::DEFAULT_SEED;
use scripts::{d28_folders, imapgate, procedures};

mod scripts;

fn small_files() -> Vec<(String, Vec<u8>)> {
    build(Profile::Small, DEFAULT_SEED)
        .files()
        .cloned()
        .collect()
}

fn pretty(value: &serde_json::Value) -> Vec<u8> {
    let mut text = serde_json::to_string_pretty(value).unwrap_or_default();
    text.push('\n');
    text.into_bytes()
}

/// Write the stored DS-GM-27 and DS-GM-28 fixtures into `dir`.
pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    for (name, bytes) in procedures().into_iter().chain(imapgate()) {
        write_file(&dir.join(name), &bytes)?;
    }
    write_file(&dir.join("d28-folders.json"), &d28_folders())?;
    Ok(())
}

/// The files `write_fixtures` writes, for the drift test.
#[cfg(test)]
pub const FILES: &[&str] = &[
    "arc-stop.json",
    "arc-pick-again.json",
    "imapgate-resume.json",
    "d28-folders.json",
];

/// How many 1 MB padding messages take the 4 GiB boundary's mbox past 4.5 GB.
pub const ZIP64_PADDING: usize = 4_608;

/// `takeout-archive` At the 4 GiB entry boundary, written on demand
/// (R-GM-182): `small`'s files with the mbox entry made past 4.5 GB by 1 MB
/// padding messages, in Zip64 (APPNOTE 4.3.9). It
/// compresses to a few MB, but takes minutes to write and to read, so it is
/// never committed.
pub fn write_zip64(path: &Path, padding: usize) -> Result<u64, String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut writer = ZipWriter::new(file);
    let options = zip_options(DEFAULT_SEED).large_file(true);
    let mut messages = 0u64;
    for (name, bytes) in small_files() {
        writer
            .start_file(&name, options)
            .map_err(|e| e.to_string())?;
        writer.write_all(&bytes).map_err(|e| e.to_string())?;
        if name != MBOX {
            continue;
        }
        messages += messages_in(&bytes);
        let line = format!("{}\n", "x".repeat(1023));
        for n in 0..padding {
            writer
                .write_all(
                    format!(
                        "From pad@zip64-padding.test Mon Oct 28 00:00:00 2026\nFrom: Padding <pad@zip64-padding.test>\nSubject: Padding {n}\nMessage-ID: <DLPH-D27-FIX-ZIP64-{n}@zip64-padding.test>\n\nDLPH-D27-FIX-ZIP64-{n}\n"
                    )
                    .as_bytes(),
                )
                .map_err(|e| e.to_string())?;
            for _ in 0..1024 {
                writer
                    .write_all(line.as_bytes())
                    .map_err(|e| e.to_string())?;
            }
            writer.write_all(b"\n").map_err(|e| e.to_string())?;
            messages += 1;
        }
    }
    writer.finish().map_err(|e| e.to_string())?;
    Ok(messages)
}

fn messages_in(mbox: &[u8]) -> u64 {
    let text = String::from_utf8_lossy(mbox);
    let starts = text
        .lines()
        .filter(|line| line.starts_with("From "))
        .count();
    starts as u64
}

/// The mbox of DS-GM-27 `small` addressed to Mara, for tests that read it.
#[cfg(test)]
pub(crate) fn small_mbox() -> Vec<u8> {
    super::mbox(
        &super::messages(Profile::Small, DEFAULT_SEED),
        super::Owner::Mara,
    )
}

#[cfg(test)]
mod tests;
