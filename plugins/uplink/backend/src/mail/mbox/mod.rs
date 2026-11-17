//! Header-only mbox reading. Message bodies are counted for size and then
//! discarded. Nothing here keeps a header value except the sender's domain,
//! which is the service estimate, and the folder names from Gmail's labels,
//! for the move (GM-07).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufReader, Read};

use crate::mail::headers::{first_address, sender_domain};
use crate::mail::limits::{keep, read_line_capped, tally, MAX_HEADER_BLOCK, MAX_LINE};

pub(crate) mod messages;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderScan {
    pub messages: u64,
    pub domains: BTreeSet<String>,
    pub header_names: BTreeSet<String>,
    pub charsets: BTreeSet<String>,
    pub encodings: BTreeSet<String>,
    pub lf: bool,
    pub crlf: bool,
    pub bytes: u64,
    /// Messages per set of folders, keyed by `folder_key`.
    pub folder_sets: BTreeMap<String, u64>,
    /// How often each address appears as Delivered-To, then as To. The most
    /// common one is the user's own Gmail address, for the notice (GM-20).
    pub delivered_to: BTreeMap<String, u64>,
    pub to: BTreeMap<String, u64>,
}

impl HeaderScan {
    /// A scan with nothing read yet.
    pub fn new() -> Self {
        Self {
            messages: 0,
            domains: BTreeSet::new(),
            header_names: BTreeSet::new(),
            charsets: BTreeSet::new(),
            encodings: BTreeSet::new(),
            lf: false,
            crlf: false,
            bytes: 0,
            folder_sets: BTreeMap::new(),
            delivered_to: BTreeMap::new(),
            to: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pull {
    /// More of the file is left.
    Chunk,
    Eof,
    /// `pause` returned true between messages.
    Paused,
}

/// One message's unfolded headers. The body is not included.
pub type MessageHeaders = [(String, String)];

/// Stream an mbox. `skip` messages are passed over and not recorded.
/// Each `pull` then records up to `limit` more.
pub struct MboxScan<R> {
    reader: BufReader<R>,
    /// A line read ahead, with its full length before any cut.
    pending: Option<(Vec<u8>, u64)>,
    skip_left: u64,
    pub scan: HeaderScan,
}

impl<R: Read> MboxScan<R> {
    /// Read `reader`, passing over the first `skip` messages, which a
    /// resumed job has already counted.
    pub fn new(reader: R, skip: u64) -> Self {
        Self {
            reader: BufReader::new(reader),
            pending: None,
            skip_left: skip,
            scan: HeaderScan::new(),
        }
    }

    pub fn remaining_skip(&self) -> u64 {
        self.skip_left
    }

    pub fn pull(&mut self, limit: u64, pause: &mut dyn FnMut() -> bool) -> std::io::Result<Pull> {
        self.pull_visiting(limit, pause, &mut |_| {})
    }

    /// Like `pull`, and calls `visit` with each recorded message's headers.
    /// Skipped messages are not visited. The body is still discarded.
    pub fn pull_visiting(
        &mut self,
        limit: u64,
        pause: &mut dyn FnMut() -> bool,
        visit: &mut dyn FnMut(&MessageHeaders),
    ) -> std::io::Result<Pull> {
        let mut recorded = 0u64;
        loop {
            if recorded >= limit {
                return Ok(Pull::Chunk);
            }
            if pause() {
                return Ok(Pull::Paused);
            }
            let Some(from_len) = self.next_from_line()? else {
                return Ok(Pull::Eof);
            };
            self.scan.bytes += from_len;
            let headers = self.read_headers()?;
            if self.skip_left > 0 {
                self.skip_left -= 1;
                self.skip_body()?;
                continue;
            }
            self.record(&headers);
            visit(&headers);
            self.skip_body()?;
            recorded += 1;
            self.scan.messages += 1;
        }
    }

    fn record(&mut self, headers: &[(String, String)]) {
        let labels = headers
            .iter()
            .find(|(name, _)| name == "x-gmail-labels")
            .map(|(_, value)| value.as_str())
            .unwrap_or("");
        tally(
            &mut self.scan.folder_sets,
            &folder_key(&folders_of(labels)),
            1,
        );
        for (name, value) in headers {
            if name == "delivered-to" || name == "to" {
                if let Some(address) = first_address(value) {
                    let counts = if name == "to" {
                        &mut self.scan.to
                    } else {
                        &mut self.scan.delivered_to
                    };
                    tally(counts, &address, 1);
                }
            }
            keep(&mut self.scan.header_names, name.clone());
            if name == "from" {
                if let Some(domain) = sender_domain(value) {
                    keep(&mut self.scan.domains, domain);
                }
            } else if name == "content-type" {
                if let Some(charset) = token_after(value, "charset") {
                    keep(&mut self.scan.charsets, charset);
                }
            } else if name == "content-transfer-encoding" {
                let encoding = value
                    .split(';')
                    .next()
                    .unwrap_or(value)
                    .trim()
                    .to_ascii_lowercase();
                if !encoding.is_empty() {
                    keep(&mut self.scan.encodings, encoding);
                }
            }
        }
    }

    fn read_headers(&mut self) -> std::io::Result<Vec<(String, String)>> {
        let mut lines = Vec::new();
        let mut kept = 0usize;
        while let Some((line, len)) = self.read_line()? {
            if starts_with_from(&line) {
                // A message with no blank line ends at the next one.
                self.pending = Some((line, len));
                break;
            }
            self.scan.bytes += len;
            if line == b"\n" || line == b"\r\n" || line.is_empty() {
                break;
            }
            if kept < MAX_HEADER_BLOCK {
                kept += line.len();
                lines.push(String::from_utf8_lossy(strip_ending(&line)).into_owned());
            }
        }
        Ok(unfold(&lines))
    }

    fn skip_body(&mut self) -> std::io::Result<()> {
        loop {
            let Some((line, len)) = self.read_line()? else {
                return Ok(());
            };
            if starts_with_from(&line) {
                self.pending = Some((line, len));
                return Ok(());
            }
            self.scan.bytes += len;
        }
    }

    /// The length of the next `From ` line, skipping anything before it.
    fn next_from_line(&mut self) -> std::io::Result<Option<u64>> {
        loop {
            let Some((line, len)) = self.read_line()? else {
                return Ok(None);
            };
            if starts_with_from(&line) {
                return Ok(Some(len));
            }
            self.scan.bytes += len;
        }
    }

    /// The next line, cut to `MAX_LINE`, with its full length.
    fn read_line(&mut self) -> std::io::Result<Option<(Vec<u8>, u64)>> {
        if let Some((line, len)) = self.pending.take() {
            note_ending(&line, &mut self.scan);
            return Ok(Some((line, len)));
        }
        let mut buf = Vec::new();
        let n = read_line_capped(&mut self.reader, &mut buf, MAX_LINE)?;
        if n == 0 {
            return Ok(None);
        }
        note_ending(&buf, &mut self.scan);
        Ok(Some((buf, n as u64)))
    }
}

fn note_ending(line: &[u8], scan: &mut HeaderScan) {
    if line.ends_with(b"\r\n") {
        scan.crlf = true;
    } else if line.ends_with(b"\n") {
        scan.lf = true;
    }
}

fn strip_ending(line: &[u8]) -> &[u8] {
    if let Some(stripped) = line.strip_suffix(b"\r\n") {
        stripped
    } else if let Some(stripped) = line.strip_suffix(b"\n") {
        stripped
    } else {
        line
    }
}

fn starts_with_from(line: &[u8]) -> bool {
    line.starts_with(b"From ")
}

/// Join a header's folded lines into name and value pairs.
pub(crate) fn unfold<L: AsRef<str>>(lines: &[L]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in lines {
        let line = line.as_ref();
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some((_, value)) = out.last_mut() {
                value.push(' ');
                value.push_str(line.trim());
            }
        } else if let Some((name, value)) = line.split_once(':') {
            out.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
        }
    }
    out
}

/// IMAP flags for a message from its labels: read unless Unread, and
/// flagged when Starred.
pub fn flags_of(labels: &str) -> String {
    let has = |name: &str| {
        labels
            .split(',')
            .any(|l| l.trim().trim_matches('"') == name)
    };
    let mut flags = Vec::new();
    if !has("Unread") {
        flags.push("\\Seen");
    }
    if has("Starred") {
        flags.push("\\Flagged");
    }
    format!("({})", flags.join(" "))
}

/// An RFC 5322 date as an IMAP date-time, such as
/// `28-Oct-2026 00:00:00 +0000`. None when it does not parse.
pub fn imap_date(date: &str) -> Option<String> {
    let rest = match date.split_once(',') {
        Some((_, rest)) => rest,
        None => date,
    };
    let parts: Vec<&str> = rest.split_whitespace().collect();
    let [day, month, year, time, zone, ..] = parts.as_slice() else {
        return None;
    };
    let day: u32 = day.parse().ok()?;
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .into_iter()
    .find(|m| m.eq_ignore_ascii_case(month))?;
    let year: u32 = year.parse().ok()?;
    let time_ok = time.len() == 8
        && time
            .split(':')
            .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_digit()));
    let zone_ok = zone.len() == 5
        && zone.starts_with(['+', '-'])
        && zone[1..].chars().all(|c| c.is_ascii_digit());
    if !(1..=31).contains(&day) || !time_ok || !zone_ok {
        return None;
    }
    Some(format!("{day:02}-{month}-{year} {time} {zone}"))
}

