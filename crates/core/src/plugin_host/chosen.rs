//! The files a user chose under one key: an ordered list (D-APP-083). A
//! Takeout comes as several files, and the user chooses each one (D-GM-149).
//! Core reads a file's export and part from its name, so it can offer the
//! export's other files beside a chosen one (D-GM-153). It never joins them
//! by itself.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use freeorbit_plugin_api::{ApprovedFile, OfferedFile, PluginError};
use rusqlite::Connection;

use crate::error::CoreError;
use crate::real_path::real_path;
use crate::storage::files::{self as files_store, Row};

/// What a file's name says: its export, set, and part.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Named {
    pub(crate) export: String,
    pub(crate) set: Option<u32>,
    pub(crate) part: Option<u32>,
}

/// The export, set, and part a name holds. `takeout-<stamp>-1-002.zip` is
/// export `takeout-<stamp>`, set 1, part 2; `takeout-<stamp>-002.zip` has no
/// set. A name with no part number, such as `mail-backup.zip` or a browser's
/// `-001 (1).zip` copy, is its own export (D-GM-167).
pub(crate) fn named(name: &str) -> Named {
    let alone = || Named {
        export: name.to_owned(),
        set: None,
        part: None,
    };
    let lower = name.to_ascii_lowercase();
    let Some(ext) = [".tar.gz", ".tgz", ".zip"]
        .into_iter()
        .find(|ext| lower.ends_with(ext))
    else {
        return alone();
    };
    let stem = &name[..name.len() - ext.len()];
    let Some((head, part)) = stem
        .rsplit_once('-')
        .filter(|(head, n)| !head.is_empty() && digits(n, 3))
    else {
        return alone();
    };
    let Ok(part) = part.parse::<u32>() else {
        return alone();
    };
    if part == 0 {
        return alone();
    }
    match head.rsplit_once('-').filter(|(export, n)| {
        !export.is_empty() && (1..=2).contains(&n.len()) && digits(n, n.len())
    }) {
        Some((export, set)) => Named {
            export: export.to_owned(),
            set: set.parse().ok(),
            part: Some(part),
        },
        None => Named {
            export: head.to_owned(),
            set: None,
            part: Some(part),
        },
    }
}

fn digits(text: &str, len: usize) -> bool {
    text.len() == len && text.chars().all(|c| c.is_ascii_digit())
}

/// The chosen files under a key, in entry order. Read under the database
/// lock; the disk work that follows runs after it is dropped (ERR-060).
pub(crate) fn rows(db: &Connection, plugin_id: &str, key: &str) -> Result<Vec<Row>, PluginError> {
    Ok(files_store::chosen(db, plugin_id, key)?)
}

/// What a plugin sees of one chosen file. A file no longer where it was
/// chosen keeps its name, with size 0 (GM-01.13).
pub(crate) fn describe(row: &Row) -> ApprovedFile {
    let named = named(&row.name);
    let bytes = std::fs::metadata(&row.path)
        .ok()
        .filter(|meta| meta.is_file())
        .map(|meta| meta.len());
    ApprovedFile {
        entry: row.entry,
        name: row.name.clone(),
        bytes: bytes.unwrap_or(0),
        export: named.export,
        set: named.set,
        part: named.part,
        missing: bytes.is_none(),
    }
}

/// Check a file the user chose: its real path, name, and size. Disk work
/// only, so it runs without the database lock.
pub(crate) fn check_pick(path: &Path) -> Result<(PathBuf, String, u64), CoreError> {
    let meta = std::fs::metadata(path).map_err(|err| {
        CoreError::Plugin(PluginError::Other(
            if err.kind() == std::io::ErrorKind::NotFound {
                "That file is not there. It may have been moved or deleted. Choose it again."
            } else {
                "Choose a file that is on this computer."
            }
            .into(),
        ))
    })?;
    if !meta.is_file() {
        return Err(CoreError::Plugin(PluginError::Other(
            "Choose a file, not a folder.".into(),
        )));
    }
    // Its own sentence, so a drive that will not name the file never reads
    // as a data-folder problem (CoreError::Io).
    let canonical = real_path(path).map_err(|_| {
        CoreError::Plugin(PluginError::Other(
            "Choose a file that is on this computer.".into(),
        ))
    })?;
    let name = file_name(&canonical);
    Ok((canonical, name, meta.len()))
}

/// A path's file name, for the user; never the folder it is in.
pub(crate) fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_owned())
}

