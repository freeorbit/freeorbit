//! The Takeout files the user chose (GM-01): what each holds, the export's
//! other files beside them, a part left out, and the rule that mail comes
//! from one export (D-GM-149 to D-GM-155 and D-GM-164 to D-GM-167).

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension};
use freeorbit_plugin_api::{ApprovedFile, CoreStep, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::archive::{self, Class};
use super::FILE_KEY;

/// One chosen file, as Prepare lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChosenFile {
    pub entry: u32,
    pub name: String,
    /// A JavaScript number holds this size exactly.
    #[specta(type = specta_typescript::Number)]
    pub bytes: u64,
    /// What it holds: `mail`, `contacts`, `calendars`. None until known: a
    /// `.tgz` is only listed by reading it whole (D-GM-154).
    pub kinds: Option<Vec<String>>,
    pub read: bool,
    /// No longer where it was chosen (GM-01.13).
    pub missing: bool,
}

/// A file of a chosen export, beside it and not chosen yet (D-GM-153).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OfferedArchiveFile {
    pub name: String,
    #[specta(type = specta_typescript::Number)]
    pub bytes: u64,
}

/// A file with another export's mail, added after the read: the step asks
/// whether to replace the mail (D-GM-152).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceAsk {
    pub name: String,
    /// The export the read mail came from.
    pub export: String,
    #[specta(type = specta_typescript::Number)]
    pub messages: u64,
    /// The user said replace, and every file is being read again.
    pub reading: bool,
}

/// What adding files did: each refused file with why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FilesAdded {
    pub refused: Vec<String>,
    #[serde(skip)]
    pub steps: Vec<CoreStep>,
    /// The read has run, so the files kept are read now, alone (D-GM-152).
    #[serde(skip)]
    pub read_new: bool,
}

const MAIL: &str = "mail";
const CONTACTS: &str = "contacts";
const CALENDARS: &str = "calendars";

/// A refusal's line for a file with mail from another export (D-GM-151).
fn other_export(name: &str) -> String {
    format!(
        "{name} was not added: it holds mail from another export. Mail comes from one export, so choose files from that one, or a file with only contacts or calendars."
    )
}

/// A refusal's line for a file with mail once Accounts' scan has run (D-GM-165).
fn after_scan(name: &str) -> String {
    format!(
        "{name} was not added: it holds mail, and Accounts has already scanned your mail. To change the mail, forget the archive and start again."
    )
}

/// Kinds as stored: a comma list, or NULL when not known.
fn kinds_text(kinds: &BTreeSet<&'static str>) -> String {
    kinds.iter().copied().collect::<Vec<_>>().join(",")
}

fn kinds_of(text: Option<String>) -> Option<BTreeSet<String>> {
    text.map(|text| {
        text.split(',')
            .filter(|k| !k.is_empty())
            .map(str::to_owned)
            .collect()
    })
}

/// The kinds a class list holds.
pub(crate) fn kinds_from(classes: &[Class]) -> BTreeSet<&'static str> {
    classes
        .iter()
        .filter_map(|class| match class {
            Class::Mail => Some(MAIL),
            Class::Contacts => Some(CONTACTS),
            Class::Calendars => Some(CALENDARS),
            Class::Filters => None,
        })
        .collect()
}

/// A file waiting to replace the mail, asked (`replace`) or being read
/// (`replacing`), and an old export's file the replacement retired.
const NOT_IN_USE: [&str; 3] = ["replace", "replacing", "retired"];

/// The entries the mail and its contacts come from: every chosen file but
/// one waiting to replace the mail or retired by it.
pub(crate) fn in_use(ctx: &PluginContext, key: &str) -> Result<Vec<u32>, PluginError> {
    let stored = if key == FILE_KEY {
        ctx.with_db(rows)?
    } else {
        BTreeMap::new()
    };
    Ok(ctx
        .files(key)?
        .iter()
        .filter(|file| {
            stored
                .get(&file.entry)
                .is_none_or(|(_, state)| !NOT_IN_USE.contains(&state.as_str()))
        })
        .map(|file| file.entry)
        .collect())
}

/// The retired files come off core's list: forgotten once the mail that
/// replaced them is read (D-GM-166). The status reads this on each refetch,
/// so it writes only when a retired file is there (PERF-049).
pub fn retired_steps(ctx: &PluginContext) -> Result<Vec<CoreStep>, PluginError> {
    ctx.with_db(|conn| {
        let retired: Vec<u32> = conn
            .prepare("SELECT entry FROM takeout_file WHERE state = 'retired'")?
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        if !retired.is_empty() {
            conn.execute("DELETE FROM takeout_file WHERE state = 'retired'", [])?;
        }
        Ok(retired
            .into_iter()
            .map(|entry| CoreStep::RemoveFile {
                key: FILE_KEY.to_owned(),
                entry,
            })
            .collect())
    })
}

