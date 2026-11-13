//! The stored edge fixtures of `assess/read-faults.md` and `assess/imap.md`
//! (GM-01, GM-13, GM-26), over D27 `small` unless a row says otherwise.
//! Typed fixtures (`arc-odd-name`, `imapgate-echo`, `imapgate-spaces`) need
//! no file. What is too big to commit is written on demand: `arc-cancel-late`
//! is D27 `large`, and `arc-zip64` comes from `generate uplink d27-zip64`.
//! `arc-read-only` needs a folder's mode, which git does not keep, so its
//! crate test makes one.

use std::io::{Cursor, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::{build, build_split, messages, pack, people, Form, Profile, MBOX};
use crate::uplink::checklist_mailbox::render;
use crate::uplink::takeout::{write_file, zip_bytes, zip_options};
use crate::DEFAULT_SEED;
use scripts::{d28_folders, imapgate, procedures};

mod scripts;

/// A second export's stamp, a fortnight on, for `arc-two-exports`.
pub const LATER_STAMP: &str = "20261113T000000Z";

fn small_files() -> Vec<(String, Vec<u8>)> {
    build(Profile::Small, DEFAULT_SEED)
        .files()
        .cloned()
        .collect()
}

fn small_zip() -> Result<Vec<u8>, String> {
    zip_bytes(&small_files(), DEFAULT_SEED)
}

fn pretty(value: &serde_json::Value) -> Vec<u8> {
    let mut text = serde_json::to_string_pretty(value).unwrap_or_default();
    text.push('\n');
    text.into_bytes()
}

/// A zip of `files`, then whatever `more` adds with the same options.
fn zip_then(
    files: &[(String, Vec<u8>)],
    more: impl FnOnce(
        &mut ZipWriter<&mut Cursor<Vec<u8>>>,
        SimpleFileOptions,
    ) -> zip::result::ZipResult<()>,
) -> Result<Vec<u8>, String> {
    let options = zip_options(DEFAULT_SEED);
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        for (name, body) in files {
            writer
                .start_file(name, options)
                .map_err(|e| e.to_string())?;
            writer.write_all(body).map_err(|e| e.to_string())?;
        }
        more(&mut writer, options).map_err(|e| e.to_string())?;
        writer.finish().map_err(|e| e.to_string())?;
    }
    Ok(cursor.into_inner())
}

/// `arc-two-exports`: two parts of `small` stamped one day, and three parts
/// of `tiny` stamped another, in one folder.
fn two_exports(dir: &Path) -> Result<(), String> {
    let folder = dir.join("arc-two-exports");
    for (stamp, profile, parts) in [
        (super::STAMP, Profile::Small, 2),
        (LATER_STAMP, Profile::Tiny, 3),
    ] {
        for (n, (_, bytes)) in pack(&build_split(profile, DEFAULT_SEED, parts), Form::Zip)?
            .into_iter()
            .enumerate()
        {
            write_file(
                &folder.join(format!("takeout-{stamp}-{:03}.zip", n + 1)),
                &bytes,
            )?;
        }
    }
    Ok(())
}

/// `arc-crc-bad`: the mbox entry's CRC-32 flipped in its local header and
/// in the central directory, so its bytes no longer match it.
fn crc_bad() -> Result<Vec<u8>, String> {
    let mut bytes = small_zip()?;
    let name = MBOX.as_bytes();
    let mut patched = 0;
    for at in 0..bytes.len().saturating_sub(46) {
        let (sig, crc, name_at) = match &bytes[at..at + 4] {
            b"PK\x03\x04" => (true, at + 14, at + 30),
            b"PK\x01\x02" => (true, at + 16, at + 46),
            _ => (false, 0, 0),
        };
        if sig && bytes.get(name_at..name_at + name.len()) == Some(name) {
            bytes[crc] ^= 0xFF;
            patched += 1;
        }
    }
    if patched != 2 {
        return Err(format!("arc-crc-bad patched {patched} CRCs, not 2"));
    }
    Ok(bytes)
}

