//! The Archive read part's SQL (FREE-STORE, D-APP-087): the chosen files,
//! the read's summary, progress, domains, folder sets, calendars, filters,
//! owner, and contacts, as docs/plugins/uplink/data-model/archive-read.md says.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result};

use super::contacts::Contact;
use super::filters::Filter;
use super::TakeoutSummary;

const MAIL: &str = "mail";
const CONTACTS: &str = "contacts";
const CALENDARS: &str = "calendars";

/// A chosen file's state, one value of `takeout_file.state` (MOD-256).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileState {
    /// Not read yet.
    Chosen,
    Read,
    /// Another export's mail, waiting on the user (D-GM-152).
    Replace,
    /// That file, being read to replace the mail.
    Replacing,
    /// The old export's file, off core's list once the new mail is read (D-GM-166).
    Retired,
}

impl FileState {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Chosen => "chosen",
            Self::Read => "read",
            Self::Replace => "replace",
            Self::Replacing => "replacing",
            Self::Retired => "retired",
        }
    }

    fn parse(text: &str) -> Self {
        match text {
            "read" => Self::Read,
            "replace" => Self::Replace,
            "replacing" => Self::Replacing,
            "retired" => Self::Retired,
            _ => Self::Chosen,
        }
    }

    /// Waiting to replace the mail, asked or being read.
    pub(crate) fn is_waiting(self) -> bool {
        matches!(self, Self::Replace | Self::Replacing)
    }

    /// The mail and its contacts come from it: not waiting, not retired.
    pub(crate) fn is_in_use(self) -> bool {
        !self.is_waiting() && self != Self::Retired
    }
}

/// One chosen file's row: what it holds, once known, and its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredFile {
    pub kinds: Option<BTreeSet<&'static str>>,
    pub state: FileState,
}

/// Each chosen file's row, by core's id for it.
pub(crate) fn files(conn: &Connection) -> Result<BTreeMap<u32, StoredFile>> {
    let mut stmt = conn.prepare(
        "SELECT approved_file_id, is_known, has_mail, has_contacts, has_calendars, state
         FROM takeout_file",
    )?;
    let rows = stmt.query_map([], |row| {
        let known: bool = row.get(1)?;
        let kinds = known.then(|| {
            [(2, MAIL), (3, CONTACTS), (4, CALENDARS)]
                .into_iter()
                .filter(|(at, _)| row.get::<_, bool>(*at).unwrap_or(false))
                .map(|(_, kind)| kind)
                .collect()
        });
        Ok((
            row.get::<_, u32>(0)?,
            StoredFile {
                kinds,
                state: FileState::parse(&row.get::<_, String>(5)?),
            },
        ))
    })?;
    rows.collect()
}

/// Record one file's state, and what it holds when `kinds` is known. Called
/// once per file in a read or an add, so it is cached (PERF-047).
pub(crate) fn save_file(
    conn: &Connection,
    approved_file_id: u32,
    kinds: Option<&BTreeSet<&'static str>>,
    state: FileState,
) -> Result<()> {
    let has = |kind: &str| kinds.is_some_and(|kinds| kinds.contains(kind));
    conn.prepare_cached(
        "INSERT INTO takeout_file
            (approved_file_id, is_known, has_mail, has_contacts, has_calendars, state)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (approved_file_id) DO UPDATE SET
            is_known = max(is_known, excluded.is_known),
            has_mail = iif(excluded.is_known = 1, excluded.has_mail, has_mail),
            has_contacts = iif(excluded.is_known = 1, excluded.has_contacts, has_contacts),
            has_calendars = iif(excluded.is_known = 1, excluded.has_calendars, has_calendars),
            state = excluded.state",
    )?
    .execute(params![
        approved_file_id,
        kinds.is_some(),
        has(MAIL),
        has(CONTACTS),
        has(CALENDARS),
        state.as_str()
    ])?;
    Ok(())
}

