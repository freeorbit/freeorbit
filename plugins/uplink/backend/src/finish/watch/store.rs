//! What the mailbox watch keeps: its proposals, its state row, and where its
//! last Inbox read got to (D-GM-140). Split from the watch's runs (MOD-224).

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::{self, params, Connection, OptionalExtension};
use freeorbit_plugin_api::{PluginContext, PluginError};

use super::{WatchProblem, WatchSender};
use crate::imap;
use crate::services::scan::{self, Org};

/// What a sender is checked against before it is proposed: the checklist's
/// organizations and the names the user added.
pub(super) struct Known {
    scanned: BTreeSet<String>,
    added: BTreeSet<String>,
}

/// What a new sender is checked against: the checklist and the names added.
pub(super) fn checked_against(ctx: &PluginContext) -> Result<Known, PluginError> {
    Ok(Known {
        scanned: scan::scanned_keys(ctx)?,
        added: crate::services::checklist::added(ctx)?
            .into_values()
            .map(|name| name.to_lowercase())
            .collect(),
    })
}

/// Save what a check found as proposals, in the caller's transaction: one for
/// each shown organization the checklist does not have, never Google's own. A
/// known sender keeps its state. With `adds`, the check read only new mail,
/// so its counts, dates, and lists add to the proposal already there;
/// otherwise they replace it (D-GM-140).
pub(super) fn save_proposals(
    conn: &Connection,
    mut orgs: BTreeMap<String, Org>,
    adds: bool,
    known: &Known,
) -> Result<(), PluginError> {
    if adds {
        for (organization, old) in proposals_found(conn, orgs.keys())? {
            if let Some(org) = orgs.get_mut(&organization) {
                org.count += old.count;
                org.earliest = [org.earliest.take(), old.earliest]
                    .into_iter()
                    .flatten()
                    .min();
                org.latest = [org.latest.take(), old.latest].into_iter().flatten().max();
                org.kinds.extend(old.kinds);
                org.domains.extend(old.domains);
                org.addresses.extend(old.addresses);
            }
        }
    }
    for (organization, org) in orgs {
        let named = known.added.contains(&org.name.to_lowercase());
        if known.scanned.contains(&organization)
            || named
            || is_google(&organization)
            || !scan::is_visible(&org)
        {
            continue;
        }
        conn.execute(
            "INSERT INTO watch_proposal
                (organization, name, count, earliest, latest, kinds, domains, addresses, state)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'pending')
             ON CONFLICT(organization) DO UPDATE SET
                count = excluded.count, earliest = excluded.earliest,
                latest = excluded.latest, kinds = excluded.kinds,
                domains = excluded.domains, addresses = excluded.addresses",
            params![
                organization,
                org.name,
                org.count as i64,
                org.earliest,
                org.latest,
                crate::services::placement::join_list(&org.kinds),
                crate::services::placement::join_list(&org.domains),
                crate::services::placement::join_list(&org.addresses),
            ],
        )?;
    }
    Ok(())
}

/// The columns `proposal_org` reads, in its order.
const PROPOSAL_COLUMNS: &str = "name, count, earliest, latest, kinds, domains, addresses";

/// One `watch_proposal` row read into an Org, from its column `first` on in
/// `PROPOSAL_COLUMNS`' order: the one place its columns are read (MOD-229).
fn proposal_org(row: &rusqlite::Row<'_>, first: usize) -> rusqlite::Result<Org> {
    let list = |at: usize| -> rusqlite::Result<BTreeSet<String>> {
        Ok(crate::services::placement::split_list(
            &row.get::<_, String>(first + at)?,
        ))
    };
    Ok(Org {
        name: row.get(first)?,
        count: row.get::<_, i64>(first + 1)? as u64,
        earliest: row.get(first + 2)?,
        latest: row.get(first + 3)?,
        kinds: list(4)?,
        domains: list(5)?,
        addresses: list(6)?,
        ..Org::named(String::new())
    })
}