/// `arc-empty-part`: `small` in three parts, part 002 empty.
fn empty_part(dir: &Path) -> Result<(), String> {
    let folder = dir.join("arc-empty-part");
    for (n, (name, bytes)) in pack(&build_split(Profile::Small, DEFAULT_SEED, 3), Form::Zip)?
        .into_iter()
        .enumerate()
    {
        write_file(&folder.join(name), if n == 1 { &[] } else { &bytes })?;
    }
    Ok(())
}

/// `arc-not-takeout`: a zip of photos, with no `Takeout/` folder.
fn not_takeout() -> Result<Vec<u8>, String> {
    let photos: Vec<(String, Vec<u8>)> = (1..=3)
        .map(|n| {
            let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0];
            jpeg.extend_from_slice(format!("DLPH-D27-FIX-PHOTO-{n}").as_bytes());
            jpeg.extend_from_slice(&[0xFF, 0xD9]);
            (format!("Photos/IMG_000{n}.jpg"), jpeg)
        })
        .collect();
    zip_bytes(&photos, DEFAULT_SEED)
}

/// `arc-no-mail`: Contacts and Drive, no Mail folder.
fn no_mail() -> Result<Vec<u8>, String> {
    zip_bytes(
        &[
            (
                people::CONTACTS.to_owned(),
                people::contacts(Profile::Small.people()),
            ),
            (
                "Takeout/Drive/notes.txt".to_owned(),
                b"DLPH-D27-FIX-DRIVE-1\n".to_vec(),
            ),
        ],
        DEFAULT_SEED,
    )
}

const ESCAPED_MBOX: &[u8] = b"From escape@escape.test Mon Oct 28 00:00:00 2026\n\
From: Escape <escape@escape.test>\nSubject: DLPH-D27-FIX-ESCAPE\n\nDLPH-D27-FIX-ESCAPE\n\n";

/// `arc-path-escape`: `small`, plus an entry that climbs out, one with an
/// absolute path, and a symlink that points out of the archive.
fn path_escape() -> Result<Vec<u8>, String> {
    zip_then(&small_files(), |writer, options| {
        writer.start_file("../../escape.mbox", options)?;
        writer.write_all(ESCAPED_MBOX)?;
        writer.start_file("/tmp/dlph-d27-absolute.mbox", options)?;
        writer.write_all(ESCAPED_MBOX)?;
        writer.add_symlink(
            "Takeout/Mail/linked.mbox",
            "../../../../escape-target",
            options,
        )?;
        Ok(())
    })
}

/// How far `arc-bomb`'s one entry inflates. A single deflate stream gives
/// about 1,000 to 1, so a 40 KB entry reaches about 40 MB, not the spec's
/// 50 GB, which needs entries that share one compressed body.
pub const BOMB_BYTES: usize = 40 * 1024 * 1024;

/// `arc-bomb`: `small`, plus one mail entry of 40 MB of one byte that
/// deflates to about 40 KB.
fn bomb() -> Result<Vec<u8>, String> {
    let options = zip_options(DEFAULT_SEED)
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(9));
    zip_then(&small_files(), |writer, _| {
        writer.start_file("Takeout/Mail/Bomb.mbox", options)?;
        let chunk = vec![b'A'; 1024 * 1024];
        for _ in 0..BOMB_BYTES / chunk.len() {
            writer.write_all(&chunk)?;
        }
        Ok(())
    })
}

/// `arc-foreign-names`: `small` with German folder and file names. The
/// names are placeholders until a shape check of a German export (R-66).
fn foreign_names() -> Result<Vec<u8>, String> {
    let files: Vec<(String, Vec<u8>)> = small_files()
        .into_iter()
        .map(|(name, bytes)| {
            let name = if name == MBOX {
                "Takeout/E-Mail/Alle E-Mails einschließlich Spam und Papierkorb.mbox".to_owned()
            } else if name == people::CONTACTS {
                "Takeout/Kontakte/Alle Kontakte/Alle Kontakte.vcf".to_owned()
            } else {
                name.replace("Takeout/Calendar/", "Takeout/Kalender/")
            };
            (name, bytes)
        })
        .collect();
    zip_bytes(&files, DEFAULT_SEED)
}

