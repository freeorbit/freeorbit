//! Read a Takeout `.zip` or `.tgz` without writing it anywhere.
//! Mail is read as headers only. A path that leaves the archive is refused.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use flate2::read::GzDecoder;
use freeorbit_plugin_api::{cap_tar_records, PluginContext, PluginError};
use tar::Archive;
use zip::ZipArchive;

use crate::mail::limits::{
    read_entry, read_line_capped, MAX_CONTACTS_FILE, MAX_CONTACTS_KEPT, MAX_FILTER_FILE, MAX_LINE,
};
use crate::mail::mbox::line_endings;
use crate::takeout::contacts::ContactFiles;
use crate::takeout::mail_pass::MailScan;
use crate::takeout::tgz::{list_tgz, tgz_member, tgz_path};

pub(crate) const INCOMPLETE: &str = "This archive could not be read. It may be incomplete.";
pub(crate) const NOT_TAKEOUT: &str = "This file does not look like a Google Takeout archive.";
const ESCAPES: &str = "This archive contains a path that leaves its folder.";
pub(crate) const CHUNK: u64 = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Mail,
    Contacts,
    Calendars,
    /// Gmail's filter file in the mail settings (GM-12).
    Filters,
}

pub(crate) struct Listed {
    pub(crate) index: usize,
    pub(crate) path: String,
    pub(crate) size: u64,
    pub(crate) class: Option<Class>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub messages: u64,
    pub mailbox_bytes: u64,
    pub contacts: u64,
    pub calendars: u64,
    pub domains: BTreeSet<String>,
    pub missing: Vec<String>,
    pub paths: Vec<String>,
    pub header_names: BTreeSet<String>,
    pub charsets: BTreeSet<String>,
    pub encodings: BTreeSet<String>,
    pub line_endings: String,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub paused: bool,
    /// Messages per set of folders (GM-07).
    pub folder_sets: BTreeMap<String, u64>,
    /// Each calendar file's name and its event count (GM-09).
    pub calendar_list: Vec<(String, u64)>,
    /// Gmail's filters, or none when the archive has no filter file (GM-12).
    pub filters: Option<Vec<crate::takeout::filters::Filter>>,
    /// Each contact's name and addresses (GM-19). From the "All Contacts"
    /// file when there is one, since Takeout repeats contacts in group files.
    pub contact_list: Vec<crate::takeout::contacts::Contact>,
    /// The user's own Gmail address, the most common Delivered-To or To.
    pub owner: Option<String>,
    /// What each file read holds, in the order read (D-GM-151).
    pub file_classes: Vec<Vec<Class>>,
}

/// What is said when no archive has been picked.
pub const CHOOSE_ARCHIVE: &str = "Choose a Takeout archive first.";

/// How far an earlier attempt got. Mail messages already counted are skipped.
/// Contacts and calendars are counted again from the start; they are small.
#[derive(Debug, Clone)]
pub struct Resume {
    pub messages: u64,
    pub domains: BTreeSet<String>,
    pub folder_sets: BTreeMap<String, u64>,
}

impl Resume {
    /// Nothing read yet.
    pub fn fresh() -> Self {
        Self {
            messages: 0,
            domains: BTreeSet::new(),
            folder_sets: BTreeMap::new(),
        }
    }
}

/// How an archive is packed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    Zip,
    Tgz,
}

/// How a file is packed, from its name.
pub fn kind_of(name: &str) -> Result<ArchiveKind, PluginError> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".zip") {
        Ok(ArchiveKind::Zip)
    } else if lower.ends_with(".tgz") || lower.ends_with(".tar.gz") {
        Ok(ArchiveKind::Tgz)
    } else {
        Err(PluginError::Other(
            "Choose a Takeout .zip or .tgz file.".into(),
        ))
    }
}

/// One chosen file of an archive, opened, with how it is packed: a Takeout's
/// files may come from several exports, packed apart (D-GM-151).
pub struct Part {
    pub file: File,
    pub kind: ArchiveKind,
}

/// Open every file chosen under `key`, in the order chosen. `missing` is the
/// line to show when there is none.
pub fn open(ctx: &PluginContext, key: &str, missing: &str) -> Result<Vec<Part>, PluginError> {
    let entries = crate::takeout::chosen::in_use(ctx, key)?;
    if entries.is_empty() {
        return Err(PluginError::Other(missing.to_owned()));
    }
    open_entries(ctx, key, &entries)
}

