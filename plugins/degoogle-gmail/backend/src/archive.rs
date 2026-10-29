//! Read a Takeout `.zip` or `.tgz` without writing it anywhere.
//! Mail is read as headers only. A path that leaves the archive is refused.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, Read, Seek, SeekFrom};
use std::path::Path;

use flate2::read::GzDecoder;
use tar::Archive;
use zip::ZipArchive;

use crate::mbox::{line_endings, HeaderScan, MboxScan, MessageHeaders, Pull};

const INCOMPLETE: &str = "This archive could not be read. It may be incomplete.";
const NOT_TAKEOUT: &str = "This file does not look like a Google Takeout archive.";
const ESCAPES: &str = "This archive contains a path that leaves its folder.";
const CHUNK: u64 = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Mail,
    Contacts,
    Calendars,
    /// Gmail's filter file in the mail settings (GM-12).
    Filters,
}

struct Listed {
    index: usize,
    path: String,
    size: u64,
    class: Option<Class>,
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
    pub filters: Option<Vec<crate::filters::Filter>>,
    /// Each contact's name and addresses (GM-19). From the "All Contacts"
    /// file when there is one, since Takeout repeats contacts in group files.
    pub contact_list: Vec<crate::contacts::Contact>,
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

/// Read one archive for the shape check. Prints nothing; the caller chooses fields.
pub fn inspect(path: &Path) -> Result<Snapshot, String> {
    read_path(
        path,
        &Resume {
            messages: 0,
            domains: BTreeSet::new(),
            folder_sets: BTreeMap::new(),
        },
        &mut || false,
        &mut |_, _| {},
    )
}

/// Read one archive, or every numbered part sitting beside it.
pub fn read_path(
    path: &Path,
    resume: &Resume,
    pause: &mut dyn FnMut() -> bool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<Snapshot, String> {
    let parts = sibling_paths(path)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let kind = kind_of(&name)?;
    let mut files = Vec::new();
    for part in &parts {
        files.push(
            File::open(part)
                .map_err(|_| "Choose an archive that is on this computer.".to_owned())?,
        );
    }
    read_files(&mut files, kind, resume, pause, progress)
}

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
    let mut filters: Option<Vec<crate::filters::Filter>> = None;
    let mut contact_cards: Vec<(bool, Vec<crate::contacts::Contact>)> = Vec::new();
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
        owner: crate::mbox::top_address(&mail.delivered_to)
            .or_else(|| crate::mbox::top_address(&mail.to)),
    })
}

/// Count and read one vCard file. Returns how many cards it has.
fn read_contacts<R: Read>(
    entry: &mut R,
    path: &str,
    files: &mut Vec<(bool, Vec<crate::contacts::Contact>)>,
) -> Result<u64, String> {
    let mut text = String::new();
    entry
        .read_to_string(&mut text)
        .map_err(|_| INCOMPLETE.to_owned())?;
    let cards = text
        .lines()
        .filter(|line| line.trim().eq_ignore_ascii_case("BEGIN:VCARD"))
        .count() as u64;
    let all = path
        .rsplit('/')
        .next()
        .is_some_and(|file| file.starts_with("All Contacts"));
    files.push((all, crate::contacts::parse(&text)));
    Ok(cards)
}

