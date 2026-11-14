//! The save jobs of the move (GM-07): the mail file, the contacts file,
//! and one calendar file per ticked calendar.

use std::collections::BTreeSet;
use std::io::{BufWriter, Seek, SeekFrom, Write};

use freeorbit_plugin_api::rusqlite::{params, OptionalExtension};
use freeorbit_plugin_api::{JobRun, PluginContext, PluginError};

use super::view::state;
use super::{MoveItem, CALENDAR_TARGET, CHECKPOINT_EVERY, CONTACTS_TARGET, MAIL_TARGET};
use crate::mail::limits;
use crate::mail::mbox::messages::{self, CopyMark};
use crate::takeout::archive::CHOOSE_ARCHIVE;
use crate::takeout::archive::{self, Class};

/// Run one save job.
pub fn run(
    ctx: &PluginContext,
    kind: &str,
    pause: &mut dyn FnMut() -> bool,
) -> Result<JobRun, PluginError> {
    let item =
        MoveItem::from_job(kind).ok_or_else(|| PluginError::Other(format!("no job `{kind}`")))?;
    let (mut files, kind) = archive::open(ctx, crate::takeout::FILE_KEY, CHOOSE_ARCHIVE)?;
    match item {
        MoveItem::Mail => save_mail(ctx, &mut files, kind, pause),
        MoveItem::Contacts => save_contacts(ctx, &mut files, kind),
        MoveItem::Calendar => save_calendars(ctx, &mut files, kind),
    }
}

/// Mark an item saved with its count, and drop the mail checkpoint.
fn finish(ctx: &PluginContext, item: MoveItem, saved: u64) -> Result<JobRun, PluginError> {
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO move_item (item, state, saved) VALUES (?1, 'saved', ?2)
             ON CONFLICT(item) DO UPDATE SET state = 'saved', saved = ?2",
            params![item.id(), saved as i64],
        )?;
        if item == MoveItem::Mail {
            conn.execute("DELETE FROM move_mail_progress", [])?;
        }
        Ok(())
    })?;
    Ok(JobRun::Finished)
}

/// Copy the ticked folders' messages into one mbox file, resumably.
fn save_mail(
    ctx: &PluginContext,
    files: &mut [std::fs::File],
    kind: archive::ArchiveKind,
    pause: &mut dyn FnMut() -> bool,
) -> Result<JobRun, PluginError> {
    let state = state(ctx, &[])?;
    let included: BTreeSet<String> = state
        .folders
        .iter()
        .filter(|f| f.included)
        .map(|f| f.name.clone())
        .collect();
    let total = crate::takeout::summary(ctx)?
        .map(|s| s.messages)
        .unwrap_or(0);
    let start = ctx.with_db(|conn| {
        Ok(conn
            .query_row(
                "SELECT seen, written, bytes FROM move_mail_progress WHERE id = 1",
                [],
                |row| {
                    Ok(CopyMark {
                        seen: row.get::<_, i64>(0)? as u64,
                        written: row.get::<_, i64>(1)? as u64,
                        bytes: row.get::<_, i64>(2)? as u64,
                    })
                },
            )
            .optional()?)
    })?;
    let done =
        write_mail(ctx, files, kind, pause, &included, total, start).and_then(|(paused, mark)| {
            if !paused {
                ctx.commit_file(MAIL_TARGET)?;
            }
            Ok((paused, mark))
        });
    match done {
        Ok((true, _)) => Ok(JobRun::Paused),
        Ok((false, mark)) => finish(ctx, MoveItem::Mail, mark.written),
        Err(err) => {
            // No partial file is left, and the next save starts over (D-GM-102).
            let _ = ctx.discard_file(MAIL_TARGET);
            let _ = ctx.with_db(|conn| {
                conn.execute("DELETE FROM move_mail_progress", [])?;
                Ok(())
            });
            Err(err)
        }
    }
}

/// Copy into the mail file's `.part` from the checkpoint `start`, if any.
/// Returns whether the job paused, and how far it got.
fn write_mail(
    ctx: &PluginContext,
    files: &mut [std::fs::File],
    kind: archive::ArchiveKind,
    pause: &mut dyn FnMut() -> bool,
    included: &BTreeSet<String>,
    total: u64,
    start: Option<CopyMark>,
) -> Result<(bool, CopyMark), PluginError> {
    let resuming = start.is_some();
    let mut mark = start.unwrap_or_default();
    let mut out = ctx.create_file(MAIL_TARGET, resuming)?;
    if resuming {
        if out.metadata()?.len() < mark.bytes {
            // The `.part` is gone or short, so the checkpoint cannot be trusted.
            mark = CopyMark::default();
        }
        // A crash after the last checkpoint may have left part of a message.
        out.set_len(mark.bytes)?;
        out.seek(SeekFrom::End(0))?;
    }
    let mut out = BufWriter::new(out);
    let mut skip = mark.seen;
    let mut paused = false;
    let mut save = |mark: CopyMark| -> std::io::Result<()> {
        ctx.report(mark.seen, total, "Saving the mail file");
        ctx.with_db(|conn| {
            conn.execute(
                "INSERT INTO move_mail_progress (id, seen, written, bytes) VALUES (1, ?1, ?2, ?3)
                 ON CONFLICT(id) DO UPDATE SET seen = ?1, written = ?2, bytes = ?3",
                params![mark.seen as i64, mark.written as i64, mark.bytes as i64],
            )?;
            Ok(())
        })
        .map_err(std::io::Error::other)
    };
    archive::each_entry(files, kind, Class::Mail, &mut |_, entry| {
        paused = messages::copy_messages(
            entry,
            &mut skip,
            &mut mark,
            CHECKPOINT_EVERY,
            pause,
            &mut |folders| folders.iter().any(|f| included.contains(f)),
            &mut out,
            &mut save,
        )
        .map_err(io_sentence)?;
        Ok(paused)
    })?;
    out.flush()?;
    save(mark)?;
    Ok((paused, mark))
}

