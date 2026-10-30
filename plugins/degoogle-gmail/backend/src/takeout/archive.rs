//! Read a Takeout `.zip` or `.tgz` without writing it anywhere.
//! Mail is read as headers only. A path that leaves the archive is refused.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use flate2::read::GzDecoder;
use tar::Archive;
use zip::ZipArchive;

use crate::mail::limits::{
    read_entry, read_line_capped, MAX_ARCHIVE_ENTRIES, MAX_CONTACTS_FILE, MAX_FILTER_FILE, MAX_LINE,
};
use crate::mail::mbox::line_endings;
use crate::takeout::mail_pass::MailScan;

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
}

/// How far an earlier attempt got. Mail messages already counted are skipped.
/// Contacts and calendars are counted again from the start; they are small.
#[derive(Debug, Clone)]
pub struct Resume {
    pub messages: u64,
    pub domains: BTreeSet<String>,
    pub folder_sets: BTreeMap<String, u64>,
}

pub fn kind_of(name: &str) -> Result<&'static str, String> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".zip") {
        Ok("zip")
    } else if lower.ends_with(".tgz") || lower.ends_with(".tar.gz") {
        Ok("tgz")
    } else {
        Err("Choose a Takeout .zip or .tgz file.".into())
    }
}

/// Read every part of an archive, opened in order.
pub fn read_files(
    files: &mut [File],
    kind: &str,
    resume: &Resume,
    pause: &mut dyn FnMut() -> bool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<Snapshot, String> {
    if pause() {
        return Ok(empty_paused(resume));
    }
    read_listed(files, kind, resume, pause, progress)
}

fn read_listed(
    files: &mut [File],
    kind: &str,
    resume: &Resume,
    pause: &mut dyn FnMut() -> bool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<Snapshot, String> {
    let mut paths = Vec::new();
    let mut plans: Vec<Vec<Listed>> = Vec::new();
    let mut saw_takeout = false;
    let mut bytes_total = 0u64;
    let mut mailbox_bytes = 0u64;
    let mut mail_files = 0u64;
    let mut contact_files = 0u64;
    let mut calendar_files = 0u64;
    for file in files.iter_mut() {
        file.seek(SeekFrom::Start(0))
            .map_err(|_| INCOMPLETE.to_owned())?;
        let part = match kind {
            "zip" => list_zip(file)?,
            _ => list_tgz(file)?,
        };
        for item in &part {
            if item.path.split('/').any(|p| p == "Takeout") {
                saw_takeout = true;
            }
            paths.push(item.path.clone());
            if let Some(class) = item.class {
                bytes_total += item.size;
                match class {
                    Class::Mail => {
                        mailbox_bytes += item.size;
                        mail_files += 1;
                    }
                    Class::Contacts => contact_files += 1,
                    Class::Calendars => calendar_files += 1,
                    Class::Filters => {}
                }
            }
        }
        plans.push(part);
        file.seek(SeekFrom::Start(0))
            .map_err(|_| INCOMPLETE.to_owned())?;
    }
    if !saw_takeout {
        return Err(NOT_TAKEOUT.to_owned());
    }
    progress(0, bytes_total);

    let mut contacts = 0u64;
    let mut calendars = 0u64;
    let mut calendar_list = Vec::new();
    let mut filters: Option<Vec<crate::takeout::filters::Filter>> = None;
    let mut contact_cards: Vec<(bool, Vec<crate::takeout::contacts::Contact>)> = Vec::new();
    let mut mail = MailScan::new(resume);
    let mut bytes_done = 0u64;
    let mut paused = false;

    for (file, plan) in files.iter_mut().zip(plans.iter()) {
        if paused {
            break;
        }
        file.seek(SeekFrom::Start(0))
            .map_err(|_| INCOMPLETE.to_owned())?;
        match kind {
            "zip" => {
                let mut archive = ZipArchive::new(file).map_err(|_| INCOMPLETE.to_owned())?;
                for item in plan {
                    if paused {
                        break;
                    }
                    let Some(class) = item.class else { continue };
                    let mut entry = archive
                        .by_index(item.index)
                        .map_err(|_| INCOMPLETE.to_owned())?;
                    match class {
                        Class::Contacts => {
                            contacts += read_contacts(&mut entry, &item.path, &mut contact_cards)?;
                            bytes_done += item.size;
                        }
                        Class::Calendars => {
                            if let Some(events) = calendar_events(&mut entry)? {
                                calendars += 1;
                                calendar_list.push((calendar_name(&item.path), events));
                            }
                            bytes_done += item.size;
                        }
                        Class::Mail => {
                            paused = mail.read(&mut entry, pause)?;
                            if !paused {
                                bytes_done += item.size;
                            }
                            progress(bytes_done.min(bytes_total), bytes_total);
                        }
                        Class::Filters => {
                            read_filters(&mut entry, &mut filters)?;
                            bytes_done += item.size;
                        }
                    }
                }
            }
            _ => {
                let mut archive = Archive::new(GzDecoder::new(file));
                let entries = archive.entries().map_err(|_| INCOMPLETE.to_owned())?;
                for entry in entries {
                    if paused {
                        break;
                    }
                    let mut entry = entry.map_err(|_| INCOMPLETE.to_owned())?;
                    let raw = entry
                        .path()
                        .map_err(|_| INCOMPLETE.to_owned())?
                        .to_string_lossy()
                        .into_owned();
                    let path = check_path(&raw)?;
                    let Some(class) = classify(&path) else {
                        continue;
                    };
                    let size = entry.size();
                    match class {
                        Class::Contacts => {
                            contacts += read_contacts(&mut entry, &path, &mut contact_cards)?;
                            bytes_done += size;
                        }
                        Class::Calendars => {
                            if let Some(events) = calendar_events(&mut entry)? {
                                calendars += 1;
                                calendar_list.push((calendar_name(&path), events));
                            }
                            bytes_done += size;
                        }
                        Class::Mail => {
                            paused = mail.read(&mut entry, pause)?;
                            if !paused {
                                bytes_done += size;
                            }
                        }
                        Class::Filters => {
                            read_filters(&mut entry, &mut filters)?;
                            bytes_done += size;
                        }
                    }
                }
            }
        }
    }

    let mut missing = Vec::new();
    if mail_files == 0 {
        missing.push("mail".into());
    }
    if contact_files == 0 {
        missing.push("contacts".into());
    }
    if calendar_files == 0 {
        missing.push("calendars".into());
    }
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
        contact_list: pick_contacts(contact_cards),
        owner: crate::mail::headers::top_address(&mail.delivered_to)
            .or_else(|| crate::mail::headers::top_address(&mail.to)),
    })
}