/// Drop one file's row.
pub(crate) fn delete_file(conn: &Connection, approved_file_id: u32) -> Result<()> {
    conn.prepare_cached("DELETE FROM takeout_file WHERE approved_file_id = ?1")?
        .execute([approved_file_id])?;
    Ok(())
}

/// The retired files' ids, their rows dropped.
pub(crate) fn take_retired(conn: &Connection) -> Result<Vec<u32>> {
    let retired: Vec<u32> = conn
        .prepare("SELECT approved_file_id FROM takeout_file WHERE state = 'retired'")?
        .query_map([], |row| row.get(0))?
        .collect::<Result<_>>()?;
    if !retired.is_empty() {
        conn.execute("DELETE FROM takeout_file WHERE state = 'retired'", [])?;
    }
    Ok(retired)
}

/// The user said replace: the waiting file is read. How many changed.
pub(crate) fn start_replacing(conn: &Connection) -> Result<usize> {
    conn.execute(
        "UPDATE takeout_file SET state = 'replacing' WHERE state IN ('replace', 'replacing')",
        [],
    )
}

/// The export the read mail came from, if the read has run.
pub(crate) fn mail_export(conn: &Connection) -> Result<Option<String>> {
    conn.query_row(
        "SELECT export_name FROM takeout_mail_export WHERE id = 1",
        [],
        |row| row.get(0),
    )
    .optional()
}

pub(crate) fn save_mail_export(conn: &Connection, export_name: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO takeout_mail_export (id, export_name) VALUES (1, ?1)
         ON CONFLICT (id) DO UPDATE SET export_name = excluded.export_name",
        [export_name],
    )?;
    Ok(())
}

/// Why the files last added were refused, in order.
pub(crate) fn refused(conn: &Connection) -> Result<Vec<String>> {
    conn.prepare("SELECT line FROM takeout_refused ORDER BY id")?
        .query_map([], |row| row.get(0))?
        .collect()
}

pub(crate) fn add_refused(conn: &Connection, line: &str) -> Result<()> {
    conn.prepare_cached("INSERT INTO takeout_refused (line) VALUES (?1)")?
        .execute([line])?;
    Ok(())
}

pub(crate) fn clear_refused(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM takeout_refused", [])?;
    Ok(())
}

/// The read's totals; none until a read finished.
pub(crate) fn summary(conn: &Connection) -> Result<Option<TakeoutSummary>> {
    conn.query_row(
        "SELECT message_count, mailbox_bytes, contact_count, calendar_count,
                service_estimate_count, is_mail_missing, is_contacts_missing,
                is_calendars_missing
         FROM takeout_summary WHERE id = 1",
        [],
        |row| {
            let missing = [(5, MAIL), (6, CONTACTS), (7, CALENDARS)]
                .into_iter()
                .filter(|(at, _)| row.get::<_, bool>(*at).unwrap_or(false))
                .map(|(_, kind)| kind.to_owned())
                .collect();
            Ok(TakeoutSummary {
                messages: row.get::<_, i64>(0)? as u64,
                mailbox_bytes: row.get::<_, i64>(1)? as u64,
                contacts: row.get::<_, i64>(2)? as u64,
                calendars: row.get::<_, i64>(3)? as u64,
                service_estimate: row.get::<_, i64>(4)? as u64,
                missing,
            })
        },
    )
    .optional()
}

