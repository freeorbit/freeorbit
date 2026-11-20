//! Ways in for the fuzz targets in `fuzz/`. Each takes outside bytes the way
//! the app does. An error is a fine answer. A panic or a hang is the finding.

use std::fs::{self, File};

use crate::mail::mbox::{MboxScan, Pull};
use crate::takeout::archive::{read_files, ArchiveKind, Part, Resume};

/// Messages read between looks at the pause, as the job does.
const PULL: u64 = 100;

/// Read bytes as a mail file.
pub fn mbox(data: &[u8]) {
    let mut scan = MboxScan::new(data, 0);
    while matches!(scan.pull(PULL, &mut || false), Ok(Pull::Chunk)) {}
}

/// Read bytes as a Takeout archive. The first byte picks the packing.
pub fn archive(data: &[u8]) {
    let Some((first, rest)) = data.split_first() else {
        return;
    };
    let kind = if first & 1 == 0 {
        ArchiveKind::Zip
    } else {
        ArchiveKind::Tgz
    };
    let path = std::env::temp_dir().join(format!("freeorbit-fuzz-{}", std::process::id()));
    if fs::write(&path, rest).is_err() {
        return;
    }
    if let Ok(file) = File::open(&path) {
        let _ = read_files(
            &mut [Part { file, kind }],
            &Resume::fresh(),
            &mut || false,
            &mut |_, _| {},
        );
    }
    let _ = fs::remove_file(&path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_is_read_without_a_panic() {
        mbox(b"From a\nSubject: \xff\n\nbody\nFrom ");
        archive(b"\x00not a zip");
        archive(b"\x01not a tgz");
        archive(b"");
    }
}
