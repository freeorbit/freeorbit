//! The IMAP copy into the new mailbox (GM-07, GM-10), for a provider this
//! app can write to. One pass over the archive copies each message into each
//! ticked folder it is in. A folder that already holds a message, by its
//! Message-ID, does not get it again, so a retry or a resume adds only what
//! is missing. Gmail and the archive are only read.
//!
//! The server is the one the user approved for the manifest's
//! `new-mailbox-imap` line. The password is in the keychain.

use std::collections::{BTreeMap, BTreeSet};

use dealphabet_plugin_api::rusqlite::{params, OptionalExtension};
use dealphabet_plugin_api::{JobRun, JobSnapshot, JobState, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::archive::{self, Class};
use crate::imap::{self, Account, ImapError};
use crate::mbox;

pub const JOB_KIND: &str = "move-imap-copy";
pub const JOB_TITLE: &str = "Copying mail";
pub const HOST_ID: &str = "new-mailbox-imap";
const PASSWORD_KEY: &str = "new-mailbox-password";
const CHECKPOINT_EVERY: u64 = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum FolderState {
    LeftOut,
    Pending,
    Copying,
    Copied,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CopyFolder {
    pub name: String,
    #[specta(type = specta_typescript::Number)]
    pub count: u64,
    pub included: bool,
    /// Where it goes on the new side, once connected.
    pub destination: Option<String>,
    /// The destination does not exist yet and will be made.
    pub new_folder: bool,
    pub state: FolderState,
    #[specta(type = specta_typescript::Number)]
    pub copied: u64,
    /// Messages the server would not take.
    #[specta(type = specta_typescript::Number)]
    pub turned_away: u64,
    pub message: String,
    /// The last count read from the new side, for the check.
    #[specta(type = Option<specta_typescript::Number>)]
    pub counted: Option<u64>,
    pub accepted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CopyView {
    pub server: Option<String>,
    pub user: Option<String>,
    pub connected: bool,
    pub folders: Vec<CopyFolder>,
    /// Copies the ticked folders add up to. A message in two folders counts twice.
    #[specta(type = specta_typescript::Number)]
    pub copies: u64,
    pub running: bool,
    pub paused: bool,
    #[specta(type = specta_typescript::Number)]
    pub done: u64,
    #[specta(type = specta_typescript::Number)]
    pub total: u64,
    /// Every ticked folder is copied and its count is the same or accepted.
    pub checked: bool,
}

/// The copy for the move page. `folders` are the archive's folders as the
/// user ticked them, from the move state.
pub fn view(
    ctx: &PluginContext,
    folders: &[crate::moving::Choice],
    jobs: &[JobSnapshot],
) -> Result<CopyView, PluginError> {
    let server = ctx.host(HOST_ID)?;
    let (user, rows) = ctx.with_db(|conn| Ok((load_user(conn)?, load_folders(conn)?)))?;
    let connected = user.is_some() && server.is_some() && ctx.secret(PASSWORD_KEY)?.is_some();
    let job = jobs.iter().find(|job| job.kind == JOB_KIND);
    let running = job.is_some_and(|j| matches!(j.state, JobState::Running | JobState::Queued));
    let paused = job.is_some_and(|j| j.state == JobState::Paused);
    let folders: Vec<CopyFolder> = folders
        .iter()
        .map(|choice| {
            let row = rows.get(&choice.name);
            let state = match (choice.included, row.map(|r| r.state)) {
                (false, Some(FolderState::Copied)) => FolderState::Copied,
                (false, _) => FolderState::LeftOut,
                (true, Some(state)) if state != FolderState::LeftOut => state,
                _ => FolderState::Pending,
            };
            CopyFolder {
                name: choice.name.clone(),
                count: choice.count,
                included: choice.included,
                destination: row.map(|r| r.destination.clone()),
                new_folder: row.is_some_and(|r| r.new_folder),
                state,
                copied: row.map(|r| r.copied).unwrap_or(0),
                turned_away: row.map(|r| r.turned_away).unwrap_or(0),
                message: row.map(|r| r.message.clone()).unwrap_or_default(),
                counted: row.and_then(|r| r.counted),
                accepted: row.is_some_and(|r| r.accepted),
            }
        })
        .collect();
    let copies = folders.iter().filter(|f| f.included).map(|f| f.count).sum();
    let ticked: Vec<&CopyFolder> = folders.iter().filter(|f| f.included).collect();
    let checked = !ticked.is_empty()
        && ticked.iter().all(|f| {
            f.state == FolderState::Copied
                && (f.counted == Some(f.count) || (f.counted.is_some() && f.accepted))
        });
    Ok(CopyView {
        server: server.map(|s| s.host),
        user,
        connected,
        folders,
        copies,
        running,
        paused,
        done: job.map(|j| j.done).unwrap_or(0),
        total: job.map(|j| j.total).unwrap_or(0),
        checked,
    })
}

/// Sign in with the password the user typed. On success it is kept in the
/// keychain and each folder's destination is worked out. A refusal is
/// returned as the line to show, and the password is not kept.
pub fn connect(
    ctx: &PluginContext,
    user: &str,
    password: &str,
    folders: &[String],
) -> Result<Option<String>, PluginError> {
    let server = ctx
        .host(HOST_ID)?
        .ok_or_else(|| PluginError::Other("Approve the server first.".into()))?;
    let account = Account {
        host: server.host,
        port: server.port,
        user: user.trim().to_owned(),
        password: password.to_owned(),
    };
    let rt = imap::runtime().map_err(|err| PluginError::Other(err.to_string()))?;
    let result = rt.block_on(async {
        let mut session = imap::sign_in(&account).await?;
        let listed = imap::folders(&mut session).await;
        imap::sign_out(session).await;
        listed
    });
    let (existing, delimiter) =
        match result {
            Ok(listed) => listed,
            Err(ImapError::Refused) => return Ok(Some(
                "The server did not accept that password. Use an app password made for this app."
                    .into(),
            )),
            Err(err) => return Ok(Some(err.to_string())),
        };
    ctx.set_secret(PASSWORD_KEY, password)?;
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO imap_account (id, user) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET user = ?1",
            params![account.user],
        )?;
        conn.execute("DELETE FROM imap_folder", [])?;
        conn.execute("DELETE FROM imap_progress", [])?;
        for name in folders {
            let (dest, exists) = imap::destination(name, &existing, &delimiter);
            conn.execute(
                "INSERT INTO imap_folder (gmail, dest, new_folder, state, copied, turned_away, message, counted, accepted)
                 VALUES (?1, ?2, ?3, 'pending', 0, 0, '', NULL, 0)",
                params![name, dest, !exists],
            )?;
        }
        Ok(())
    })?;
    Ok(None)
}

