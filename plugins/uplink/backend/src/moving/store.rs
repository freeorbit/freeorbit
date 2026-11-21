//! The Move part's SQL (FREE-STORE, D-APP-087): folder and calendar choices,
//! saved items, the mail checkpoint, typed counts, the IMAP copy, the review
//! marks, and forwarding, as docs/plugins/uplink/data-model/move.md says.

use std::collections::BTreeMap;

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result};

/// Forget every move table taken from what was read: the saves, checks,
/// checkpoint, choices, and review marks. The copy's are `clear_copy`'s.
pub(crate) fn clear_all(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM move_item;
         DELETE FROM move_check;
         DELETE FROM move_mail_progress;
         DELETE FROM move_choice;
         DELETE FROM review_mark;",
    )
}

/// Forget the contacts and calendar saves, when an archive beside Gmail goes.
pub(crate) fn clear_contacts_and_calendars(conn: &Connection) -> Result<()> {
    conn.execute(
        "DELETE FROM move_item WHERE item IN ('contacts', 'calendar')",
        [],
    )?;
    Ok(())
}

/// Each folder or calendar choice, by (kind, name).
pub(crate) fn choices(conn: &Connection) -> Result<BTreeMap<(String, String), bool>> {
    conn.prepare("SELECT kind, name, is_included FROM move_choice")?
        .query_map([], |row| Ok(((row.get(0)?, row.get(1)?), row.get(2)?)))?
        .collect()
}

/// Tick or untick these names of one kind, one cached statement.
pub(crate) fn save_choices(
    conn: &Connection,
    kind: &str,
    names: &[&str],
    included: bool,
) -> Result<()> {
    let mut upsert = conn.prepare_cached(
        "INSERT INTO move_choice (kind, name, is_included) VALUES (?1, ?2, ?3)
         ON CONFLICT (kind, name) DO UPDATE SET is_included = excluded.is_included",
    )?;
    for name in names {
        upsert.execute(params![kind, name, included])?;
    }
    Ok(())
}

/// An item's row: state, how many were saved, and the provider it was
/// imported into.
pub(crate) type ItemRow = (String, u64, Option<String>);

pub(crate) fn items(conn: &Connection) -> Result<BTreeMap<String, ItemRow>> {
    conn.prepare("SELECT item, state, saved_count, provider_slug FROM move_item")?
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                (row.get(1)?, row.get::<_, i64>(2)? as u64, row.get(3)?),
            ))
        })?
        .collect()
}

/// Mark an item saved with its count.
pub(crate) fn save_item_saved(conn: &Connection, item: &str, saved: u64) -> Result<()> {
    conn.execute(
        "INSERT INTO move_item (item, state, saved_count) VALUES (?1, 'saved', ?2)
         ON CONFLICT (item) DO UPDATE SET state = 'saved', saved_count = excluded.saved_count",
        params![item, saved as i64],
    )?;
    Ok(())
}

/// Mark a saved item imported into a provider. How many changed: none
/// when it was not saved.
pub(crate) fn save_item_imported(
    conn: &Connection,
    item: &str,
    provider_slug: Option<&str>,
) -> Result<usize> {
    conn.execute(
        "UPDATE move_item SET state = 'imported', provider_slug = ?2 WHERE item = ?1",
        params![item, provider_slug],
    )
}

/// Mark an item skipped; its check goes.
pub(crate) fn save_item_skipped(conn: &Connection, item: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO move_item (item, state, saved_count) VALUES (?1, 'skipped', 0)
         ON CONFLICT (item) DO UPDATE SET state = 'skipped', saved_count = 0",
        [item],
    )?;
    clear_check(conn, item)
}

/// Back to not started: the item's row and its check go.
pub(crate) fn clear_item(conn: &Connection, item: &str) -> Result<()> {
    conn.execute("DELETE FROM move_item WHERE item = ?1", [item])?;
    clear_check(conn, item)
}

/// Each item's typed count and whether a difference was accepted.
pub(crate) fn checks(conn: &Connection) -> Result<BTreeMap<String, (Option<u64>, bool)>> {
    conn.prepare("SELECT item, typed_count, is_difference_accepted FROM move_check")?
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                (row.get::<_, Option<i64>>(1)?.map(|n| n as u64), row.get(2)?),
            ))
        })?
        .collect()
}

