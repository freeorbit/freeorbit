//! The copy job: one pass over where mail comes from, from the archive or from
//! Gmail, that puts each message into each ticked folder it is in.

use std::collections::BTreeMap;

use freeorbit_plugin_api::rusqlite::{params, OptionalExtension};
use freeorbit_plugin_api::{JobRun, PluginContext, PluginError};

use super::{account, load_folders, FolderState};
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

/// A folder never stays on Pending or Copying once the job has failed, so
/// each one shows why (CS-ERR).
fn unstick_folders(ctx: &PluginContext, message: &str) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute(
            "UPDATE imap_folder SET state = 'failed', message = ?1
             WHERE state IN ('pending', 'copying')",
            params![message],
        )?;
        Ok(())
    })
}

/// One pass over where mail comes from.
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
    let session = rt.block_on(prepare_folders(&account, &mut work, pause));
    let session = match session {
        Ok(Some(session)) => session,
        Ok(None) => {
            // Every new folder is made before the first pause check, so the
            // destinations are kept as they are.
            save_destinations(ctx, &work)?;
            return Ok(JobRun::Paused);
        }
        Err(err) => {
            fail_all(ctx, &mut work, &err)?;
            return Ok(JobRun::Finished);
        }
    };
    save_destinations(ctx, &work)?;
    set_states(ctx, &work, FolderState::Copying)?;

    let mut copier = Copier {
        ctx,
        rt: &rt,
        session,
        work,
        start,
        total,
        visited: 0,
        stop: None,
    };
    let mut seen = 0u64;
    let paused = if ctx.with_db(crate::gmail_imap::mail_is_from_gmail)? {
        let (n, paused) = crate::gmail_imap::each_message(ctx, start, pause, &mut |message| {
            copier.message(Incoming {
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
                copier
                    .message(Incoming {
                        bytes: &message.bytes,
                        labels: message.labels,
                        flags: mbox::flags_of(message.labels),
                        date: message.date.and_then(mbox::imap_date),
                        too_big: message.too_big,
                    })
                    .map_err(std::io::Error::other)
            })
            .map_err(read_failed)
        })?
    };
    let Copier {
        session,
        mut work,
        stop,
        ..
    } = copier;
    let paused = paused || stop.is_some();
    checkpoint(ctx, &work, start + seen, total)?;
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

/// A pass's copying, message by message (MOD-041): the folders' work, the
/// signed-in session, and how far it has read.
struct Copier<'a> {
    ctx: &'a PluginContext,
    rt: &'a tokio::runtime::Runtime,
    session: imap::Imap,
    work: BTreeMap<String, Work>,
    /// Messages read before this pass.
    start: u64,
    total: u64,
    /// Messages read in this pass.
    visited: u64,
    /// The error that stopped the copy, when one did.
    stop: Option<ImapError>,
}

impl Copier<'_> {
    /// One message into each ticked folder it is in. Returns false to stop.
    fn message(&mut self, message: Incoming<'_>) -> Result<bool, PluginError> {
        self.visited += 1;
        let folders = mbox::folders_of(message.labels);
        if message.too_big {
            // Too large to hold for an append; counted as turned away.
            for folder in &folders {
                if let Some(item) = self
                    .work
                    .get_mut(folder)
                    .filter(|item| item.failed.is_none())
                {
                    item.turned_away += 1;
                }
            }
        } else if !self.send(&message, &folders) {
            return Ok(false);
        }
        let at = self.start + self.visited;
        if at.is_multiple_of(CHECKPOINT_EVERY) {
            checkpoint(self.ctx, &self.work, at, self.total)?;
        }
        Ok(true)
    }

    /// Append one message to each of its folders not failed. A message already
    /// on the server counts as copied. Returns false when the connection
    /// failed, with the error kept in `stop`.
    fn send(&mut self, message: &Incoming<'_>, folders: &[String]) -> bool {
        let id = imap::message_id(&message.bytes[..header_end(message.bytes)]);
        for folder in folders {
            let Some(item) = self.work.get_mut(folder) else {
                continue;
            };
            if item.failed.is_some() {
                continue;
            }
            // One already on the server stands for one message here, so a
            // second message with the same ID is still sent.
            if let Some(left) = id.as_ref().and_then(|id| item.present.get_mut(id)) {
                if *left > 0 {
                    *left -= 1;
                    item.copied += 1;
                    continue;
                }
            }
            let sent = self.rt.block_on(imap::append(
                &mut self.session,
                &item.destination,
                &message.flags,
                message.date.as_deref(),
                message.bytes,
            ));
            match sent {
                Ok(()) => item.copied += 1,
                Err(ImapError::No(_)) => item.turned_away += 1,
                Err(err) => {
                    self.stop = Some(err);
                    return false;
                }
            }
        }
        true
    }
}

/// Keep the place and each folder's counts. The status bar says how many are
/// in, beside the share of the mail gone through (37n); it changes only at a
/// checkpoint.
fn checkpoint(
    ctx: &PluginContext,
    work: &BTreeMap<String, Work>,
    at: u64,
    total: u64,
) -> Result<(), PluginError> {
    let copied: u64 = work.values().map(|item| item.copied).sum();
    ctx.report(at, total, &copied_line(copied));
    ctx.with_tx(|conn| {
        conn.execute(
            "INSERT INTO imap_progress (id, seen) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET seen = ?1",
            params![at as i64],
        )?;
        let mut stmt = conn.prepare_cached(
            "UPDATE imap_folder SET copied = ?2, turned_away = ?3, new_folder = ?4 WHERE gmail = ?1",
        )?;
        for (name, item) in work {
            stmt.execute(params![
                name,
                item.copied as i64,
                item.turned_away as i64,
                item.new_folder
            ])?;
        }
        Ok(())
    })
}

