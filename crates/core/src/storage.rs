//! One SQLite file for the app and one per plugin, under the data folder.

use std::fs;
use std::path::{Path, PathBuf};

use dealphabet_plugin_api::Migration;
use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};

use crate::error::CoreError;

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
];

pub fn app_db_path(data_dir: &Path) -> PathBuf {
    data_dir.join("app.sqlite")
}

pub fn plugin_dir(data_dir: &Path, plugin_id: &str) -> PathBuf {
    data_dir.join("plugins").join(plugin_id)
}

pub fn plugin_db_path(data_dir: &Path, plugin_id: &str) -> PathBuf {
    plugin_dir(data_dir, plugin_id).join("plugin.sqlite")
}

pub fn open_app_db(data_dir: &Path) -> Result<Connection, CoreError> {
    fs::create_dir_all(data_dir)?;
    open_with(&app_db_path(data_dir), APP_MIGRATIONS)
}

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
    if !migrations.is_empty() {
        let steps = migrations.iter().map(|sql| M::up(sql)).collect();
        Migrations::new(steps).to_latest(&mut conn)?;
    }
    Ok(conn)
}