/// The one writer of the summary, for the archive read and Gmail's read.
pub(crate) fn save_summary(conn: &Connection, summary: &TakeoutSummary) -> Result<()> {
    let missing = |kind: &str| summary.missing.iter().any(|m| m == kind);
    conn.execute(
        "INSERT INTO takeout_summary
            (id, message_count, mailbox_bytes, contact_count, calendar_count,
             service_estimate_count, is_mail_missing, is_contacts_missing, is_calendars_missing)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT (id) DO UPDATE SET
            message_count = excluded.message_count, mailbox_bytes = excluded.mailbox_bytes,
            contact_count = excluded.contact_count, calendar_count = excluded.calendar_count,
            service_estimate_count = excluded.service_estimate_count,
            is_mail_missing = excluded.is_mail_missing,
            is_contacts_missing = excluded.is_contacts_missing,
            is_calendars_missing = excluded.is_calendars_missing",
        params![
            summary.messages as i64,
            summary.mailbox_bytes as i64,
            summary.contacts as i64,
            summary.calendars as i64,
            summary.service_estimate as i64,
            missing(MAIL),
            missing(CONTACTS),
            missing(CALENDARS),
        ],
    )?;
    Ok(())
}

/// Set the summary's contact and calendar counts, each missing when zero.
pub(crate) fn save_extra_counts(conn: &Connection, contacts: u64, calendars: u64) -> Result<()> {
    conn.execute(
        "UPDATE takeout_summary SET
            contact_count = ?1, calendar_count = ?2,
            is_contacts_missing = ?1 = 0, is_calendars_missing = ?2 = 0",
        params![contacts as i64, calendars as i64],
    )?;
    Ok(())
}

/// The messages read before a pause.
pub(crate) fn progress(conn: &Connection) -> Result<Option<u64>> {
    conn.query_row(
        "SELECT message_count FROM takeout_progress WHERE id = 1",
        [],
        |row| row.get::<_, i64>(0),
    )
    .optional()
    .map(|n| n.map(|n| n as u64))
}

pub(crate) fn save_progress(conn: &Connection, messages: u64) -> Result<()> {
    conn.execute(
        "INSERT INTO takeout_progress (id, message_count) VALUES (1, ?1)
         ON CONFLICT (id) DO UPDATE SET message_count = excluded.message_count",
        [messages as i64],
    )?;
    Ok(())
}

pub(crate) fn clear_progress(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM takeout_progress", [])?;
    Ok(())
}

/// Every sender domain read so far.
pub(crate) fn domains(conn: &Connection) -> Result<BTreeSet<String>> {
    conn.prepare("SELECT domain FROM takeout_domain")?
        .query_map([], |row| row.get(0))?
        .collect()
}

/// Replace the domains read, with one cached insert (PERF-047).
pub(crate) fn save_domains(conn: &Connection, domains: &BTreeSet<String>) -> Result<()> {
    conn.execute("DELETE FROM takeout_domain", [])?;
    let mut insert = conn.prepare_cached("INSERT INTO takeout_domain (domain) VALUES (?1)")?;
    for domain in domains {
        insert.execute([domain])?;
    }
    Ok(())
}

/// Messages per set of folders, each set keyed as `mbox::folder_key` makes it.
pub(crate) fn folder_sets(conn: &Connection) -> Result<BTreeMap<String, u64>> {
    let mut stmt = conn.prepare("SELECT folder_names, message_count FROM takeout_folder_set")?;
    let rows = stmt.query_map([], |row| {
        let names: String = row.get(0)?;
        let names: Vec<String> = serde_json::from_str(&names).map_err(|err| {
            freeorbit_plugin_api::rusqlite::Error::FromSqlConversionFailure(
                0,
                freeorbit_plugin_api::rusqlite::types::Type::Text,
                Box::new(err),
            )
        })?;
        Ok((
            crate::mail::mbox::folder_key(&names),
            row.get::<_, i64>(1)? as u64,
        ))
    })?;
    rows.collect()
}

/// The one writer of the folder sets, for the archive read and Gmail's read.
pub(crate) fn save_folder_sets(conn: &Connection, sets: &BTreeMap<String, u64>) -> Result<()> {
    conn.execute("DELETE FROM takeout_folder_set", [])?;
    let mut insert = conn.prepare_cached(
        "INSERT INTO takeout_folder_set (folder_names, message_count) VALUES (?1, ?2)",
    )?;
    for (key, messages) in sets {
        let names = serde_json::Value::from(crate::mail::mbox::folders_in_key(key)).to_string();
        insert.execute(params![names, *messages as i64])?;
    }
    Ok(())
}