/// A failed pass over the archive as a sentence. A failure of the copy itself
/// comes back whole, and anything else is the archive's own read.
fn read_failed(err: std::io::Error) -> PluginError {
    err.downcast::<PluginError>()
        .unwrap_or_else(|_| PluginError::Other(archive::INCOMPLETE.to_owned()))
}

/// The folders still to copy, and how far the mail has been read.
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
                    present: BTreeMap::new(),
                    failed: None,
                },
            )
        })
        .collect();
    Ok((work, start))
}

/// Sign in, make each new folder, and read what each folder already holds.
/// `None`, signed out, when `pause` stopped the read.
async fn prepare_folders(
    account: &imap::Account,
    work: &mut BTreeMap<String, Work>,
    pause: &mut dyn FnMut() -> bool,
) -> Result<Option<imap::Imap>, ImapError> {
    let mut session = imap::sign_in(account).await?;
    // A folder ticked after the sign-in gets its destination now (37n).
    if work.values().any(|item| item.destination.is_empty()) {
        let (existing, delimiter) = imap::folders(&mut session).await?;
        for (name, item) in work
            .iter_mut()
            .filter(|(_, item)| item.destination.is_empty())
        {
            let (dest, exists) = imap::destination(name, &existing, &delimiter);
            item.destination = dest;
            item.new_folder = !exists;
        }
    }
    for item in work.values_mut().filter(|item| item.new_folder) {
        imap::create(&mut session, &item.destination).await?;
        item.new_folder = false;
    }
    for item in work.values_mut() {
        match imap::message_ids(&mut session, &item.destination, pause).await? {
            Some(present) => item.present = present,
            None => {
                imap::sign_out(session).await;
                return Ok(None);
            }
        }
    }
    Ok(Some(session))
}

/// Keep each folder's destination, with what the copy worked out at sign-in.
fn save_destinations(
    ctx: &PluginContext,
    work: &BTreeMap<String, Work>,
) -> Result<(), PluginError> {
    ctx.with_tx(|conn| {
        let mut stmt = conn
            .prepare_cached("UPDATE imap_folder SET dest = ?2, new_folder = 0 WHERE gmail = ?1")?;
        for (name, item) in work {
            stmt.execute(params![name, item.destination])?;
        }
        Ok(())
    })
}

/// Mark every folder copied, with what the server turned away.
fn finish_folders(ctx: &PluginContext, work: &BTreeMap<String, Work>) -> Result<(), PluginError> {
    ctx.with_tx(|conn| {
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

/// The status bar's words for a copy under way.
fn copied_line(copied: u64) -> String {
    format!("{} copied", group_thousands(copied))
}

/// 12345 as "12,345", as the page shows counts.
fn group_thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

struct Work {
    destination: String,
    new_folder: bool,
    copied: u64,
    turned_away: u64,
    present: BTreeMap<String, u64>,
    failed: Option<String>,
}

fn fail_all(
    ctx: &PluginContext,
    work: &mut BTreeMap<String, Work>,
    err: &ImapError,
) -> Result<(), PluginError> {
    let message = err.to_string();
    ctx.with_tx(|conn| {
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
    ctx.with_tx(|conn| {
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

    /// The status bar's count reads as the page's does (37n).
    #[test]
    fn the_copied_line_groups_thousands() {
        assert_eq!(copied_line(0), "0 copied");
        assert_eq!(copied_line(999), "999 copied");
        assert_eq!(copied_line(1_204), "1,204 copied");
        assert_eq!(copied_line(1_234_567), "1,234,567 copied");
    }

    #[test]
    fn a_copy_that_cannot_start_says_why_on_each_folder_left() {
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            conn.execute_batch(
                "INSERT INTO imap_folder
                    (gmail, dest, new_folder, state, copied, turned_away, message, counted, accepted)
                 VALUES ('Inbox', 'INBOX', 0, 'pending', 0, 0, '', NULL, 0),
                        ('Sent', 'Sent', 0, 'copied', 4, 0, '', NULL, 0)",
            )?;
            Ok(())
        })
        .unwrap();
        let err = run(&ctx, &mut || false).unwrap_err().to_string();
        let rows = ctx.with_db(load_folders).unwrap();
        assert_eq!(rows["Inbox"].state, FolderState::Failed);
        assert_eq!(rows["Inbox"].message, err);
        assert_eq!(rows["Sent"].state, FolderState::Copied);
        assert!(rows["Sent"].message.is_empty());
    }

    #[test]
    fn a_broken_archive_reads_as_one_sentence() {
        let raw = std::io::Error::other("invalid gzip header at byte 12");
        assert_eq!(read_failed(raw).to_string(), archive::INCOMPLETE);
        let own = std::io::Error::other(PluginError::StorageLock);
        assert!(matches!(read_failed(own), PluginError::StorageLock));
    }

    #[test]
    fn the_header_ends_at_the_first_blank_line() {
        let bytes = b"Message-ID: <a@b>\r\nSubject: x\r\n\r\nbody\r\n";
        assert_eq!(
            &bytes[..header_end(bytes)],
            b"Message-ID: <a@b>\r\nSubject: x\r\n"
        );
    }
}
