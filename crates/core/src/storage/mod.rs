//! One SQLite file for the app and one per plugin, under the data folder:
//! opening one and running its migrations. Where the files are is in
//! `paths`, and sizes in `sizes`.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use freeorbit_plugin_api::Migration;
use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};

use crate::error::CoreError;

pub mod paths;
pub mod sizes;

use paths::{app_db_path, plugin_db_path, plugin_dir};

/// Each plugin's open database, by plugin id.
pub type PluginDbs = Arc<Mutex<HashMap<String, Arc<Mutex<Connection>>>>>;

/// The app database's schema, from `migrations/` (see build.rs). A released
/// migration never changes; a change is a new file at the end.
const APP_MIGRATIONS: &[Migration] = include!(concat!(env!("OUT_DIR"), "/migrations.rs"));

/// How many migrations this app knows, to spot data from a newer one.
pub fn app_migration_count() -> usize {
    APP_MIGRATIONS.len()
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

/// The plugin's shared database, opened and migrated on first use.
pub fn shared_plugin_db(
    dbs: &PluginDbs,
    data_dir: &Path,
    plugin_id: &str,
    migrations: &'static [Migration],
    changes: &Arc<crate::changes::Changes>,
) -> Result<Arc<Mutex<Connection>>, CoreError> {
    let mut dbs = dbs.lock().map_err(|_| CoreError::StorageLock)?;
    if let Some(db) = dbs.get(plugin_id) {
        return Ok(db.clone());
    }
    let mut conn = open_plugin_db(data_dir, plugin_id, migrations)?;
    // Every write to it is heard, so pages refetch then (D-APP-081).
    changes.watch(&mut conn, plugin_id)?;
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
        // Chunk 38i: the order journeys were last used in (APP-11.4).
        "ee1f49160188efe9",
        // Chunk 37a: Claude's spend by local month (APP-44.10).
        "8f4644afc77212dc",
        // Chunk 37o1: a key's chosen files as a list (D-APP-083).
        "441a442b83375bb4",
    ];

    #[test]
    fn released_migrations_are_unchanged_and_in_order() {
        freeorbit_plugin_api::assert_released_migrations(super::APP_MIGRATIONS, RELEASED);
    }
}
