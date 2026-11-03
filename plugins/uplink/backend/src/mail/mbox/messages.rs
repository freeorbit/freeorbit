//! The passes over whole messages in one mbox: the mail file's byte-for-byte
//! copy, and each message made ready for IMAP. Both read in pieces of at most
//! `MAX_LINE` bytes.

use std::io::{BufRead, BufReader, Read};

use super::{folders_of, starts_with_from, strip_ending, unfold};
use crate::mail::limits::{read_line_capped, MAX_HEADER_BLOCK, MAX_LINE, MAX_MESSAGE};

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

#[cfg(test)]
mod tests {
    use super::super::{flags_of, imap_date};
    use super::*;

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
    fn a_date_zone_must_be_a_sign_and_four_digits() {
        let date = |zone: &str| imap_date(&format!("28 Oct 2026 09:05:00 {zone}"));
        assert!(date("-0530").is_some());
        assert_eq!(date("+01\"0"), None);
        assert_eq!(date("+é00"), None);
        assert_eq!(date("0000+"), None);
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
}
