//! The header-only passes over every mailbox in an archive: the counts for
//! the Takeout read, and the visiting pass the service scan uses.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::Read;

use dealphabet_plugin_api::PluginError;

use crate::mail::limits::{keep, tally};
use crate::mail::mbox::{HeaderScan, MboxScan, MessageHeaders, Pull};
use crate::takeout::archive::{each_entry, ArchiveKind, Class, Resume, CHUNK, INCOMPLETE};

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
            if step != Pull::Chunk {
                break false;
            }
        };
        self.skip_left = scan.remaining_skip();
        self.messages = base + scan.scan.messages;
        for (key, count) in &scan.scan.folder_sets {
            tally(&mut self.folder_sets, key, *count);
        }
        for (key, count) in &scan.scan.delivered_to {
            tally(&mut self.delivered_to, key, *count);
        }
        for (key, count) in &scan.scan.to {
            tally(&mut self.to, key, *count);
        }
        self.merge(scan.scan);
        Ok(paused)
    }

    /// Add one finished mailbox's names, charsets, and endings.
    fn merge(&mut self, scan: HeaderScan) {
        scan.domains
            .into_iter()
            .for_each(|v| keep(&mut self.domains, v));
        scan.header_names
            .into_iter()
            .for_each(|v| keep(&mut self.header_names, v));
        scan.charsets
            .into_iter()
            .for_each(|v| keep(&mut self.charsets, v));
        scan.encodings
            .into_iter()
            .for_each(|v| keep(&mut self.encodings, v));
        self.lf = self.lf || scan.lf;
        self.crlf = self.crlf || scan.crlf;
    }
}

/// Walk mail headers in the archive. `skip` messages are passed over.
/// Returns how many messages were passed (including the skip) and whether it paused.
/// Bodies are not kept.
pub fn scan_mail(
    files: &mut [File],
    kind: ArchiveKind,
    skip: u64,
    pause: &mut dyn FnMut() -> bool,
    progress: &mut dyn FnMut(u64),
    visit: &mut dyn FnMut(&MessageHeaders),
) -> Result<(u64, bool), PluginError> {
    if pause() {
        return Ok((skip, true));
    }
    let mut pass = HeaderPass {
        seen: 0,
        skip_left: skip,
    };
    let paused = each_entry(files, kind, Class::Mail, &mut |_, entry| {
        Ok(pass.read(entry, pause, progress, visit)?)
    })?;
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
