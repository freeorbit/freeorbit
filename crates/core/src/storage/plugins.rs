//! The Plugins part's SQL and row mapping (FREE-STORE, D-APP-087, D-APP-091):
//! the tables `plugin`, `plugin_approved_line`, `plugin_declined_ai_tool`,
//! `keychain_entry`, `plugin_tool_use`, `plugin_tool_choice`, and
//! `tool_server`, as docs/app/data-model.md#plugins says.

use std::collections::HashSet;

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::CoreError;

/// What every store function returns (MOD-264).
type Result<T> = std::result::Result<T, CoreError>;

/// A tool line's permission, and the server address and tool it picked.
pub(crate) type SavedToolUse = (String, Option<String>, Option<String>);

/// Whether a plugin is installed and on. None when the app has no row for it.
pub(crate) fn flags(db: &Connection, plugin_id: &str) -> Result<Option<(bool, bool)>> {
    db.query_row(
        "SELECT is_installed, is_enabled FROM plugin WHERE id = ?1",
        params![plugin_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
    .map_err(CoreError::from)
}

/// Record a plugin installed and on, at the version the user approved.
pub(crate) fn install(db: &Connection, plugin_id: &str, version: &str) -> Result<()> {
    db.execute(
        "INSERT INTO plugin (id, is_installed, is_enabled, approved_version)
         VALUES (?1, 1, 1, ?2)
         ON CONFLICT(id) DO UPDATE SET is_installed = 1, is_enabled = 1, approved_version = ?2",
        params![plugin_id, version],
    )?;
    Ok(())
}

/// Say the app knows a plugin, with no install, such as one a restored
/// backup's secrets name.
pub(crate) fn know(db: &Connection, plugin_id: &str) -> Result<()> {
    db.execute(
        "INSERT OR IGNORE INTO plugin (id) VALUES (?1)",
        params![plugin_id],
    )?;
    Ok(())
}

/// Turn a plugin on or off.
pub(crate) fn set_enabled(db: &Connection, plugin_id: &str, enabled: bool) -> Result<()> {
    db.execute(
        "UPDATE plugin SET is_enabled = ?2 WHERE id = ?1",
        params![plugin_id, enabled],
    )?;
    Ok(())
}

/// Record a plugin uninstalled; its row stays (docs/app/data-model.md).
pub(crate) fn uninstall(db: &Connection, plugin_id: &str) -> Result<()> {
    db.execute(
        "UPDATE plugin SET is_installed = 0, is_enabled = 0 WHERE id = ?1",
        params![plugin_id],
    )?;
    Ok(())
}

/// The model a plugin's assistant uses, when the user chose one (APP-31).
pub(crate) fn assistant_model(db: &Connection, plugin_id: &str) -> Result<Option<String>> {
    Ok(db
        .query_row(
            "SELECT assistant_model FROM plugin WHERE id = ?1",
            params![plugin_id],
            |row| row.get(0),
        )
        .optional()?
        .flatten())
}

/// Choose the model for one plugin's assistant (APP-31).
pub(crate) fn set_assistant_model(db: &Connection, plugin_id: &str, model: &str) -> Result<()> {
    db.execute(
        "UPDATE plugin SET assistant_model = ?2 WHERE id = ?1",
        params![plugin_id, model],
    )?;
    Ok(())
}

/// Forget every plugin's choice of a model that has gone.
pub(crate) fn clear_assistant_model(db: &Connection, model: &str) -> Result<()> {
    db.execute(
        "UPDATE plugin SET assistant_model = NULL WHERE assistant_model = ?1",
        params![model],
    )?;
    Ok(())
}

/// Whether the user dismissed the model tip for a plugin (APP-30).
pub(crate) fn is_model_tip_dismissed(db: &Connection, plugin_id: &str) -> Result<bool> {
    Ok(db
        .query_row(
            "SELECT is_model_tip_dismissed FROM plugin WHERE id = ?1",
            params![plugin_id],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or(false))
}

/// Stop suggesting a model for a plugin (APP-30).
pub(crate) fn dismiss_model_tip(db: &Connection, plugin_id: &str) -> Result<()> {
    db.execute(
        "UPDATE plugin SET is_model_tip_dismissed = 1 WHERE id = ?1",
        params![plugin_id],
    )?;
    Ok(())
}

/// Keep a manifest line as approved, once. Cached, since an install approves
/// every line in one transaction.
pub(crate) fn approve_line(db: &Connection, plugin_id: &str, line: &str) -> Result<()> {
    db.prepare_cached(
        "INSERT OR IGNORE INTO plugin_approved_line (plugin_id, line) VALUES (?1, ?2)",
    )?
    .execute(params![plugin_id, line])?;
    Ok(())
}

/// The manifest lines the user approved for a plugin.
pub(crate) fn approved_lines(db: &Connection, plugin_id: &str) -> Result<HashSet<String>> {
    let mut stmt = db.prepare("SELECT line FROM plugin_approved_line WHERE plugin_id = ?1")?;
    let rows = stmt.query_map(params![plugin_id], |row| row.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The optional AI actions the user declined at install.
pub(crate) fn declined_ai_tools(db: &Connection, plugin_id: &str) -> Result<HashSet<String>> {
    let mut stmt =
        db.prepare("SELECT tool_id FROM plugin_declined_ai_tool WHERE plugin_id = ?1")?;
    let rows = stmt.query_map(params![plugin_id], |row| row.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Keep the optional AI actions declined at install, in place of the last.
pub(crate) fn set_declined_ai_tools(
    db: &Connection,
    plugin_id: &str,
    tools: &[String],
) -> Result<()> {
    db.execute(
        "DELETE FROM plugin_declined_ai_tool WHERE plugin_id = ?1",
        params![plugin_id],
    )?;
    let mut insert =
        db.prepare("INSERT INTO plugin_declined_ai_tool (plugin_id, tool_id) VALUES (?1, ?2)")?;
    for tool in tools {
        insert.execute(params![plugin_id, tool])?;
    }
    Ok(())
}

/// Every keychain entry the app keeps a note of, as `(owner, name)`, the
/// app's own under its reserved id. Never a value.
pub(crate) fn keychain_entries(db: &Connection) -> Result<Vec<(String, String)>> {
    db.prepare("SELECT ifnull(plugin_id, ?1), secret_name FROM keychain_entry ORDER BY 1, 2")?
        .query_map(params![freeorbit_plugin_api::RESERVED_ID], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<rusqlite::Result<_>>()
        .map_err(CoreError::from)
}

/// The names of the keychain entries a plugin stored.
pub(crate) fn keychain_names(db: &Connection, plugin_id: &str) -> Result<Vec<String>> {
    let mut stmt = db.prepare("SELECT secret_name FROM keychain_entry WHERE plugin_id = ?1")?;
    let rows = stmt.query_map(params![plugin_id], |row| row.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Note a keychain entry, once; `owner` None is the app's own.
pub(crate) fn add_keychain_entry(db: &Connection, owner: Option<&str>, name: &str) -> Result<()> {
    db.execute(
        "INSERT INTO keychain_entry (plugin_id, secret_name) VALUES (?1, ?2) ON CONFLICT DO NOTHING",
        params![owner, name],
    )?;
    Ok(())
}

/// Forget a keychain entry's note; `owner` None is the app's own.
pub(crate) fn remove_keychain_entry(
    db: &Connection,
    owner: Option<&str>,
    name: &str,
) -> Result<()> {
    db.execute(
        "DELETE FROM keychain_entry WHERE ifnull(plugin_id, '') = ?1 AND secret_name = ?2",
        params![owner.unwrap_or_default(), name],
    )?;
    Ok(())
}

/// One tool line's saved permission, and the server address and tool it
/// picked. None when the line has no row.
pub(crate) fn tool_use(
    db: &Connection,
    plugin_id: &str,
    use_id: &str,
) -> Result<Option<SavedToolUse>> {
    db.query_row(
        "SELECT plugin_tool_use.permission, tool_server.address, plugin_tool_choice.tool
         FROM plugin_tool_use
         LEFT JOIN plugin_tool_choice USING (plugin_id, use_id)
         LEFT JOIN tool_server ON tool_server.id = plugin_tool_choice.tool_server_id
         WHERE plugin_tool_use.plugin_id = ?1 AND plugin_tool_use.use_id = ?2",
        params![plugin_id, use_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
    .optional()
    .map_err(CoreError::from)
}

/// Keep a tool line's permission, and its pick of a server's tool, or none.
/// A tool on a server no longer saved is no pick at all.
pub(crate) fn save_tool_use(
    db: &Connection,
    plugin_id: &str,
    use_id: &str,
    permission: &str,
    choice: Option<(&str, &str)>,
) -> Result<()> {
    db.execute(
        "INSERT INTO plugin_tool_use (plugin_id, use_id, permission) VALUES (?1, ?2, ?3)
         ON CONFLICT(plugin_id, use_id) DO UPDATE SET permission = ?3",
        params![plugin_id, use_id, permission],
    )?;
    db.execute(
        "DELETE FROM plugin_tool_choice WHERE plugin_id = ?1 AND use_id = ?2",
        params![plugin_id, use_id],
    )?;
    if let Some((server, tool)) = choice {
        db.execute(
            "INSERT INTO plugin_tool_choice (plugin_id, use_id, tool_server_id, tool)
             SELECT ?1, ?2, id, ?4 FROM tool_server WHERE address = ?3",
            params![plugin_id, use_id, server, tool],
        )?;
    }
    Ok(())
}

/// Forget every tool line a plugin saved; their picks go by cascade.
pub(crate) fn clear_tool_uses(db: &Connection, plugin_id: &str) -> Result<()> {
    db.execute(
        "DELETE FROM plugin_tool_use WHERE plugin_id = ?1",
        params![plugin_id],
    )?;
    Ok(())
}

/// Set every tool line to ask first, as a restored backup must (SEC-TRUST).
pub(crate) fn ask_every_tool_use(db: &Connection) -> Result<()> {
    db.execute("UPDATE plugin_tool_use SET permission = 'ask'", [])?;
    Ok(())
}

/// The saved tool server addresses, in the order added.
pub(crate) fn tool_servers(db: &Connection) -> Result<Vec<String>> {
    let mut stmt = db.prepare("SELECT address FROM tool_server ORDER BY id")?;
    let rows = stmt.query_map([], |row| row.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Save a tool server's address, once.
pub(crate) fn add_tool_server(db: &Connection, address: &str) -> Result<()> {
    db.execute(
        "INSERT OR IGNORE INTO tool_server (address) VALUES (?1)",
        params![address],
    )?;
    Ok(())
}

/// Forget a tool server; each tool picked on it goes by cascade.
pub(crate) fn remove_tool_server(db: &Connection, address: &str) -> Result<()> {
    db.execute(
        "DELETE FROM tool_server WHERE address = ?1",
        params![address],
    )?;
    Ok(())
}