/// Each calendar in the archive with its event count, by name (MOD-105).
pub(crate) fn calendars(conn: &Connection) -> Result<Vec<(String, u64)>> {
    conn.prepare("SELECT name, event_count FROM takeout_calendar ORDER BY name")?
        .query_map([], |row| Ok((row.get(0)?, row.get::<_, i64>(1)? as u64)))?
        .collect()
}

pub(crate) fn add_calendars(conn: &Connection, calendars: &[(String, u64)]) -> Result<()> {
    let mut insert = conn.prepare_cached(
        "INSERT INTO takeout_calendar (name, event_count) VALUES (?1, ?2)
         ON CONFLICT (name) DO UPDATE SET event_count = excluded.event_count",
    )?;
    for (name, events) in calendars {
        insert.execute(params![name, *events as i64])?;
    }
    Ok(())
}

/// Whether the archive held a filter file; false before any archive.
pub(crate) fn has_filter_file(conn: &Connection) -> Result<bool> {
    conn.query_row(
        "SELECT has_filter_file FROM takeout_filter_file WHERE id = 1",
        [],
        |row| row.get(0),
    )
    .optional()
    .map(|found| found.unwrap_or(false))
}

pub(crate) fn save_has_filter_file(conn: &Connection, present: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO takeout_filter_file (id, has_filter_file) VALUES (1, ?1)
         ON CONFLICT (id) DO UPDATE SET has_filter_file = excluded.has_filter_file",
        [present],
    )?;
    Ok(())
}

/// Every filter, in the file's order.
pub(crate) fn filters(conn: &Connection) -> Result<Vec<Filter>> {
    conn.prepare("SELECT criteria, action, is_forwarding FROM takeout_filter ORDER BY id")?
        .query_map([], |row| {
            Ok(Filter {
                criteria: row.get(0)?,
                action: row.get(1)?,
                forwards: row.get(2)?,
            })
        })?
        .collect()
}

/// Add filters after those kept; the database gives each its id (MOD-258).
pub(crate) fn add_filters(conn: &Connection, filters: &[Filter]) -> Result<()> {
    let mut insert = conn.prepare_cached(
        "INSERT INTO takeout_filter (criteria, action, is_forwarding) VALUES (?1, ?2, ?3)",
    )?;
    for filter in filters {
        insert.execute(params![filter.criteria, filter.action, filter.forwards])?;
    }
    Ok(())
}

/// The user's own Gmail address (GM-19).
pub(crate) fn owner(conn: &Connection) -> Result<Option<String>> {
    conn.query_row(
        "SELECT address FROM takeout_owner WHERE id = 1",
        [],
        |row| row.get(0),
    )
    .optional()
}

/// Replace the owner's address; none clears it.
pub(crate) fn save_owner(conn: &Connection, address: Option<&str>) -> Result<()> {
    conn.execute("DELETE FROM takeout_owner", [])?;
    if let Some(address) = address {
        conn.execute(
            "INSERT INTO takeout_owner (id, address) VALUES (1, ?1)",
            [address],
        )?;
    }
    Ok(())
}

/// Every contact card in the file's order, with its addresses in card order.
pub(crate) fn contacts(conn: &Connection) -> Result<Vec<Contact>> {
    let mut stmt = conn.prepare(
        "SELECT contact.id, contact.name, contact_email.email
         FROM contact LEFT JOIN contact_email ON contact_email.contact_id = contact.id
         ORDER BY contact.id, contact_email.id",
    )?;
    let mut rows = stmt.query([])?;
    let mut out: Vec<(i64, Contact)> = Vec::new();
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        if out.last().is_none_or(|(last, _)| *last != id) {
            out.push((
                id,
                Contact {
                    name: row.get(1)?,
                    emails: Vec::new(),
                },
            ));
        }
        if let (Some((_, card)), Some(email)) = (out.last_mut(), row.get::<_, Option<String>>(2)?) {
            card.emails.push(email);
        }
    }
    Ok(out.into_iter().map(|(_, card)| card).collect())
}