/// The "All Contacts" files when there are any, else every file, with a
/// contact listed once by its first address.
fn pick_contacts(
    files: Vec<(bool, Vec<crate::contacts::Contact>)>,
) -> Vec<crate::contacts::Contact> {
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

/// Add one filter file's filters. A file that does not parse counts as a
/// filter file with nothing readable in it.
fn read_filters<R: Read>(
    entry: &mut R,
    filters: &mut Option<Vec<crate::filters::Filter>>,
) -> Result<(), String> {
    let mut text = String::new();
    entry
        .read_to_string(&mut text)
        .map_err(|_| INCOMPLETE.to_owned())?;
    let parsed = crate::filters::parse(&text).unwrap_or_default();
    filters.get_or_insert_with(Vec::new).extend(parsed);
    Ok(())
}

struct MailScan {
    messages: u64,
    skip_left: u64,
    domains: BTreeSet<String>,
    header_names: BTreeSet<String>,
    charsets: BTreeSet<String>,
    encodings: BTreeSet<String>,
    lf: bool,
    crlf: bool,
    folder_sets: BTreeMap<String, u64>,
    delivered_to: BTreeMap<String, u64>,
    to: BTreeMap<String, u64>,
}

impl MailScan {
    fn new(resume: &Resume) -> Self {
        Self {
            messages: resume.messages,
            skip_left: resume.messages,
            domains: resume.domains.clone(),
            header_names: BTreeSet::new(),
            charsets: BTreeSet::new(),
            encodings: BTreeSet::new(),
            lf: false,
            crlf: false,
            folder_sets: resume.folder_sets.clone(),
            delivered_to: BTreeMap::new(),
            to: BTreeMap::new(),
        }
    }

    fn read<R: Read>(&mut self, entry: R, pause: &mut dyn FnMut() -> bool) -> Result<bool, String> {
        let base = self.messages;
        let mut scan = MboxScan::new(entry, self.skip_left);
        let paused = loop {
            if pause() {
                break true;
            }
            let step = scan
                .pull(CHUNK, &mut || false)
                .map_err(|_| INCOMPLETE.to_owned())?;
            self.messages = base + scan.scan.messages;
            self.merge(&scan.scan);
            if step != Pull::Chunk {
                break false;
            }
        };
        self.skip_left = scan.remaining_skip();
        self.messages = base + scan.scan.messages;
        for (key, count) in &scan.scan.folder_sets {
            *self.folder_sets.entry(key.clone()).or_default() += count;
        }
        for (key, count) in &scan.scan.delivered_to {
            *self.delivered_to.entry(key.clone()).or_default() += count;
        }
        for (key, count) in &scan.scan.to {
            *self.to.entry(key.clone()).or_default() += count;
        }
        Ok(paused)
    }

    fn merge(&mut self, scan: &HeaderScan) {
        self.domains.extend(scan.domains.iter().cloned());
        self.header_names.extend(scan.header_names.iter().cloned());
        self.charsets.extend(scan.charsets.iter().cloned());
        self.encodings.extend(scan.encodings.iter().cloned());
        self.lf = self.lf || scan.lf;
        self.crlf = self.crlf || scan.crlf;
    }
}

/// Walk mail headers in the archive. `skip` messages are passed over.
/// Returns how many messages were passed (including the skip) and whether it paused.
/// Bodies are not kept.
pub fn scan_mail(
    files: &mut [File],
    kind: &str,
    skip: u64,
    pause: &mut dyn FnMut() -> bool,
    progress: &mut dyn FnMut(u64),
    visit: &mut dyn FnMut(&MessageHeaders),
) -> Result<(u64, bool), String> {
    if pause() {
        return Ok((skip, true));
    }
    let mut plans: Vec<Vec<Listed>> = Vec::new();
    let mut saw_takeout = false;
    for file in files.iter_mut() {
        file.seek(SeekFrom::Start(0))
            .map_err(|_| INCOMPLETE.to_owned())?;
        let part = match kind {
            "zip" => list_zip(file)?,
            _ => list_tgz(file)?,
        };
        if part
            .iter()
            .any(|item| item.path.split('/').any(|p| p == "Takeout"))
        {
            saw_takeout = true;
        }
        plans.push(part);
        file.seek(SeekFrom::Start(0))
            .map_err(|_| INCOMPLETE.to_owned())?;
    }
    if !saw_takeout {
        return Err(NOT_TAKEOUT.to_owned());
    }

    let mut pass = HeaderPass {
        seen: 0,
        skip_left: skip,
    };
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
                    if item.class != Some(Class::Mail) {
                        continue;
                    }
                    let entry = archive
                        .by_index(item.index)
                        .map_err(|_| INCOMPLETE.to_owned())?;
                    paused = pass.read(entry, pause, progress, visit)?;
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
                    if classify(&path) != Some(Class::Mail) {
                        continue;
                    }
                    paused = pass.read(&mut entry, pause, progress, visit)?;
                }
            }
        }
    }
    Ok((pass.seen, paused))
}

struct HeaderPass {
    seen: u64,
    skip_left: u64,
}