/// Gmail labels that are not folders: they mark a message, and every message
/// with them is also in a folder.
fn is_flag(label: &str) -> bool {
    matches!(
        label,
        "All Mail" | "Important" | "Starred" | "Unread" | "Opened"
    ) || label.starts_with("Category ")
}

/// The folders a message is in, from its `X-Gmail-Labels` value. A message
/// with no folder label is Archived. Labels are split on commas outside
/// double quotes.
pub fn folders_of(labels: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for c in labels.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut current)),
            c => current.push(c),
        }
    }
    out.push(current);
    let mut folders: Vec<String> = out
        .into_iter()
        .map(|label| label.trim().to_owned())
        .filter(|label| !label.is_empty() && !is_flag(label))
        .collect();
    folders.sort();
    folders.dedup();
    if folders.is_empty() {
        folders.push("Archived".to_owned());
    }
    folders
}

/// One string per set of folders. The unit separator cannot be in a label.
pub fn folder_key(folders: &[String]) -> String {
    folders.join("\u{1f}")
}

pub fn folders_in_key(key: &str) -> Vec<String> {
    key.split('\u{1f}').map(str::to_owned).collect()
}

fn token_after(value: &str, key: &str) -> Option<String> {
    let lower = value.to_ascii_lowercase();
    let idx = lower.find(key)?;
    let after = value[idx + key.len()..].trim_start();
    let after = after.trim_start_matches('=').trim();
    let token = after
        .trim_start_matches('"')
        .split(['"', ';', ' ', '\t'])
        .next()
        .unwrap_or("")
        .trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_ascii_lowercase())
    }
}