/// How many contact cards were read.
pub(crate) fn contacts_count(conn: &Connection) -> Result<u64> {
    conn.query_row("SELECT count(*) FROM contact", [], |row| {
        row.get::<_, i64>(0)
    })
    .map(|n| n as u64)
}

/// The addresses of each card that holds this one, ignoring case.
pub(crate) fn cards_with(conn: &Connection, email: &str) -> Result<Vec<Vec<String>>> {
    let mut stmt = conn.prepare_cached(
        "SELECT contact_id, email FROM contact_email
         WHERE contact_id IN (SELECT contact_id FROM contact_email WHERE email = ?1 COLLATE NOCASE)
         ORDER BY contact_id, id",
    )?;
    let mut rows = stmt.query([email])?;
    let mut out: Vec<(i64, Vec<String>)> = Vec::new();
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        if out.last().is_none_or(|(last, _)| *last != id) {
            out.push((id, Vec::new()));
        }
        if let Some((_, emails)) = out.last_mut() {
            emails.push(row.get(1)?);
        }
    }
    Ok(out.into_iter().map(|(_, emails)| emails).collect())
}

/// Add contact cards after those kept; the database gives each its id (MOD-258).
pub(crate) fn add_contacts(conn: &Connection, cards: &[Contact]) -> Result<()> {
    let mut card_insert = conn.prepare_cached("INSERT INTO contact (name) VALUES (?1)")?;
    let mut email_insert =
        conn.prepare_cached("INSERT INTO contact_email (contact_id, email) VALUES (?1, ?2)")?;
    for card in cards {
        card_insert.execute([&card.name])?;
        let id = conn.last_insert_rowid();
        for email in card.emails.iter().filter(|email| !email.is_empty()) {
            email_insert.execute(params![id, email])?;
        }
    }
    Ok(())
}

/// An archive beside Gmail over IMAP was read for its extras.
pub(crate) fn extra_archive_read(conn: &Connection) -> Result<bool> {
    conn.query_row("SELECT EXISTS (SELECT 1 FROM extra_archive)", [], |row| {
        row.get(0)
    })
}

pub(crate) fn save_extra_archive(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT INTO extra_archive (id) VALUES (1) ON CONFLICT (id) DO NOTHING",
        [],
    )?;
    Ok(())
}

/// Empty the contacts, filters, and calendars, before a first read adds them.
pub(crate) fn clear_extras_read(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM takeout_filter;
         DELETE FROM contact;
         DELETE FROM takeout_calendar;",
    )
}

/// Forget what an archive added beside Gmail over IMAP: its contacts,
/// calendars, and filters, with the summary's counts of them.
pub(crate) fn clear_extras(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM extra_archive;
         DELETE FROM contact;
         DELETE FROM takeout_calendar;
         DELETE FROM takeout_filter_file;
         DELETE FROM takeout_filter;
         UPDATE takeout_summary SET
            contact_count = 0, calendar_count = 0,
            is_contacts_missing = 1, is_calendars_missing = 1;",
    )
}

/// Forget everything read: each table of this part but the chosen files,
/// which go back to chosen.
pub(crate) fn clear_read(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM takeout_summary;
         DELETE FROM takeout_progress;
         DELETE FROM takeout_domain;
         DELETE FROM takeout_folder_set;
         DELETE FROM takeout_calendar;
         DELETE FROM takeout_filter_file;
         DELETE FROM takeout_filter;
         DELETE FROM takeout_owner;
         DELETE FROM contact;
         DELETE FROM extra_archive;
         DELETE FROM takeout_mail_export;
         DELETE FROM takeout_refused;
         UPDATE takeout_file SET state = 'chosen' WHERE state = 'read';",
    )
}
