//! Watch for services the snapshot missed (GM-21). It reads the senders of
//! mail Gmail forwards to the new mailbox, or, where that mailbox cannot be
//! read, a newer Takeout. Neither replaces the Prepare archive or touches the
//! move. Nothing is added to the checklist until the user accepts it.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension};
use freeorbit_plugin_api::{CoreStep, JobRun, JobSnapshot, JobState, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::imap::{self, ImapError};
use crate::mail::day::Clock;
use crate::mail::headers::{header, headers_named, mailboxes};
use crate::provider::providers::{self, MailCopy};
use crate::services::scan::{self, organizations, Org};

pub const JOB_KIND: &str = "finish-watch";
pub const JOB_TITLE: &str = "Checking for services you missed";
pub const TAKEOUT_JOB_KIND: &str = "finish-watch-takeout";
pub const TAKEOUT_JOB_TITLE: &str = "Looking for new senders";
/// The newer Takeout, kept apart from the Prepare archive's `takeout` key.
pub const FILE_KEY: &str = "takeout-watch";
/// How often the app checks the mailbox while it is open.
pub const CHECK_EVERY: Duration = Duration::from_secs(15 * 60);
/// Shown after a check that found no server. The next check clears it.
const NOT_REACHED: &str =
    "This app could not reach your new mailbox. It keeps trying, or use Check now.";

/// Where the watch reads from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum WatchMode {
    Mailbox,
    Takeout,
}