/// Count and read one vCard file. Returns how many cards it has.
fn read_contacts<R: Read>(
    entry: &mut R,
    path: &str,
    files: &mut Vec<(bool, Vec<crate::takeout::contacts::Contact>)>,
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
    files.push((all, crate::takeout::contacts::parse(&text)));
    Ok(cards)
}

/// The "All Contacts" files when there are any, else every file, with a
/// contact listed once by its first address.
fn pick_contacts(
    files: Vec<(bool, Vec<crate::takeout::contacts::Contact>)>,
) -> Vec<crate::takeout::contacts::Contact> {
    let any_all = files.iter().any(|(all, _)| *all);
    let mut seen = BTreeSet::new();
    files
        .into_iter()
        .filter(|(all, _)| *all || !any_all)
        .flat_map(|(_, cards)| cards)
        .filter(|card| match card.emails.first() {
            Some(first) => seen.insert(first.to_ascii_lowercase()),
            None => true,
        })
        .collect()
}

/// A whole entry as text, refused past `max` bytes or when not UTF-8.
fn read_text<R: Read>(entry: &mut R, max: u64) -> Result<String, String> {
    let bytes = read_entry(entry, max)
        .ok()
        .flatten()
        .ok_or_else(|| INCOMPLETE.to_owned())?;
    String::from_utf8(bytes).map_err(|_| INCOMPLETE.to_owned())
}

