//! The header-only passes over every mailbox in an archive: the counts for
//! the Takeout read, and the visiting pass the service scan uses.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use flate2::read::GzDecoder;
use tar::Archive;
use zip::ZipArchive;

use crate::archive::{
    check_path, classify, list_tgz, list_zip, Class, Listed, Resume, CHUNK, INCOMPLETE, NOT_TAKEOUT,
};
use crate::mbox::{HeaderScan, MboxScan, MessageHeaders, Pull};

/// The running totals of a header-only read of every mailbox.
pub(crate) struct MailScan {
    pub(crate) messages: u64,
    pub(crate) skip_left: u64,
    pub(crate) domains: BTreeSet<String>,
    pub(crate) header_names: BTreeSet<String>,
    pub(crate) charsets: BTreeSet<String>,
    pub(crate) encodings: BTreeSet<String>,
    pub(crate) lf: bool,
    pub(crate) crlf: bool,
    pub(crate) folder_sets: BTreeMap<String, u64>,
    pub(crate) delivered_to: BTreeMap<String, u64>,
    pub(crate) to: BTreeMap<String, u64>,
}

impl MailScan {
    /// Start from a paused read's counts.
    pub(crate) fn new(resume: &Resume) -> Self {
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

    /// Read one mailbox's headers. Returns true when `pause` stopped it.
    pub(crate) fn read<R: Read>(
        &mut self,
        entry: R,
        pause: &mut dyn FnMut() -> bool,
    ) -> Result<bool, String> {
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

    /// Add one mailbox's names, charsets, and endings.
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

/// Where a visiting pass over every mailbox has got to.
struct HeaderPass {
    seen: u64,
    skip_left: u64,
}

impl HeaderPass {
    /// Visit one mailbox's headers. Returns true when `pause` stopped it.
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
