//! The `.tgz` side of reading a Takeout archive: its members and its listing.

use std::fs::File;
use std::io::{self, Read};

use flate2::read::GzDecoder;
use freeorbit_plugin_api::{cap_tar_records, TarCap};
use tar::{Archive, Entry};

use crate::mail::limits::{MAX_ARCHIVE_ENTRIES, MAX_ARCHIVE_PATHS};
use crate::takeout::archive::{check_path, classify, Listed, INCOMPLETE};

/// List a `.tgz`, up to the limits on entries and path bytes.
pub(crate) fn list_tgz(file: &mut File) -> Result<Vec<Listed>, String> {
    list_tgz_up_to(file, MAX_ARCHIVE_ENTRIES, MAX_ARCHIVE_PATHS)
}

/// One member of a `.tgz`, with the record cap moved on past it. A GNU sparse
/// member is refused: Takeout writes none, and its size is not its bytes.
pub(super) fn tgz_member<'a, R: Read>(
    entry: io::Result<Entry<'a, R>>,
    cap: &TarCap,
) -> Result<Entry<'a, R>, String> {
    let entry = entry.map_err(|_| INCOMPLETE.to_owned())?;
    if entry.header().entry_type().is_gnu_sparse() {
        return Err(INCOMPLETE.to_owned());
    }
    cap.member_at(entry.raw_file_position(), entry.size());
    Ok(entry)
}

/// A `.tgz` member's checked path.
pub(super) fn tgz_path<R: Read>(entry: &Entry<'_, R>) -> Result<String, String> {
    let raw = entry.path().map_err(|_| INCOMPLETE.to_owned())?;
    check_path(&raw.to_string_lossy())
}

fn list_tgz_up_to(
    file: &mut File,
    max_entries: usize,
    max_path_bytes: usize,
) -> Result<Vec<Listed>, String> {
    let (reader, cap) = cap_tar_records(GzDecoder::new(file));
    let mut archive = Archive::new(reader);
    let entries = archive.entries().map_err(|_| INCOMPLETE.to_owned())?;
    let mut out = Vec::new();
    let mut path_bytes = 0usize;
    for (index, entry) in entries.enumerate() {
        let entry = tgz_member(entry, &cap)?;
        if index >= max_entries {
            return Err(INCOMPLETE.to_owned());
        }
        if entry.header().entry_type().is_dir() {
            continue;
        }
        let path = tgz_path(&entry)?;
        path_bytes += path.len();
        if path_bytes > max_path_bytes {
            return Err(INCOMPLETE.to_owned());
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    // GM-01.11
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

        let result = list_tgz_up_to(&mut File::open(&path).unwrap(), 10, usize::MAX);
        assert_eq!(result.err().as_deref(), Some(INCOMPLETE));
        assert!(list_tgz_up_to(&mut File::open(&path).unwrap(), 11, usize::MAX).is_ok());
    }

    // GM-01.11
    #[test]
    fn listed_paths_past_their_total_are_refused() {
        let fixture = crate::fixture("takeout-deep-path.tgz");
        let listed = list_tgz_up_to(&mut File::open(&fixture).unwrap(), 10, usize::MAX).unwrap();
        let total: usize = listed.iter().map(|item| item.path.len()).sum();
        let mut file = File::open(&fixture).unwrap();
        assert!(list_tgz_up_to(&mut file, 10, total).is_ok());
        let mut file = File::open(&fixture).unwrap();
        let result = list_tgz_up_to(&mut file, 10, total - 1);
        assert_eq!(result.err().as_deref(), Some(INCOMPLETE));
    }
}