/// Forget the sign-in: the password, the account, and the copy's progress.
/// Mail already copied stays in the new mailbox.
pub fn disconnect(ctx: &PluginContext) -> Result<(), PluginError> {
    ctx.delete_secret(PASSWORD_KEY)?;
    ctx.with_db(|conn| {
        conn.execute_batch(
            "DELETE FROM imap_account; DELETE FROM imap_folder; DELETE FROM imap_progress;",
        )?;
        Ok(())
    })
}

/// Before the copy job starts, or a retry: every ticked folder that is not
/// copied goes back to pending, and the pass starts from the first message.
pub fn begin(ctx: &PluginContext, included: &BTreeSet<String>) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute("DELETE FROM imap_progress", [])?;
        let mut stmt = conn.prepare("SELECT gmail, state FROM imap_folder")?;
        let rows = stmt
            .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        for (name, state) in rows {
            let next = if state == "copied" {
                "copied"
            } else if included.contains(&name) {
                "pending"
            } else {
                "left-out"
            };
            conn.execute(
                "UPDATE imap_folder SET state = ?2, message = '', turned_away = CASE WHEN ?2 = 'copied' THEN turned_away ELSE 0 END WHERE gmail = ?1",
                params![name, next],
            )?;
        }
        Ok(())
    })
}