/// The word for what line endings a file used.
pub fn line_endings(lf: bool, crlf: bool) -> &'static str {
    match (lf, crlf) {
        (true, true) => "mixed",
        (false, true) => "crlf",
        (true, false) => "lf",
        (false, false) => "none",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ten_senders() -> Vec<u8> {
        std::fs::read(crate::fixture("mbox-ten-senders.mbox")).unwrap()
    }

    #[test]
    fn labels_become_folders_and_flags_are_dropped() {
        assert_eq!(
            folders_of("Important,Inbox,Category Updates,Receipts,Opened"),
            ["Inbox", "Receipts"]
        );
        assert_eq!(folders_of("All Mail,Starred"), ["Archived"]);
        assert_eq!(folders_of(""), ["Archived"]);
        assert_eq!(
            folders_of("Inbox,\"Trips, 2026\",Inbox"),
            ["Inbox", "Trips, 2026"]
        );
        let key = folder_key(&folders_of("Sent,Work/Projects"));
        assert_eq!(folders_in_key(&key), ["Sent", "Work/Projects"]);
    }

    #[test]
    fn long_lines_are_cut_but_counted_in_full() {
        let long = "x".repeat(MAX_LINE * 3);
        let raw = format!(
            "From a\nFrom: A <a@one.example.test>\nX-Long: {long}\nFrom b\nFrom: B <b@two.example.test>\n\n{long}\n"
        );
        let mut scan = MboxScan::new(raw.as_bytes(), 0);
        let mut longest = 0;
        scan.pull_visiting(10, &mut || false, &mut |headers| {
            longest = longest.max(headers.iter().map(|(_, v)| v.len()).max().unwrap_or(0));
        })
        .unwrap();
        assert_eq!(scan.scan.messages, 2);
        assert_eq!(scan.scan.bytes, raw.len() as u64);
        assert!(longest <= MAX_LINE);
        assert!(scan.scan.domains.contains("two.example.test"));
    }

    #[test]
    fn headers_are_counted_and_bodies_are_not_kept() {
        let raw = ten_senders();
        let mut scan = MboxScan::new(&raw[..], 0);
        assert_eq!(scan.pull(11, &mut || false).unwrap(), Pull::Eof);
        assert_eq!(scan.scan.messages, 10);
        assert_eq!(scan.scan.domains.len(), 10);
        assert!(scan.scan.domains.contains("s3.example.test"));
        assert!(scan.scan.header_names.contains("from"));
        assert!(scan.scan.header_names.contains("subject"));
        assert!(scan.scan.charsets.contains("utf-8"));
        assert!(scan.scan.encodings.contains("7bit"));
        assert!(scan.scan.crlf);
        assert!(!format!("{:?}", scan.scan).contains("DLPH-CANARY-BODY"));
    }

    #[test]
    fn a_folded_from_header_still_yields_the_domain() {
        let raw = "From a@people.example.test Mon Oct 28 00:00:00 2026\nFrom: Mara\n Lindqvist <mara@gmail.test>\n\nbody\n";
        let mut scan = MboxScan::new(raw.as_bytes(), 0);
        assert_eq!(scan.pull(5, &mut || false).unwrap(), Pull::Eof);
        assert_eq!(scan.scan.messages, 1);
        assert!(scan.scan.domains.contains("gmail.test"));
        assert!(scan.scan.lf);
    }

    #[test]
    fn skip_then_pause_then_the_rest() {
        let raw = ten_senders();
        let mut scan = MboxScan::new(&raw[..], 4);
        assert_eq!(scan.pull(3, &mut || false).unwrap(), Pull::Chunk);
        assert_eq!(scan.scan.messages, 3);
        assert_eq!(scan.scan.domains.len(), 3);
        let mut stop = true;
        assert_eq!(
            scan.pull(10, &mut || std::mem::replace(&mut stop, false))
                .unwrap(),
            Pull::Paused
        );
        let mut rest = MboxScan::new(&raw[..], 7);
        assert_eq!(rest.pull(10, &mut || false).unwrap(), Pull::Eof);
        assert_eq!(rest.scan.messages, 3);
        assert_eq!(rest.scan.domains.len(), 3);
    }

    /// One mbox message from `host` with these extra header lines and body.
    fn message(n: usize, host: &str, headers: &str, body: &str) -> String {
        format!(
            "From a{n}@{host} Mon Oct 28 00:00:00 2026\nFrom: Sender <a{n}@{host}>\nSubject: Note {n}\n{headers}\n{body}\n\n"
        )
    }

    /// The `mbox` and message cases that the count
    /// rests on (R-GM-45, R-GM-46): each stored message is counted once, whatever
    /// its headers hold. Values are restated here, never stored.
    #[test]
    fn each_mbox_and_message_class_counts_every_stored_message() {
        let huge_block = format!("X-Pad: {}\n", "p".repeat(1000)).repeat(1024);
        let received = "Received: from relay.test by mx.test\n".repeat(5_000);
        let long_subject = format!("Subject: {}\n", "s".repeat(64 * 1024));
        let rows: Vec<(&str, Vec<u8>, u64)> = vec![
            (
                "mbox / From at a body line start (quoted)",
                [
                    message(1, "quoted.test", "", ">From the desk of the editor\n>>From an older note"),
                    message(2, "quoted.test", "", "plain"),
                ]
                .concat()
                .into_bytes(),
                2,
            ),
            (
                "mbox / Cut short",
                [message(1, "cut.test", "", "whole"), "From a2@cut.test Mon Oct 28 00:00:00 2026\nFrom: Sen".to_owned()]
                    .concat()
                    .into_bytes(),
                2,
            ),
            (
                "message / Wrong or mixed charsets",
                [
                    message(1, "charset.test", "Content-Type: text/plain; charset=UTF-8\n", "Gr\u{fc}\u{df}e"),
                    message(2, "charset.test", "Content-Type: text/plain; charset=ISO-2022-JP\n", "plain"),
                ]
                .concat()
                .into_bytes()
                .into_iter()
                .chain(b"From a3@charset.test Mon Oct 28 00:00:00 2026\nFrom: Gr\xFC\xDFe <a3@charset.test>\nSubject: Re\xE7u\n\nbody\n\n".iter().copied())
                .collect(),
                3,
            ),
            (
                "message / Origin missing or odd",
                [
                    "From x Mon Oct 28 00:00:00 2026\nSubject: No From\n\nbody\n\n".to_owned(),
                    "From x Mon Oct 28 00:00:00 2026\nFrom: Team: a@group.test, b@group.test;\n\nbody\n\n".to_owned(),
                    "From x Mon Oct 28 00:00:00 2026\nFrom: a@obsolete.test (Obsolete Form)\n\nbody\n\n".to_owned(),
                    "From x Mon Oct 28 00:00:00 2026\nSender: bulk@sender-only.test\n\nbody\n\n".to_owned(),
                ]
                .concat()
                .into_bytes(),
                4,
            ),
            (
                "message / Huge headers",
                [
                    message(1, "huge.test", &huge_block, "body"),
                    message(2, "huge.test", &received, "body"),
                    message(3, "huge.test", &long_subject, "body"),
                ]
                .concat()
                .into_bytes(),
                3,
            ),
            (
                "message / Message-ID missing or shared",
                [
                    message(1, "ids.test", "", "no id"),
                    message(2, "ids.test", "Message-ID: <same@ids.test>\n", "stored twice"),
                    message(2, "ids.test", "Message-ID: <same@ids.test>\n", "stored twice"),
                    message(3, "ids.test", "Message-ID: <shared@ids.test>\n", "one"),
                    message(4, "ids.test", "Message-ID: <shared@ids.test>\n", "another"),
                ]
                .concat()
                .into_bytes(),
                5,
            ),
            (
                "message / No or bad Date",
                [
                    message(1, "dates.test", "", "no date"),
                    message(2, "dates.test", "Date:\n", "empty"),
                    message(3, "dates.test", "Date: someday\n", "bad"),
                ]
                .concat()
                .into_bytes(),
                3,
            ),
        ];
        for (class, raw, want) in rows {
            let mut scan = MboxScan::new(&raw[..], 0);
            assert_eq!(
                scan.pull(u64::MAX, &mut || false).unwrap(),
                Pull::Eof,
                "{class}"
            );
            assert_eq!(scan.scan.messages, want, "{class}");
            assert_eq!(
                scan.scan.bytes,
                raw.len() as u64,
                "{class}: every byte read"
            );
        }
    }

    #[test]
    fn an_empty_file_has_no_messages() {
        let mut scan = MboxScan::new(&b""[..], 0);
        assert_eq!(scan.pull(5, &mut || false).unwrap(), Pull::Eof);
        assert_eq!(scan.scan.messages, 0);
    }
}