/// Open the named entries under `key`, in that order.
pub fn open_entries(
    ctx: &PluginContext,
    key: &str,
    entries: &[u32],
) -> Result<Vec<Part>, PluginError> {
    let listed = ctx.files(key)?;
    let kinds = entries
        .iter()
        .map(|entry| {
            let file = listed
                .iter()
                .find(|file| file.entry == *entry)
                .ok_or_else(|| PluginError::Other("That file is no longer chosen.".into()))?;
            kind_of(&file.name)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let files = ctx.open_entries(key, entries)?;
    Ok(files
        .into_iter()
        .zip(kinds)
        .map(|(file, kind)| Part { file, kind })
        .collect())
}

/// Read every chosen file of an archive, in order.
pub fn read_files(
    files: &mut [Part],
    resume: &Resume,
    pause: &mut dyn FnMut() -> bool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<Snapshot, PluginError> {
    if pause() {
        return Ok(empty_paused(resume));
    }
    read_listed(files, resume, pause, progress)
}

fn read_listed(
    files: &mut [Part],
    resume: &Resume,
    pause: &mut dyn FnMut() -> bool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<Snapshot, PluginError> {
    let plans = list_all(files)?;
    let Tally {
        file_classes,
        mut paths,
        bytes_total,
        mailbox_bytes,
        missing,
    } = Tally::of(&plans);
    progress(0, bytes_total);

    let mut contacts = 0u64;
    let mut calendars = 0u64;
    let mut calendar_list = Vec::new();
    let mut filters: Option<Vec<crate::takeout::filters::Filter>> = None;
    let mut filter_bytes = 0u64;
    let mut contact_cards = ContactFiles::new(MAX_CONTACTS_KEPT);
    let mut mail = MailScan::new(resume);
    let mut bytes_done = 0u64;
    let paused = walk(files, &plans, &mut |path, class, size, mut entry| {
        match class {
            Class::Contacts => {
                contacts += read_contacts(&mut entry, path, &mut contact_cards)?;
            }
            Class::Calendars => {
                if let Some(events) = calendar_events(&mut entry)? {
                    calendars += 1;
                    calendar_list.push((calendar_name(path), events));
                }
            }
            Class::Mail => {
                // Within a mailbox, the bytes read so far, never past its size.
                let before = bytes_done;
                let mut within =
                    |read: u64| progress((before + read.min(size)).min(bytes_total), bytes_total);
                if mail.read(&mut entry, pause, &mut within)? {
                    return Ok(true);
                }
            }
            Class::Filters => {
                read_filters(&mut entry, &mut filters, &mut filter_bytes)?;
            }
        }
        bytes_done += size;
        progress(bytes_done.min(bytes_total), bytes_total);
        Ok(false)
    })?;

    paths.sort();
    Ok(Snapshot {
        messages: mail.messages,
        mailbox_bytes,
        contacts,
        calendars,
        domains: mail.domains,
        missing,
        paths,
        header_names: mail.header_names,
        charsets: mail.charsets,
        encodings: mail.encodings,
        line_endings: line_endings(mail.lf, mail.crlf).to_owned(),
        bytes_done: bytes_done.min(bytes_total),
        bytes_total,
        paused,
        folder_sets: mail.folder_sets,
        calendar_list,
        filters,
        contact_list: contact_cards.pick(),
        owner: crate::mail::headers::top_address(&mail.delivered_to)
            .or_else(|| crate::mail::headers::top_address(&mail.to)),
        file_classes,
    })
}

/// What the listing says before anything is read (MOD-253): each file's
/// classes, every path, the bytes to read, the mail's size, and the kinds
/// no file holds.
struct Tally {
    file_classes: Vec<Vec<Class>>,
    paths: Vec<String>,
    bytes_total: u64,
    mailbox_bytes: u64,
    missing: Vec<String>,
}

impl Tally {
    fn of(plans: &[Vec<Listed>]) -> Self {
        let mut tally = Self {
            file_classes: plans
                .iter()
                .map(|plan| plan.iter().filter_map(|item| item.class).collect())
                .collect(),
            paths: Vec::new(),
            bytes_total: 0,
            mailbox_bytes: 0,
            missing: Vec::new(),
        };
        let mut seen = BTreeSet::new();
        for item in plans.iter().flatten() {
            tally.paths.push(item.path.clone());
            if let Some(class) = item.class {
                tally.bytes_total += item.size;
                if class == Class::Mail {
                    tally.mailbox_bytes += item.size;
                }
                seen.insert(class as u8);
            }
        }
        for (class, name) in [
            (Class::Mail, "mail"),
            (Class::Contacts, "contacts"),
            (Class::Calendars, "calendars"),
        ] {
            if !seen.contains(&(class as u8)) {
                tally.missing.push(name.into());
            }
        }
        tally
    }
}

/// Count and read one vCard file. Returns how many cards it has.
fn read_contacts<R: Read>(
    entry: &mut R,
    path: &str,
    files: &mut ContactFiles,
) -> Result<u64, String> {
    let text = read_text(entry, MAX_CONTACTS_FILE)?;
    let cards = text
        .lines()
        .filter(|line| line.trim().eq_ignore_ascii_case("BEGIN:VCARD"))
        .count() as u64;
    let all = path
        .rsplit('/')
        .next()
        .is_some_and(|file| file.starts_with("All Contacts"));
    if !files.add(all, crate::takeout::contacts::parse(&text)) {
        return Err(INCOMPLETE.to_owned());
    }
    Ok(cards)
}

/// A whole entry as text, refused past `max` bytes or when not UTF-8.
fn read_text<R: Read>(entry: &mut R, max: u64) -> Result<String, String> {
    let bytes = read_entry(entry, max)
        .ok()
        .flatten()
        .ok_or_else(|| INCOMPLETE.to_owned())?;
    String::from_utf8(bytes).map_err(|_| INCOMPLETE.to_owned())
}

/// Add one filter file's filters, with `read` counting filter bytes across the
/// archive. A file that does not parse counts as a filter file with nothing
/// readable in it.
fn read_filters<R: Read>(
    entry: &mut R,
    filters: &mut Option<Vec<crate::takeout::filters::Filter>>,
    read: &mut u64,
) -> Result<(), String> {
    let text = read_text(entry, MAX_FILTER_FILE - *read)?;
    *read += text.len() as u64;
    let parsed = crate::takeout::filters::parse(&text).unwrap_or_default();
    filters.get_or_insert_with(Vec::new).extend(parsed);
    Ok(())
}

/// Visit each entry of one class, in archive order, with its path. `visit`
/// returns true to stop early, and so does this.
pub fn each_entry(
    files: &mut [Part],
    class: Class,
    visit: &mut dyn FnMut(&str, &mut dyn Read) -> Result<bool, PluginError>,
) -> Result<bool, PluginError> {
    let plans = list_all(files)?;
    walk(files, &plans, &mut |path, found, _, entry| {
        if found == class {
            visit(path, entry)
        } else {
            Ok(false)
        }
    })
}

/// List every chosen file. An archive with no Takeout folder is refused here.
fn list_all(files: &mut [Part]) -> Result<Vec<Vec<Listed>>, PluginError> {
    let mut plans = Vec::new();
    for part in files.iter_mut() {
        plans.push(list_part(part)?);
    }
    let takeout = plans
        .iter()
        .flatten()
        .any(|item| item.path.split('/').any(|p| p == "Takeout"));
    if takeout {
        Ok(plans)
    } else {
        Err(PluginError::Other(NOT_TAKEOUT.to_owned()))
    }
}

/// What `walk` calls for each classified entry: its path, class, size, and
/// bytes. It returns true to stop.
type Visit<'a> = dyn FnMut(&str, Class, u64, &mut dyn Read) -> Result<bool, PluginError> + 'a;

/// Go through every classified entry of every part, in archive order.
fn walk(
    files: &mut [Part],
    plans: &[Vec<Listed>],
    visit: &mut Visit<'_>,
) -> Result<bool, PluginError> {
    for (part, plan) in files.iter_mut().zip(plans) {
        let file = &mut part.file;
        file.seek(SeekFrom::Start(0))
            .map_err(|_| INCOMPLETE.to_owned())?;
        let stopped = match part.kind {
            ArchiveKind::Zip => walk_zip(file, plan, visit)?,
            ArchiveKind::Tgz => walk_tgz(file, visit)?,
        };
        if stopped {
            return Ok(true);
        }
    }
    Ok(false)
}

/// One `.zip` part, in the order it was listed.
fn walk_zip(file: &mut File, plan: &[Listed], visit: &mut Visit<'_>) -> Result<bool, PluginError> {
    let mut archive = ZipArchive::new(file).map_err(|_| INCOMPLETE.to_owned())?;
    for item in plan {
        let Some(class) = item.class else { continue };
        let mut entry = archive
            .by_index(item.index)
            .map_err(|_| INCOMPLETE.to_owned())?;
        if visit(&item.path, class, item.size, &mut entry)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// One `.tgz` part. A tar stream has no index, so it is read in order.
fn walk_tgz(file: &mut File, visit: &mut Visit<'_>) -> Result<bool, PluginError> {
    let (reader, cap) = cap_tar_records(GzDecoder::new(file));
    let mut archive = Archive::new(reader);
    let entries = archive.entries().map_err(|_| INCOMPLETE.to_owned())?;
    for entry in entries {
        let mut entry = tgz_member(entry, &cap)?;
        let path = tgz_path(&entry)?;
        let Some(class) = classify(&path) else {
            continue;
        };
        let size = entry.size();
        if visit(&path, class, size, &mut entry)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn empty_paused(resume: &Resume) -> Snapshot {
    Snapshot {
        messages: resume.messages,
        mailbox_bytes: 0,
        contacts: 0,
        calendars: 0,
        domains: resume.domains.clone(),
        missing: Vec::new(),
        paths: Vec::new(),
        header_names: BTreeSet::new(),
        charsets: BTreeSet::new(),
        encodings: BTreeSet::new(),
        line_endings: "none".into(),
        bytes_done: 0,
        bytes_total: 0,
        paused: true,
        folder_sets: resume.folder_sets.clone(),
        calendar_list: Vec::new(),
        filters: None,
        contact_list: Vec::new(),
        owner: None,
        file_classes: Vec::new(),
    }
}

/// List one chosen file's entries, from its start.
pub(crate) fn list_part(part: &mut Part) -> Result<Vec<Listed>, String> {
    part.file
        .seek(SeekFrom::Start(0))
        .map_err(|_| INCOMPLETE.to_owned())?;
    match part.kind {
        ArchiveKind::Zip => list_zip(&mut part.file),
        ArchiveKind::Tgz => list_tgz(&mut part.file),
    }
}

/// List a `.zip` part.
pub(crate) fn list_zip(file: &mut File) -> Result<Vec<Listed>, String> {
    let mut archive = ZipArchive::new(file).map_err(|_| INCOMPLETE.to_owned())?;
    let mut out = Vec::new();
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|_| INCOMPLETE.to_owned())?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map_err(|_| INCOMPLETE.to_owned())?;
        let path = check_path(&name)?;
        let class = classify(&path);
        out.push(Listed {
            index,
            path,
            size: entry.size(),
            class,
        });
    }
    Ok(out)
}

/// The event count of a calendar file, or none when it is not a calendar.
fn calendar_events<R: Read>(reader: &mut R) -> Result<Option<u64>, String> {
    let mut reader = std::io::BufReader::new(reader);
    let mut bytes = Vec::new();
    let (mut calendar, mut events) = (false, 0u64);
    loop {
        bytes.clear();
        let len = read_line_capped(&mut reader, &mut bytes, MAX_LINE)
            .map_err(|_| INCOMPLETE.to_owned())?;
        if len == 0 {
            break;
        }
        let line = if len > MAX_LINE {
            // A cut line is never a marker, so its text need not be whole.
            String::from_utf8_lossy(&bytes).into_owned()
        } else {
            String::from_utf8(std::mem::take(&mut bytes)).map_err(|_| INCOMPLETE.to_owned())?
        };
        let trimmed = line.trim();
        if trimmed.eq_ignore_ascii_case("BEGIN:VCALENDAR") {
            calendar = true;
        } else if trimmed.eq_ignore_ascii_case("BEGIN:VEVENT") {
            events += 1;
        }
    }
    Ok(calendar.then_some(events))
}

/// A calendar's name is its file name without `.ics`.
pub fn calendar_name(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.strip_suffix(".ics")
        .or_else(|| file.strip_suffix(".ICS"))
        .unwrap_or(file)
        .to_owned()
}

/// What an archive path holds, by where Takeout puts it.
pub(crate) fn classify(path: &str) -> Option<Class> {
    let lower_file = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let parts: Vec<&str> = path.split('/').collect();
    if parts.contains(&"Mail") && lower_file.ends_with(".mbox") {
        Some(Class::Mail)
    } else if parts.contains(&"Contacts") && lower_file.ends_with(".vcf") {
        Some(Class::Contacts)
    } else if parts.contains(&"Mail")
        && lower_file.ends_with(".xml")
        && lower_file.contains("filter")
    {
        Some(Class::Filters)
    } else if (parts.contains(&"Calendar") || parts.contains(&"Calendars"))
        && lower_file.ends_with(".ics")
    {
        Some(Class::Calendars)
    } else {
        None
    }
}

/// Refuse a path that would leave the archive.
pub(crate) fn check_path(name: &str) -> Result<String, String> {
    let name = name.replace('\\', "/");
    if name.starts_with('/') || name.split('/').any(|part| part == "..") || name.contains('\0') {
        return Err(ESCAPES.to_owned());
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_fixture(name: &str) -> Result<Snapshot, PluginError> {
        read_kind(name, ArchiveKind::Zip)
    }

    fn read_tgz(name: &str) -> Result<Snapshot, PluginError> {
        read_kind(name, ArchiveKind::Tgz)
    }

    fn read_kind(name: &str, kind: ArchiveKind) -> Result<Snapshot, PluginError> {
        let file = File::open(crate::fixture(name)).unwrap();
        read_files(
            &mut [Part { file, kind }],
            &Resume::fresh(),
            &mut || false,
            &mut |_, _| {},
        )
    }

    const MBOX: &str = "Takeout/Mail/All mail Including Spam and Trash.mbox";
    const ONE_MESSAGE: &[u8] =
        b"From a@lane-and-co.test Mon Oct 28 00:00:00 2026\nFrom: Shop <a@lane-and-co.test>\n\nHi\n\n";

    /// A zip of these entries, and symlinks as (name, target).
    fn zip_of(entries: &[(&str, &[u8])], links: &[(&str, &str)]) -> Vec<u8> {
        use std::io::Write;
        let mut cursor = std::io::Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(&mut cursor);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, body) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(body).unwrap();
        }
        for (name, target) in links {
            writer.add_symlink(*name, *target, options).unwrap();
        }
        writer.finish().unwrap();
        cursor.into_inner()
    }

    fn read_bytes(bytes: &[u8]) -> Result<Snapshot, PluginError> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("takeout.zip");
        std::fs::write(&path, bytes).unwrap();
        let file = File::open(&path).unwrap();
        read_files(
            &mut [Part {
                file,
                kind: ArchiveKind::Zip,
            }],
            &Resume::fresh(),
            &mut || false,
            &mut |_, _| {},
        )
    }

    /// The `takeout-archive` input classes of `formats.md` (GM-01, R-GM-43,
    /// R-GM-44, R-GM-94) a zip shows: each fails with its reason, or reads to its
    /// summary. Values are restated here, never stored; the 4 GiB boundary
    /// is `takeout-zip64.zip` below and an opt-in profile (R-GM-182). Each
    /// escaping entry names a canary, searched for after the reads.
    // GM-01.9, R-GM-179
    #[test]
    fn each_takeout_archive_class_fails_or_reads_as_its_expect() {
        let whole = zip_of(&[(MBOX, ONE_MESSAGE)], &[]);
        // The CRC-32 sits 14 bytes into the local header and 16 into the
        // central one; both are flipped, as a damaged copy would have them.
        let mut bad_crc = whole.clone();
        let central = whole.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
        bad_crc[14] ^= 0xFF;
        bad_crc[central + 16] ^= 0xFF;
        let photos = zip_of(&[("Photos/IMG_0001.jpg", b"\xFF\xD8\xFF\xD9")], &[]);
        let no_mail = zip_of(
            &[
                (
                    "Takeout/Contacts/All Contacts/All Contacts.vcf",
                    b"BEGIN:VCARD\nFN:Ada\nEND:VCARD\n",
                ),
                ("Takeout/Drive/notes.txt", b"notes"),
            ],
            &[],
        );
        let rows: Vec<(&str, Vec<u8>, Result<u64, &str>)> = vec![
            (
                "Damaged container: cut at 60%",
                whole[..whole.len() * 6 / 10].to_vec(),
                Err(INCOMPLETE),
            ),
            ("Damaged container: wrong CRC-32", bad_crc, Err(INCOMPLETE)),
            ("Not a Takeout: photos", photos, Err(NOT_TAKEOUT)),
            ("Not a Takeout: 0 bytes", Vec::new(), Err(INCOMPLETE)),
            (
                "Entry paths leaving the folder: ..",
                zip_of(
                    &[
                        (MBOX, ONE_MESSAGE),
                        ("../../DLPH-D27-CANARY-ESCAPE-1.mbox", ONE_MESSAGE),
                    ],
                    &[],
                ),
                Err(ESCAPES),
            ),
            (
                "Entry paths leaving the folder: absolute",
                zip_of(
                    &[
                        (MBOX, ONE_MESSAGE),
                        ("/tmp/DLPH-D27-CANARY-ESCAPE-2.mbox", ONE_MESSAGE),
                    ],
                    &[],
                ),
                Err(ESCAPES),
            ),
            (
                "Entry paths leaving the folder: a symlink entry",
                zip_of(
                    &[(MBOX, ONE_MESSAGE)],
                    &[(
                        "Takeout/Mail/linked.mbox",
                        "../../DLPH-D27-CANARY-ESCAPE-3.mbox",
                    )],
                ),
                Ok(1),
            ),
            ("A Takeout with no Mail", no_mail, Ok(0)),
            ("Whole", whole, Ok(1)),
        ];
        for (class, bytes, want) in rows {
            let got = read_bytes(&bytes);
            match (got, want) {
                (Ok(snap), Ok(messages)) => {
                    assert_eq!(snap.messages, messages, "{class}");
                    assert_eq!(
                        snap.missing.iter().any(|m| m == "mail"),
                        messages == 0,
                        "{class}"
                    );
                }
                (Err(err), Err(reason)) => assert_eq!(err.to_string(), reason, "{class}"),
                (got, want) => panic!("{class}: got {got:?}, want {want:?}"),
            }
        }
        // Nothing was written outside the app home (R-GM-179).
        let temp = std::env::temp_dir();
        for folder in [
            temp.clone(),
            temp.join(".."),
            std::env::current_dir().unwrap(),
        ] {
            for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                assert!(
                    !name.contains("DLPH-D27-CANARY-ESCAPE"),
                    "{}",
                    entry.path().display()
                );
            }
        }
        // `takeout-parts` A part of 0 bytes: chosen with the others, and the
        // read fails. Naming the part is not done yet.
        let dir = tempfile::tempdir().unwrap();
        let (first, empty) = (dir.path().join("t-001.zip"), dir.path().join("t-002.zip"));
        std::fs::write(&first, zip_of(&[(MBOX, ONE_MESSAGE)], &[])).unwrap();
        std::fs::write(&empty, b"").unwrap();
        let zip = |path: &std::path::Path| Part {
            file: File::open(path).unwrap(),
            kind: ArchiveKind::Zip,
        };
        let mut parts = vec![zip(&first), zip(&empty)];
        let read = read_files(&mut parts, &Resume::fresh(), &mut || false, &mut |_, _| {});
        assert_eq!(
            read.unwrap_err().to_string(),
            INCOMPLETE,
            "A part of 0 bytes"
        );
    }

    #[test]
    fn a_tgz_read_reports_its_progress() {
        let file = File::open(crate::fixture("takeout-deep-path.tgz")).unwrap();
        let mut files = vec![Part {
            file,
            kind: ArchiveKind::Tgz,
        }];
        let mut last = (0, 0);
        read_files(
            &mut files,
            &Resume::fresh(),
            &mut || false,
            &mut |done, total| last = (done, total),
        )
        .unwrap();
        assert!(last.1 > 0);
        assert_eq!(last.0, last.1);
    }

    #[test]
    fn a_zip64_archive_is_read() {
        let snap = read_fixture("takeout-zip64.zip").unwrap();
        assert_eq!(snap.messages, 157, "DS-GM-27 tiny");
        assert!(snap.domains.contains("netflix.com"));
    }

    // GM-01.11
    #[test]
    fn a_long_name_past_the_cap_is_refused_and_one_inside_it_is_read() {
        let refused = read_tgz("takeout-long-name.tgz");
        assert_eq!(refused.unwrap_err().to_string(), INCOMPLETE);
        let snap = read_tgz("takeout-deep-path.tgz").unwrap();
        assert_eq!(snap.messages, 1);
    }

    // GM-01.11
    #[test]
    fn filter_text_past_its_total_is_refused() {
        let mut filters = None;
        let mut read = MAX_FILTER_FILE - 4;
        let result = read_filters(&mut &b"<a/>"[..], &mut filters, &mut read);
        assert!(result.is_ok());
        let result = read_filters(&mut &b"x"[..], &mut filters, &mut read);
        assert_eq!(result.err().as_deref(), Some(INCOMPLETE));
    }
}