/// The count the user typed, or none; a new count clears an accept.
pub(crate) fn save_typed(conn: &Connection, item: &str, typed: Option<u64>) -> Result<()> {
    conn.execute(
        "INSERT INTO move_check (item, typed_count, is_difference_accepted) VALUES (?1, ?2, 0)
         ON CONFLICT (item) DO UPDATE SET
            typed_count = excluded.typed_count, is_difference_accepted = 0",
        params![item, typed.map(|n| n as i64)],
    )?;
    Ok(())
}

/// Accept a difference (GM-10).
pub(crate) fn accept_check(conn: &Connection, item: &str) -> Result<()> {
    conn.execute(
        "UPDATE move_check SET is_difference_accepted = 1 WHERE item = ?1",
        [item],
    )?;
    Ok(())
}

fn clear_check(conn: &Connection, item: &str) -> Result<()> {
    conn.execute("DELETE FROM move_check WHERE item = ?1", [item])?;
    Ok(())
}

/// The mail save's checkpoint: messages passed, written, and the file's length.
pub(crate) fn mail_progress(conn: &Connection) -> Result<Option<(u64, u64, u64)>> {
    conn.query_row(
        "SELECT seen_count, written_count, file_bytes FROM move_mail_progress WHERE id = 1",
        [],
        |row| {
            Ok((
                row.get::<_, i64>(0)? as u64,
                row.get::<_, i64>(1)? as u64,
                row.get::<_, i64>(2)? as u64,
            ))
        },
    )
    .optional()
}

pub(crate) fn save_mail_progress(
    conn: &Connection,
    seen: u64,
    written: u64,
    bytes: u64,
) -> Result<()> {
    conn.prepare_cached(
        "INSERT INTO move_mail_progress (id, seen_count, written_count, file_bytes)
         VALUES (1, ?1, ?2, ?3)
         ON CONFLICT (id) DO UPDATE SET
            seen_count = excluded.seen_count, written_count = excluded.written_count,
            file_bytes = excluded.file_bytes",
    )?
    .execute(params![seen as i64, written as i64, bytes as i64])?;
    Ok(())
}

pub(crate) fn clear_mail_progress(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM move_mail_progress", [])?;
    Ok(())
}

/// The new mailbox's login for the copy.
pub(crate) fn imap_username(conn: &Connection) -> Result<Option<String>> {
    conn.query_row(
        "SELECT username FROM imap_account WHERE id = 1",
        [],
        |row| row.get(0),
    )
    .optional()
}

/// The provider an earlier copy went to.
pub(crate) fn imap_provider(conn: &Connection) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT provider_slug FROM imap_account WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()?
        .flatten())
}

pub(crate) fn save_imap_account(
    conn: &Connection,
    username: &str,
    provider_slug: Option<&str>,
) -> Result<()> {
    conn.execute(
        "INSERT INTO imap_account (id, username, provider_slug) VALUES (1, ?1, ?2)
         ON CONFLICT (id) DO UPDATE SET
            username = excluded.username, provider_slug = excluded.provider_slug",
        params![username, provider_slug],
    )?;
    Ok(())
}

/// Forget the sign-in and the copy's progress.
pub(crate) fn forget_imap_account(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM imap_account", [])?;
    clear_copy(conn)
}

/// Forget the copy's folders and progress.
pub(crate) fn clear_copy(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM imap_folder;
         DELETE FROM imap_progress;",
    )
}

/// One folder of the copy as stored.
pub(crate) struct FolderRow {
    pub dest_folder: String,
    pub is_new_folder: bool,
    pub state: String,
    pub copied: u64,
    pub turned_away: u64,
    pub note: String,
    pub server_count: Option<u64>,
    pub is_accepted: bool,
}

/// Every folder of the copy, by its Gmail name.
pub(crate) fn imap_folders(conn: &Connection) -> Result<BTreeMap<String, FolderRow>> {
    conn.prepare(
        "SELECT gmail_folder, dest_folder, is_new_folder, state, copied_count, turned_away_count,
                note, server_count, is_difference_accepted
         FROM imap_folder",
    )?
    .query_map([], |row| {
        Ok((
            row.get(0)?,
            FolderRow {
                dest_folder: row.get(1)?,
                is_new_folder: row.get(2)?,
                state: row.get(3)?,
                copied: row.get::<_, i64>(4)? as u64,
                turned_away: row.get::<_, i64>(5)? as u64,
                note: row.get(6)?,
                server_count: row.get::<_, Option<i64>>(7)?.map(|n| n as u64),
                is_accepted: row.get(8)?,
            },
        ))
    })?
    .collect()
}

