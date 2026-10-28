//! Header-only mbox reading. Message bodies are counted for size and then
//! discarded. Nothing here keeps a header value except the sender's domain,
//! which is the service estimate.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read};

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
    pending: Option<Vec<u8>>,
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
            let Some(from_line) = self.next_from_line()? else {
                return Ok(Pull::Eof);
            };
            self.scan.bytes += from_line.len() as u64;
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
        for (name, value) in headers {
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
        while let Some(line) = self.read_line()? {
            self.scan.bytes += line.len() as u64;
            if line == b"\n" || line == b"\r\n" || line.is_empty() {
                break;
            }
            let text = String::from_utf8_lossy(strip_ending(&line)).into_owned();
            lines.push(text);
        }
        Ok(unfold(&lines))
    }

    fn skip_body(&mut self) -> std::io::Result<()> {
        loop {
            let Some(line) = self.read_line()? else {
                return Ok(());
            };
            if starts_with_from(&line) {
                self.pending = Some(line);
                return Ok(());
            }
            self.scan.bytes += line.len() as u64;
        }
    }

    /// The next `From ` line, skipping anything before it.
    fn next_from_line(&mut self) -> std::io::Result<Option<Vec<u8>>> {
        loop {
            let Some(line) = self.read_line()? else {
                return Ok(None);
            };
            if starts_with_from(&line) {
                return Ok(Some(line));
            }
            self.scan.bytes += line.len() as u64;
        }
    }

    fn read_line(&mut self) -> std::io::Result<Option<Vec<u8>>> {
        if let Some(line) = self.pending.take() {
            note_ending(&line, &mut self.scan);
            return Ok(Some(line));
        }
        let mut buf = Vec::new();
        let n = self.reader.read_until(b'\n', &mut buf)?;
        if n == 0 {
            return Ok(None);
        }
        note_ending(&buf, &mut self.scan);
        Ok(Some(buf))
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

fn unfold(lines: &[String]) -> Vec<(String, String)> {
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