/// The proposals already saved for these organizations, in any state.
pub(super) fn proposals_found<'a>(
    conn: &Connection,
    organizations: impl Iterator<Item = &'a String>,
) -> Result<BTreeMap<String, Org>, PluginError> {
    let mut stmt = conn.prepare_cached(&format!(
        "SELECT {PROPOSAL_COLUMNS} FROM watch_proposal WHERE organization = ?1"
    ))?;
    let mut found = BTreeMap::new();
    for organization in organizations {
        let row = stmt
            .query_row([organization], |row| proposal_org(row, 0))
            .optional()?;
        if let Some(org) = row {
            found.insert(organization.clone(), org);
        }
    }
    Ok(found)
}

/// The accepted proposals, by organization.
pub(super) fn accepted_proposals(conn: &Connection) -> Result<BTreeMap<String, Org>, PluginError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT organization, {PROPOSAL_COLUMNS} FROM watch_proposal WHERE state = 'accepted'"
    ))?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, proposal_org(row, 1)?))
    })?;
    Ok(rows.collect::<Result<BTreeMap<_, _>, _>>()?)
}

/// Accept or dismiss one proposal not accepted yet. Returns how many changed.
pub(super) fn decide_proposal(
    conn: &Connection,
    organization: &str,
    accept: bool,
) -> Result<usize, PluginError> {
    let state = if accept { "accepted" } else { "dismissed" };
    Ok(conn.execute(
        "UPDATE watch_proposal SET state = ?2 WHERE organization = ?1 AND state != 'accepted'",
        params![organization, state],
    )?)
}

/// Stop or start watching.
pub(super) fn save_stopped(conn: &Connection, stopped: bool) -> Result<(), PluginError> {
    ensure_state(conn)?;
    conn.execute(
        "UPDATE watch_state SET stopped = ?1 WHERE id = 1",
        params![stopped as i64],
    )?;
    Ok(())
}

/// A newer Takeout was read today, local time.
pub(super) fn save_archive_read(conn: &Connection) -> Result<(), PluginError> {
    ensure_state(conn)?;
    conn.execute(
        "UPDATE watch_state SET archive_read = strftime('%Y-%m-%d', 'now', 'localtime') WHERE id = 1",
        [],
    )?;
    Ok(())
}

/// The Prepare Takeout's owner, the old address forwarded mail names.
pub(super) fn owner(conn: &Connection) -> Result<Option<String>, PluginError> {
    Ok(conn
        .query_row(
            "SELECT address FROM takeout_owner WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()?)
}

/// Where the last check's Inbox read got to.
pub(super) fn read_to(conn: &Connection) -> Result<Option<imap::ReadTo>, PluginError> {
    Ok(conn
        .query_row(
            "SELECT inbox_validity, inbox_last_uid FROM watch_state WHERE id = 1",
            [],
            |row| Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, Option<i64>>(1)?)),
        )
        .optional()?
        .and_then(|(validity, last)| {
            Some(imap::ReadTo {
                validity: u32::try_from(validity?).ok()?,
                last_uid: u32::try_from(last?).ok()?,
            })
        }))
}

/// Remember where this check's Inbox read got to, for the next one.
pub(super) fn save_read_to(
    conn: &Connection,
    reached: Option<imap::ReadTo>,
) -> Result<(), PluginError> {
    ensure_state(conn)?;
    conn.execute(
        "UPDATE watch_state SET inbox_validity = ?1, inbox_last_uid = ?2 WHERE id = 1",
        params![
            reached.map(|to| i64::from(to.validity)),
            reached.map(|to| i64::from(to.last_uid))
        ],
    )?;
    Ok(())
}

/// The forwarded count the last check saved, which a read of new mail adds to.
pub(super) fn saved_forwarded(conn: &Connection) -> Result<u64, PluginError> {
    Ok(conn
        .query_row(
            "SELECT forwarded FROM watch_state WHERE id = 1",
            [],
            |row| row.get::<_, i64>(0),
        )
        .optional()?
        .unwrap_or(0) as u64)
}

/// Google's own mail: google.com and its subdomains (GM-21.12). Gmail sends
/// it to every account, so it is never a service to move (GM-21.10).
pub(super) fn is_google(organization: &str) -> bool {
    organization == "google.com" || organization.ends_with(".google.com")
}