/// One vCard file. When the archive has an "All Contacts" file, only that is
/// saved, because Takeout repeats each contact in its group files. One entry
/// is held at a time, so the total can be any size.
fn save_contacts(
    ctx: &PluginContext,
    files: &mut [std::fs::File],
    kind: archive::ArchiveKind,
) -> Result<JobRun, PluginError> {
    let mut has_all = false;
    archive::each_entry(files, kind, Class::Contacts, &mut |path, _| {
        has_all = is_all_contacts(path);
        Ok(has_all)
    })?;
    let cards = ctx.save_file(CONTACTS_TARGET, |file| {
        let mut out = BufWriter::new(file);
        let mut cards = 0u64;
        archive::each_entry(files, kind, Class::Contacts, &mut |path, entry| {
            if has_all && !is_all_contacts(path) {
                return Ok(false);
            }
            let bytes = limits::read_entry(entry, limits::MAX_CONTACTS_FILE)
                .map_err(io_sentence)?
                .ok_or_else(|| archive::INCOMPLETE.to_owned())?;
            cards += count_lines(&bytes, "BEGIN:VCARD");
            out.write_all(&bytes).map_err(io_sentence)?;
            if !bytes.ends_with(b"\n") {
                out.write_all(b"\n").map_err(io_sentence)?;
            }
            Ok(false)
        })?;
        out.flush()?;
        Ok(cards)
    })?;
    finish(ctx, MoveItem::Contacts, cards)
}

fn is_all_contacts(path: &str) -> bool {
    path.rsplit('/')
        .next()
        .is_some_and(|file| file.starts_with("All Contacts"))
}

/// One iCal file per ticked calendar, named after the calendar.
fn save_calendars(
    ctx: &PluginContext,
    files: &mut [std::fs::File],
    kind: archive::ArchiveKind,
) -> Result<JobRun, PluginError> {
    let state = state(ctx, &[])?;
    let off: BTreeSet<String> = state
        .calendars
        .iter()
        .filter(|c| !c.included)
        .map(|c| c.name.clone())
        .collect();
    let mut events = 0u64;
    let mut written: BTreeSet<String> = BTreeSet::new();
    archive::each_entry(files, kind, Class::Calendars, &mut |path, entry| {
        let name = archive::calendar_name(path);
        if off.contains(&name) {
            return Ok(false);
        }
        let bytes = limits::read_entry(entry, limits::MAX_CALENDAR_FILE)
            .map_err(io_sentence)?
            .ok_or_else(|| archive::INCOMPLETE.to_owned())?;
        let mut file_name = format!("{}.ics", safe_name(&name));
        let mut n = 2;
        while written.contains(&file_name) {
            file_name = format!("{} {n}.ics", safe_name(&name));
            n += 1;
        }
        ctx.save_in_folder(
            CALENDAR_TARGET,
            &file_name,
            |out| Ok(out.write_all(&bytes)?),
        )
        .map_err(io_sentence)?;
        written.insert(file_name);
        events += count_lines(&bytes, "BEGIN:VEVENT");
        Ok(false)
    })?;
    finish(ctx, MoveItem::Calendar, events)
}

/// A calendar name as a plain file name.
fn safe_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | '\0' | ':') {
                '-'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "calendar".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// How many lines are exactly `marker`, ignoring case.
fn count_lines(bytes: &[u8], marker: &str) -> u64 {
    bytes
        .split(|b| *b == b'\n')
        .filter(|line| {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            line.eq_ignore_ascii_case(marker.as_bytes())
        })
        .count() as u64
}

/// The plain sentence for a failed read or write, in place of the system's
/// own text, so a full disk does not read "os error 28" (ERR-002).
fn io_sentence(err: impl Into<PluginError>) -> String {
    err.into().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_calendar_name_becomes_a_plain_file_name() {
        assert_eq!(safe_name("Work/Team: 2026"), "Work-Team- 2026");
        assert_eq!(safe_name(".."), "calendar");
    }

    #[test]
    fn only_the_all_contacts_file_counts_as_it() {
        assert!(is_all_contacts(
            "Takeout/Contacts/All Contacts/All Contacts.vcf"
        ));
        assert!(!is_all_contacts(
            "Takeout/Contacts/All Contacts/Friends.vcf"
        ));
    }

    #[test]
    fn markers_are_counted_on_their_own_line() {
        let bytes = b"BEGIN:VCARD\r\nFN:A\r\nEND:VCARD\nBEGIN:vcard\nNOTE:BEGIN:VCARD\n";
        assert_eq!(count_lines(bytes, "BEGIN:VCARD"), 2);
    }
}