/// The copy job. A pause keeps the place. A dropped connection or a full
/// mailbox marks the folders still copying as failed, and the rest stay as
/// they are.
pub fn run(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let account = account(ctx)?;
    let total = crate::takeout::summary(ctx)?
        .map(|s| s.messages)
        .unwrap_or(0);
    let (rows, start) = ctx.with_db(|conn| {
        let start: Option<i64> = conn
            .query_row("SELECT seen FROM imap_progress WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        Ok((load_folders(conn)?, start.unwrap_or(0) as u64))
    })?;
    let mut work: BTreeMap<String, Work> = rows
        .iter()
        .filter(|(_, row)| matches!(row.state, FolderState::Pending | FolderState::Copying))
        .map(|(name, row)| {
            (
                name.clone(),
                Work {
                    destination: row.destination.clone(),
                    new_folder: row.new_folder,
                    copied: row.copied,
                    turned_away: row.turned_away,
                    present: BTreeSet::new(),
                    failed: None,
                },
            )
        })
        .collect();
    if work.is_empty() {
        return Ok(JobRun::Finished);
    }

    let rt = imap::runtime().map_err(|err| PluginError::Other(err.to_string()))?;
    let session = rt.block_on(async {
        let mut session = imap::sign_in(&account).await?;
        for item in work.values_mut() {
            if item.new_folder {
                imap::create(&mut session, &item.destination).await?;
                item.new_folder = false;
            }
            item.present = imap::message_ids(&mut session, &item.destination).await?;
        }
        Ok::<_, ImapError>(session)
    });
    let mut session = match session {
        Ok(session) => session,
        Err(err) => {
            fail_all(ctx, &mut work, &err)?;
            return Ok(JobRun::Finished);
        }
    };
    set_states(ctx, &work, FolderState::Copying)?;

    let mut seen = 0u64;
    let mut visited = 0u64;
    let mut stop: Option<ImapError> = None;
    let save = |work: &BTreeMap<String, Work>, at: u64| -> Result<(), PluginError> {
        ctx.report(at, total, JOB_TITLE);
        ctx.with_db(|conn| {
            conn.execute(
                "INSERT INTO imap_progress (id, seen) VALUES (1, ?1)
                 ON CONFLICT(id) DO UPDATE SET seen = ?1",
                params![at as i64],
            )?;
            for (name, item) in work {
                conn.execute(
                    "UPDATE imap_folder SET copied = ?2, turned_away = ?3, new_folder = ?4 WHERE gmail = ?1",
                    params![name, item.copied as i64, item.turned_away as i64, item.new_folder],
                )?;
            }
            Ok(())
        })
    };
    // One message into each ticked folder it is in. Returns false to stop.
    let mut copy_one = |message: Incoming<'_>| -> Result<bool, PluginError> {
        visited += 1;
        let folders = mbox::folders_of(message.labels);
        if message.too_big {
            // Too large to hold for an append; counted as turned away.
            for folder in &folders {
                if let Some(item) = work.get_mut(folder).filter(|item| item.failed.is_none()) {
                    item.turned_away += 1;
                }
            }
        } else {
            let id = imap::message_id(&message.bytes[..header_end(message.bytes)]);
            for folder in &folders {
                let Some(item) = work.get_mut(folder) else {
                    continue;
                };
                if item.failed.is_some() {
                    continue;
                }
                if id.as_ref().is_some_and(|id| item.present.contains(id)) {
                    item.copied += 1;
                    continue;
                }
                let sent = rt.block_on(imap::append(
                    &mut session,
                    &item.destination,
                    &message.flags,
                    message.date.as_deref(),
                    message.bytes,
                ));
                match sent {
                    Ok(()) => {
                        item.copied += 1;
                        if let Some(id) = &id {
                            item.present.insert(id.clone());
                        }
                    }
                    Err(ImapError::No(_)) => item.turned_away += 1,
                    Err(err) => {
                        stop = Some(err);
                        return Ok(false);
                    }
                }
            }
        }
        if (start + visited).is_multiple_of(CHECKPOINT_EVERY) {
            save(&work, start + visited)?;
        }
        Ok(true)
    };
    let paused = if ctx.with_db(crate::gmail_imap::is_source)? {
        let (n, paused) = crate::gmail_imap::each_message(ctx, start, pause, &mut |message| {
            copy_one(Incoming {
                bytes: &message.bytes,
                labels: &message.labels,
                flags: message.flags.clone(),
                date: message.date.clone(),
                too_big: message.too_big,
            })
        })?;
        seen = n.saturating_sub(start);
        paused
    } else {
        let info = ctx
            .file(crate::takeout::FILE_KEY)?
            .ok_or_else(|| PluginError::Other("Choose a Takeout archive first.".into()))?;
        let kind = archive::kind_of(&info.name).map_err(PluginError::Other)?;
        let mut files = ctx.open_file(crate::takeout::FILE_KEY)?;
        let mut skip = start;
        archive::each_entry(&mut files, kind, Class::Mail, &mut |_, entry| {
            mbox::each_message(entry, &mut skip, &mut seen, pause, &mut |message| {
                copy_one(Incoming {
                    bytes: &message.bytes,
                    labels: message.labels,
                    flags: mbox::flags_of(message.labels),
                    date: message.date.and_then(mbox::imap_date),
                    too_big: message.too_big,
                })
                .map_err(std::io::Error::other)
            })
            .map_err(|err| err.to_string())
        })
        .map_err(PluginError::Other)?
    };
    let paused = paused || stop.is_some();
    save(&work, start + seen)?;
    rt.block_on(imap::sign_out(session));

    if let Some(err) = stop {
        fail_all(ctx, &mut work, &err)?;
        return Ok(JobRun::Finished);
    }
    if paused {
        return Ok(JobRun::Paused);
    }
    ctx.with_db(|conn| {
        for (name, item) in &work {
            let message = if item.turned_away > 0 {
                format!("{} turned away by the server.", item.turned_away)
            } else {
                String::new()
            };
            conn.execute(
                "UPDATE imap_folder SET state = 'copied', message = ?2 WHERE gmail = ?1",
                params![name, message],
            )?;
        }
        conn.execute("DELETE FROM imap_progress", [])?;
        Ok(())
    })?;
    Ok(JobRun::Finished)
}

