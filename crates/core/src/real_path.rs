//! The path a chosen file or save target is kept and shown under.
//!
//! `canonicalize` resolves links, but on Windows it gives a verbatim path,
//! `\\?\D:\…`, that the user never typed, and on a drive whose file system
//! will not name its own files, such as a virtiofs share, it fails with
//! error 1005. Both were found in the first Windows pass (2026-12-01).

use std::io;
use std::path::{Path, PathBuf};

/// The real path of something that exists: links resolved, and on Windows in
/// its plain `D:\…` form. Where the drive will not say, the absolute path as
/// given. A path that is not there stays an error.
pub(crate) fn real_path(path: &Path) -> io::Result<PathBuf> {
    match path.canonicalize() {
        Ok(real) => Ok(plain(real)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Err(err),
        Err(_) => std::path::absolute(path),
    }
}

/// On Windows, a verbatim drive path without its `\\?\`, where the plain form
/// names the same file. Elsewhere, the path as it is.
fn plain(path: PathBuf) -> PathBuf {
    if cfg!(windows) {
        if let Some(rest) = path.to_str().and_then(drive_path) {
            return PathBuf::from(rest);
        }
    }
    path
}

/// Names Windows keeps for devices, which a plain path would open instead of
/// the file.
const DEVICES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// The plain drive path inside a verbatim one, `\\?\D:\a` to `D:\a`, when the
/// plain form means the same thing: short enough for the old path limit, no
/// part ending in a dot or space, and no device name. A network path,
/// `\\?\UNC\…`, is left verbatim.
fn drive_path(text: &str) -> Option<&str> {
    let rest = text.strip_prefix(r"\\?\")?;
    let bytes = rest.as_bytes();
    let is_drive =
        bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\';
    if !is_drive || rest.len() >= 260 {
        return None;
    }
    let safe = rest[3..]
        .split('\\')
        .filter(|part| !part.is_empty())
        .all(|part| {
            let stem = part.split('.').next().unwrap_or(part).trim_end();
            !part.ends_with(['.', ' '])
                && !DEVICES
                    .iter()
                    .any(|device| stem.eq_ignore_ascii_case(device))
        });
    safe.then_some(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verbatim_drive_path_drops_its_prefix_only_when_that_is_safe() {
        assert_eq!(
            drive_path(r"\\?\D:\freeorbit-test\d27-small.zip"),
            Some(r"D:\freeorbit-test\d27-small.zip")
        );
        assert_eq!(drive_path(r"\\?\C:\"), Some(r"C:\"));
        assert_eq!(
            drive_path(r"\\?\UNC\server\share\a.zip"),
            None,
            "a network path stays verbatim"
        );
        assert_eq!(drive_path(r"D:\already\plain"), None);
        assert_eq!(
            drive_path(r"\\?\D:\folder.\a.zip"),
            None,
            "a part ending in a dot"
        );
        assert_eq!(drive_path(r"\\?\D:\aux.txt"), None, "a device name");
        assert_eq!(
            drive_path(r"\\?\D:\auxiliary.txt"),
            Some(r"D:\auxiliary.txt")
        );
        let long = format!(r"\\?\D:\{}", "a".repeat(300));
        assert_eq!(drive_path(&long), None, "past the old path limit");
    }

    #[test]
    fn a_real_path_resolves_what_exists_and_refuses_what_does_not() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("archive.zip");
        std::fs::write(&file, b"zip").unwrap();
        assert_eq!(real_path(&file).unwrap(), file.canonicalize().unwrap());
        let gone = dir.path().join("gone.zip");
        assert_eq!(
            real_path(&gone).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }
}