/// Why the new mailbox cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum WatchProblem {
    /// The provider has no IMAP this app can use (Proton, Tuta).
    NoImap,
    /// The provider has IMAP, but the move never connected to it.
    NotConnected,
    /// The server turned down the sign-in. Connecting again clears it.
    Refused,
    /// The last check found no server. Checks go on, so this can clear itself.
    Unreachable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WatchSender {
    pub organization: String,
    pub name: String,
    #[specta(type = specta_typescript::Number)]
    pub count: u64,
    pub earliest: Option<String>,
    pub kinds: Vec<String>,
    pub address: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Watch {
    pub mode: WatchMode,
    pub problem: Option<WatchProblem>,
    /// Why the last check or read stopped, in words.
    pub failed: Option<String>,
    pub provider_name: Option<String>,
    pub new_address: Option<String>,
    pub stopped: bool,
    pub checking: bool,
    /// `YYYY-MM-DD HH:MM`, local time.
    pub checked: Option<String>,
    #[specta(type = specta_typescript::Number)]
    pub forwarded: u64,
    /// The newer Takeout last read, and the day it was read.
    pub archive: Option<String>,
    pub archive_read: Option<String>,
    pub pending: Vec<WatchSender>,
    pub dismissed: Vec<WatchSender>,
}

/// The watch as Finish shows it, with what is waiting for the user.
pub fn view(ctx: &PluginContext, jobs: &[JobSnapshot]) -> Result<Watch, PluginError> {
    let setup = crate::provider::setup::setup(ctx)?;
    let provider = setup
        .as_ref()
        .and_then(|s| providers::get_in(providers::catalog(), &s.provider_id));
    let connected = crate::moving::copy::credentials(ctx)?.is_some()
        && ctx.host(crate::moving::copy::HOST_ID)?.is_some();
    let stored = ctx.with_db(load_state)?;
    let problem = if provider.is_some_and(|p| p.mail_copy != MailCopy::Imap) {
        Some(WatchProblem::NoImap)
    } else if !connected {
        Some(WatchProblem::NotConnected)
    } else {
        stored.problem
    };
    let mode = match problem {
        None | Some(WatchProblem::Unreachable) => WatchMode::Mailbox,
        Some(_) => WatchMode::Takeout,
    };
    let checking = jobs.iter().any(|job| {
        (job.kind == JOB_KIND || job.kind == TAKEOUT_JOB_KIND) && job.state == JobState::Running
    });
    let failed = jobs
        .iter()
        .find(|job| {
            (job.kind == JOB_KIND || job.kind == TAKEOUT_JOB_KIND) && job.state == JobState::Failed
        })
        .map(|job| job.message.clone())
        .or_else(|| {
            let waiting = problem == Some(WatchProblem::Unreachable) && !stored.stopped;
            waiting.then(|| NOT_REACHED.to_owned())
        });
    let (pending, dismissed) = ctx.with_db(|conn| {
        Ok((
            watch_senders(conn, "pending")?,
            watch_senders(conn, "dismissed")?,
        ))
    })?;
    Ok(Watch {
        failed,
        mode,
        problem,
        provider_name: setup.as_ref().map(|s| s.provider_name.clone()),
        new_address: setup.and_then(|s| s.address.map(|a| a.address)),
        stopped: stored.stopped,
        checking,
        checked: stored.checked,
        forwarded: stored.forwarded,
        archive: ctx.file(FILE_KEY)?.map(|info| info.name),
        archive_read: stored.archive_read,
        pending,
        dismissed,
    })
}

/// Whether a mailbox check should start now: watching, and readable.
pub fn should_check(ctx: &PluginContext) -> Result<bool, PluginError> {
    let watch = view(ctx, &[])?;
    Ok(!watch.stopped && watch.mode == WatchMode::Mailbox)
}

/// Replace a watch job's row with a fresh start.
fn restart(kind: &str, title: &str) -> Vec<CoreStep> {
    vec![
        CoreStep::DeleteJob { kind: kind.into() },
        CoreStep::StartJob {
            kind: kind.into(),
            title: title.into(),
            part: super::JOB_PART.into(),
        },
    ]
}

/// Check the mailbox now, unless a check is already running.
pub fn check_steps(jobs: &[JobSnapshot]) -> Vec<CoreStep> {
    let waiting = jobs
        .iter()
        .any(|job| job.kind == JOB_KIND && job.state == JobState::Running);
    if waiting {
        return Vec::new();
    }
    restart(JOB_KIND, JOB_TITLE)
}

/// Read a newer Takeout from the start, stopping any read of an earlier one.
pub fn takeout_steps() -> Vec<CoreStep> {
    restart(TAKEOUT_JOB_KIND, TAKEOUT_JOB_TITLE)
}

/// The check at launch and while the app is open. It does nothing while
/// watching is stopped or the mailbox cannot be read.
pub fn tick(ctx: &PluginContext, jobs: &[JobSnapshot]) -> Result<Vec<CoreStep>, PluginError> {
    if should_check(ctx)? {
        Ok(check_steps(jobs))
    } else {
        Ok(Vec::new())
    }
}

/// Accept or dismiss one sender. An accepted one becomes a To do row.
pub fn decide(ctx: &PluginContext, organization: &str, accept: bool) -> Result<(), PluginError> {
    let state = if accept { "accepted" } else { "dismissed" };
    let changed = ctx.with_db(|conn| {
        Ok(conn.execute(
            "UPDATE watch_proposal SET state = ?2 WHERE organization = ?1 AND state != 'accepted'",
            params![organization, state],
        )?)
    })?;
    if changed == 0 {
        return Err(PluginError::Other(
            "That service is no longer waiting.".into(),
        ));
    }
    Ok(())
}

/// Stop or start watching. Waiting senders stay either way. Starting again
/// takes a turn at once, so a check that is due does not wait for the timer.
pub fn set_stopped(
    ctx: &PluginContext,
    stopped: bool,
    jobs: &[JobSnapshot],
) -> Result<Vec<CoreStep>, PluginError> {
    ctx.with_db(|conn| {
        ensure_state(conn)?;
        conn.execute(
            "UPDATE watch_state SET stopped = ?1 WHERE id = 1",
            params![stopped as i64],
        )?;
        Ok(())
    })?;
    if stopped {
        return Ok(Vec::new());
    }
    tick(ctx, jobs)
}

/// Accepted senders, for the checklist (GM-21 uses the GM-17 statuses).
pub(crate) fn accepted(ctx: &PluginContext) -> Result<BTreeMap<String, Org>, PluginError> {
    ctx.with_db(|conn| {
        let mut stmt = conn.prepare(
            "SELECT organization, name, count, earliest, latest, kinds, domains, addresses
             FROM watch_proposal WHERE state = 'accepted'",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                Org {
                    name: row.get(1)?,
                    count: row.get::<_, i64>(2)? as u64,
                    earliest: row.get(3)?,
                    latest: row.get(4)?,
                    kinds: crate::services::placement::split_list(&row.get::<_, String>(5)?),
                    domains: crate::services::placement::split_list(&row.get::<_, String>(6)?),
                    addresses: crate::services::placement::split_list(&row.get::<_, String>(7)?),
                    ..Org::named(String::new())
                },
            ))
        })?;
        Ok(rows.collect::<Result<BTreeMap<_, _>, _>>()?)
    })
}

