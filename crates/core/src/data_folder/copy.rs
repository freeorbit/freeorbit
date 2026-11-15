//! A consistent copy of the data folder, shared by backup and the folder move.

use std::fs;
use std::io::{Read, Write};
use std::path::Path;

use rusqlite::Connection;

use crate::error::CoreError;

/// Where a backup or a restore works before it finishes.
pub(crate) const STAGING: &str = ".staging";
pub(crate) const PENDING_RESTORE: &str = ".pending-restore";
pub(crate) const REPLACED: &str = ".replaced";
/// Names the default folder after a move, so this stays outside the data.
pub(crate) const LOCATION_FILE: &str = "location.txt";
pub(crate) const MOVE_DONE_FILE: &str = "move-done.txt";
/// Names a move's target while it copies, so a launch after a crash removes
/// the partial copy (APP-18.6).
pub const MOVING_FILE: &str = "moving-to.txt";

/// What a backup holds. The default folder also holds WebKit's own files, which
/// are in use while the app runs, so nothing here treats the folder as a whole.
const DATA_ENTRIES: [&str; 2] = ["app.sqlite", "plugins"];
/// Downloaded models. They move with the data, and a backup leaves them out,
/// because they can be downloaded again.
pub(crate) const MODELS: &str = "models";

/// Whether a top-level entry is what a backup holds or a restore replaces.
pub(crate) fn is_backed_up_entry(name: &str) -> bool {
    DATA_ENTRIES.contains(&name) || name.starts_with("app.sqlite-")
}

/// Whether a top-level entry moves with the data folder.
pub(crate) fn is_data_entry(name: &str) -> bool {
    is_backed_up_entry(name) || name == MODELS
}

/// Bytes the data takes up in this folder.
pub(crate) fn data_size(folder: &Path) -> Result<u64, CoreError> {
    let mut total = 0;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if !is_data_entry(&entry.file_name().to_string_lossy()) {
            continue;
        }
        total += if entry.file_type()?.is_dir() {
            crate::storage::sizes::dir_size(&entry.path())?
        } else {
            entry.metadata()?.len()
        };
    }
    Ok(total)
}

fn is_sqlite(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "sqlite")
}

/// SQLite's journal files. A snapshot holds everything they would add.
pub(crate) fn is_sqlite_journal(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext == "sqlite-wal" || ext == "sqlite-shm" || ext == "sqlite-journal")
}

/// Copy what a backup holds into `dest`. Each SQLite file is a snapshot, so a
/// database that is open and in use still copies whole.
pub(crate) fn copy_backed_up(source: &Path, dest: &Path) -> Result<(), CoreError> {
    copy_entries(source, dest, &DATA_ENTRIES)
}

/// Copy everything that moves with the data folder into `dest`.
pub(crate) fn copy_data(source: &Path, dest: &Path) -> Result<(), CoreError> {
    copy_entries(source, dest, &[DATA_ENTRIES[0], DATA_ENTRIES[1], MODELS])
}

fn copy_entries(source: &Path, dest: &Path, names: &[&str]) -> Result<(), CoreError> {
    fs::create_dir_all(dest)?;
    for name in names {
        let from = source.join(name);
        if from.exists() {
            copy_entry(&from, &dest.join(name))?;
        }
    }
    Ok(())
}

fn copy_entry(from: &Path, to: &Path) -> Result<(), CoreError> {
    let kind = fs::symlink_metadata(from)?.file_type();
    if kind.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy_entry(&entry.path(), &to.join(entry.file_name()))?;
        }
    } else if kind.is_file() && !is_sqlite_journal(from) {
        if is_sqlite(from) {
            snapshot_sqlite(from, to)?;
        } else {
            fs::copy(from, to)?;
        }
    }
    Ok(())
}

fn snapshot_sqlite(from: &Path, to: &Path) -> Result<(), CoreError> {
    let conn = Connection::open(from)?;
    conn.execute("VACUUM INTO ?1", [to.to_string_lossy()])?;
    Ok(())
}

/// Check every file in the copy against its source. Plain files match byte
/// for byte. A SQLite snapshot is rewritten, so it is checked by SQLite.
pub(crate) fn verify_copy(source: &Path, dest: &Path) -> Result<(), CoreError> {
    for name in [DATA_ENTRIES[0], DATA_ENTRIES[1], MODELS] {
        let from = source.join(name);
        if from.exists() {
            verify_entry(&from, &dest.join(name))?;
        }
    }
    Ok(())
}

fn verify_entry(from: &Path, to: &Path) -> Result<(), CoreError> {
    let kind = fs::symlink_metadata(from)?.file_type();
    if kind.is_dir() {
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            verify_entry(&entry.path(), &to.join(entry.file_name()))?;
        }
    } else if kind.is_file() && !is_sqlite_journal(from) {
        let same = if is_sqlite(from) {
            sqlite_matches(from, to)?
        } else {
            same_bytes(from, to)?
        };
        if !same {
            return Err(CoreError::Refused(format!(
                "The copy of {} did not match.",
                from.display()
            )));
        }
    }
    Ok(())
}

/// Compare two files a piece at a time, since a model is many gigabytes.
fn same_bytes(from: &Path, to: &Path) -> Result<bool, CoreError> {
    if !to.is_file() || fs::metadata(from)?.len() != fs::metadata(to)?.len() {
        return Ok(false);
    }
    let (mut left, mut right) = (fs::File::open(from)?, fs::File::open(to)?);
    let (mut one, mut two) = (vec![0u8; 1 << 20], vec![0u8; 1 << 20]);
    loop {
        let read = left.read(&mut one)?;
        if read == 0 {
            return Ok(true);
        }
        right.read_exact(&mut two[..read])?;
        if one[..read] != two[..read] {
            return Ok(false);
        }
    }
}

fn sqlite_matches(from: &Path, to: &Path) -> Result<bool, CoreError> {
    if !to.is_file() {
        return Ok(false);
    }
    let source = Connection::open(from)?;
    let copy = Connection::open(to)?;
    let check: String = copy.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    Ok(check == "ok" && schema_version(&source)? == schema_version(&copy)?)
}

/// The number of migrations a SQLite file has run.
pub(crate) fn schema_version(conn: &Connection) -> Result<i64, CoreError> {
    Ok(conn.query_row("PRAGMA user_version", [], |row| row.get(0))?)
}

/// Remove the data from a folder, and leave whatever else is there.
pub(crate) fn remove_data(folder: &Path) -> Result<(), CoreError> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if !is_data_entry(&entry.file_name().to_string_lossy()) {
            continue;
        }
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

/// Write bytes through to `path`, then rename, so a reader never sees half.
pub(crate) fn write_whole(path: &Path, text: &str) -> Result<(), CoreError> {
    let part = path.with_extension("part");
    let mut file = fs::File::create(&part)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(part, path)?;
    Ok(())
}
