//! The IMAP copy into the new mailbox (GM-07, GM-10), for a provider this
//! app can write to. One pass over the archive copies each message into each
//! ticked folder it is in. A folder that already holds a message, by its
//! Message-ID, does not get it again, so a retry or a resume adds only what
//! is missing. Gmail and the archive are only read.
//!
//! The server is the one the user approved for the manifest's
//! `new-mailbox-imap` line. The password is in the keychain.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::{params, OptionalExtension};
use freeorbit_plugin_api::{JobSnapshot, JobState, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::imap::{self, Account, ImapError};

pub(crate) mod run;

pub const JOB_KIND: &str = "move-imap-copy";
pub const JOB_TITLE: &str = "Copying mail";
pub const HOST_ID: &str = "new-mailbox-imap";
const PASSWORD_KEY: &str = "new-mailbox-password";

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

/// Where the copy stands. Every screen reads this, so none works it out again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum CopyPhase {
    NotStarted,
    Ready,
    Running,
    Paused,
    Failed,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CopyView {
    pub phase: CopyPhase,
    pub server: Option<String>,
    pub user: Option<String>,
    pub connected: bool,
    pub folders: Vec<CopyFolder>,
    /// Copies the ticked folders add up to. A message in two folders counts twice.
    #[specta(type = specta_typescript::Number)]
    pub copies: u64,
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
    let connected =
        user.is_some() && server.is_some() && ctx.server_secret(HOST_ID, PASSWORD_KEY)?.is_some();
    let job = jobs.iter().find(|job| job.kind == JOB_KIND);
    let running = job.is_some_and(|j| matches!(j.state, JobState::Running));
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
    let ticked = || folders.iter().filter(|f| f.included);
    let phase = if running {
        CopyPhase::Running
    } else if paused {
        CopyPhase::Paused
    } else if ticked().any(|f| f.state == FolderState::Failed) {
        CopyPhase::Failed
    } else if ticked().next().is_some() && ticked().all(|f| f.state == FolderState::Copied) {
        CopyPhase::Done
    } else if connected {
        CopyPhase::Ready
    } else {
        CopyPhase::NotStarted
    };
    Ok(CopyView {
        phase,
        server: server.map(|s| s.host),
        user,
        connected,
        folders,
        copies,
        done: job.map(|j| j.done).unwrap_or(0),
        total: job.map(|j| j.total).unwrap_or(0),
        checked,
    })
}

/// Sign in with the password the user typed. On success it is kept in the
/// keychain and each folder's destination is worked out. A refusal is
/// returned as the line to show, and the password is not kept. The folders
/// are read here, not built into a view by the caller (MOD-232).
pub fn connect(
    ctx: &PluginContext,
    user: &str,
    password: &str,
) -> Result<Option<String>, PluginError> {
    let folders = &crate::moving::view::folder_names(ctx)?;
    let Some(password) = imap::app_password(password) else {
        return Ok(Some(imap::NO_APP_PASSWORD.into()));
    };
    let account = imap::typed_account(ctx, HOST_ID, user, &password)?;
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
    ctx.set_server_secret(HOST_ID, PASSWORD_KEY, &password)?;
    ctx.with_tx(|conn| {
        // The same mailbox signed in again keeps what was copied and what
        // failed, so a retry copies only what is missing (GM-10).
        let same = load_user(conn)?.is_some_and(|before| before.eq_ignore_ascii_case(&account.user));
        // The copy keeps the provider it went to, for after a re-pick (GM-04.7).
        let picked: Option<String> = conn
            .query_row("SELECT provider_id FROM provider_pick WHERE id = 1", [], |row| row.get(0))
            .optional()?;
        conn.execute(
            "INSERT INTO imap_account (id, user, provider_id) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET user = ?1, provider_id = ?2",
            params![account.user, picked],
        )?;
        if !same {
            conn.execute("DELETE FROM imap_folder", [])?;
            conn.execute("DELETE FROM imap_progress", [])?;
        }
        crate::finish::watch::clear_problem(conn)?;
        for name in folders {
            let (dest, exists) = imap::destination(name, &existing, &delimiter);
            conn.execute(
                "INSERT INTO imap_folder (gmail, dest, new_folder, state, copied, turned_away, message, counted, accepted)
                 VALUES (?1, ?2, ?3, 'pending', 0, 0, '', NULL, 0)
                 ON CONFLICT(gmail) DO UPDATE SET dest = ?2, new_folder = ?3",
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
    ctx.with_tx(|conn| {
        conn.execute("DELETE FROM imap_progress", [])?;
        // A folder found after the sign-in has no row yet: it gets one with no
        // destination, which the copy works out once it signs in, so a ticked
        // folder is never passed over without a word (37n).
        let mut add = conn.prepare_cached(
            "INSERT OR IGNORE INTO imap_folder (gmail, dest, new_folder, state, copied, turned_away, message, counted, accepted)
             VALUES (?1, '', 0, 'pending', 0, 0, '', NULL, 0)",
        )?;
        for name in included {
            add.execute(params![name])?;
        }
        drop(add);
        let mut stmt = conn.prepare("SELECT gmail, state, turned_away FROM imap_folder")?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (name, state, turned_away) in rows {
            // A copied folder with turned-away mail is tried again: the pass
            // skips what the server already holds (GM-07.10).
            let next = if state == "copied" && !(turned_away > 0 && included.contains(&name)) {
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
    ctx.with_tx(|conn| {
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

/// Accept a folder whose count differs, so the check can finish.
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
pub fn clear(conn: &freeorbit_plugin_api::rusqlite::Connection) -> Result<(), PluginError> {
    conn.execute_batch("DELETE FROM imap_folder; DELETE FROM imap_progress;")?;
    Ok(())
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
    let password = ctx.server_secret(HOST_ID, PASSWORD_KEY)?;
    Ok(user.zip(password))
}

/// The kept sign-in for the new mailbox.
pub(crate) fn account(ctx: &PluginContext) -> Result<Account, PluginError> {
    let user = ctx.with_db(load_user)?;
    imap::kept_account(
        ctx,
        HOST_ID,
        PASSWORD_KEY,
        user,
        "Connect to the new mailbox first.",
    )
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

/// Where an earlier copy went, when the provider picked now is another one:
/// that provider's id and the messages copied there (GM-04.7).
pub(crate) fn copied_elsewhere(
    ctx: &PluginContext,
    picked: Option<&str>,
) -> Result<Option<(String, u64)>, PluginError> {
    ctx.with_db(|conn| {
        let copied_to: Option<String> = conn
            .query_row(
                "SELECT provider_id FROM imap_account WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        let copied: i64 = conn.query_row(
            "SELECT COALESCE(SUM(copied), 0) FROM imap_folder",
            [],
            |row| row.get(0),
        )?;
        Ok(copied_to
            .filter(|id| Some(id.as_str()) != picked && copied > 0)
            .map(|id| (id, copied as u64)))
    })
}

fn load_user(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
) -> Result<Option<String>, PluginError> {
    Ok(conn
        .query_row("SELECT user FROM imap_account WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()?)
}

fn load_folders(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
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
