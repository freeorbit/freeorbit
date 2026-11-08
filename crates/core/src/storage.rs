//! One SQLite file for the app and one per plugin, under the data folder.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use freeorbit_plugin_api::Migration;
use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};

use crate::error::CoreError;

/// Each plugin's open database, by plugin id.
pub type PluginDbs = Arc<Mutex<HashMap<String, Arc<Mutex<Connection>>>>>;

const APP_MIGRATIONS: &[Migration] = &[
    "CREATE TABLE settings (
        key TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );
    CREATE TABLE plugin_state (
        id TEXT PRIMARY KEY,
        installed INTEGER NOT NULL DEFAULT 0,
        enabled INTEGER NOT NULL DEFAULT 0,
        approved_version TEXT
    );",
    "CREATE TABLE declined_ai_tool (
        plugin_id TEXT NOT NULL REFERENCES plugin_state(id),
        tool_id TEXT NOT NULL,
        PRIMARY KEY (plugin_id, tool_id)
    );",
    "CREATE TABLE plugin_secret (
        plugin_id TEXT NOT NULL,
        key TEXT NOT NULL,
        PRIMARY KEY (plugin_id, key)
    );",
    "CREATE TABLE journey_place (
        plugin_id TEXT PRIMARY KEY,
        part TEXT NOT NULL,
        item TEXT NOT NULL
    );",
    "CREATE TABLE approved_file (
        plugin_id TEXT NOT NULL,
        key TEXT NOT NULL,
        path TEXT NOT NULL,
        name TEXT NOT NULL,
        bytes INTEGER NOT NULL,
        PRIMARY KEY (plugin_id, key)
    );
    CREATE TABLE job (
        id TEXT PRIMARY KEY,
        plugin_id TEXT NOT NULL,
        kind TEXT NOT NULL,
        state TEXT NOT NULL,
        title TEXT NOT NULL,
        part TEXT NOT NULL,
        done INTEGER NOT NULL,
        total INTEGER NOT NULL,
        message TEXT NOT NULL
    );",
    "CREATE TABLE hidden_help (
        plugin_id TEXT NOT NULL,
        step_id TEXT NOT NULL,
        PRIMARY KEY (plugin_id, step_id)
    );",
    "CREATE TABLE save_target (
        plugin_id TEXT NOT NULL,
        key TEXT NOT NULL,
        path TEXT NOT NULL,
        folder INTEGER NOT NULL,
        PRIMARY KEY (plugin_id, key)
    );",
    "CREATE TABLE approved_host (
        plugin_id TEXT NOT NULL,
        host_id TEXT NOT NULL,
        host TEXT NOT NULL,
        port INTEGER NOT NULL,
        PRIMARY KEY (plugin_id, host_id)
    );",
    "CREATE TABLE approved_line (
        plugin_id TEXT NOT NULL,
        line TEXT NOT NULL,
        PRIMARY KEY (plugin_id, line)
    );
    ALTER TABLE plugin_state ADD COLUMN lines_recorded INTEGER NOT NULL DEFAULT 0;",
    "CREATE TABLE tool_server (address TEXT PRIMARY KEY);
    INSERT OR IGNORE INTO tool_server (address)
        SELECT value FROM settings WHERE key = 'tool_address';
    DELETE FROM settings WHERE key IN ('tool_address', 'tool_name', 'tool_text');
    CREATE TABLE plugin_tool_use (
        plugin_id TEXT NOT NULL,
        use_id TEXT NOT NULL,
        permission TEXT NOT NULL,
        server TEXT,
        tool TEXT,
        PRIMARY KEY (plugin_id, use_id)
    );",
];

/// How many migrations this app knows, to spot data from a newer one.
pub fn app_migration_count() -> usize {
    APP_MIGRATIONS.len()
}

pub fn app_db_path(data_dir: &Path) -> PathBuf {
    data_dir.join("app.sqlite")
}

pub fn plugin_dir(data_dir: &Path, plugin_id: &str) -> PathBuf {
    data_dir.join("plugins").join(plugin_id)
}

pub fn plugin_db_path(data_dir: &Path, plugin_id: &str) -> PathBuf {
    plugin_dir(data_dir, plugin_id).join("plugin.sqlite")
}

/// Open the app's database, running its migrations.
pub fn open_app_db(data_dir: &Path) -> Result<Connection, CoreError> {
    fs::create_dir_all(data_dir)?;
    keep_private(data_dir);
    open_with(&app_db_path(data_dir), APP_MIGRATIONS)
}

/// Keep the data folder from other accounts on this computer (SEC-STORE). A
/// disk with no such permissions refuses, and the folder still works.
fn keep_private(data_dir: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(data_dir, fs::Permissions::from_mode(0o700));
    }
    #[cfg(not(unix))]
    let _ = data_dir;
}