/// Add one filter file's filters. A file that does not parse counts as a
/// filter file with nothing readable in it.
fn read_filters<R: Read>(
    entry: &mut R,
    filters: &mut Option<Vec<crate::takeout::filters::Filter>>,
) -> Result<(), String> {
    let text = read_text(entry, MAX_FILTER_FILE)?;
    let parsed = crate::takeout::filters::parse(&text).unwrap_or_default();
    filters.get_or_insert_with(Vec::new).extend(parsed);
    Ok(())
}

/// Visit each entry of one class, in archive order, with its path. `visit`
/// returns true to stop early, and so does this.
pub fn each_entry(
    files: &mut [File],
    kind: &str,
    class: Class,
    visit: &mut dyn FnMut(&str, &mut dyn Read) -> Result<bool, String>,
) -> Result<bool, String> {
    let mut plans: Vec<Vec<Listed>> = Vec::new();
    for file in files.iter_mut() {
        file.seek(SeekFrom::Start(0))
            .map_err(|_| INCOMPLETE.to_owned())?;
        plans.push(match kind {
            "zip" => list_zip(file)?,
            _ => list_tgz(file)?,
        });
        file.seek(SeekFrom::Start(0))
            .map_err(|_| INCOMPLETE.to_owned())?;
    }
    if !plans
        .iter()
        .flatten()
        .any(|item| item.path.split('/').any(|p| p == "Takeout"))
    {
        return Err(NOT_TAKEOUT.to_owned());
    }
    for (file, plan) in files.iter_mut().zip(plans.iter()) {
        file.seek(SeekFrom::Start(0))
            .map_err(|_| INCOMPLETE.to_owned())?;
        match kind {
            "zip" => {
                let mut archive = ZipArchive::new(file).map_err(|_| INCOMPLETE.to_owned())?;
                for item in plan {
                    if item.class != Some(class) {
                        continue;
                    }
                    let mut entry = archive
                        .by_index(item.index)
                        .map_err(|_| INCOMPLETE.to_owned())?;
                    if visit(&item.path, &mut entry)? {
                        return Ok(true);
                    }
                }
            }
            _ => {
                let mut archive = Archive::new(GzDecoder::new(file));
                let entries = archive.entries().map_err(|_| INCOMPLETE.to_owned())?;
                for entry in entries {
                    let mut entry = entry.map_err(|_| INCOMPLETE.to_owned())?;
                    let raw = entry
                        .path()
                        .map_err(|_| INCOMPLETE.to_owned())?
                        .to_string_lossy()
                        .into_owned();
                    let path = check_path(&raw)?;
                    if classify(&path) != Some(class) {
                        continue;
                    }
                    if visit(&path, &mut entry)? {
                        return Ok(true);
                    }
                }
            }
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
    }
}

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

pub(crate) fn list_tgz(file: &mut File) -> Result<Vec<Listed>, String> {
    list_tgz_up_to(file, MAX_ARCHIVE_ENTRIES)
}

fn list_tgz_up_to(file: &mut File, max_entries: usize) -> Result<Vec<Listed>, String> {
    let mut archive = Archive::new(GzDecoder::new(file));
    let entries = archive.entries().map_err(|_| INCOMPLETE.to_owned())?;
    let mut out = Vec::new();
    for (index, entry) in entries.enumerate() {
        let entry = entry.map_err(|_| INCOMPLETE.to_owned())?;
        if index >= max_entries {
            return Err(INCOMPLETE.to_owned());
        }
        if entry.header().entry_type().is_dir() {
            continue;
        }
        let raw = entry
            .path()
            .map_err(|_| INCOMPLETE.to_owned())?
            .to_string_lossy()
            .into_owned();
        let path = check_path(&raw)?;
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
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn zip_with(files: &[(&str, &str)]) -> Vec<u8> {
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            for (name, body) in files {
                writer
                    .start_file(*name, SimpleFileOptions::default())
                    .unwrap();
                writer.write_all(body.as_bytes()).unwrap();
            }
            writer.finish().unwrap();
        }
        cursor.into_inner()
    }

    fn read_bytes(bytes: &[u8]) -> Result<Snapshot, String> {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(bytes).unwrap();
        file.flush().unwrap();
        let mut opened = File::open(file.path()).unwrap();
        let resume = Resume {
            messages: 0,
            domains: BTreeSet::new(),
            folder_sets: BTreeMap::new(),
        };
        // NamedTempFile path ends in no zip suffix. Read as zip directly.
        read_files(
            std::slice::from_mut(&mut opened),
            "zip",
            &resume,
            &mut || false,
            &mut |_, _| {},
        )
    }

    #[test]
    fn a_takeout_zip_counts_headers_contacts_and_calendars() {
        let mbox = "\
From a@shop.example.test Mon Oct 28 00:00:00 2026\n\
From: Shop <a@shop.example.test>\n\
\n\
Hello\n";
        let vcf = "BEGIN:VCARD\nFN:A\nEND:VCARD\nBEGIN:VCARD\nFN:B\nEND:VCARD\n";
        let ics = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nSUMMARY:X\nEND:VEVENT\nEND:VCALENDAR\n";
        let bytes = zip_with(&[
            ("Takeout/Mail/All mail Including Spam and Trash.mbox", mbox),
            ("Takeout/Contacts/All Contacts.vcf", vcf),
            ("Takeout/Calendar/Personal.ics", ics),
        ]);
        let snap = read_bytes(&bytes).unwrap();
        assert_eq!(snap.messages, 1);
        assert_eq!(snap.contacts, 2);
        assert_eq!(snap.calendars, 1);
        assert!(snap.domains.contains("shop.example.test"));
        assert!(!format!("{snap:?}").contains("Hello"));
        assert!(!snap.paused);
    }

    #[test]
    fn unrelated_files_are_not_a_takeout() {
        let bytes = zip_with(&[("notes/hello.txt", "hello")]);
        let err = read_bytes(&bytes).unwrap_err();
        assert_eq!(err, NOT_TAKEOUT);
    }

    #[test]
    fn a_path_that_leaves_the_archive_is_refused() {
        let bytes = zip_with(&[
            ("Takeout/../../outside.txt", "no"),
            ("Takeout/Mail/x.mbox", ""),
        ]);
        let err = read_bytes(&bytes).unwrap_err();
        assert_eq!(err, ESCAPES);
    }

    #[test]
    fn a_zip64_archive_is_read() {
        let mbox = "\
From a@shop.example.test Mon Oct 28 00:00:00 2026\n\
From: Shop <a@shop.example.test>\n\
\n\
Hi\n";
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            let options = SimpleFileOptions::default().large_file(true);
            writer
                .start_file(
                    "Takeout/Mail/All mail Including Spam and Trash.mbox",
                    options,
                )
                .unwrap();
            writer.write_all(mbox.as_bytes()).unwrap();
            writer.finish().unwrap();
        }
        let snap = read_bytes(&cursor.into_inner()).unwrap();
        assert_eq!(snap.messages, 1);
        assert!(snap.domains.contains("shop.example.test"));
    }

    #[test]
    fn a_cut_off_zip_fails_without_a_summary() {
        let bytes = zip_with(&[("Takeout/Mail/x.mbox", "From a@b.test Mon\n\nHi\n")]);
        let cut = &bytes[..bytes.len() / 2];
        let err = read_bytes(cut).unwrap_err();
        assert_eq!(err, INCOMPLETE);
    }

    #[test]
    fn a_tgz_with_too_many_entries_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("many.tgz");
        let mut gz = flate2::write::GzEncoder::new(
            File::create(&path).unwrap(),
            flate2::Compression::fast(),
        );
        let mut header = tar::Header::new_gnu();
        header.set_size(0);
        header.set_path("Takeout/Mail/empty.txt").unwrap();
        header.set_cksum();
        for _ in 0..=10 {
            std::io::Write::write_all(&mut gz, header.as_bytes()).unwrap();
        }
        std::io::Write::write_all(&mut gz, &[0u8; 1024]).unwrap();
        gz.finish().unwrap();

        let result = list_tgz_up_to(&mut File::open(&path).unwrap(), 10);
        assert_eq!(result.err().as_deref(), Some(INCOMPLETE));
        assert!(list_tgz_up_to(&mut File::open(&path).unwrap(), 11).is_ok());
    }
}