/// The picks not chosen already: not the same path, and not the same bytes
/// as a chosen file of the same size, such as a browser's second copy
/// (D-GM-167). A pick given twice is kept once.
pub(crate) fn new_picks(
    chosen: &[Row],
    picks: Vec<(PathBuf, String, u64)>,
) -> Vec<(PathBuf, String, u64)> {
    let mut kept: Vec<(PathBuf, String, u64)> = Vec::new();
    for pick in picks {
        let seen = chosen
            .iter()
            .map(|row| row.path.as_path())
            .chain(kept.iter().map(|k| k.0.as_path()));
        let mut same = false;
        for path in seen {
            if path == pick.0 || same_bytes(path, &pick.0, pick.2) {
                same = true;
                break;
            }
        }
        if !same {
            kept.push(pick);
        }
    }
    kept
}

/// Two files hold the same bytes. Only files of the same size are read, so
/// a real copy is caught and a different file is never read in full.
fn same_bytes(a: &Path, b: &Path, b_len: u64) -> bool {
    let same_len = std::fs::metadata(a).is_ok_and(|meta| meta.len() == b_len);
    if !same_len {
        return false;
    }
    let (Ok(mut a), Ok(mut b)) = (File::open(a), File::open(b)) else {
        return false;
    };
    let mut left = vec![0u8; 1 << 20];
    let mut right = vec![0u8; 1 << 20];
    loop {
        let n = match read_full(&mut a, &mut left) {
            Ok(n) => n,
            Err(_) => return false,
        };
        let m = match read_full(&mut b, &mut right) {
            Ok(m) => m,
            Err(_) => return false,
        };
        if n != m || left[..n] != right[..m] {
            return false;
        }
        if n == 0 {
            return true;
        }
    }
}

/// Fill `buf` as far as the file goes.
fn read_full(file: &mut File, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut filled = 0;
    while filled < buf.len() {
        match file.read(&mut buf[filled..])? {
            0 => break,
            n => filled += n,
        }
    }
    Ok(filled)
}

/// Point a chosen entry whose file is gone at a pick of the same name, so a
/// moved file chosen again keeps its entry (GM-01.13). Returns the picks
/// left to add.
pub(crate) fn repoint_moved(
    db: &Connection,
    plugin_id: &str,
    key: &str,
    rows: &[Row],
    picks: Vec<(PathBuf, String, u64)>,
) -> Result<Vec<(PathBuf, String, u64)>, CoreError> {
    // One commit for every moved pick (PERF-052).
    let tx = db.unchecked_transaction()?;
    let mut left = Vec::with_capacity(picks.len());
    for pick in picks {
        let moved = rows
            .iter()
            .find(|row| row.name == pick.1 && !row.path.is_file());
        match moved {
            Some(row) => files_store::repoint(&tx, plugin_id, key, row.entry, &pick.0, pick.2)?,
            None => left.push(pick),
        }
    }
    tx.commit()?;
    Ok(left)
}

/// Add checked picks after the key's last entry. Each gets a number never
/// used before.
pub(crate) fn add_rows(
    db: &Connection,
    plugin_id: &str,
    key: &str,
    picks: &[(PathBuf, String, u64)],
) -> Result<Vec<u32>, CoreError> {
    // Every pick lands in one commit, or none does (PERF-052).
    let tx = db.unchecked_transaction()?;
    let mut entries = Vec::with_capacity(picks.len());
    for (path, name, bytes) in picks {
        entries.push(files_store::add_chosen(
            &tx, plugin_id, key, path, name, *bytes,
        )?);
    }
    tx.commit()?;
    Ok(entries)
}