/// The mailbox check: read forwarded mail's headers and propose new senders.
pub fn run(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    if pause() {
        return Ok(JobRun::Paused);
    }
    if !should_check(ctx)? {
        return Ok(JobRun::Finished);
    }
    let account = crate::moving::copy::account(ctx)?;
    let rt = imap::runtime().map_err(|err| PluginError::Other(err.to_string()))?;
    let old = owner(ctx)?;
    let clock = Clock::system();
    let mut orgs = BTreeMap::new();
    let mut forwarded = 0;
    let read = rt.block_on(async {
        let mut session = imap::sign_in(&account).await?;
        let walked = imap::each_header(
            &mut session,
            "INBOX",
            crate::mail::limits::MAX_HEADER_BLOCK,
            pause,
            &mut |headers| {
                if was_forwarded(headers, old.as_deref()) {
                    forwarded += 1;
                    organizations::absorb(&mut orgs, headers, &clock);
                }
            },
        )
        .await;
        imap::sign_out(session).await;
        walked
    });
    match read {
        Ok(true) => return Ok(JobRun::Paused),
        Ok(false) => {}
        Err(err) => {
            let problem = match err {
                ImapError::Refused => WatchProblem::Refused,
                _ => WatchProblem::Unreachable,
            };
            ctx.with_db(|conn| save_check(conn, Some(problem), None))?;
            return Ok(JobRun::Finished);
        }
    }
    propose(ctx, orgs)?;
    ctx.with_db(|conn| save_check(conn, None, Some(forwarded)))?;
    Ok(JobRun::Finished)
}

/// Read the newer Takeout's headers for senders newer than the Prepare
/// archive. The Prepare archive, its scan, and the move are not touched.
pub fn run_takeout(
    ctx: &PluginContext,
    pause: &mut dyn FnMut() -> bool,
) -> Result<JobRun, PluginError> {
    let (mut files, kind) =
        crate::takeout::archive::open(ctx, FILE_KEY, "Choose the newer Takeout first.")?;
    let after = scan::newest_scanned(ctx)?;
    let clock = Clock::system();
    let mut orgs = BTreeMap::new();
    let (_, paused) = crate::takeout::mail_pass::scan_mail(
        &mut files,
        kind,
        0,
        pause,
        &mut |n| ctx.report(n, 0, TAKEOUT_JOB_TITLE),
        &mut |headers| {
            let date = header(headers, "date").and_then(|value| clock.day(value));
            let newer = match (&after, &date) {
                (Some(after), Some(date)) => date > after,
                (None, _) => true,
                (Some(_), None) => false,
            };
            if newer {
                organizations::absorb(&mut orgs, headers, &clock);
            }
        },
    )?;
    if paused {
        return Ok(JobRun::Paused);
    }
    propose(ctx, orgs)?;
    ctx.with_db(|conn| {
        ensure_state(conn)?;
        conn.execute(
            "UPDATE watch_state SET archive_read = strftime('%Y-%m-%d', 'now', 'localtime') WHERE id = 1",
            [],
        )?;
        Ok(())
    })?;
    Ok(JobRun::Finished)
}

/// Mail Gmail forwarded: a delivery or forwarding header names the old address.
fn was_forwarded(headers: &[(String, String)], old: Option<&str>) -> bool {
    let Some(old) = old else { return false };
    ["delivered-to", "x-forwarded-to", "x-forwarded-for"]
        .iter()
        .any(|name| {
            headers_named(headers, name).any(|value| {
                mailboxes(value)
                    .iter()
                    .any(|(address, _)| address.eq_ignore_ascii_case(old))
                    || value
                        .to_ascii_lowercase()
                        .contains(&old.to_ascii_lowercase())
            })
        })
}