/// A short size, or an empty string when there is nothing stored. Sizes count
/// in thousands, as a download page does, so a model reads the same everywhere.
pub fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return String::new();
    }
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let kb = bytes as f64 / 1000.0;
    if kb < 1000.0 {
        return format!("{} KB", kb.round() as u64);
    }
    let mb = kb / 1000.0;
    if mb >= 1000.0 {
        return format!("{:.1} GB", mb / 1000.0);
    }
    if mb >= 10.0 {
        format!("{} MB", mb.round() as u64)
    } else {
        format!("{mb:.1} MB")
    }
}

/// Bytes in a folder and everything under it. Zero when the folder is gone.
pub fn dir_size(path: &Path) -> Result<u64, CoreError> {
    if !path.exists() {
        return Ok(0);
    }
    let mut total = 0;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        if meta.is_dir() {
            total += dir_size(&entry.path())?;
        } else {
            total += meta.len();
        }
    }
    Ok(total)
}

/// Delete a plugin's data folder. It is fine if there is none.
pub fn remove_plugin_dir(data_dir: &Path, plugin_id: &str) -> Result<(), CoreError> {
    let dir = plugin_dir(data_dir, plugin_id);
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

/// The plugin's shared database, opened and migrated on first use.
pub fn shared_plugin_db(
    dbs: &PluginDbs,
    data_dir: &Path,
    plugin_id: &str,
    migrations: &'static [Migration],
) -> Result<Arc<Mutex<Connection>>, CoreError> {
    let mut dbs = dbs.lock().map_err(|_| CoreError::StorageLock)?;
    if let Some(db) = dbs.get(plugin_id) {
        return Ok(db.clone());
    }
    let conn = open_plugin_db(data_dir, plugin_id, migrations)?;
    let db = Arc::new(Mutex::new(conn));
    dbs.insert(plugin_id.to_owned(), db.clone());
    Ok(db)
}

/// Open a plugin's database, running its migrations.
pub fn open_plugin_db(
    data_dir: &Path,
    plugin_id: &str,
    migrations: &'static [Migration],
) -> Result<Connection, CoreError> {
    fs::create_dir_all(plugin_dir(data_dir, plugin_id))?;
    open_with(&plugin_db_path(data_dir, plugin_id), migrations)
}

fn open_with(path: &Path, migrations: &'static [Migration]) -> Result<Connection, CoreError> {
    let mut conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    // Deleted rows are overwritten, not left in free pages, so text the user
    // removed cannot be read back out of the file (DR-17, decided 2026-11-05).
    conn.pragma_update(None, "secure_delete", "ON")?;
    if !migrations.is_empty() {
        let steps = migrations.iter().map(|sql| M::up(sql)).collect();
        Migrations::new(steps).to_latest(&mut conn)?;
    }
    Ok(conn)
}

/// Whether a name is one plain file name, so joining it to a folder stays
/// inside it: not empty, no folder separator, not `.` or `..`, and no NUL.
pub fn plain_file_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\', '\0']) && name != "." && name != ".."
}

#[cfg(test)]
mod names {
    #[test]
    fn a_plain_file_name_stays_inside_its_folder() {
        assert!(super::plain_file_name("test-secrets.json"));
        for bad in ["", ".", "..", "a/b", "a\\b", "../x", "a\0b"] {
            assert!(!super::plain_file_name(bad), "{bad:?}");
        }
    }
}

#[cfg(test)]
mod released_migrations {
    /// One fingerprint per migration already in someone's database. A
    /// migration is never edited, removed, or moved once listed here: a new
    /// one goes at the end of the list, and its fingerprint is added here.
    const RELEASED: &[&str] = &[
        "09d572957158becd",
        "424458ac79628918",
        "5e2ac9961f2a95a7",
        "669e0ffd4e373d88",
        "65d9a2ee806eef9c",
        "8a7c5ff735211e5b",
        "bcc7867e330bba40",
        "aa11a43854badd31",
        "0eb130e828a6b26b",
        "341b584356166144",
    ];

    fn fingerprint(text: &str) -> String {
        let mut hash = 0xcbf29ce484222325u64;
        for byte in text.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        format!("{hash:016x}")
    }

    #[test]
    fn released_migrations_are_unchanged_and_in_order() {
        let now: Vec<String> = super::APP_MIGRATIONS
            .iter()
            .map(|m| fingerprint(m))
            .collect();
        assert!(
            now.len() >= RELEASED.len(),
            "a released migration was removed"
        );
        for (n, (got, want)) in now.iter().zip(RELEASED).enumerate() {
            assert_eq!(
                got, want,
                "migration {n} changed or moved. Add new ones at the end."
            );
        }
        assert_eq!(
            now.len(),
            RELEASED.len(),
            "a new migration is not fingerprinted yet. Add these to RELEASED: {:?}",
            &now[RELEASED.len()..]
        );
    }
}
