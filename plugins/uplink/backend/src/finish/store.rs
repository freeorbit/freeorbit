//! The Finish part's SQL (FREE-STORE, D-APP-087): the tables `watch_state`,
//! `finish_backup`, and `finish_retire`, as
//! docs/plugins/uplink/data-model/finish.md says. The watch's proposals are
//! services, in the Checklist part's store.

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result};

/// The final backup's state and day (GM-22); none: not started.
pub(crate) fn backup(conn: &Connection) -> Result<Option<(String, String)>> {
    conn.query_row(
        "SELECT state, set_on FROM finish_backup WHERE id = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

/// Set the backup done or skipped on a day, or back to not started with none.
pub(crate) fn save_backup(conn: &Connection, state: Option<&str>, day: &str) -> Result<()> {
    match state {
        None => conn.execute("DELETE FROM finish_backup", [])?,
        Some(state) => conn.execute(
            "INSERT INTO finish_backup (id, state, set_on) VALUES (1, ?1, ?2)
             ON CONFLICT (id) DO UPDATE SET state = excluded.state, set_on = excluded.set_on",
            params![state, day],
        )?,
    };
    Ok(())
}

/// Gmail's retirement and its day (GM-23); none: not chosen.
pub(crate) fn retire(conn: &Connection) -> Result<Option<(String, String)>> {
    conn.query_row(
        "SELECT choice, set_on FROM finish_retire WHERE id = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

pub(crate) fn save_retire(conn: &Connection, choice: &str, day: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO finish_retire (id, choice, set_on) VALUES (1, ?1, ?2)
         ON CONFLICT (id) DO UPDATE SET choice = excluded.choice, set_on = excluded.set_on",
        params![choice, day],
    )?;
    Ok(())
}

/// The watch's state row as stored: stopped, last check, forwarded count,
/// problem, and the day a newer Takeout was read.
pub(crate) type WatchRow = (bool, Option<String>, u64, Option<String>, Option<String>);

pub(crate) fn watch_state(conn: &Connection) -> Result<Option<WatchRow>> {
    conn.query_row(
        "SELECT is_stopped, checked_at, forwarded_count, problem, archive_read_on
         FROM watch_state WHERE id = 1",
        [],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get::<_, i64>(2)? as u64,
                row.get(3)?,
                row.get(4)?,
            ))
        },
    )
    .optional()
}

/// Make the state row, so an UPDATE has a row to change.
fn ensure_state(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT INTO watch_state (id) VALUES (1) ON CONFLICT (id) DO NOTHING",
        [],
    )?;
    Ok(())
}

/// Stop or start watching.
pub(crate) fn save_stopped(conn: &Connection, stopped: bool) -> Result<()> {
    ensure_state(conn)?;
    conn.execute(
        "UPDATE watch_state SET is_stopped = ?1 WHERE id = 1",
        [stopped],
    )?;
    Ok(())
}

/// A newer Takeout was read today, local time.
pub(crate) fn save_archive_read(conn: &Connection) -> Result<()> {
    ensure_state(conn)?;
    conn.execute(
        "UPDATE watch_state SET archive_read_on = strftime('%Y-%m-%d', 'now', 'localtime')
         WHERE id = 1",
        [],
    )?;
    Ok(())
}

/// Where the last check's Inbox read got to: UIDVALIDITY and the last UID.
pub(crate) fn read_to(conn: &Connection) -> Result<Option<(i64, i64)>> {
    conn.query_row(
        "SELECT inbox_uid_validity, inbox_last_uid FROM watch_state
         WHERE id = 1 AND inbox_uid_validity IS NOT NULL",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

/// Remember where this check's Inbox read got to, or forget it with none.
pub(crate) fn save_read_to(conn: &Connection, reached: Option<(i64, i64)>) -> Result<()> {
    ensure_state(conn)?;
    conn.execute(
        "UPDATE watch_state SET inbox_uid_validity = ?1, inbox_last_uid = ?2 WHERE id = 1",
        params![reached.map(|r| r.0), reached.map(|r| r.1)],
    )?;
    Ok(())
}

/// The forwarded count the last check saved.
pub(crate) fn forwarded(conn: &Connection) -> Result<u64> {
    conn.query_row(
        "SELECT forwarded_count FROM watch_state WHERE id = 1",
        [],
        |row| row.get::<_, i64>(0),
    )
    .optional()
    .map(|n| n.unwrap_or(0) as u64)
}

/// Forget why the last check failed, and where it read to (D-GM-140).
pub(crate) fn clear_problem(conn: &Connection) -> Result<()> {
    conn.execute(
        "UPDATE watch_state SET problem = NULL, inbox_uid_validity = NULL, inbox_last_uid = NULL",
        [],
    )?;
    Ok(())
}

/// Record a mailbox check now. A failed one keeps the last good count.
pub(crate) fn save_check(
    conn: &Connection,
    problem: Option<&str>,
    forwarded: Option<u64>,
) -> Result<()> {
    ensure_state(conn)?;
    conn.execute(
        "UPDATE watch_state SET problem = ?1,
            checked_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
            forwarded_count = coalesce(?2, forwarded_count)
         WHERE id = 1",
        params![problem, forwarded.map(|n| n as i64)],
    )?;
    Ok(())
}