/// Count each copied folder on the new side, for the check (GM-10). A new
/// count clears an earlier accept.
pub fn count(ctx: &PluginContext) -> Result<Option<String>, PluginError> {
    let account = account(ctx)?;
    let rows = ctx.with_db(load_folders)?;
    let rt = imap::runtime().map_err(|err| PluginError::Other(err.to_string()))?;
    let counted = rt.block_on(async {
        let mut session = imap::sign_in(&account).await?;
        let mut out = Vec::new();
        for (name, row) in &rows {
            if row.state == FolderState::Copied {
                out.push((
                    name.clone(),
                    imap::count(&mut session, &row.destination).await?,
                ));
            }
        }
        imap::sign_out(session).await;
        Ok::<_, ImapError>(out)
    });
    let counted = match counted {
        Ok(counted) => counted,
        Err(err) => return Ok(Some(err.to_string())),
    };
    ctx.with_db(|conn| {
        for (name, n) in counted {
            conn.execute(
                "UPDATE imap_folder SET accepted = CASE WHEN counted = ?2 THEN accepted ELSE 0 END, counted = ?2 WHERE gmail = ?1",
                params![name, n as i64],
            )?;
        }
        Ok(())
    })?;
    Ok(None)
}

pub fn accept(ctx: &PluginContext, folder: &str) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute(
            "UPDATE imap_folder SET accepted = 1 WHERE gmail = ?1 AND counted IS NOT NULL",
            params![folder],
        )?;
        Ok(())
    })
}

/// Forget the copy's folders and progress. The sign-in stays. Used when the
/// archive changes, since the folders are the archive's.
pub fn clear(conn: &dealphabet_plugin_api::rusqlite::Connection) -> Result<(), PluginError> {
    conn.execute_batch("DELETE FROM imap_folder; DELETE FROM imap_progress;")?;
    Ok(())
}

/// One message on its way into the new mailbox, from the archive or from Gmail.
struct Incoming<'a> {
    bytes: &'a [u8],
    labels: &'a str,
    flags: String,
    date: Option<String>,
    too_big: bool,
}

struct Work {
    destination: String,
    new_folder: bool,
    copied: u64,
    turned_away: u64,
    present: BTreeSet<String>,
    failed: Option<String>,
}

struct Row {
    destination: String,
    new_folder: bool,
    state: FolderState,
    copied: u64,
    turned_away: u64,
    message: String,
    counted: Option<u64>,
    accepted: bool,
}