/// The other files of the chosen files' exports, beside them in their
/// folders, not chosen yet. Only finished archives with a part number count:
/// a download still in progress has another ending (`takeout-parts`).
pub(crate) fn offered(chosen: &[Row]) -> Vec<(PathBuf, OfferedFile)> {
    let exports: Vec<String> = chosen
        .iter()
        .map(|row| named(&row.name))
        .filter(|named| named.part.is_some())
        .map(|named| named.export.to_ascii_lowercase())
        .collect();
    let mut folders: Vec<PathBuf> = chosen
        .iter()
        .filter_map(|row| row.path.parent().map(Path::to_path_buf))
        .collect();
    folders.sort();
    folders.dedup();
    let mut out: Vec<(PathBuf, OfferedFile)> = Vec::new();
    for folder in folders {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let found = named(&name);
            if found.part.is_none() || !exports.contains(&found.export.to_ascii_lowercase()) {
                continue;
            }
            let path = entry.path();
            if chosen.iter().any(|row| row.path == path) {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if !meta.is_file() {
                continue;
            }
            out.push((
                path,
                OfferedFile {
                    name,
                    bytes: meta.len(),
                },
            ));
        }
    }
    out.sort_by(|a, b| a.1.name.cmp(&b.1.name));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // TEST-052, PERF-052: picks land in one commit, or none does.
    #[test]
    fn adding_picks_stops_whole_when_one_fails() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../../migrations/0001-schema.sql"))
            .unwrap();
        db.execute_batch(
            "INSERT INTO plugin (id) VALUES ('sample');
             CREATE TEMP TRIGGER stop_second BEFORE INSERT ON approved_file
             WHEN (SELECT COUNT(*) FROM approved_file) >= 1
             BEGIN SELECT RAISE(ABORT, 'stopped'); END;",
        )
        .unwrap();
        let pick = |name: &str| (PathBuf::from(format!("/tmp/{name}")), name.to_owned(), 1);
        let picks = [pick("takeout-001.zip"), pick("takeout-002.zip")];
        assert!(add_rows(&db, "sample", "takeout", &picks).is_err());
        let kept: i64 = db
            .query_row("SELECT COUNT(*) FROM approved_file", [], |row| row.get(0))
            .unwrap();
        assert_eq!(kept, 0, "the first pick went back with the second");
    }

    #[test]
    fn a_name_gives_its_export_set_and_part() {
        let row = |name| named(name);
        assert_eq!(
            row("takeout-20261019T081234Z-1-002.zip"),
            Named {
                export: "takeout-20261019T081234Z".into(),
                set: Some(1),
                part: Some(2)
            }
        );
        assert_eq!(
            row("takeout-20261019T081234Z-003.tgz"),
            Named {
                export: "takeout-20261019T081234Z".into(),
                set: None,
                part: Some(3)
            }
        );
        assert_eq!(row("Takeout-001.tar.gz").part, Some(1));
        for alone in [
            "mail-backup.zip",
            "takeout-001 (1).zip",
            "takeout-000.zip",
            "takeout.zip",
            "-001.zip",
        ] {
            let found = row(alone);
            assert_eq!(
                (found.export.as_str(), found.part),
                (alone, None),
                "{alone}"
            );
        }
    }

    fn chosen(dir: &Path, names: &[&str]) -> Vec<Row> {
        names
            .iter()
            .enumerate()
            .map(|(n, name)| Row {
                entry: n as u32 + 1,
                path: dir.join(name),
                name: (*name).into(),
            })
            .collect()
    }

    /// The `takeout-parts` classes the offer decides (R-GM-95): only the
    /// chosen export's finished parts are offered, never a download in
    /// progress or another export's parts.
    #[test]
    fn each_takeout_parts_class_offers_its_own_export() {
        let dir = tempfile::tempdir().unwrap();
        for name in [
            "t-20261028T000000Z-1-001.zip",
            "t-20261028T000000Z-1-002.zip",
            "t-20261028T000000Z-2-001.zip",
            "t-20261028T000000Z-1-003.zip.crdownload",
            "t-20261028T000000Z-1-004.zip.part",
            "t-20261113T000000Z-001.zip",
            "notes.txt",
        ] {
            std::fs::write(dir.path().join(name), b"part").unwrap();
        }
        std::fs::create_dir(dir.path().join("t-20261028T000000Z-1-005.zip.download")).unwrap();
        let offer = offered(&chosen(dir.path(), &["t-20261028T000000Z-1-001.zip"]));
        let names: Vec<&str> = offer.iter().map(|(_, f)| f.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "t-20261028T000000Z-1-002.zip",
                "t-20261028T000000Z-2-001.zip"
            ]
        );
        assert!(
            offered(&chosen(dir.path(), &["notes.txt"])).is_empty(),
            "a file with no part number offers nothing"
        );
    }

    /// `picked-files` "The same file twice": listed once, by path or by bytes.
    #[test]
    fn the_same_file_twice_is_listed_once() {
        let dir = tempfile::tempdir().unwrap();
        let (a, copy, other) = (
            dir.path().join("t-001.zip"),
            dir.path().join("t-001 (1).zip"),
            dir.path().join("t-002.zip"),
        );
        std::fs::write(&a, b"same bytes").unwrap();
        std::fs::write(&copy, b"same bytes").unwrap();
        std::fs::write(&other, b"diff bytes").unwrap();
        let pick = |p: &Path| (p.to_path_buf(), file_name(p), 10u64);
        let kept = new_picks(
            &chosen(dir.path(), &["t-001.zip"]),
            vec![pick(&a), pick(&copy), pick(&other), pick(&other)],
        );
        let names: Vec<&str> = kept.iter().map(|k| k.1.as_str()).collect();
        assert_eq!(names, ["t-002.zip"]);
    }
}
