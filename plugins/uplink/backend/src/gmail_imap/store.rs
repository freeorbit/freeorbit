//! The Gmail over IMAP part's SQL (FREE-STORE, D-APP-087): the tables
//! `gmail_imap_account`, `gmail_imap_folder`, `gmail_imap_message`, and a read
//! under way's `gmail_imap_read` and `gmail_imap_progress`, as
//! docs/plugins/uplink/data-model/gmail-imap.md says.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result};

use super::{GmailFolder, Place, Seen};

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

/// Stop taking mail from Gmail: the account, its folders, and a read under
/// way go.
pub(crate) fn forget_account(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM gmail_imap_account;
         DELETE FROM gmail_imap_folder;
         DELETE FROM gmail_imap_read;
         DELETE FROM gmail_imap_progress;",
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

fn read_labels(text: &str) -> Result<BTreeSet<String>> {
    serde_json::from_str(text).map_err(|err| {
        freeorbit_plugin_api::rusqlite::Error::FromSqlConversionFailure(
            1,
            freeorbit_plugin_api::rusqlite::types::Type::Text,
            Box::new(err),
        )
    })
}

fn labels_json(labels: &BTreeSet<String>) -> Result<String> {
    serde_json::to_string(labels)
        .map_err(|err| freeorbit_plugin_api::rusqlite::Error::ToSqlConversionFailure(Box::new(err)))
}

/// Each message's labels, by its key, as the last finished read saved them,
/// `Unread` among them. `list` turns them into the form the readers take.
pub(crate) fn labels(
    conn: &Connection,
    list: impl Fn(&BTreeSet<String>) -> String,
) -> Result<BTreeMap<String, String>> {
    let mut stmt = conn.prepare("SELECT message_id, labels FROM gmail_imap_message")?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get(0)?, list(&read_labels(&row.get::<_, String>(1)?)?)))
    })?;
    rows.collect()
}

/// The label an unread message carries, here and in the read's folder sets
/// (MOD-288).
pub(crate) const UNREAD: &str = "Unread";

/// The finished read's messages, built from its checkpointed rows in one
/// statement, [`UNREAD`] added to each unread one's sorted labels, then the
/// read cleared (PERF-062). Every page is checkpointed as it is read, the last
/// too, so the rows are the whole read.
pub(crate) fn save_messages_from_read(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM gmail_imap_message", [])?;
    conn.execute(
        "INSERT INTO gmail_imap_message (message_id, labels)
         SELECT message_id,
                CASE WHEN is_read THEN labels ELSE (
                    SELECT json_group_array(value ORDER BY value)
                    FROM (SELECT value FROM json_each(gmail_imap_read.labels) UNION SELECT ?1)
                ) END
         FROM gmail_imap_read",
        [UNREAD],
    )?;
    clear_read(conn)
}

/// Every message a read under way has read so far, by its key.
pub(crate) fn read_so_far(conn: &Connection) -> Result<BTreeMap<String, Seen>> {
    let mut stmt = conn.prepare(
        "SELECT message_id, labels, is_read, size_bytes, from_domain FROM gmail_imap_read",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get(0)?,
            Seen {
                labels: read_labels(&row.get::<_, String>(1)?)?,
                read: row.get(2)?,
                bytes: row.get::<_, i64>(3)? as u64,
                domain: row.get(4)?,
            },
        ))
    })?;
    rows.collect()
}

/// A page's checkpoint: the messages it touched, as they stand now, and where
/// the read got to, in the caller's transaction, so a pause costs one page
/// (PERF-055).
pub(crate) fn save_page<'a>(
    conn: &Connection,
    touched: impl Iterator<Item = (&'a str, &'a Seen)>,
    place: &Place,
) -> Result<()> {
    let mut upsert = conn.prepare_cached(
        "INSERT INTO gmail_imap_read (message_id, labels, is_read, size_bytes, from_domain)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (message_id) DO UPDATE SET
            labels = excluded.labels, is_read = excluded.is_read,
            size_bytes = excluded.size_bytes, from_domain = excluded.from_domain",
    )?;
    for (key, message) in touched {
        upsert.execute(params![
            key,
            labels_json(&message.labels)?,
            message.read,
            message.bytes as i64,
            message.domain
        ])?;
    }
    conn.prepare_cached(
        "INSERT INTO gmail_imap_progress
            (id, folder_name, uid_validity, last_uid, next_number, message_count,
             folder_message_count)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (id) DO UPDATE SET
            folder_name = excluded.folder_name, uid_validity = excluded.uid_validity,
            last_uid = excluded.last_uid, next_number = excluded.next_number,
            message_count = excluded.message_count,
            folder_message_count = excluded.folder_message_count",
    )?
    .execute(params![
        place.folder,
        place.at.validity,
        place.at.last_uid,
        place.next,
        place.done as i64,
        place.in_folder as i64
    ])?;
    Ok(())
}

/// Where a read under way got to.
pub(crate) fn place(conn: &Connection) -> Result<Option<Place>> {
    conn.query_row(
        "SELECT folder_name, uid_validity, last_uid, next_number, message_count,
                folder_message_count
         FROM gmail_imap_progress WHERE id = 1",
        [],
        |row| {
            Ok(Place {
                folder: row.get(0)?,
                at: crate::imap::ReadTo {
                    validity: row.get(1)?,
                    last_uid: row.get(2)?,
                },
                next: row.get(3)?,
                done: row.get::<_, i64>(4)? as u64,
                in_folder: row.get::<_, i64>(5)? as u64,
            })
        },
    )
    .optional()
}

/// Forget a read under way: the rows it read and where it got to.
pub(crate) fn clear_read(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM gmail_imap_read;
         DELETE FROM gmail_imap_progress;",
    )
}

/// Forget the messages read, and any read under way.
pub(crate) fn clear_messages(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM gmail_imap_message", [])?;
    clear_read(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    // PERF-062: the SQL copy writes each message's labels as Rust would:
    // sorted, with Unread added to an unread one, and the read cleared.
    #[test]
    fn a_finished_read_becomes_the_messages_with_unread_added() {
        let conn = Connection::open_in_memory().unwrap();
        for sql in crate::migrations::MIGRATIONS {
            conn.execute_batch(sql).unwrap();
        }
        let rows: [(&str, &[&str], bool); 4] = [
            ("<a@x>", &["Inbox", "Clubs"], false),
            ("<b@x>", &["Inbox"], true),
            ("<c@x>", &[], false),
            ("<d@x>", &["Zürich", "Ärger", "Work/2026"], false),
        ];
        for (key, labels, read) in rows {
            let set: BTreeSet<String> = labels.iter().map(|l| (*l).to_owned()).collect();
            conn.execute(
                "INSERT INTO gmail_imap_read (message_id, labels, is_read) VALUES (?1, ?2, ?3)",
                params![key, labels_json(&set).unwrap(), read],
            )
            .unwrap();
        }
        save_messages_from_read(&conn).unwrap();
        for (key, labels, read) in rows {
            let mut want: BTreeSet<String> = labels.iter().map(|l| (*l).to_owned()).collect();
            if !read {
                want.insert("Unread".into());
            }
            let got: String = conn
                .query_row(
                    "SELECT labels FROM gmail_imap_message WHERE message_id = ?1",
                    [key],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(got, labels_json(&want).unwrap(), "{key}");
        }
        let left: i64 = conn
            .query_row("SELECT count(*) FROM gmail_imap_read", [], |row| row.get(0))
            .unwrap();
        assert_eq!(left, 0, "the read is cleared");
    }
}
