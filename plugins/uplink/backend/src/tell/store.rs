//! The Tell part's SQL (FREE-STORE, D-APP-087): the tables `tell_pick`,
//! `tell_message`, `tell_result`, and `tell_done`, as
//! docs/plugins/uplink/data-model/tell.md says. Contacts are the Archive read
//! part's.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result};

/// Every picked address, lower case.
pub(crate) fn picks(conn: &Connection) -> Result<BTreeSet<String>> {
    conn.prepare("SELECT email FROM tell_pick")?
        .query_map([], |row| row.get(0))?
        .collect()
}

/// Each pick with its result's state, if any.
pub(crate) fn pick_states(conn: &Connection) -> Result<Vec<(String, Option<String>)>> {
    conn.prepare(
        "SELECT tell_pick.email, tell_result.state FROM tell_pick
         LEFT JOIN tell_result ON tell_result.email = tell_pick.email",
    )?
    .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
    .collect()
}

/// Pick or unpick these addresses, lower case, one cached statement (PERF-032).
/// A change of picks undoes "tell nobody".
pub(crate) fn save_picks<'a>(
    conn: &Connection,
    emails: impl Iterator<Item = &'a str>,
    picked: bool,
) -> Result<()> {
    conn.execute("DELETE FROM tell_done", [])?;
    let mut stmt = conn.prepare_cached(if picked {
        "INSERT INTO tell_pick (email) VALUES (?1) ON CONFLICT (email) DO NOTHING"
    } else {
        "DELETE FROM tell_pick WHERE email = ?1"
    })?;
    for email in emails {
        stmt.execute([email.to_lowercase()])?;
    }
    Ok(())
}

pub(crate) fn clear_picks(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM tell_pick", [])?;
    Ok(())
}

/// The subject, the body, and whether the assistant drafted the body; none
/// until the user edits.
pub(crate) fn message(conn: &Connection) -> Result<Option<(String, String, bool)>> {
    conn.query_row(
        "SELECT subject, body, is_drafted FROM tell_message WHERE id = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
    .optional()
}

/// Save the subject and body, and whether the assistant drafted the body.
pub(crate) fn save_message(
    conn: &Connection,
    subject: &str,
    body: &str,
    drafted: bool,
) -> Result<()> {
    conn.execute(
        "INSERT INTO tell_message (id, subject, body, is_drafted) VALUES (1, ?1, ?2, ?3)
         ON CONFLICT (id) DO UPDATE SET
            subject = excluded.subject, body = excluded.body, is_drafted = excluded.is_drafted",
        params![subject, body, drafted],
    )?;
    Ok(())
}

/// Each result by address: its state and why it failed.
pub(crate) fn results(conn: &Connection) -> Result<BTreeMap<String, (String, String)>> {
    conn.prepare("SELECT email, state, failure FROM tell_result")?
        .query_map([], |row| Ok((row.get(0)?, (row.get(1)?, row.get(2)?))))?
        .collect()
}

/// Record one person's result: sent, failed with why, or told by hand.
pub(crate) fn save_result(
    conn: &Connection,
    email: &str,
    name: &str,
    state: &str,
    failure: &str,
) -> Result<()> {
    conn.prepare_cached(
        "INSERT INTO tell_result (email, name, state, failure) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (email) DO UPDATE SET
            name = excluded.name, state = excluded.state, failure = excluded.failure",
    )?
    .execute(params![email.to_lowercase(), name, state, failure])?;
    Ok(())
}

/// Whether the user finished without telling anyone (GM-19).
pub(crate) fn nobody_told(conn: &Connection) -> Result<bool> {
    conn.query_row(
        "SELECT is_nobody_told FROM tell_done WHERE id = 1",
        [],
        |row| row.get(0),
    )
    .optional()
    .map(|found| found.unwrap_or(false))
}

/// "Finish without telling anyone": the picks are cleared.
pub(crate) fn save_nobody_told(conn: &Connection) -> Result<()> {
    clear_picks(conn)?;
    conn.execute(
        "INSERT INTO tell_done (id, is_nobody_told) VALUES (1, 1)
         ON CONFLICT (id) DO UPDATE SET is_nobody_told = 1",
        [],
    )?;
    Ok(())
}