/// The sign-in for the new mailbox, for sending as well as copying.
pub(crate) fn credentials(ctx: &PluginContext) -> Result<Option<(String, String)>, PluginError> {
    let user = ctx.with_db(load_user)?;
    let password = ctx.secret(PASSWORD_KEY)?;
    Ok(user.zip(password))
}

pub(crate) fn account(ctx: &PluginContext) -> Result<Account, PluginError> {
    let server = ctx
        .host(HOST_ID)?
        .ok_or_else(|| PluginError::Other("Connect to the new mailbox first.".into()))?;
    let user = ctx
        .with_db(load_user)?
        .ok_or_else(|| PluginError::Other("Connect to the new mailbox first.".into()))?;
    let password = ctx
        .secret(PASSWORD_KEY)?
        .ok_or_else(|| PluginError::Other("Connect to the new mailbox first.".into()))?;
    Ok(Account {
        host: server.host,
        port: server.port,
        user,
        password,
    })
}

fn fail_all(
    ctx: &PluginContext,
    work: &mut BTreeMap<String, Work>,
    err: &ImapError,
) -> Result<(), PluginError> {
    let message = match err {
        ImapError::Unreachable(_) => "The connection dropped.".to_owned(),
        ImapError::Full(_) => "The new mailbox is full.".to_owned(),
        ImapError::Refused => {
            "The server no longer accepts the password. Connect again.".to_owned()
        }
        ImapError::No(why) => format!("The server said no: {why}"),
    };
    ctx.with_db(|conn| {
        for (name, item) in work.iter_mut() {
            item.failed = Some(message.clone());
            conn.execute(
                "UPDATE imap_folder SET state = 'failed', message = ?2, copied = ?3, turned_away = ?4 WHERE gmail = ?1",
                params![name, message, item.copied as i64, item.turned_away as i64],
            )?;
        }
        Ok(())
    })
}

fn set_states(
    ctx: &PluginContext,
    work: &BTreeMap<String, Work>,
    state: FolderState,
) -> Result<(), PluginError> {
    let state = state_id(state);
    ctx.with_db(|conn| {
        for name in work.keys() {
            conn.execute(
                "UPDATE imap_folder SET state = ?2 WHERE gmail = ?1",
                params![name, state],
            )?;
        }
        Ok(())
    })
}

fn state_id(state: FolderState) -> &'static str {
    match state {
        FolderState::LeftOut => "left-out",
        FolderState::Pending => "pending",
        FolderState::Copying => "copying",
        FolderState::Copied => "copied",
        FolderState::Failed => "failed",
    }
}

fn parse_state(text: &str) -> FolderState {
    match text {
        "left-out" => FolderState::LeftOut,
        "copying" => FolderState::Copying,
        "copied" => FolderState::Copied,
        "failed" => FolderState::Failed,
        _ => FolderState::Pending,
    }
}

/// Where the header block ends: the first empty line.
fn header_end(bytes: &[u8]) -> usize {
    bytes
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|at| at + 2)
        .unwrap_or(bytes.len())
}

fn load_user(
    conn: &dealphabet_plugin_api::rusqlite::Connection,
) -> Result<Option<String>, PluginError> {
    Ok(conn
        .query_row("SELECT user FROM imap_account WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()?)
}

fn load_folders(
    conn: &dealphabet_plugin_api::rusqlite::Connection,
) -> Result<BTreeMap<String, Row>, PluginError> {
    let mut stmt = conn.prepare(
        "SELECT gmail, dest, new_folder, state, copied, turned_away, message, counted, accepted FROM imap_folder",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                Row {
                    destination: row.get(1)?,
                    new_folder: row.get(2)?,
                    state: parse_state(&row.get::<_, String>(3)?),
                    copied: row.get::<_, i64>(4)? as u64,
                    turned_away: row.get::<_, i64>(5)? as u64,
                    message: row.get(6)?,
                    counted: row.get::<_, Option<i64>>(7)?.map(|n| n as u64),
                    accepted: row.get(8)?,
                },
            ))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_ends_at_the_first_blank_line() {
        let bytes = b"Message-ID: <a@b>\r\nSubject: x\r\n\r\nbody\r\n";
        assert_eq!(
            &bytes[..header_end(bytes)],
            b"Message-ID: <a@b>\r\nSubject: x\r\n"
        );
    }
}
