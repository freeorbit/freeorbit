//! The Files and hosts part's SQL and row mapping (FREE-STORE, D-APP-087,
//! D-APP-091): the tables `approved_file`, `save_target`, and
//! `approved_host`, as docs/app/data-model.md#files-and-hosts says.

use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::CoreError;

/// What every store function returns (MOD-264).
type Result<T> = std::result::Result<T, CoreError>;

/// One chosen file as stored: its entry, path, and name.
pub(crate) struct Row {
    pub(crate) entry: u32,
    pub(crate) path: PathBuf,
    pub(crate) name: String,
}

/// The chosen files under a key, in entry order.
pub(crate) fn chosen(db: &Connection, plugin_id: &str, key: &str) -> Result<Vec<Row>> {
    let mut stmt = db.prepare(
        "SELECT id, path, name FROM approved_file
         WHERE plugin_id = ?1 AND file_key = ?2 ORDER BY id",
    )?;
    let rows = stmt.query_map(params![plugin_id, key], |row| {
        Ok(Row {
            entry: row.get(0)?,
            path: PathBuf::from(row.get::<_, String>(1)?),
            name: row.get(2)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Add one chosen file after the key's last entry; its entry number, never
/// used before. Cached, since a pick adds several in one transaction.
pub(crate) fn add_chosen(
    db: &Connection,
    plugin_id: &str,
    key: &str,
    path: &Path,
    name: &str,
    bytes: u64,
) -> Result<u32> {
    db.prepare_cached(
        "INSERT INTO approved_file (plugin_id, file_key, path, name, size_bytes)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?
    .execute(params![
        plugin_id,
        key,
        path.to_string_lossy().as_ref(),
        name,
        bytes as i64
    ])?;
    Ok(db.last_insert_rowid() as u32)
}

/// Point a chosen entry at where its file is now (GM-01.13).
pub(crate) fn repoint(
    db: &Connection,
    plugin_id: &str,
    key: &str,
    entry: u32,
    path: &Path,
    bytes: u64,
) -> Result<()> {
    db.prepare_cached(
        "UPDATE approved_file SET path = ?1, size_bytes = ?2
         WHERE plugin_id = ?3 AND file_key = ?4 AND id = ?5",
    )?
    .execute(params![
        path.to_string_lossy().as_ref(),
        bytes as i64,
        plugin_id,
        key,
        entry
    ])?;
    Ok(())
}

/// Take one file off a key's list.
pub(crate) fn remove_chosen(db: &Connection, plugin_id: &str, key: &str, entry: u32) -> Result<()> {
    db.execute(
        "DELETE FROM approved_file WHERE plugin_id = ?1 AND file_key = ?2 AND id = ?3",
        params![plugin_id, key, entry],
    )?;
    Ok(())
}

/// Drop every file chosen under a key.
pub(crate) fn forget_key(db: &Connection, plugin_id: &str, key: &str) -> Result<()> {
    db.execute(
        "DELETE FROM approved_file WHERE plugin_id = ?1 AND file_key = ?2",
        params![plugin_id, key],
    )?;
    Ok(())
}

/// Drop everything a plugin picked or was approved for.
pub(crate) fn forget_plugin(db: &Connection, plugin_id: &str) -> Result<()> {
    db.execute(
        "DELETE FROM approved_file WHERE plugin_id = ?1",
        params![plugin_id],
    )?;
    db.execute(
        "DELETE FROM save_target WHERE plugin_id = ?1",
        params![plugin_id],
    )?;
    db.execute(
        "DELETE FROM approved_host WHERE plugin_id = ?1",
        params![plugin_id],
    )?;
    Ok(())
}

/// A save target's path, and whether it is a folder.
pub(crate) fn save_target(
    db: &Connection,
    plugin_id: &str,
    key: &str,
) -> Result<Option<(PathBuf, bool)>> {
    db.query_row(
        "SELECT path, is_folder FROM save_target WHERE plugin_id = ?1 AND target_key = ?2",
        params![plugin_id, key],
        |row| Ok((PathBuf::from(row.get::<_, String>(0)?), row.get(1)?)),
    )
    .optional()
    .map_err(CoreError::from)
}

/// Keep where the user chose to save, in place of the last.
pub(crate) fn set_save_target(
    db: &Connection,
    plugin_id: &str,
    key: &str,
    path: &Path,
    folder: bool,
) -> Result<()> {
    db.execute(
        "INSERT INTO save_target (plugin_id, target_key, path, is_folder) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(plugin_id, target_key) DO UPDATE SET path = ?3, is_folder = ?4",
        params![plugin_id, key, path.to_string_lossy().as_ref(), folder],
    )?;
    Ok(())
}

/// The server approved for one host line: its name and port.
pub(crate) fn host(
    db: &Connection,
    plugin_id: &str,
    host_id: &str,
) -> Result<Option<(String, u16)>> {
    db.query_row(
        "SELECT host, port FROM approved_host WHERE plugin_id = ?1 AND host_id = ?2",
        params![plugin_id, host_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
    .map_err(CoreError::from)
}

/// Keep the server approved for one host line, in place of the last.
pub(crate) fn set_host(
    db: &Connection,
    plugin_id: &str,
    host_id: &str,
    host: &str,
    port: u16,
) -> Result<()> {
    db.execute(
        "INSERT INTO approved_host (plugin_id, host_id, host, port) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(plugin_id, host_id) DO UPDATE SET host = ?3, port = ?4",
        params![plugin_id, host_id, host, port],
    )?;
    Ok(())
}

/// Every approved server: its plugin, host line, and host name.
pub(crate) fn hosts(db: &Connection) -> Result<Vec<(String, String, String)>> {
    db.prepare("SELECT plugin_id, host_id, host FROM approved_host")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<std::result::Result<_, _>>()
        .map_err(CoreError::from)
}

/// Forget the server approved for one host line.
pub(crate) fn delete_host(db: &Connection, plugin_id: &str, host_id: &str) -> Result<()> {
    db.execute(
        "DELETE FROM approved_host WHERE plugin_id = ?1 AND host_id = ?2",
        params![plugin_id, host_id],
    )?;
    Ok(())
}

/// Forget every save target, as a restored backup must: nothing is written
/// until the user chooses again (SEC-TRUST).
pub(crate) fn clear_save_targets(db: &Connection) -> Result<()> {
    db.execute("DELETE FROM save_target", [])?;
    Ok(())
}