/// Messages copied in all.
pub(crate) fn copied_total(conn: &Connection) -> Result<u64> {
    conn.query_row(
        "SELECT coalesce(sum(copied_count), 0) FROM imap_folder",
        [],
        |row| row.get::<_, i64>(0),
    )
    .map(|n| n as u64)
}

/// Add a folder, pending, or set where an existing one goes.
pub(crate) fn save_folder_dest(
    conn: &Connection,
    gmail_folder: &str,
    dest_folder: &str,
    is_new_folder: bool,
) -> Result<()> {
    conn.prepare_cached(
        "INSERT INTO imap_folder (gmail_folder, dest_folder, is_new_folder, state)
         VALUES (?1, ?2, ?3, 'pending')
         ON CONFLICT (gmail_folder) DO UPDATE SET
            dest_folder = excluded.dest_folder, is_new_folder = excluded.is_new_folder",
    )?
    .execute(params![gmail_folder, dest_folder, is_new_folder])?;
    Ok(())
}

/// Add a folder found after the sign-in, with no destination yet.
pub(crate) fn add_folder(conn: &Connection, gmail_folder: &str) -> Result<()> {
    conn.prepare_cached(
        "INSERT INTO imap_folder (gmail_folder, state) VALUES (?1, 'pending')
         ON CONFLICT (gmail_folder) DO NOTHING",
    )?
    .execute([gmail_folder])?;
    Ok(())
}

/// Set a folder's state, clearing its note; turned-away mail counts only
/// on a copied folder.
pub(crate) fn restart_folder(conn: &Connection, gmail_folder: &str, state: &str) -> Result<()> {
    conn.prepare_cached(
        "UPDATE imap_folder SET state = ?2, note = '',
            turned_away_count = iif(?2 = 'copied', turned_away_count, 0)
         WHERE gmail_folder = ?1",
    )?
    .execute(params![gmail_folder, state])?;
    Ok(())
}

/// Record a count read on the new side; a new count clears an accept.
pub(crate) fn save_server_count(conn: &Connection, gmail_folder: &str, count: u64) -> Result<()> {
    conn.prepare_cached(
        "UPDATE imap_folder SET
            is_difference_accepted = iif(server_count = ?2, is_difference_accepted, 0),
            server_count = ?2
         WHERE gmail_folder = ?1",
    )?
    .execute(params![gmail_folder, count as i64])?;
    Ok(())
}

/// Accept a folder whose count differs.
pub(crate) fn accept_folder(conn: &Connection, gmail_folder: &str) -> Result<()> {
    conn.execute(
        "UPDATE imap_folder SET is_difference_accepted = 1
         WHERE gmail_folder = ?1 AND server_count IS NOT NULL",
        [gmail_folder],
    )?;
    Ok(())
}

/// Every pending or copying folder fails with this note.
pub(crate) fn unstick_folders(conn: &Connection, note: &str) -> Result<()> {
    conn.execute(
        "UPDATE imap_folder SET state = 'failed', note = ?1 WHERE state IN ('pending', 'copying')",
        [note],
    )?;
    Ok(())
}

/// How far the copy's pass got.
pub(crate) fn imap_progress(conn: &Connection) -> Result<Option<u64>> {
    conn.query_row(
        "SELECT seen_count FROM imap_progress WHERE id = 1",
        [],
        |row| row.get::<_, i64>(0),
    )
    .optional()
    .map(|n| n.map(|n| n as u64))
}

pub(crate) fn clear_imap_progress(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM imap_progress", [])?;
    Ok(())
}

