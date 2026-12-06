//! One SQLite file for the app and one per plugin, under the data folder:
//! opening one and running its migrations. Where the files are is in
//! `paths`, and sizes in `sizes`.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use freeorbit_plugin_api::Migration;
use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};

use crate::error::CoreError;

pub mod files;
pub mod jobs;
pub mod journeys;
pub mod paths;
pub mod plugins;
pub mod settings;
pub mod sizes;

use paths::{app_db_path, plugin_db_path, plugin_dir};

/// The plugin a row belongs to: None for the app's own rows, which the
/// schema keeps with a null `plugin_id` (docs/app/data-model.md, MOD-265).
pub(crate) fn owner_of(plugin_id: &str) -> Option<&str> {
    (plugin_id != freeorbit_plugin_api::RESERVED_ID).then_some(plugin_id)
}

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
    let conn = open_with(&app_db_path(data_dir), APP_MIGRATIONS)?;
    settings::ensure_rows(&conn)?;
    Ok(conn)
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

/// How long a statement waits on another connection's lock before it fails:
/// the hot-paths doc's budget for a database lock (PERF-054).
const BUSY_WAIT: Duration = Duration::from_secs(1);

fn open_with(path: &Path, migrations: &'static [Migration]) -> Result<Connection, CoreError> {
    let mut conn = Connection::open(path)?;
    conn.busy_timeout(BUSY_WAIT)?;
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
        // Chunk 38t: the schema reset before release (D-APP-084).
        "e35c8966726af5e5",
        // Chunk 39f: launch_when_paused (D-APP-092).
        "46d35e23af14b618",
        // Chunk CH-57: look_name (D-DS-164).
        "5a96501aeebdfa0b",
        // Chunk CH-57: an existing install keeps Breeze (D-DS-164, DATA-006).
        "0d4757272cf6d8e5",
        // Chunk CH-58: look_motion (D-APP-129).
        "4224a8245f04bc7d",
        // Chunk CH-61: look_title_bar (D-DS-173).
        "b902ccea695ce5a7",
        // Chunk CH-69: setup_step, existing installs done (D-APP-145).
        "2ad92a1c9ab7db98",
        // Chunk CH-52: the support card's choices and instants (D-APP-148).
        "d99f2f7a9a61bb5d",
        // Chunk CH-52: an earlier install's first run starts at the update (D-APP-149).
        "5923794d1059d7e3",
        // Chunk CH-83: a new install's accent is Amber (D-DS-203).
        "56be770fafb92517",
        // Chunk CH-85: look_panels, Solid panels (D-APP-167).
        "5f00e35926ea31b5",
    ];

    #[test]
    fn released_migrations_are_unchanged_and_in_order() {
        freeorbit_plugin_api::assert_released_migrations(super::APP_MIGRATIONS, RELEASED);
    }
}

#[cfg(test)]
mod look_name_migration {
    use super::{app_db_path, open_app_db, open_with, settings, APP_MIGRATIONS};

    fn look_name(dir: &std::path::Path) -> String {
        open_app_db(dir)
            .unwrap()
            .query_row("SELECT look_name FROM app_setting", [], |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn an_install_from_before_the_freeorbit_look_keeps_breeze() {
        // 0004: an existing settings row keeps the only look it had (D-DS-164).
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path()).unwrap();
        let before = open_with(&app_db_path(dir.path()), &APP_MIGRATIONS[..2]).unwrap();
        settings::ensure_rows(&before).unwrap();
        drop(before);
        assert_eq!(look_name(dir.path()), "breeze");
    }
}

#[cfg(test)]
mod accent_migration {
    use super::{app_db_path, open_app_db, open_with, settings, APP_MIGRATIONS};

    fn accent(dir: &std::path::Path) -> String {
        open_app_db(dir)
            .unwrap()
            .query_row("SELECT accent FROM app_setting", [], |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn an_install_from_before_amber_keeps_its_accent() {
        // 0010 rebuilds app_setting; the row it copies keeps the accent it had.
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path()).unwrap();
        let before = open_with(&app_db_path(dir.path()), &APP_MIGRATIONS[..9]).unwrap();
        settings::ensure_rows(&before).unwrap();
        before
            .execute("UPDATE app_setting SET look_title_bar = 'system'", [])
            .unwrap();
        drop(before);
        assert_eq!(accent(dir.path()), "blue");
        let title_bar: String = open_app_db(dir.path())
            .unwrap()
            .query_row("SELECT look_title_bar FROM app_setting", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(title_bar, "system");
    }
}