/// Google's own mail: google.com and its subdomains (GM-21.12). Gmail sends
/// it to every account, so it is never a service to move (GM-21.10).
fn is_google(organization: &str) -> bool {
    organization == "google.com" || organization.ends_with(".google.com")
}

/// Add a sender for each shown organization the checklist does not have,
/// never Google's own. A known sender keeps its state and gets the new counts.
fn propose(ctx: &PluginContext, orgs: BTreeMap<String, Org>) -> Result<(), PluginError> {
    let known = scan::scanned_keys(ctx)?;
    let added: BTreeSet<String> = crate::services::checklist::added(ctx)?
        .into_values()
        .map(|name| name.to_lowercase())
        .collect();
    ctx.with_db(|conn| {
        for (organization, org) in orgs {
            let named = added.contains(&org.name.to_lowercase());
            if known.contains(&organization)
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
                    count = excluded.count, latest = excluded.latest, kinds = excluded.kinds,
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
    })
}

fn owner(ctx: &PluginContext) -> Result<Option<String>, PluginError> {
    ctx.with_db(|conn| {
        Ok(conn
            .query_row(
                "SELECT address FROM takeout_owner WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?)
    })
}

fn watch_senders(conn: &Connection, state: &str) -> Result<Vec<WatchSender>, PluginError> {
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

struct Stored {
    stopped: bool,
    checked: Option<String>,
    forwarded: u64,
    problem: Option<WatchProblem>,
    archive_read: Option<String>,
}

fn load_state(conn: &Connection) -> Result<Stored, PluginError> {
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

fn ensure_state(conn: &Connection) -> Result<(), PluginError> {
    conn.execute(
        "INSERT INTO watch_state (id, stopped, forwarded) VALUES (1, 0, 0) ON CONFLICT(id) DO NOTHING",
        [],
    )?;
    Ok(())
}

/// Forget why the last check failed, because the sign-in changed.
pub(crate) fn clear_problem(conn: &Connection) -> Result<(), PluginError> {
    conn.execute("UPDATE watch_state SET problem = NULL", [])?;
    Ok(())
}

/// Record a mailbox check. A failed one keeps the last good count.
fn save_check(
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

    fn job(kind: &str, state: JobState) -> JobSnapshot {
        JobSnapshot {
            id: kind.into(),
            plugin_id: crate::ID.into(),
            kind: kind.into(),
            title: String::new(),
            part: String::new(),
            state,
            done: 0,
            total: 0,
            message: String::new(),
        }
    }

    const OLD: &str = "mara.lindqvist@gmail.test";

    /// A message Gmail forwarded from the old address, with these headers.
    fn forwarded(from: &str, subject: &str, more: &[(&str, &str)]) -> Vec<(String, String)> {
        let mut headers = vec![
            ("delivered-to".to_owned(), OLD.to_owned()),
            ("from".to_owned(), from.to_owned()),
            ("subject".to_owned(), subject.to_owned()),
            (
                "date".to_owned(),
                "Tue, 10 Nov 2026 09:00:00 +1100".to_owned(),
            ),
        ];
        headers.extend(more.iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned())));
        headers
    }

    /// The `straggler-mail` input classes of `retire/watch.md` (GM-21,
    /// R-GM-146): one watch read's messages, and the names added by hand, give
    /// these proposals. The IMAP read itself is the testdata crate's
    /// `inbox-read` test. A row whose Expect the app does not meet yet is
    /// in `GAPS`. GM-21.10, GM-21.12
    #[test]
    fn each_straggler_mail_class_proposes_as_its_expect() {
        const GAPS: &[&str] = &[];
        let receipt = |from: &str| forwarded(from, "Your receipt", &[]);
        let id = |n: &'static str| [("message-id", n)];
        /// A class, its messages, the names added by hand, and what is proposed.
        type Row = (
            &'static str,
            Vec<Vec<(String, String)>>,
            &'static [&'static str],
            &'static [&'static str],
        );
        let rows: Vec<Row> = vec![
            (
                "No English kind, one mail",
                vec![
                    forwarded("Quittung Laden <info@quittung-laden.test>", "Quittung", &[]),
                    forwarded("Boutique Recu <info@boutique-recu.test>", "Re\u{e7}u", &[]),
                ],
                &[],
                &[],
            ),
            (
                "List headers only",
                vec![forwarded(
                    "Listonly News <news@listonly.test>",
                    "Hello",
                    &[
                        ("list-id", "\"Listonly\" <news.listonly.test>"),
                        ("list-unsubscribe", "<https://listonly.test/unsub>"),
                    ],
                )],
                &[],
                &["listonly.test"],
            ),
            (
                "One message twice",
                vec![
                    forwarded(
                        "Dropbox <no-reply@dropbox.com>",
                        "Your receipt",
                        &id("<n2@dropbox.com>"),
                    ),
                    forwarded(
                        "Dropbox <no-reply@dropbox.com>",
                        "Your receipt",
                        &id("<n2@dropbox.com>"),
                    ),
                    forwarded(
                        "Dropbox <no-reply@mail.dropbox.com>",
                        "Your receipt",
                        &id("<n2b@dropbox.com>"),
                    ),
                ],
                &[],
                &["dropbox.com"],
            ),
            (
                "Forged forwarding",
                vec![vec![
                    (
                        "from".to_owned(),
                        "Forged Forward <billing@forged-forward.test>".to_owned(),
                    ),
                    ("subject".to_owned(), "Your receipt".to_owned()),
                    (
                        "x-forwarded-for".to_owned(),
                        format!("{OLD} mara.lindqvist@newmail.example.net"),
                    ),
                ]],
                &[],
                &["forged-forward.test"],
            ),
            (
                "Google's own",
                vec![
                    forwarded(
                        "Google <no-reply@accounts.google.com>",
                        "Security alert",
                        &[],
                    ),
                    forwarded(
                        "Google Calendar <calendar-notification@google.com>",
                        "Invitation: Dentist",
                        &[],
                    ),
                ],
                &[],
                &[],
            ),
            (
                "One past Google",
                vec![
                    receipt("Mailer <billing@google.com.mailer.test>"),
                    receipt("Mail <billing@mail-google.test>"),
                ],
                &[],
                // `google.com.mailer.test` is registered under `mailer.test`.
                &["mail-google.test", "mailer.test"],
            ),
            (
                "Whole added name",
                vec![receipt("Spotify <no-reply@spotify.com>")],
                &["  SPOTIFY "],
                &[],
            ),
            (
                "Part of an added name",
                vec![receipt("Parkwise <billing@parkwise.test>")],
                &["Park"],
                &["parkwise.test"],
            ),
        ];
        let mut gaps = Vec::new();
        for (class, messages, added, want) in rows {
            let (_dir, core) = crate::installed();
            let ctx = core.context(crate::ID).unwrap();
            for name in added {
                crate::services::checklist::add_service(&ctx, name).unwrap();
            }
            let mut orgs = BTreeMap::new();
            for headers in messages.iter().filter(|h| was_forwarded(h, Some(OLD))) {
                organizations::absorb(&mut orgs, headers, &Clock::system());
            }
            propose(&ctx, orgs).unwrap();
            let got: Vec<String> = ctx
                .with_db(|conn| watch_senders(conn, "pending"))
                .unwrap()
                .into_iter()
                .map(|sender| sender.organization)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            if got != want {
                gaps.push(class);
            }
        }
        assert_eq!(gaps, GAPS);
    }

    #[test]
    fn a_check_waits_for_one_already_running() {
        assert_eq!(check_steps(&[job(JOB_KIND, JobState::Running)]), Vec::new());
    }

    #[test]
    fn a_check_replaces_a_row_that_has_stopped() {
        let fresh = restart(JOB_KIND, JOB_TITLE);
        assert_eq!(check_steps(&[]), fresh);
        for state in [JobState::Done, JobState::Failed, JobState::Paused] {
            assert_eq!(check_steps(&[job(JOB_KIND, state)]), fresh);
        }
        let other = job(TAKEOUT_JOB_KIND, JobState::Running);
        assert_eq!(check_steps(&[other]), fresh);
    }
}
