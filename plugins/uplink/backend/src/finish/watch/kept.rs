//! What the mailbox watch keeps: its proposals, its state row, and where its
//! last Inbox read got to (D-GM-140). Split from the watch's runs (MOD-224).
//! The SQL is in the Checklist and Finish stores (FREE-STORE).

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::Connection;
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
        crate::services::store::save_proposal(conn, &organization, &org)?;
    }
    Ok(())
}

/// The proposals already saved for these organizations, in any state.
pub(super) fn proposals_found<'a>(
    conn: &Connection,
    organizations: impl Iterator<Item = &'a String>,
) -> Result<BTreeMap<String, Org>, PluginError> {
    Ok(crate::services::store::proposals_found(
        conn,
        organizations,
    )?)
}

/// The accepted proposals, by organization.
pub(super) fn accepted_proposals(conn: &Connection) -> Result<BTreeMap<String, Org>, PluginError> {
    Ok(crate::services::store::accepted_proposals(conn)?)
}

/// Accept or dismiss one proposal not accepted yet. Returns how many changed.
pub(super) fn decide_proposal(
    conn: &Connection,
    organization: &str,
    accept: bool,
) -> Result<usize, PluginError> {
    Ok(crate::services::store::decide_proposal(
        conn,
        organization,
        accept,
    )?)
}

/// Stop or start watching.
pub(super) fn save_stopped(conn: &Connection, stopped: bool) -> Result<(), PluginError> {
    Ok(crate::finish::store::save_stopped(conn, stopped)?)
}

/// A newer Takeout was read on `day`, the app's today.
pub(super) fn save_archive_read(conn: &Connection, day: &str) -> Result<(), PluginError> {
    Ok(crate::finish::store::save_archive_read(conn, day)?)
}

/// The Prepare Takeout's owner, the old address forwarded mail names.
pub(super) fn owner(conn: &Connection) -> Result<Option<String>, PluginError> {
    Ok(crate::takeout::store::owner(conn)?)
}

/// Where the last check's Inbox read got to.
pub(super) fn read_to(conn: &Connection) -> Result<Option<imap::ReadTo>, PluginError> {
    Ok(
        crate::finish::store::read_to(conn)?.and_then(|(validity, last)| {
            Some(imap::ReadTo {
                validity: u32::try_from(validity).ok()?,
                last_uid: u32::try_from(last).ok()?,
            })
        }),
    )
}

/// Remember where this check's Inbox read got to, for the next one.
pub(super) fn save_read_to(
    conn: &Connection,
    reached: Option<imap::ReadTo>,
) -> Result<(), PluginError> {
    Ok(crate::finish::store::save_read_to(
        conn,
        reached.map(|to| (i64::from(to.validity), i64::from(to.last_uid))),
    )?)
}

/// The forwarded count the last check saved, which a read of new mail adds to.
pub(super) fn saved_forwarded(conn: &Connection) -> Result<u64, PluginError> {
    Ok(crate::finish::store::forwarded(conn)?)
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
    Ok(crate::services::store::proposals_in(conn, state)?
        .into_iter()
        .map(|(organization, org)| WatchSender {
            organization,
            name: org.name,
            count: org.count,
            earliest: org.earliest,
            kinds: crate::services::placement::labels_in_order(&org.kinds),
            address: org.addresses.into_iter().next(),
        })
        .collect())
}

pub(super) struct Stored {
    pub(super) stopped: bool,
    pub(super) checked: Option<String>,
    pub(super) forwarded: u64,
    pub(super) problem: Option<WatchProblem>,
    pub(super) archive_read: Option<String>,
}

/// The watch's one state row, or a fresh one when there is none yet. The
/// last check is shown as `YYYY-MM-DD HH:MM` in the user's zone.
pub(super) fn load_state(conn: &Connection) -> Result<Stored, PluginError> {
    let Some((stopped, checked, forwarded, problem, archive_read)) =
        crate::finish::store::watch_state(conn)?
    else {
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
    let zone = crate::mail::day::Clock::system().zone;
    Ok(Stored {
        stopped,
        checked: checked.and_then(|at| crate::mail::day::local_minute(&at, &zone)),
        forwarded,
        problem,
        archive_read,
    })
}

/// Forget why the last check failed, and where it read to, because the
/// sign-in changed: the next check reads the new Inbox afresh (D-GM-140).
pub(crate) fn clear_problem(conn: &Connection) -> Result<(), PluginError> {
    Ok(crate::finish::store::clear_problem(conn)?)
}

/// Record a mailbox check. A failed one keeps the last good count.
pub(super) fn save_check(
    conn: &Connection,
    checked_at: &str,
    problem: Option<WatchProblem>,
    forwarded: Option<u64>,
) -> Result<(), PluginError> {
    let problem = problem.map(|p| match p {
        WatchProblem::Refused => "refused",
        _ => "unreachable",
    });
    Ok(crate::finish::store::save_check(
        conn, checked_at, problem, forwarded,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 38s: with the app's fixed day, a check reads as that day at 09:14
    // local, so the Watch step's screen says the same at every run.
    #[test]
    fn a_check_on_a_fixed_day_reads_the_same_each_time() {
        let (_dir, core) = crate::installed();
        core.set_today(Some("2026-11-05")).unwrap();
        let ctx = core.context(crate::ID).unwrap();
        let at = crate::mail::day::checked_now(&ctx);
        assert_eq!(at, crate::mail::day::checked_now(&ctx));
        let zone = crate::mail::day::Clock::system().zone;
        assert_eq!(
            crate::mail::day::local_minute(&at, &zone).as_deref(),
            Some("2026-11-05 09:14")
        );
    }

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
