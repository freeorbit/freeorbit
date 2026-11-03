//! Size limits on what is read from an archive, so a small crafted entry
//! cannot make the app hold gigabytes (SEC-PARSE).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, Read};

/// Largest vCard file read whole; contact photos make these large.
pub const MAX_CONTACTS_FILE: u64 = 128 * 1024 * 1024;
/// Largest calendar file read whole.
pub const MAX_CALENDAR_FILE: u64 = 128 * 1024 * 1024;
/// Most contact data kept from all of an archive's vCard files, once parsed.
pub const MAX_CONTACTS_KEPT: u64 = 256 * 1024 * 1024;
/// Largest filter file read whole, and the most across one archive.
pub const MAX_FILTER_FILE: u64 = 16 * 1024 * 1024;
/// Longest line kept from a header, a calendar, or a scanned body.
pub const MAX_LINE: usize = 64 * 1024;
/// Most header bytes kept for one message; later header lines are dropped.
/// The mail file copy holds this much to read the labels, then streams.
pub const MAX_HEADER_BLOCK: usize = 256 * 1024;
/// Longest Message-ID kept, the longest line a message may have.
pub const MAX_MESSAGE_ID: usize = 998;
/// Largest message the IMAP copy keeps; a bigger one is skipped. The copy checks
/// the size the server states before it fetches, and the real size after, since
/// a server can state anything. The IMAP library bounds what can arrive at all,
/// at 512 MiB for one response.
pub const MAX_MESSAGE: usize = 64 * 1024 * 1024;

/// Most entries listed from a compressed archive. A tar header compresses to
/// almost nothing, so a small file could otherwise list millions.
pub const MAX_ARCHIVE_ENTRIES: usize = 500_000;
/// Most bytes of paths listed from a compressed archive, for the same reason.
pub const MAX_ARCHIVE_PATHS: usize = 256 * 1024 * 1024;

/// Most different values kept for one header summary, such as sender domains.
/// Each costs memory however small the message that named it.
pub const MAX_DISTINCT: usize = 100_000;

/// Longest value kept in a summary, so a full one has a limit in bytes too.
pub const MAX_SUMMARY_VALUE: usize = 1024;

/// Add a value to a summary, until it is full.
pub fn keep(set: &mut BTreeSet<String>, value: String) {
    if set.len() < MAX_DISTINCT && value.len() <= MAX_SUMMARY_VALUE {
        set.insert(value);
    }
}

/// Count a key in a summary. A key new to a full summary is not added.
pub fn tally(counts: &mut BTreeMap<String, u64>, key: &str, by: u64) {
    if let Some(count) = counts.get_mut(key) {
        *count += by;
    } else if counts.len() < MAX_DISTINCT && key.len() <= MAX_SUMMARY_VALUE {
        counts.insert(key.to_owned(), by);
    }
}

/// Read a whole entry of at most `max` bytes. `None` when it is longer.
pub fn read_entry<R: Read + ?Sized>(entry: &mut R, max: u64) -> std::io::Result<Option<Vec<u8>>> {
    let mut bytes = Vec::new();
    (&mut *entry).take(max + 1).read_to_end(&mut bytes)?;
    Ok((bytes.len() as u64 <= max).then_some(bytes))
}

/// Read one line into `buf`, keeping at most `max` bytes plus its ending.
/// Returns the line's full length, so 0 means the end of the input.
pub fn read_line_capped<R: BufRead>(
    reader: &mut R,
    buf: &mut Vec<u8>,
    max: usize,
) -> std::io::Result<usize> {
    let start = buf.len();
    let mut total = 0usize;
    let mut cut = false;
    let mut last = 0u8;
    let mut before_newline = 0u8;
    loop {
        let available = match reader.fill_buf() {
            Ok(available) => available,
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        };
        if available.is_empty() {
            break;
        }
        let (used, done) = match available.iter().position(|byte| *byte == b'\n') {
            Some(at) => (at + 1, true),
            None => (available.len(), false),
        };
        let room = max.saturating_sub(buf.len() - start);
        buf.extend_from_slice(&available[..used.min(room)]);
        cut |= used > room;
        if done {
            before_newline = if used >= 2 { available[used - 2] } else { last };
        }
        last = available[used - 1];
        total += used;
        reader.consume(used);
        if done {
            break;
        }
    }
    if cut && last == b'\n' {
        // Keep the ending, so line-ending checks still see it.
        buf.extend_from_slice(if before_newline == b'\r' {
            b"\r\n"
        } else {
            b"\n"
        });
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_summary_keeps_what_it_has_and_adds_nothing_new() {
        let mut set = BTreeSet::new();
        let mut counts = BTreeMap::new();
        for n in 0..=MAX_DISTINCT {
            keep(&mut set, n.to_string());
            tally(&mut counts, &n.to_string(), 1);
        }
        assert_eq!(set.len(), MAX_DISTINCT);
        assert_eq!(counts.len(), MAX_DISTINCT);
        tally(&mut counts, "0", 2);
        assert_eq!(counts["0"], 3, "a key already there still counts");

        let long = "a".repeat(MAX_SUMMARY_VALUE + 1);
        let mut set = BTreeSet::new();
        keep(&mut set, long.clone());
        assert!(set.is_empty(), "a value past the limit is not kept");
        let mut counts = BTreeMap::new();
        tally(&mut counts, &long, 1);
        assert!(counts.is_empty());
    }

    #[test]
    fn a_long_line_is_cut_and_keeps_its_ending() {
        let text = format!("{}\r\nnext\n", "a".repeat(100));
        let mut reader = std::io::BufReader::with_capacity(16, text.as_bytes());
        let mut line = Vec::new();
        assert_eq!(read_line_capped(&mut reader, &mut line, 10).unwrap(), 102);
        assert_eq!(line, b"aaaaaaaaaa\r\n");
        line.clear();
        assert_eq!(read_line_capped(&mut reader, &mut line, 10).unwrap(), 5);
        assert_eq!(line, b"next\n");
        line.clear();
        assert_eq!(read_line_capped(&mut reader, &mut line, 10).unwrap(), 0);
    }

    #[test]
    fn an_entry_past_its_cap_is_refused() {
        assert_eq!(
            read_entry(&mut &b"abcd"[..], 4).unwrap(),
            Some(b"abcd".to_vec())
        );
        assert_eq!(read_entry(&mut &b"abcde"[..], 4).unwrap(), None);
    }
}