/// `arc-from-lines`: `small` with `>From ` and `>>From ` lines in every
/// tenth body, quoted as mbox quotes them (R-45).
fn from_lines() -> Result<Vec<u8>, String> {
    let mut mail = messages(Profile::Small, DEFAULT_SEED);
    for message in mail.iter_mut().step_by(10) {
        message
            .body
            .push(">From the desk of the editor, DLPH-D27-FIX-FROM-1".to_owned());
        message
            .body
            .push(">>From an older note, DLPH-D27-FIX-FROM-2".to_owned());
    }
    let files: Vec<(String, Vec<u8>)> = small_files()
        .into_iter()
        .map(|(name, bytes)| {
            if name == MBOX {
                (name, render(&mail))
            } else {
                (name, bytes)
            }
        })
        .collect();
    zip_bytes(&files, DEFAULT_SEED)
}

/// One body line in each of core.md's charsets, as raw bytes, and whether
/// it needs 8bit.
fn charset_line(i: usize) -> (&'static str, Vec<u8>, bool) {
    match i % 100 {
        0..=83 => (
            "UTF-8",
            "Grüße, 山田 DLPH-D27-FIX-CHARSET".as_bytes().to_vec(),
            true,
        ),
        84..=87 => (
            "ISO-8859-1",
            b"Gr\xFC\xDFe DLPH-D27-FIX-CHARSET".to_vec(),
            true,
        ),
        88..=91 => (
            "Windows-1252",
            b"\x80 5 \x93quoted\x94 DLPH-D27-FIX-CHARSET".to_vec(),
            true,
        ),
        92 | 93 => (
            "ISO-2022-JP",
            b"\x1b$B$3$s$K$A$O\x1b(B DLPH-D27-FIX-CHARSET".to_vec(),
            false,
        ),
        94 => (
            "Shift_JIS",
            b"\x82\xb1\x82\xf1\x82\xc9\x82\xbf\x82\xcd DLPH-D27-FIX-CHARSET".to_vec(),
            true,
        ),
        95 | 96 => (
            "KOI8-R",
            b"\xf0\xd2\xc9\xd7\xc5\xd4 DLPH-D27-FIX-CHARSET".to_vec(),
            true,
        ),
        97 => (
            "GB2312",
            b"\xc4\xe3\xba\xc3 DLPH-D27-FIX-CHARSET".to_vec(),
            true,
        ),
        98 => (
            "Big5",
            b"\xa7\x41\xa6\x6e DLPH-D27-FIX-CHARSET".to_vec(),
            true,
        ),
        // Mislabeled: Shift_JIS bytes that claim to be UTF-8.
        _ => (
            "UTF-8",
            b"\x82\xb1\x82\xf1 DLPH-D27-FIX-CHARSET-MISLABELED".to_vec(),
            true,
        ),
    }
}

/// `arc-charset-mix`: `tiny`, each message's body in one of core.md's
/// charset shares, 1% mislabeled (R-46).
fn charset_mix() -> Result<Vec<u8>, String> {
    let mail = messages(Profile::Tiny, DEFAULT_SEED);
    let mut mbox = Vec::new();
    for (i, message) in mail.iter().enumerate() {
        let one = String::from_utf8_lossy(&render(std::slice::from_ref(message))).into_owned();
        let (charset, line, eight) = charset_line(i);
        let one = one
            .replace("charset=UTF-8", &format!("charset={charset}"))
            .replace(
                "Content-Transfer-Encoding: 7bit",
                if eight {
                    "Content-Transfer-Encoding: 8bit"
                } else {
                    "Content-Transfer-Encoding: 7bit"
                },
            );
        let body_end = one.len() - 1;
        mbox.extend_from_slice(&one.as_bytes()[..body_end]);
        mbox.extend_from_slice(&line);
        mbox.extend_from_slice(b"\n\n");
    }
    let files: Vec<(String, Vec<u8>)> = build(Profile::Tiny, DEFAULT_SEED)
        .files()
        .map(|(name, bytes)| {
            if name == MBOX {
                (name.clone(), mbox.clone())
            } else {
                (name.clone(), bytes.clone())
            }
        })
        .collect();
    zip_bytes(&files, DEFAULT_SEED)
}

