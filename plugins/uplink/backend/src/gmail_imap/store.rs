//! The Gmail over IMAP part's SQL (FREE-STORE, D-APP-087): the tables
//! `gmail_imap_account`, `gmail_imap_folder`, and `gmail_imap_message`, as
//! docs/plugins/uplink/data-model/gmail-imap.md says.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result};

use super::GmailFolder;

/// The Gmail login; none unless mail comes from Gmail.
pub(crate) fn username(conn: &Connection) -> Result<Option<String>> {
    conn.query_row(
        "SELECT username FROM gmail_imap_account WHERE id = 1",
        [],
        |row| row.get(0),
    )
    .optional()
}

pub(crate) fn save_username(conn: &Connection, username: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO gmail_imap_account (id, username) VALUES (1, ?1)
         ON CONFLICT (id) DO UPDATE SET username = excluded.username",
        [username],
    )?;
    Ok(())
}

/// Stop taking mail from Gmail: the account and its folders go.
pub(crate) fn forget_account(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM gmail_imap_account;
         DELETE FROM gmail_imap_folder;",
    )
}

/// Each Gmail folder and its count, in the server's order.
pub(crate) fn folders(conn: &Connection) -> Result<Vec<GmailFolder>> {
    conn.prepare("SELECT name, message_count FROM gmail_imap_folder ORDER BY id")?
        .query_map([], |row| {
            Ok(GmailFolder {
                name: row.get(0)?,
                count: row.get::<_, i64>(1)? as u64,
            })
        })?
        .collect()
}

/// Replace the folders, in the server's order.
pub(crate) fn save_folders(conn: &Connection, folders: &[GmailFolder]) -> Result<()> {
    conn.execute("DELETE FROM gmail_imap_folder", [])?;
    let mut insert =
        conn.prepare_cached("INSERT INTO gmail_imap_folder (name, message_count) VALUES (?1, ?2)")?;
    for folder in folders {
        insert.execute(params![folder.name, folder.count as i64])?;
    }
    Ok(())
}

/// Each message's labels, by its key. `list` turns the stored labels into
/// the form the readers take.
pub(crate) fn labels(
    conn: &Connection,
    list: impl Fn(&BTreeSet<String>) -> String,
) -> Result<BTreeMap<String, String>> {
    let mut stmt = conn.prepare("SELECT message_id, labels FROM gmail_imap_message")?;
    let rows = stmt.query_map([], |row| {
        let text: String = row.get(1)?;
        let labels: BTreeSet<String> = serde_json::from_str(&text).map_err(|err| {
            freeorbit_plugin_api::rusqlite::Error::FromSqlConversionFailure(
                1,
                freeorbit_plugin_api::rusqlite::types::Type::Text,
                Box::new(err),
            )
        })?;
        Ok((row.get(0)?, list(&labels)))
    })?;
    rows.collect()
}

/// Replace the messages, one cached insert each (PERF-041).
pub(crate) fn save_messages<'a>(
    conn: &Connection,
    messages: impl Iterator<Item = (&'a str, &'a BTreeSet<String>)>,
) -> Result<()> {
    conn.execute("DELETE FROM gmail_imap_message", [])?;
    let mut insert =
        conn.prepare_cached("INSERT INTO gmail_imap_message (message_id, labels) VALUES (?1, ?2)")?;
    for (key, labels) in messages {
        let labels = serde_json::Value::from_iter(labels.iter().cloned()).to_string();
        insert.execute(params![key, labels])?;
    }
    Ok(())
}

pub(crate) fn clear_messages(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM gmail_imap_message", [])?;
    Ok(())
}
