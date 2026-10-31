//! A size cap on the records a tar archive keeps before a member.
//!
//! The `tar` crate reads a GNU long name or a PAX block whole inside
//! `entries()`, before a caller sees anything, and the block's own header sets
//! the size. Long names compress very well, so a small archive could make it
//! hold gigabytes. `entries().raw(true)` would give the caller those records,
//! but it also drops PAX sizes and the long paths `unpack_in` needs, so the cap
//! sits under `tar` instead: past the end of a member, a read may go only
//! `MAX_TAR_RECORDS` further before the next member is reached.
//!
//! A caller passes each member to [`TarCap::member_at`] as soon as it gets it.

use std::cell::Cell;
use std::io::{Error, ErrorKind, Read, Result};
use std::rc::Rc;

/// Most bytes of headers, long names, and PAX blocks before one member.
pub const MAX_TAR_RECORDS: u64 = 1024 * 1024;

const BLOCK: u64 = 512;

/// The reader to give `tar::Archive`.
pub struct TarReader<R> {
    inner: R,
    position: u64,
    stop_at: Rc<Cell<u64>>,
}

/// Moves the reader's stopping point on as members arrive.
pub struct TarCap {
    stop_at: Rc<Cell<u64>>,
}

/// Wrap the decompressed bytes of a tar archive.
pub fn cap_tar_records<R: Read>(inner: R) -> (TarReader<R>, TarCap) {
    let stop_at = Rc::new(Cell::new(MAX_TAR_RECORDS));
    let cap = TarCap {
        stop_at: Rc::clone(&stop_at),
    };
    let reader = TarReader {
        inner,
        position: 0,
        stop_at,
    };
    (reader, cap)
}

impl TarCap {
    /// Allow a member's data, from `raw_file_position` for `size` bytes, plus
    /// the records before the next member. `size` must be the bytes in the
    /// archive, which a GNU sparse member's is not, so a caller refuses those.
    pub fn member_at(&self, raw_file_position: u64, size: u64) {
        let end = raw_file_position.saturating_add(size);
        let end = end.saturating_add(BLOCK - 1) & !(BLOCK - 1);
        self.stop_at.set(end.saturating_add(MAX_TAR_RECORDS));
    }
}

impl<R: Read> Read for TarReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let room = self.stop_at.get().saturating_sub(self.position);
        if room == 0 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "a tar record is too long",
            ));
        }
        let most = buf.len().min(usize::try_from(room).unwrap_or(usize::MAX));
        let read = self.inner.read(&mut buf[..most])?;
        self.position += read as u64;
        Ok(read)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use tar::{Archive, Builder, EntryType, Header};

    use super::*;

    /// One tar record with a body, padded to whole blocks.
    fn record(out: &mut Vec<u8>, kind: EntryType, name: &str, size: u64, body: &[u8]) {
        let mut header = Header::new_gnu();
        header.set_entry_type(kind);
        header.set_size(size);
        header.set_path(name).unwrap();
        header.set_cksum();
        out.extend_from_slice(header.as_bytes());
        out.extend_from_slice(body);
        out.resize(out.len().next_multiple_of(BLOCK as usize), 0);
    }

    /// PAX's `length key=value` record, whose length counts itself.
    fn pax(key: &str, value: &str) -> Vec<u8> {
        let rest = format!(" {key}={value}\n").len();
        let mut length = rest;
        while length != rest + length.to_string().len() {
            length = rest + length.to_string().len();
        }
        format!("{length} {key}={value}\n").into_bytes()
    }

    /// Each member's path and size, the way the app's readers walk them.
    fn members(bytes: &[u8]) -> Result<Vec<(String, u64)>> {
        let (reader, cap) = cap_tar_records(Cursor::new(bytes));
        let mut archive = Archive::new(reader);
        let mut out = Vec::new();
        for entry in archive.entries()? {
            let entry = entry?;
            cap.member_at(entry.raw_file_position(), entry.size());
            out.push((entry.path()?.display().to_string(), entry.size()));
        }
        Ok(out)
    }

    fn with_long_name(length: usize) -> Vec<u8> {
        let name = format!("Takeout/{}", "a".repeat(length));
        let mut bytes = Vec::new();
        record(
            &mut bytes,
            EntryType::GNULongName,
            "././@LongLink",
            name.len() as u64 + 1,
            format!("{name}\0").as_bytes(),
        );
        record(&mut bytes, EntryType::Regular, "short", 1, b"x");
        bytes
    }

    #[test]
    fn a_long_name_inside_the_cap_is_read() {
        let found = members(&with_long_name(4096)).unwrap();
        assert_eq!(found[0].0.len(), "Takeout/".len() + 4096);
    }

    #[test]
    fn a_long_name_past_the_cap_is_refused() {
        assert!(members(&with_long_name(MAX_TAR_RECORDS as usize + 1)).is_err());
    }

    #[test]
    fn a_pax_block_past_the_cap_is_refused() {
        let body = pax("path", &"a".repeat(MAX_TAR_RECORDS as usize + 1));
        let mut bytes = Vec::new();
        record(
            &mut bytes,
            EntryType::XHeader,
            "pax",
            body.len() as u64,
            &body,
        );
        record(&mut bytes, EntryType::Regular, "short", 1, b"x");
        assert!(members(&bytes).is_err());
    }

    #[test]
    fn a_member_of_any_size_and_the_one_after_it_are_read() {
        let body = vec![7u8; 3 * MAX_TAR_RECORDS as usize];
        let mut archive = Builder::new(Vec::new());
        for name in ["first", "second"] {
            let mut header = Header::new_gnu();
            header.set_size(body.len() as u64);
            header.set_cksum();
            archive
                .append_data(&mut header, name, body.as_slice())
                .unwrap();
        }
        let bytes = archive.into_inner().unwrap();
        assert_eq!(members(&bytes).unwrap().len(), 2);
    }

    #[test]
    fn a_pax_size_moves_the_cap_with_the_member() {
        let body = pax("size", &(3 * MAX_TAR_RECORDS).to_string());
        let mut bytes = Vec::new();
        record(
            &mut bytes,
            EntryType::XHeader,
            "pax",
            body.len() as u64,
            &body,
        );
        record(
            &mut bytes,
            EntryType::Regular,
            "large",
            0,
            &vec![7u8; 3 * MAX_TAR_RECORDS as usize],
        );
        record(&mut bytes, EntryType::Regular, "after", 1, b"x");
        let found = members(&bytes).unwrap();
        assert_eq!(found[0], ("large".to_owned(), 3 * MAX_TAR_RECORDS));
        assert_eq!(found[1].0, "after");
    }

    #[test]
    fn a_pax_size_of_zero_cannot_hide_a_long_name_in_a_body() {
        // The header says the body is large, so a reader that trusted the
        // header would count the long name below as member data.
        let hidden = with_long_name(MAX_TAR_RECORDS as usize + 1);
        let body = pax("size", "0");
        let mut bytes = Vec::new();
        record(
            &mut bytes,
            EntryType::XHeader,
            "pax",
            body.len() as u64,
            &body,
        );
        record(
            &mut bytes,
            EntryType::Regular,
            "cover",
            hidden.len() as u64,
            &hidden,
        );
        assert!(members(&bytes).is_err());
    }
}
