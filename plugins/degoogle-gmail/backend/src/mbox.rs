//! Header-only mbox reading. Message bodies are counted for size and then
//! discarded. Nothing here keeps a header value except the sender's domain,
//! which is the service estimate, and the folder names from Gmail's labels,
//! for the move (GM-07).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read};

use crate::limits::{read_line_capped, MAX_HEADER_BLOCK, MAX_LINE, MAX_MESSAGE};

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
        *self
            .scan
            .folder_sets
            .entry(folder_key(&folders_of(labels)))
            .or_default() += 1;
        for (name, value) in headers {
            if name == "delivered-to" || name == "to" {
                if let Some(address) = first_address(value) {
                    let counts = if name == "to" {
                        &mut self.scan.to
                    } else {
                        &mut self.scan.delivered_to
                    };
                    *counts.entry(address).or_default() += 1;
                }
            }
            self.scan.header_names.insert(name.clone());
            if name == "from" {
                if let Some(domain) = sender_domain(value) {
                    self.scan.domains.insert(domain);
                }
            } else if name == "content-type" {
                if let Some(charset) = token_after(value, "charset") {
                    self.scan.charsets.insert(charset);
                }
            } else if name == "content-transfer-encoding" {
                let encoding = value
                    .split(';')
                    .next()
                    .unwrap_or(value)
                    .trim()
                    .to_ascii_lowercase();
                if !encoding.is_empty() {
                    self.scan.encodings.insert(encoding);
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

pub(crate) fn unfold(lines: &[String]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in lines {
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

/// Where a copy has got to: messages passed, messages written, and bytes
/// written. A checkpoint stores these so a resume can carry on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CopyMark {
    pub seen: u64,
    pub written: u64,
    pub bytes: u64,
}

/// An mbox read in pieces of at most `MAX_LINE` bytes, each ending at a
/// newline if one comes first, so a line of any length costs no more memory
/// than that.
struct Pieces<R> {
    reader: BufReader<R>,
    piece: Vec<u8>,
    /// `piece` starts a line. `From ` further along a long line starts nothing.
    starts_line: bool,
}

impl<R: Read> Pieces<R> {
    fn new(reader: R) -> Self {
        Self {
            reader: BufReader::new(reader),
            piece: Vec::new(),
            starts_line: true,
        }
    }

    /// Read the next piece. False at the end of the file.
    fn advance(&mut self) -> std::io::Result<bool> {
        self.starts_line = self.piece.is_empty() || self.piece.ends_with(b"\n");
        self.piece.clear();
        let mut limited = (&mut self.reader).take(MAX_LINE as u64);
        Ok(limited.read_until(b'\n', &mut self.piece)? > 0)
    }

    fn at_from(&self) -> bool {
        self.starts_line && starts_with_from(&self.piece)
    }
}

/// Read a message's headers into `head` and `lines`, after its `From ` line,
/// up to the blank line or until `MAX_HEADER_BLOCK` is held. Returns false
/// when the message ended there.
fn read_head<R: Read>(
    pieces: &mut Pieces<R>,
    head: &mut Vec<u8>,
    lines: &mut Vec<String>,
) -> std::io::Result<bool> {
    while head.len() < MAX_HEADER_BLOCK {
        if !pieces.advance()? || pieces.at_from() {
            return Ok(false);
        }
        head.extend_from_slice(&pieces.piece);
        if pieces.starts_line {
            let line = strip_ending(&pieces.piece);
            if line.is_empty() {
                break;
            }
            lines.push(String::from_utf8_lossy(line).into_owned());
        }
    }
    Ok(true)
}

/// Copy whole messages from one mbox to `out`, byte for byte, keeping those
/// whose folders `keep` accepts. The first `skip` messages are passed over.
/// `checkpoint` runs every `every` messages, after `out` is flushed. Returns
/// true when `pause` stopped it between messages.
///
/// A message of any size is copied whole: only its headers are held, to read
/// its labels, and the rest goes straight to `out` in pieces. A label past
/// the first `MAX_HEADER_BLOCK` bytes is not seen.
#[allow(clippy::too_many_arguments)]
pub fn copy_messages<R: Read>(
    reader: R,
    skip: &mut u64,
    mark: &mut CopyMark,
    every: u64,
    pause: &mut dyn FnMut() -> bool,
    keep: &mut dyn FnMut(&[String]) -> bool,
    out: &mut dyn std::io::Write,
    checkpoint: &mut dyn FnMut(CopyMark) -> std::io::Result<()>,
) -> std::io::Result<bool> {
    let mut pieces = Pieces::new(reader);
    // True when `pieces` holds the next message's `From ` line.
    let mut at_from = false;
    loop {
        while !at_from {
            if !pieces.advance()? {
                return Ok(false);
            }
            at_from = pieces.at_from();
        }
        if pause() {
            return Ok(true);
        }
        let mut head = pieces.piece.clone();
        let mut header_lines: Vec<String> = Vec::new();
        let mut more = read_head(&mut pieces, &mut head, &mut header_lines)?;
        let skipped = *skip > 0;
        let write = if skipped {
            *skip -= 1;
            false
        } else {
            mark.seen += 1;
            let labels = unfold(&header_lines)
                .into_iter()
                .find(|(name, _)| name == "x-gmail-labels")
                .map(|(_, value)| value)
                .unwrap_or_default();
            keep(&folders_of(&labels))
        };
        if write {
            out.write_all(&head)?;
            mark.bytes += head.len() as u64;
        }
        while more {
            more = pieces.advance()? && !pieces.at_from();
            if more && write {
                out.write_all(&pieces.piece)?;
                mark.bytes += pieces.piece.len() as u64;
            }
        }
        at_from = pieces.at_from();
        if skipped {
            continue;
        }
        if write {
            mark.written += 1;
        }
        if every > 0 && mark.seen.is_multiple_of(every) {
            out.flush()?;
            checkpoint(*mark)?;
        }
    }
}

/// One message from an mbox, for the IMAP copy.
pub struct RawMessage<'a> {
    /// The `X-Gmail-Labels` value, as written.
    pub labels: &'a str,
    /// The `Date` header value, if any.
    pub date: Option<&'a str>,
    /// The message without the mbox `From ` line, one level of `>From `
    /// quoting removed, and every line ending CRLF, as IMAP wants it.
    /// Empty when `too_big` is set.
    pub bytes: Vec<u8>,
    /// The message is larger than `MAX_MESSAGE` and was not kept.
    pub too_big: bool,
}

/// Visit each message after the first `skip`. `visit` returns false to
/// stop. Returns true when `pause` stopped it between messages. A message
/// over `MAX_MESSAGE` is visited with `too_big` set and no bytes.
pub fn each_message<R: Read>(
    reader: R,
    skip: &mut u64,
    seen: &mut u64,
    pause: &mut dyn FnMut() -> bool,
    visit: &mut dyn FnMut(RawMessage<'_>) -> std::io::Result<bool>,
) -> std::io::Result<bool> {
    let mut reader = BufReader::new(reader);
    let mut line = Vec::new();
    // True when the last line read was the next message's `From ` line.
    let mut at_from = false;
    loop {
        if !at_from {
            loop {
                line.clear();
                if read_line_capped(&mut reader, &mut line, MAX_LINE)? == 0 {
                    return Ok(false);
                }
                if starts_with_from(&line) {
                    break;
                }
            }
        }
        at_from = false;
        if pause() {
            return Ok(true);
        }
        let mut bytes = Vec::new();
        let mut too_big = false;
        let mut header_lines: Vec<String> = Vec::new();
        let mut header_kept = 0usize;
        let mut in_headers = true;
        loop {
            line.clear();
            // Room for the rest of the message; past it, lines are only scanned.
            let room = if too_big {
                MAX_LINE
            } else {
                MAX_MESSAGE.saturating_sub(bytes.len()).max(MAX_LINE)
            };
            let len = read_line_capped(&mut reader, &mut line, room)?;
            if len == 0 {
                break;
            }
            if starts_with_from(&line) {
                at_from = true;
                break;
            }
            let body = strip_ending(&line);
            if in_headers {
                if body.is_empty() {
                    in_headers = false;
                } else if header_kept < MAX_HEADER_BLOCK {
                    let kept = &body[..body.len().min(MAX_LINE)];
                    header_kept += kept.len();
                    header_lines.push(String::from_utf8_lossy(kept).into_owned());
                }
            }
            if too_big {
                continue;
            }
            let body = if body.starts_with(b">From ") {
                &body[1..]
            } else {
                body
            };
            if len > room || bytes.len() + body.len() + 2 > MAX_MESSAGE {
                too_big = true;
                bytes = Vec::new();
                continue;
            }
            bytes.extend_from_slice(body);
            bytes.extend_from_slice(b"\r\n");
        }
        if *skip > 0 {
            *skip -= 1;
            continue;
        }
        *seen += 1;
        let headers = unfold(&header_lines);
        let find = |key: &str| {
            headers
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.as_str())
        };
        let message = RawMessage {
            labels: find("x-gmail-labels").unwrap_or(""),
            date: find("date"),
            bytes,
            too_big,
        };
        if !visit(message)? {
            return Ok(false);
        }
    }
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
    let zone_ok = zone.len() == 5 && (zone.starts_with('+') || zone.starts_with('-'));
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

/// The first address in a header value, in lower case.
pub fn first_address(value: &str) -> Option<String> {
    let first = value.split(',').next()?;
    let address = match first.rfind('<') {
        Some(start) => first[start + 1..].split('>').next()?.trim(),
        None => first.trim(),
    };
    (address.contains('@') && !address.contains(' ')).then(|| address.to_ascii_lowercase())
}

/// The most common address in the counts, if any.
pub fn top_address(counts: &BTreeMap<String, u64>) -> Option<String> {
    counts
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
        .map(|(address, _)| address.clone())
}

/// The domain of the address in a From header. The local part is not kept.
pub fn sender_domain(from: &str) -> Option<String> {
    let addr = if let Some(start) = from.rfind('<') {
        let rest = &from[start + 1..];
        let end = rest.find('>')?;
        rest[..end].trim()
    } else {
        from.trim()
    };
    let at = addr.rfind('@')?;
    let host = addr[at + 1..].trim().trim_matches(|c| c == '>' || c == '"');
    let host = host.to_ascii_lowercase();
    if host.is_empty() || host.contains(' ') {
        None
    } else {
        Some(host)
    }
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

    fn message(n: u32, domain: &str) -> String {
        format!(
            "From sender{n}@{domain} Mon Oct 28 00:00:00 2026\r\n\
             From: Sender {n} <sender{n}@{domain}>\r\n\
             Subject: A note\r\n\
             Content-Type: text/plain; charset=\"UTF-8\"\r\n\
             Content-Transfer-Encoding: 7bit\r\n\
             \r\n\
             Hello {n}\r\n\
             \r\n"
        )
    }

    #[test]
    fn each_message_is_ready_for_imap() {
        let text = "From a\nX-Gmail-Labels: Inbox,Unread\nDate: Tue, 28 Oct 2026 09:05:00 +1100\n\nhi\n>From me\nFrom b\nX-Gmail-Labels: Starred\n\nyo\n";
        let mut got = Vec::new();
        let (mut skip, mut seen) = (0, 0);
        each_message(
            text.as_bytes(),
            &mut skip,
            &mut seen,
            &mut || false,
            &mut |m| {
                got.push((
                    m.labels.to_owned(),
                    m.date.and_then(imap_date),
                    String::from_utf8(m.bytes).unwrap(),
                ));
                Ok(true)
            },
        )
        .unwrap();
        assert_eq!(seen, 2);
        assert_eq!(got[0].1.as_deref(), Some("28-Oct-2026 09:05:00 +1100"));
        assert!(got[0].2.ends_with("\r\nhi\r\nFrom me\r\n"));
        assert!(!got[0].2.contains("From a"));
        assert_eq!(flags_of(&got[0].0), "()");
        assert_eq!(flags_of(&got[1].0), "(\\Seen \\Flagged)");
        assert_eq!(imap_date("not a date"), None);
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
    fn a_copy_keeps_whole_messages_whose_folders_are_ticked() {
        let text = "From a\nX-Gmail-Labels: Inbox\n\nbody one\n>From quoted\n\
                    From b\nX-Gmail-Labels: Spam\n\nbody two\n\
                    From c\nX-Gmail-Labels: Spam,\n Receipts\n\nbody three\n";
        let mut out = Vec::new();
        let mut mark = CopyMark::default();
        let paused = copy_messages(
            text.as_bytes(),
            &mut 0,
            &mut mark,
            0,
            &mut || false,
            &mut |folders| folders.iter().any(|f| f != "Spam"),
            &mut out,
            &mut |_| Ok(()),
        )
        .unwrap();
        assert!(!paused);
        let out = String::from_utf8(out).unwrap();
        assert!(out.starts_with("From a\n") && out.contains(">From quoted\n"));
        assert!(!out.contains("body two") && out.contains("body three"));
        assert_eq!((mark.seen, mark.written), (3, 2));
        assert_eq!(mark.bytes, out.len() as u64);
    }

    /// A very small message head, then `filler` bytes of one line, then `tail`.
    fn filler_mbox(head: &'static str, filler: u64, tail: &'static str) -> impl Read {
        head.as_bytes()
            .chain(std::io::repeat(b'y').take(filler))
            .chain(tail.as_bytes())
    }

    /// Counts what `copy_messages` writes, and the most it writes at once.
    #[derive(Default)]
    struct Sink {
        bytes: u64,
        largest: usize,
    }

    impl std::io::Write for Sink {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.bytes += buf.len() as u64;
            self.largest = self.largest.max(buf.len());
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn copy_all(reader: impl Read, skip: u64, keep: &str) -> (CopyMark, Sink) {
        let mut sink = Sink::default();
        let mut mark = CopyMark::default();
        copy_messages(
            reader,
            &mut { skip },
            &mut mark,
            0,
            &mut || false,
            &mut |folders| folders.iter().any(|f| f == keep),
            &mut sink,
            &mut |_| Ok(()),
        )
        .unwrap();
        (mark, sink)
    }

    #[test]
    fn a_one_line_message_past_the_cap_is_copied_in_pieces() {
        const HEAD: &str = "From a\nX-Gmail-Labels: Inbox\n\n";
        const TAIL: &str = "\nFrom b\nX-Gmail-Labels: Inbox\n\nend\n";
        let filler = MAX_MESSAGE as u64 + 1;
        let (mark, sink) = copy_all(filler_mbox(HEAD, filler, TAIL), 0, "Inbox");
        assert_eq!((mark.seen, mark.written), (2, 2));
        let total = HEAD.len() as u64 + filler + TAIL.len() as u64;
        assert_eq!((mark.bytes, sink.bytes), (total, total));
        assert!(sink.largest <= MAX_LINE);
    }

    #[test]
    fn a_large_message_left_out_writes_nothing() {
        const HEAD: &str = "From a\nX-Gmail-Labels: Spam\n\n";
        const TAIL: &str = "\nFrom b\nX-Gmail-Labels: Inbox\n\nend\n";
        let (mark, sink) = copy_all(filler_mbox(HEAD, MAX_LINE as u64 * 3, TAIL), 0, "Inbox");
        assert_eq!((mark.seen, mark.written), (2, 1));
        let kept = TAIL.len() as u64 - 1;
        assert_eq!((mark.bytes, sink.bytes), (kept, kept));
    }

    #[test]
    fn a_skipped_large_message_is_neither_counted_nor_written() {
        const HEAD: &str = "From a\nX-Gmail-Labels: Inbox\n\n";
        const TAIL: &str = "\nFrom b\nX-Gmail-Labels: Inbox\n\nend\n";
        let (mark, _) = copy_all(filler_mbox(HEAD, MAX_LINE as u64 * 3, TAIL), 1, "Inbox");
        assert_eq!((mark.seen, mark.written), (1, 1));
        assert_eq!(mark.bytes, TAIL.len() as u64 - 1);
    }

    #[test]
    fn from_inside_a_long_line_does_not_start_a_message() {
        const HEAD: &str = "From a\nX-Gmail-Labels: Inbox\n\n";
        const TAIL: &str = "From the middle of a line\n";
        let (mark, sink) = copy_all(filler_mbox(HEAD, MAX_LINE as u64, TAIL), 0, "Inbox");
        assert_eq!((mark.seen, mark.written), (1, 1));
        assert_eq!(sink.bytes, (HEAD.len() + MAX_LINE + TAIL.len()) as u64);
    }

    #[test]
    fn headers_with_no_end_stop_being_held_at_the_block_cap() {
        const HEAD: &str = "From a\nX-Gmail-Labels: Inbox\nX-Long: ";
        let filler = MAX_HEADER_BLOCK as u64 * 3;
        let (mark, sink) = copy_all(filler_mbox(HEAD, filler, "\n"), 0, "Inbox");
        assert_eq!((mark.seen, mark.written), (1, 1));
        assert_eq!(sink.bytes, HEAD.len() as u64 + filler + 1);
        assert!(sink.largest <= MAX_HEADER_BLOCK + MAX_LINE);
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
    fn a_message_too_big_to_hold_is_visited_without_bytes() {
        let line = "y".repeat(1000);
        let mut raw = String::from("From a\nX-Gmail-Labels: Inbox\n\n");
        while raw.len() <= MAX_MESSAGE {
            raw.push_str(&line);
            raw.push('\n');
        }
        raw.push_str("From b\nX-Gmail-Labels: Inbox\n\nsmall\n");
        let (mut skip, mut seen) = (0, 0);
        let mut got = Vec::new();
        each_message(
            raw.as_bytes(),
            &mut skip,
            &mut seen,
            &mut || false,
            &mut |m| {
                got.push((m.too_big, m.bytes.len(), m.labels.to_owned()));
                Ok(true)
            },
        )
        .unwrap();
        assert_eq!(seen, 2);
        assert_eq!(got[0], (true, 0, "Inbox".to_owned()));
        assert!(!got[1].0 && got[1].1 > 0);
    }

    #[test]
    fn headers_are_counted_and_bodies_are_not_kept() {
        let raw = format!(
            "{}{}",
            message(1, "shop.example.test"),
            message(2, "shop.example.test")
        );
        let mut scan = MboxScan::new(raw.as_bytes(), 0);
        assert_eq!(scan.pull(10, &mut || false).unwrap(), Pull::Eof);
        assert_eq!(scan.scan.messages, 2);
        assert_eq!(
            scan.scan.domains.iter().cloned().collect::<Vec<_>>(),
            vec!["shop.example.test".to_owned()]
        );
        assert!(scan.scan.header_names.contains("from"));
        assert!(scan.scan.header_names.contains("subject"));
        assert!(scan.scan.charsets.contains("utf-8"));
        assert!(scan.scan.encodings.contains("7bit"));
        assert!(scan.scan.crlf);
        assert!(!format!("{:?}", scan.scan).contains("Hello"));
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
        let mut raw = String::new();
        for n in 1..=10 {
            raw.push_str(&message(n, &format!("s{n}.example.test")));
        }
        let mut scan = MboxScan::new(raw.as_bytes(), 4);
        assert_eq!(scan.pull(3, &mut || false).unwrap(), Pull::Chunk);
        assert_eq!(scan.scan.messages, 3);
        assert_eq!(scan.scan.domains.len(), 3);
        let mut stop = true;
        assert_eq!(
            scan.pull(10, &mut || std::mem::replace(&mut stop, false))
                .unwrap(),
            Pull::Paused
        );
        let mut rest = MboxScan::new(raw.as_bytes(), 7);
        assert_eq!(rest.pull(10, &mut || false).unwrap(), Pull::Eof);
        assert_eq!(rest.scan.messages, 3);
        assert_eq!(rest.scan.domains.len(), 3);
    }

    #[test]
    fn an_empty_file_has_no_messages() {
        let mut scan = MboxScan::new(&b""[..], 0);
        assert_eq!(scan.pull(5, &mut || false).unwrap(), Pull::Eof);
        assert_eq!(scan.scan.messages, 0);
    }
}