/// A copy checkpoint: the pass's place, then each folder's counts.
pub(crate) fn save_copy_checkpoint<'a>(
    conn: &Connection,
    seen: u64,
    folders: impl Iterator<Item = (&'a str, u64, u64, bool)>,
) -> Result<()> {
    conn.prepare_cached(
        "INSERT INTO imap_progress (id, seen_count) VALUES (1, ?1)
         ON CONFLICT (id) DO UPDATE SET seen_count = excluded.seen_count",
    )?
    .execute([seen as i64])?;
    let mut update = conn.prepare_cached(
        "UPDATE imap_folder SET copied_count = ?2, turned_away_count = ?3, is_new_folder = ?4
         WHERE gmail_folder = ?1",
    )?;
    for (name, copied, turned_away, is_new) in folders {
        update.execute(params![name, copied as i64, turned_away as i64, is_new])?;
    }
    Ok(())
}

/// Keep where a folder goes, worked out at sign-in.
pub(crate) fn save_destination(
    conn: &Connection,
    gmail_folder: &str,
    dest_folder: &str,
) -> Result<()> {
    conn.prepare_cached(
        "UPDATE imap_folder SET dest_folder = ?2, is_new_folder = 0 WHERE gmail_folder = ?1",
    )?
    .execute(params![gmail_folder, dest_folder])?;
    Ok(())
}

/// Set a folder's state and note.
pub(crate) fn save_folder_state(
    conn: &Connection,
    gmail_folder: &str,
    state: &str,
    note: Option<&str>,
) -> Result<()> {
    conn.prepare_cached(
        "UPDATE imap_folder SET state = ?2, note = coalesce(?3, note) WHERE gmail_folder = ?1",
    )?
    .execute(params![gmail_folder, state, note])?;
    Ok(())
}

/// A folder failed: its note and its counts so far.
pub(crate) fn save_folder_failed(
    conn: &Connection,
    gmail_folder: &str,
    note: &str,
    copied: u64,
    turned_away: u64,
) -> Result<()> {
    conn.prepare_cached(
        "UPDATE imap_folder SET state = 'failed', note = ?2, copied_count = ?3,
            turned_away_count = ?4
         WHERE gmail_folder = ?1",
    )?
    .execute(params![
        gmail_folder,
        note,
        copied as i64,
        turned_away as i64
    ])?;
    Ok(())
}

/// Each review mark, by (kind, name).
pub(crate) fn marks(conn: &Connection) -> Result<BTreeMap<(String, String), String>> {
    conn.prepare("SELECT kind, name, mark FROM review_mark")?
        .query_map([], |row| Ok(((row.get(0)?, row.get(1)?), row.get(2)?)))?
        .collect()
}

/// Mark a filter or a label, or clear its mark with none.
pub(crate) fn save_mark(
    conn: &Connection,
    kind: &str,
    name: &str,
    mark: Option<&str>,
) -> Result<()> {
    match mark {
        Some(mark) => conn.execute(
            "INSERT INTO review_mark (kind, name, mark) VALUES (?1, ?2, ?3)
             ON CONFLICT (kind, name) DO UPDATE SET mark = excluded.mark",
            params![kind, name, mark],
        )?,
        None => conn.execute(
            "DELETE FROM review_mark WHERE kind = ?1 AND name = ?2",
            params![kind, name],
        )?,
    };
    Ok(())
}

/// What the user said about forwarding: added, confirmed, on, copy kept.
pub(crate) fn forward(conn: &Connection) -> Result<Option<[bool; 4]>> {
    conn.query_row(
        "SELECT is_address_added, is_confirmed, is_turned_on, is_copy_kept
         FROM forward_state WHERE id = 1",
        [],
        |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?]),
    )
    .optional()
}

/// Save the forwarding steps, or forget them with none ("I turned it off").
pub(crate) fn save_forward(conn: &Connection, steps: Option<[bool; 4]>) -> Result<()> {
    match steps {
        None => conn.execute("DELETE FROM forward_state", [])?,
        Some([added, confirmed, on, kept]) => conn.execute(
            "INSERT INTO forward_state (id, is_address_added, is_confirmed, is_turned_on, is_copy_kept)
             VALUES (1, ?1, ?2, ?3, ?4)
             ON CONFLICT (id) DO UPDATE SET
                is_address_added = excluded.is_address_added, is_confirmed = excluded.is_confirmed,
                is_turned_on = excluded.is_turned_on, is_copy_kept = excluded.is_copy_kept",
            params![added, confirmed, on, kept],
        )?,
    };
    Ok(())
}