/// Each chosen file's stored kinds and state, by entry.
pub(crate) fn rows(
    conn: &Connection,
) -> Result<BTreeMap<u32, (Option<String>, String)>, PluginError> {
    let mut stmt = conn.prepare("SELECT entry, kinds, state FROM takeout_file")?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, u32>(0)?, (row.get(1)?, row.get(2)?)))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    Ok(rows)
}

/// The export the read mail came from, if the read has run.
pub(crate) fn mail_export(conn: &Connection) -> Result<Option<String>, PluginError> {
    Ok(conn
        .query_row(
            "SELECT export FROM takeout_mail_export WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()?)
}

/// Accounts' scan has started on the mail (D-GM-165).
fn scanned(conn: &Connection) -> Result<bool, PluginError> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM scan_progress) OR EXISTS(SELECT 1 FROM found_service)",
        [],
        |row| row.get(0),
    )?)
}

/// Peek at one file's names: what it holds, nothing read (D-GM-154). A
/// `.tgz` has no index, so it is not peeked.
fn peek(ctx: &PluginContext, file: &ApprovedFile) -> Option<BTreeSet<&'static str>> {
    if archive::kind_of(&file.name).ok()? != archive::ArchiveKind::Zip {
        return None;
    }
    let mut parts = archive::open_entries(ctx, FILE_KEY, &[file.entry]).ok()?;
    let listed = archive::list_part(parts.first_mut()?).ok()?;
    let classes: Vec<Class> = listed.iter().filter_map(|item| item.class).collect();
    Some(kinds_from(&classes))
}

