//! The copy job: one pass over the mail source, from the archive or from
//! Gmail, that puts each message into each ticked folder it is in.

use std::collections::{BTreeMap, BTreeSet};

use dealphabet_plugin_api::rusqlite::{params, OptionalExtension};
use dealphabet_plugin_api::{JobRun, PluginContext, PluginError};

use super::{account, load_folders, FolderState, JOB_TITLE};
use crate::imap::{self, ImapError};
use crate::mail::mbox;
use crate::takeout::archive::{self, Class};

const CHECKPOINT_EVERY: u64 = 32;

/// The copy job. A pause keeps the place. A dropped connection or a full
/// mailbox marks the folders still copying as failed, and the rest stay as
/// they are.
pub fn run(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let outcome = copy_pass(ctx, pause);
    if let Err(err) = &outcome {
        unstick_folders(ctx, &err.to_string())?;
    }
    outcome
}

/// A folder never stays on Copying once the job has ended (CS-ERR).
fn unstick_folders(ctx: &PluginContext, message: &str) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute(
            "UPDATE imap_folder SET state = 'failed', message = ?1 WHERE state = 'copying'",
            params![message],
        )?;
        Ok(())
    })
}

/// One pass over the mail source.
fn copy_pass(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let account = account(ctx)?;
    let total = crate::takeout::summary(ctx)?
        .map(|s| s.messages)
        .unwrap_or(0);
    let (mut work, start) = load_work(ctx)?;
    if work.is_empty() {
        return Ok(JobRun::Finished);
    }

    let rt = imap::runtime().map_err(|err| PluginError::Other(err.to_string()))?;
    let session = rt.block_on(prepare_folders(&account, &mut work));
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
    let paused = if ctx.with_db(crate::gmail_imap::mail_is_from_gmail)? {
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
        let (mut files, kind) =
            archive::open(ctx, crate::takeout::FILE_KEY, archive::CHOOSE_ARCHIVE)?;
        let mut skip = start;
        archive::each_entry(&mut files, kind, Class::Mail, &mut |_, entry| {
            mbox::messages::each_message(entry, &mut skip, &mut seen, pause, &mut |message| {
                copy_one(Incoming {
                    bytes: &message.bytes,
                    labels: message.labels,
                    flags: mbox::flags_of(message.labels),
                    date: message.date.and_then(mbox::imap_date),
                    too_big: message.too_big,
                })
                .map_err(std::io::Error::other)
            })
            .map_err(|err| PluginError::Other(err.to_string()))
        })?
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
    finish_folders(ctx, &work)?;
    Ok(JobRun::Finished)
}

/// The folders still to copy, and how far the mail source has been read.
fn load_work(ctx: &PluginContext) -> Result<(BTreeMap<String, Work>, u64), PluginError> {
    let (rows, start) = ctx.with_db(|conn| {
        let start: Option<i64> = conn
            .query_row("SELECT seen FROM imap_progress WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        Ok((load_folders(conn)?, start.unwrap_or(0) as u64))
    })?;
    let work = rows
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
    Ok((work, start))
}

/// Sign in, make each new folder, and read what each folder already holds.
async fn prepare_folders(
    account: &imap::Account,
    work: &mut BTreeMap<String, Work>,
) -> Result<imap::Imap, ImapError> {
    let mut session = imap::sign_in(account).await?;
    for item in work.values_mut() {
        if item.new_folder {
            imap::create(&mut session, &item.destination).await?;
            item.new_folder = false;
        }
        item.present = imap::message_ids(&mut session, &item.destination).await?;
    }
    Ok(session)
}

/// Mark every folder copied, with what the server turned away.
fn finish_folders(ctx: &PluginContext, work: &BTreeMap<String, Work>) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        for (name, item) in work {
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
    })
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

fn fail_all(
    ctx: &PluginContext,
    work: &mut BTreeMap<String, Work>,
    err: &ImapError,
) -> Result<(), PluginError> {
    let message = err.to_string();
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

/// Where the header block ends: the first empty line.
fn header_end(bytes: &[u8]) -> usize {
    bytes
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|at| at + 2)
        .unwrap_or(bytes.len())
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