/// Write the stored D27 and D28 fixtures into `dir`.
pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    two_exports(dir)?;
    let full = small_zip()?;
    write_file(&dir.join("arc-truncated.zip"), &full[..full.len() * 6 / 10])?;
    write_file(&dir.join("arc-crc-bad.zip"), &crc_bad()?)?;
    empty_part(dir)?;
    write_file(&dir.join("arc-not-takeout.zip"), &not_takeout()?)?;
    write_file(&dir.join("arc-no-mail.zip"), &no_mail()?)?;
    write_file(&dir.join("arc-path-escape.zip"), &path_escape()?)?;
    write_file(&dir.join("arc-bomb.zip"), &bomb()?)?;
    write_file(&dir.join("arc-foreign-names.zip"), &foreign_names()?)?;
    write_file(&dir.join("arc-from-lines.zip"), &from_lines()?)?;
    write_file(&dir.join("arc-charset-mix.zip"), &charset_mix()?)?;
    for (name, bytes) in procedures().into_iter().chain(imapgate()) {
        write_file(&dir.join(name), &bytes)?;
    }
    write_file(&dir.join("d28-folders.json"), &d28_folders())?;
    Ok(())
}

/// The files `write_fixtures` writes, for the drift test.
#[cfg(test)]
pub const FILES: &[&str] = &[
    "arc-two-exports/takeout-20261028T000000Z-001.zip",
    "arc-two-exports/takeout-20261028T000000Z-002.zip",
    "arc-two-exports/takeout-20261113T000000Z-001.zip",
    "arc-two-exports/takeout-20261113T000000Z-002.zip",
    "arc-two-exports/takeout-20261113T000000Z-003.zip",
    "arc-truncated.zip",
    "arc-crc-bad.zip",
    "arc-empty-part/takeout-20261028T000000Z-001.zip",
    "arc-empty-part/takeout-20261028T000000Z-002.zip",
    "arc-empty-part/takeout-20261028T000000Z-003.zip",
    "arc-not-takeout.zip",
    "arc-no-mail.zip",
    "arc-path-escape.zip",
    "arc-bomb.zip",
    "arc-foreign-names.zip",
    "arc-from-lines.zip",
    "arc-charset-mix.zip",
    "arc-cancel-late.json",
    "arc-pick-again.json",
    "arc-read-only.json",
    "imapgate-bad-cert.json",
    "imapgate-plaintext.json",
    "imapgate-drop.json",
    "imapgate-uidvalidity.json",
    "imapgate-utf7.json",
    "imapgate-unavailable.json",
    "d28-folders.json",
];

/// How many 1 MB padding messages take `arc-zip64`'s mbox past 4.5 GB.
pub const ZIP64_PADDING: usize = 4_608;

/// `arc-zip64`, written on demand: `small`'s files with the mbox entry made
/// past 4.5 GB by 1 MB padding messages, in Zip64 (APPNOTE 4.3.9). It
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

/// The mbox of D27 `small` addressed to Mara, for tests that read it.
#[cfg(test)]
pub(crate) fn small_mbox() -> Vec<u8> {
    super::mbox(&messages(Profile::Small, DEFAULT_SEED), super::Owner::Mara)
}

#[cfg(test)]
mod tests;