/// The proposals in one state, pending or dismissed, for the Finish page.
pub(super) fn watch_senders(
    conn: &Connection,
    state: &str,
) -> Result<Vec<WatchSender>, PluginError> {
    let mut stmt = conn.prepare(
        "SELECT organization, name, count, earliest, kinds, addresses
         FROM watch_proposal WHERE state = ?1 ORDER BY earliest, name",
    )?;
    let rows = stmt.query_map([state], |row| {
        Ok(WatchSender {
            organization: row.get(0)?,
            name: row.get(1)?,
            count: row.get::<_, i64>(2)? as u64,
            earliest: row.get(3)?,
            kinds: crate::services::placement::labels_in_order(
                &crate::services::placement::split_list(&row.get::<_, String>(4)?),
            ),
            address: crate::services::placement::split_list(&row.get::<_, String>(5)?)
                .into_iter()
                .next(),
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub(super) struct Stored {
    pub(super) stopped: bool,
    pub(super) checked: Option<String>,
    pub(super) forwarded: u64,
    pub(super) problem: Option<WatchProblem>,
    pub(super) archive_read: Option<String>,
}

/// The watch's one state row, or a fresh one when there is none yet.
pub(super) fn load_state(conn: &Connection) -> Result<Stored, PluginError> {
    let row = conn
        .query_row(
            "SELECT stopped, checked, forwarded, problem, archive_read FROM watch_state WHERE id = 1",
            [],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                ))
            },
        )
        .optional()?;
    let Some((stopped, checked, forwarded, problem, archive_read)) = row else {
        return Ok(Stored {
            stopped: false,
            checked: None,
            forwarded: 0,
            problem: None,
            archive_read: None,
        });
    };
    let problem = match problem.as_deref() {
        Some("refused") => Some(WatchProblem::Refused),
        Some("unreachable") => Some(WatchProblem::Unreachable),
        _ => None,
    };
    Ok(Stored {
        stopped: stopped == 1,
        checked,
        forwarded: forwarded as u64,
        problem,
        archive_read,
    })
}

/// Make the state row, so an UPDATE has a row to change.
pub(super) fn ensure_state(conn: &Connection) -> Result<(), PluginError> {
    conn.execute(
        "INSERT INTO watch_state (id, stopped, forwarded) VALUES (1, 0, 0) ON CONFLICT(id) DO NOTHING",
        [],
    )?;
    Ok(())
}

/// Forget why the last check failed, and where it read to, because the
/// sign-in changed: the next check reads the new Inbox afresh (D-GM-140).
pub(crate) fn clear_problem(conn: &Connection) -> Result<(), PluginError> {
    conn.execute(
        "UPDATE watch_state SET problem = NULL, inbox_validity = NULL, inbox_last_uid = NULL",
        [],
    )?;
    Ok(())
}

/// Record a mailbox check. A failed one keeps the last good count.
pub(super) fn save_check(
    conn: &Connection,
    problem: Option<WatchProblem>,
    forwarded: Option<u64>,
) -> Result<(), PluginError> {
    ensure_state(conn)?;
    let problem = problem.map(|p| match p {
        WatchProblem::Refused => "refused",
        _ => "unreachable",
    });
    conn.execute(
        "UPDATE watch_state SET problem = ?1,
            checked = strftime('%Y-%m-%d %H:%M', 'now', 'localtime'),
            forwarded = COALESCE(?2, forwarded)
         WHERE id = 1",
        params![problem, forwarded.map(|n| n as i64)],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // TEST-045, D-GM-140: where a read got to is kept as it was saved, a
    // missing one is none, and a new sign-in forgets it.
    #[test]
    fn where_the_inbox_read_got_to_is_kept_and_forgotten_on_a_new_sign_in() {
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_tx(|conn| {
            assert_eq!(read_to(conn)?, None);
            let to = imap::ReadTo {
                validity: 7,
                last_uid: 42,
            };
            save_read_to(conn, Some(to))?;
            assert_eq!(read_to(conn)?, Some(to));
            clear_problem(conn)?;
            assert_eq!(read_to(conn)?, None);
            Ok(())
        })
        .unwrap();
    }
}
