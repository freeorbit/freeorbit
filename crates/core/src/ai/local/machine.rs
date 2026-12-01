//! What this computer has room for, read when the Download row is shown, so
//! a model too big for it is warned about, never blocked (APP-13.11,
//! D-APP-061). Only two numbers are read: total memory, and free space on the
//! disk that holds the data folder (D-ST-088).

use std::path::Path;

/// The bytes of memory a catalog label such as "about 8 GB" names. None for a
/// label with no number of gigabytes, such as "very little".
pub(crate) fn memory_needed(label: &str) -> Option<u64> {
    let gb = label
        .split_whitespace()
        .zip(label.split_whitespace().skip(1))
        .find(|(_, unit)| unit.eq_ignore_ascii_case("GB"))
        .and_then(|(number, _)| number.parse::<f64>().ok())?;
    Some((gb * 1_000_000_000.0) as u64)
}

/// True when a need is known and more than what the computer has. An unread
/// amount never warns.
pub(crate) fn short_of(need: Option<u64>, have: Option<u64>) -> bool {
    matches!((need, have), (Some(need), Some(have)) if need > have)
}

/// This computer's total memory in bytes, if it can be read.
pub(crate) fn total_memory() -> Option<u64> {
    let mut system = sysinfo::System::new().ok()?;
    system.refresh_memory();
    Some(system.total_memory()).filter(|bytes| *bytes > 0)
}

/// Free bytes on the disk holding `path`: the mounted disk whose mount point
/// is the longest prefix of it.
pub(crate) fn free_space(path: &Path) -> Option<u64> {
    let path = plain(path.canonicalize().ok()?);
    let disks = sysinfo::Disks::new_with_refreshed_list().ok()?;
    disks
        .iter()
        .filter(|disk| path.starts_with(disk.mount_point()))
        .max_by_key(|disk| disk.mount_point().as_os_str().len())
        .map(|disk| disk.available_space())
}

/// Windows canonicalizes to a verbatim path, `\\?\C:\…`, while a disk's mount
/// point is the plain `C:\`, so one never starts with the other. A drive
/// path drops the `\\?\`; a network path, `\\?\UNC\…`, is left as it is.
fn plain(path: std::path::PathBuf) -> std::path::PathBuf {
    if cfg!(windows) {
        if let Some(rest) = path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
            if !rest.starts_with(r"UNC\") {
                return rest.into();
            }
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    // APP-13.11, D-APP-061: warn only when the need is known and too big.
    #[test]
    fn a_need_is_read_from_the_label_and_warns_only_when_too_big() {
        assert_eq!(memory_needed("about 8 GB"), Some(8_000_000_000));
        assert_eq!(memory_needed("about 1.5 GB"), Some(1_500_000_000));
        assert_eq!(memory_needed("very little"), None);
        assert!(short_of(Some(8_000_000_000), Some(4_000_000_000)));
        assert!(!short_of(Some(8_000_000_000), Some(16_000_000_000)));
        assert!(!short_of(None, Some(1)), "an unknown need never warns");
        assert!(!short_of(Some(1), None), "an unread machine never warns");
    }

    #[test]
    fn this_computer_can_be_read() {
        assert!(total_memory().is_some());
        assert!(free_space(Path::new(".")).is_some());
    }
}