impl HeaderPass {
    fn read<R: Read>(
        &mut self,
        entry: R,
        pause: &mut dyn FnMut() -> bool,
        progress: &mut dyn FnMut(u64),
        visit: &mut dyn FnMut(&MessageHeaders),
    ) -> Result<bool, String> {
        let base = self.seen;
        let skip_before = self.skip_left;
        let mut scan = MboxScan::new(entry, self.skip_left);
        let paused = loop {
            let step = scan
                .pull_visiting(CHUNK, pause, visit)
                .map_err(|_| INCOMPLETE.to_owned())?;
            let skipped = skip_before - scan.remaining_skip();
            self.seen = base + skipped + scan.scan.messages;
            self.skip_left = scan.remaining_skip();
            progress(self.seen);
            if step == Pull::Paused {
                break true;
            }
            if step != Pull::Chunk {
                break false;
            }
        };
        Ok(paused)
    }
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

fn list_zip(file: &mut File) -> Result<Vec<Listed>, String> {
    let mut archive = ZipArchive::new(file).map_err(|_| INCOMPLETE.to_owned())?;
    let mut out = Vec::new();
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|_| INCOMPLETE.to_owned())?;
        if entry.is_dir() {
            continue;
        }
        let path = check_path(entry.name())?;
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

fn list_tgz(file: &mut File) -> Result<Vec<Listed>, String> {
    let mut archive = Archive::new(GzDecoder::new(file));
    let entries = archive.entries().map_err(|_| INCOMPLETE.to_owned())?;
    let mut out = Vec::new();
    for (index, entry) in entries.enumerate() {
        let entry = entry.map_err(|_| INCOMPLETE.to_owned())?;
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
    let mut line = String::new();
    let (mut calendar, mut events) = (false, 0u64);
    loop {
        line.clear();
        if reader
            .read_line(&mut line)
            .map_err(|_| INCOMPLETE.to_owned())?
            == 0
        {
            break;
        }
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

fn classify(path: &str) -> Option<Class> {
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

fn check_path(name: &str) -> Result<String, String> {
    let name = name.replace('\\', "/");
    if name.starts_with('/') || name.split('/').any(|part| part == "..") || name.contains('\0') {
        return Err(ESCAPES.to_owned());
    }
    Ok(name)
}

fn sibling_paths(path: &Path) -> Result<Vec<std::path::PathBuf>, String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| "Choose an archive file, not a folder.".to_owned())?;
    let Some((head, _n, ext)) = split_part(&name) else {
        return Ok(vec![path.to_owned()]);
    };
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut found = Vec::new();
    for entry in std::fs::read_dir(parent).map_err(|_| INCOMPLETE.to_owned())? {
        let entry = entry.map_err(|_| INCOMPLETE.to_owned())?;
        let sibling = entry.file_name().to_string_lossy().into_owned();
        if let Some((sib_head, n, sib_ext)) = split_part(&sibling) {
            if sib_head.eq_ignore_ascii_case(&head) && sib_ext == ext {
                found.push((n, entry.path()));
            }
        }
    }
    found.sort_by_key(|(n, _)| *n);
    if found.is_empty() {
        return Ok(vec![path.to_owned()]);
    }
    let max = found.last().map(|(n, _)| *n).unwrap_or(1);
    for expected in 1..=max {
        if !found.iter().any(|(n, _)| *n == expected) {
            return Err(format!("Part {expected} of {max} is missing."));
        }
    }
    Ok(found.into_iter().map(|(_, path)| path).collect())
}

fn split_part(name: &str) -> Option<(String, u32, String)> {
    let lower = name.to_ascii_lowercase();
    let (stem, ext) = if let Some(stem) = lower.strip_suffix(".tar.gz") {
        (stem, "tar.gz")
    } else if let Some(stem) = lower.strip_suffix(".tgz") {
        (stem, "tgz")
    } else {
        let stem = lower.strip_suffix(".zip")?;
        (stem, "zip")
    };
    let (head, num) = stem.rsplit_once('-')?;
    if num.len() != 3 || !num.chars().all(|c| c.is_ascii_digit()) || head.is_empty() {
        return None;
    }
    let n: u32 = num.parse().ok()?;
    if n == 0 {
        return None;
    }
    Some((head.to_owned(), n, ext.to_owned()))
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
}