/// Files just added under the key: peek at each, keep what the rules allow,
/// and say why the rest were refused. Refused files come off core's list
/// through the returned steps.
pub fn files_added(ctx: &PluginContext, added: &[ApprovedFile]) -> Result<FilesAdded, PluginError> {
    let listed = ctx.files(FILE_KEY)?;
    let peeked: Vec<(ApprovedFile, Option<BTreeSet<&'static str>>)> = added
        .iter()
        .map(|file| (file.clone(), peek(ctx, file)))
        .collect();
    let from_gmail = ctx.with_db(crate::gmail_imap::mail_is_from_gmail)?;
    let read_done = ctx.with_db(|conn| {
        Ok(
            super::load_summary(conn)?.is_some() && !crate::gmail_imap::mail_is_from_gmail(conn)?
                || super::archive_extras_read(conn)?,
        )
    })?;
    ctx.with_tx(|conn| {
        // A row for a file core no longer lists, such as after a forget, is
        // dropped; core never gives its number to another file.
        let live: BTreeSet<u32> = listed.iter().map(|file| file.entry).collect();
        for entry in rows(conn)?.keys().filter(|entry| !live.contains(entry)) {
            conn.execute("DELETE FROM takeout_file WHERE entry = ?1", params![entry])?;
        }
        conn.execute("DELETE FROM takeout_refused", [])?;
        let mut current = current_mail_export(conn, &listed, added)?;
        let scan_ran = scanned(conn)?;
        let mut waiting = rows(conn)?
            .values()
            .any(|(_, state)| state == "replace" || state == "replacing");
        let mut out = FilesAdded {
            refused: Vec::new(),
            steps: Vec::new(),
            read_new: false,
        };
        for (file, kinds) in &peeked {
            let has_mail = kinds.as_ref().is_some_and(|k| k.contains(MAIL));
            let mut state = "chosen";
            if has_mail && !from_gmail {
                let other = current
                    .as_deref()
                    .is_some_and(|export| export != file.export);
                let refusal = if read_done && scan_ran {
                    Some(after_scan(&file.name))
                } else if other && (!read_done || waiting) {
                    Some(other_export(&file.name))
                } else {
                    None
                };
                if let Some(line) = refusal {
                    conn.execute(
                        "INSERT INTO takeout_refused (n, line) VALUES (?1, ?2)",
                        params![out.refused.len() as i64, line],
                    )?;
                    out.refused.push(line);
                    out.steps.push(CoreStep::RemoveFile {
                        key: FILE_KEY.to_owned(),
                        entry: file.entry,
                    });
                    continue;
                }
                if other {
                    state = "replace";
                    waiting = true;
                } else if current.is_none() {
                    current = Some(file.export.clone());
                }
            }
            conn.execute(
                "INSERT INTO takeout_file (entry, kinds, state) VALUES (?1, ?2, ?3)",
                params![file.entry, kinds.as_ref().map(kinds_text), state],
            )?;
            if state == "chosen" && read_done {
                out.read_new = true;
            }
        }
        Ok(out)
    })
}

/// Where the mail comes from: the read's export, or before the read, the
/// export of a chosen file known to hold mail.
fn current_mail_export(
    conn: &Connection,
    listed: &[ApprovedFile],
    added: &[ApprovedFile],
) -> Result<Option<String>, PluginError> {
    if let Some(export) = mail_export(conn)? {
        return Ok(Some(export));
    }
    let stored = rows(conn)?;
    Ok(listed
        .iter()
        .filter(|file| !added.iter().any(|a| a.entry == file.entry))
        .find(|file| {
            stored.get(&file.entry).is_some_and(|(kinds, state)| {
                !NOT_IN_USE.contains(&state.as_str())
                    && kinds_of(kinds.clone()).is_some_and(|k| k.contains(MAIL))
            })
        })
        .map(|file| file.export.clone()))
}

/// What Prepare shows of the chosen files: each one, the export's other
/// files beside them, the parts left out, and a replace waiting.
pub(crate) struct View {
    pub files: Vec<ChosenFile>,
    pub offered: Vec<OfferedArchiveFile>,
    pub gaps: Vec<String>,
    pub replace: Option<ReplaceAsk>,
    pub refused: Vec<String>,
    /// The one export every listed file belongs to.
    pub export: Option<String>,
}

/// Why the files last added were refused, until the next add, removal, or read.
pub(crate) fn refused(conn: &Connection) -> Result<Vec<String>, PluginError> {
    let mut stmt = conn.prepare("SELECT line FROM takeout_refused ORDER BY n")?;
    let lines = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<Vec<String>, _>>()?;
    Ok(lines)
}

/// Clear the refusals once the user acts again.
pub(crate) fn clear_refused(conn: &Connection) -> Result<(), PluginError> {
    conn.execute("DELETE FROM takeout_refused", [])?;
    Ok(())
}

pub(crate) fn view(ctx: &PluginContext) -> Result<View, PluginError> {
    let listed = ctx.files(FILE_KEY)?;
    let (stored, export, messages, refused) = ctx.with_db(|conn| {
        Ok((
            rows(conn)?,
            mail_export(conn)?,
            super::load_summary(conn)?.map(|s| s.messages).unwrap_or(0),
            refused(conn)?,
        ))
    })?;
    let mut files = Vec::new();
    let mut replace = None;
    for file in &listed {
        let (kinds, state) = stored
            .get(&file.entry)
            .cloned()
            .unwrap_or((None, "chosen".to_owned()));
        if state == "retired" {
            continue;
        }
        if state == "replace" || state == "replacing" {
            replace = Some(ReplaceAsk {
                name: file.name.clone(),
                export: export.clone().unwrap_or_default(),
                messages,
                reading: state == "replacing",
            });
            continue;
        }
        files.push(ChosenFile {
            entry: file.entry,
            name: file.name.clone(),
            bytes: file.bytes,
            kinds: kinds_of(kinds).map(|k| k.into_iter().collect()),
            read: state == "read",
            missing: file.missing,
        });
    }
    let offered = ctx
        .offered_files(FILE_KEY)?
        .into_iter()
        .map(|file| OfferedArchiveFile {
            name: file.name,
            bytes: file.bytes,
        })
        .collect();
    let shown: Vec<&ApprovedFile> = listed
        .iter()
        .filter(|file| files.iter().any(|f| f.entry == file.entry))
        .collect();
    let one_export = shown
        .first()
        .filter(|first| first.part.is_some())
        .map(|first| first.export.clone())
        .filter(|export| {
            shown
                .iter()
                .all(|file| file.part.is_some() && file.export.eq_ignore_ascii_case(export))
        });
    Ok(View {
        files,
        offered,
        gaps: gaps(&listed),
        replace,
        refused,
        export: one_export,
    })
}

/// The parts left out of each chosen set: a number below the set's highest
/// part with no file chosen, named as Takeout names it (D-GM-150). A last
/// part left out cannot be seen.
pub(crate) fn gaps(listed: &[ApprovedFile]) -> Vec<String> {
    let mut sets: BTreeMap<(String, Option<u32>), Vec<&ApprovedFile>> = BTreeMap::new();
    for file in listed.iter().filter(|file| file.part.is_some()) {
        sets.entry((file.export.to_ascii_lowercase(), file.set))
            .or_default()
            .push(file);
    }
    let mut out = Vec::new();
    for files in sets.values() {
        let have: BTreeSet<u32> = files.iter().filter_map(|file| file.part).collect();
        let top = have.iter().copied().max().unwrap_or(0);
        let sample = files[0];
        for part in (1..top).filter(|n| !have.contains(n)) {
            if let Some(name) = renumbered(&sample.name, sample.part.unwrap_or(0), part) {
                out.push(name);
            }
        }
    }
    out
}

/// `name` with its part number `from` changed to `to`.
fn renumbered(name: &str, from: u32, to: u32) -> Option<String> {
    let old = format!("-{from:03}.");
    let at = name.rfind(&old)?;
    Some(format!(
        "{}-{to:03}.{}",
        &name[..at],
        &name[at + old.len()..]
    ))
}

/// Remove one chosen file before the read; after it, only Forget removes
/// files (D-GM-152).
pub fn remove_steps(ctx: &PluginContext, entry: u32) -> Result<Vec<CoreStep>, PluginError> {
    let read = ctx.with_db(|conn| {
        Ok(rows(conn)?
            .get(&entry)
            .is_some_and(|(_, state)| state == "read"))
    })?;
    if read {
        return Err(PluginError::Other(
            "A file already read comes off only by forgetting the archive.".into(),
        ));
    }
    ctx.with_db(|conn| {
        conn.execute("DELETE FROM takeout_file WHERE entry = ?1", params![entry])?;
        clear_refused(conn)
    })?;
    Ok(vec![CoreStep::RemoveFile {
        key: FILE_KEY.to_owned(),
        entry,
    }])
}

/// Keep the mail: the file waiting to replace it comes off the list.
pub fn keep_mail_steps(ctx: &PluginContext) -> Result<Vec<CoreStep>, PluginError> {
    let waiting = waiting_entry(ctx)?;
    Ok(waiting
        .map(|entry| {
            vec![CoreStep::RemoveFile {
                key: FILE_KEY.to_owned(),
                entry,
            }]
        })
        .unwrap_or_default())
}

/// The entry of the file waiting to replace the mail, dropped from the
/// plugin's rows.
fn waiting_entry(ctx: &PluginContext) -> Result<Option<u32>, PluginError> {
    ctx.with_db(|conn| {
        let entry = rows(conn)?
            .into_iter()
            .find(|(_, (_, state))| state == "replace" || state == "replacing")
            .map(|(entry, _)| entry);
        if let Some(entry) = entry {
            conn.execute("DELETE FROM takeout_file WHERE entry = ?1", params![entry])?;
        }
        clear_refused(conn)?;
        Ok(entry)
    })
}

/// Replace the mail with the waiting file's export: every file but the old
/// export's is read again from the start. What was read stays until that
/// read succeeds (GM-01.16); then the old export's files are retired and
/// forgotten at once (D-GM-152, D-GM-166).
pub fn replace_mail_steps(ctx: &PluginContext) -> Result<Vec<CoreStep>, PluginError> {
    let changed = ctx.with_db(|conn| {
        Ok(conn.execute(
            "UPDATE takeout_file SET state = 'replacing' WHERE state IN ('replace', 'replacing')",
            [],
        )?)
    })?;
    if changed == 0 {
        return Err(PluginError::Other(
            "No file is waiting to replace the mail.".into(),
        ));
    }
    Ok(crate::shell::read_new_files_steps())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(
        entry: u32,
        name: &str,
        export: &str,
        set: Option<u32>,
        part: Option<u32>,
    ) -> ApprovedFile {
        ApprovedFile {
            entry,
            name: name.into(),
            bytes: 1,
            export: export.into(),
            set,
            part,
            missing: false,
        }
    }

    // GM-01.8, D-GM-150: a part left out of a set is named; a last part cannot be seen.
    #[test]
    fn a_part_left_out_of_a_set_is_named() {
        let t = "takeout-20261019T081234Z";
        let listed = [
            file(1, &format!("{t}-1-001.zip"), t, Some(1), Some(1)),
            file(2, &format!("{t}-1-003.zip"), t, Some(1), Some(3)),
            file(3, &format!("{t}-2-001.zip"), t, Some(2), Some(1)),
            file(4, "takeout-001.TAR.GZ", "takeout", None, Some(1)),
            file(5, "takeout-004.TAR.GZ", "takeout", None, Some(4)),
            file(6, "mail-backup.zip", "mail-backup.zip", None, None),
        ];
        assert_eq!(
            gaps(&listed),
            [
                "takeout-002.TAR.GZ".to_owned(),
                "takeout-003.TAR.GZ".to_owned(),
                format!("{t}-1-002.zip"),
            ]
        );
        assert!(
            gaps(&listed[..1]).is_empty(),
            "one part: nothing can be seen missing"
        );
    }
}
