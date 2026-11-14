//! How a request is stored: its row in the plugin's database, and the
//! details kept per company (DR-06 to DR-08).

use std::collections::HashMap;

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Row};
use freeorbit_plugin_api::PluginError;

use super::letter::Details;
use super::progress::{Event, EventKind};
use super::view::Offer;
use super::SentBy;
use crate::dates::Date;
use crate::laws::{shipped, Law, RightId};

pub(super) struct Stored {
    pub(super) id: u32,
    pub(super) company_id: u32,
    pub(super) rights: Vec<RightId>,
    pub(super) correction: String,
    pub(super) law_id: Option<String>,
    pub(super) letter: Option<String>,
    pub(super) edited: bool,
    pub(super) sent_on: Option<Date>,
    pub(super) sent_by: Option<SentBy>,
    /// The day the company got it, when the user gave one (DR-09).
    pub(super) received_on: Option<Date>,
    /// When to check again after an erasure was closed as done (DR-15).
    pub(super) check_on: Option<Date>,
    /// The address it went to, kept at Mark sent, so editing the company's
    /// contact later leaves it as it was (DR-04).
    pub(super) sent_to: Option<String>,
    /// The ID reply and the complaint as the user edited them before sending,
    /// kept so leaving the page does not lose them (DR-11, DR-13).
    pub(super) id_reply_draft: Option<String>,
    pub(super) complaint_draft: Option<String>,
    /// Set when where the user lives changed under an edited, unsent letter:
    /// what it was written under. The letter step shows a note to check it (DR-02).
    pub(super) moved_from: Option<WrittenUnder>,
}

/// What an edited letter was written under before a move (DR-02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum WrittenUnder {
    /// A law, by its name, such as "UK GDPR".
    Law(String),
    /// No law: the request was kept by hand.
    ByHand,
}

impl WrittenUnder {
    /// As the `moved_from` column holds it: the law's name, or empty for by hand.
    pub(super) fn as_stored(&self) -> &str {
        match self {
            WrittenUnder::Law(name) => name,
            WrittenUnder::ByHand => "",
        }
    }

    fn from_stored(text: String) -> Self {
        if text.is_empty() {
            WrittenUnder::ByHand
        } else {
            WrittenUnder::Law(text)
        }
    }

    /// The law's name, or None for by hand.
    pub(super) fn law(&self) -> Option<&str> {
        match self {
            WrittenUnder::Law(name) => Some(name),
            WrittenUnder::ByHand => None,
        }
    }
}

/// The rights as stored: their ids, comma-separated, always in `RightId::ALL` order.
pub(super) fn rights_text(rights: &[RightId]) -> String {
    RightId::ALL
        .into_iter()
        .filter(|right| rights.contains(right))
        .map(RightId::as_str)
        .collect::<Vec<_>>()
        .join(",")
}

pub(super) fn parse_rights(text: &str) -> Vec<RightId> {
    text.split(',').filter_map(RightId::parse).collect()
}

pub(super) const SELECT: &str = "SELECT id, company_id, rights, correction, law_id, letter, edited, sent_on, sent_by, received_on, check_on, sent_to, id_reply_draft, complaint_draft, moved_from FROM request";

/// One `request` row, in the column order of [`SELECT`].
pub(super) fn read(
    row: &freeorbit_plugin_api::rusqlite::Row<'_>,
) -> freeorbit_plugin_api::rusqlite::Result<Stored> {
    let rights: String = row.get(2)?;
    let sent_on: Option<String> = row.get(7)?;
    let sent_by: Option<String> = row.get(8)?;
    let received_on: Option<String> = row.get(9)?;
    let check_on: Option<String> = row.get(10)?;
    Ok(Stored {
        id: row.get(0)?,
        company_id: row.get(1)?,
        rights: parse_rights(&rights),
        correction: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
        law_id: row.get(4)?,
        letter: row.get(5)?,
        edited: row.get::<_, i64>(6)? != 0,
        sent_on: sent_on.and_then(|text| text.parse().ok()),
        sent_by: sent_by.as_deref().and_then(SentBy::parse),
        received_on: received_on.and_then(|text| text.parse().ok()),
        check_on: check_on.and_then(|text| text.parse().ok()),
        sent_to: row.get(11)?,
        id_reply_draft: row.get(12)?,
        complaint_draft: row.get(13)?,
        moved_from: row
            .get::<_, Option<String>>(14)?
            .map(WrittenUnder::from_stored),
    })
}

/// The request with this id, or "That request is no longer here."
pub(super) fn stored(conn: &Connection, id: u32) -> Result<Stored, PluginError> {
    conn.query_row(&format!("{SELECT} WHERE id = ?1"), [id], read)
        .optional()?
        .ok_or_else(|| PluginError::Other("That request is no longer here.".into()))
}

/// The details kept for a company, and its reference. Empty where none are kept.
pub(super) fn details_for(conn: &Connection, company_id: u32) -> Result<Details, PluginError> {
    let found: Option<(String, String)> = conn
        .query_row(
            "SELECT name, account FROM company_detail WHERE company_id = ?1",
            [company_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let reference: Option<String> = conn
        .query_row(
            "SELECT reference FROM company WHERE id = ?1",
            [company_id],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    let (name, account) = found.unwrap_or_default();
    Ok(Details {
        name,
        account,
        reference: reference.unwrap_or_default(),
    })
}

/// The name and address most recently used with another company, if any were
/// filled in, to offer on a letter that has none yet (DR-07).
pub(super) fn offer_for(conn: &Connection, company_id: u32) -> Result<Option<Offer>, PluginError> {
    Ok(conn
        .query_row(
            "SELECT company.name, company_detail.name, company_detail.account
             FROM company_detail JOIN company ON company.id = company_detail.company_id
             WHERE company_detail.company_id != ?1
               AND (company_detail.name != '' OR company_detail.account != '')
             ORDER BY company_detail.updated DESC, company_detail.company_id DESC LIMIT 1",
            [company_id],
            |row| {
                Ok(Offer {
                    company: row.get(0)?,
                    name: row.get(1)?,
                    account: row.get(2)?,
                })
            },
        )
        .optional()?)
}

/// The details kept for every company, in one query, for the Requests list (MOD-066).
pub(super) fn all_details(conn: &Connection) -> Result<HashMap<u32, Details>, PluginError> {
    let mut statement = conn.prepare(
        "SELECT company.id, company_detail.name, company_detail.account, company.reference
         FROM company LEFT JOIN company_detail ON company_detail.company_id = company.id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, u32>(0)?,
            Details {
                name: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                account: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                reference: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
            },
        ))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// What happened to every request, in one query, each in the order entered (MOD-066).
pub(super) fn all_events(conn: &Connection) -> Result<HashMap<u32, Vec<Event>>, PluginError> {
    let mut statement = conn.prepare(
        "SELECT request_id, id, kind, on_date, note, value, letter FROM request_event ORDER BY id",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, u32>(0)?, event_row(row, 1)?)))?;
    let mut all: HashMap<u32, Vec<Event>> = HashMap::new();
    for row in rows {
        let (request, event) = row?;
        if let Some(event) = event {
            all.entry(request).or_default().push(event);
        }
    }
    Ok(all
        .into_iter()
        .map(|(request, events)| (request, without_undone(events)))
        .collect())
}

/// One `request_event` row from column `at` on: id, kind, day, note, value, letter.
/// A kind or a day this build cannot read is skipped.
fn event_row(row: &Row<'_>, at: usize) -> freeorbit_plugin_api::rusqlite::Result<Option<Event>> {
    let kind: String = row.get(at + 1)?;
    let on: String = row.get(at + 2)?;
    Ok(match (EventKind::parse(&kind), on.parse()) {
        (Some(kind), Ok(on)) => Some(Event {
            id: row.get(at)?,
            kind,
            on,
            note: row.get(at + 3)?,
            value: row.get(at + 4)?,
            letter: row.get(at + 5)?,
        }),
        _ => None,
    })
}

pub(super) fn law_of(law_id: Option<&str>) -> Option<&'static Law> {
    law_id.and_then(|id| shipped().law(id))
}

/// What happened to a request, in the order it was entered.
pub(super) fn events_for(conn: &Connection, request: u32) -> Result<Vec<Event>, PluginError> {
    let mut statement = conn.prepare(
        "SELECT id, kind, on_date, note, value, letter FROM request_event WHERE request_id = ?1 ORDER BY id",
    )?;
    let rows = statement.query_map([request], |row| event_row(row, 0))?;
    let mut events = Vec::new();
    for event in rows {
        events.extend(event?);
    }
    Ok(without_undone(events))
}

/// The events with each undone one left out. The Undone events stay, so the
/// history shows the undo (DR-10).
fn without_undone(events: Vec<Event>) -> Vec<Event> {
    let undone: std::collections::HashSet<u32> = events
        .iter()
        .filter(|event| event.kind == EventKind::Undone)
        .filter_map(|event| event.value.as_deref()?.parse().ok())
        .collect();
    events
        .into_iter()
        .filter(|event| !undone.contains(&event.id))
        .collect()
}

/// Record one event on a request. `letter` is the letter as sent, for a
/// reminder or a complaint (DR-13).
pub(super) fn insert_event(
    conn: &Connection,
    request: u32,
    kind: EventKind,
    on: Date,
    note: &str,
    value: Option<&str>,
    letter: Option<&str>,
) -> Result<(), PluginError> {
    conn.execute(
        "INSERT INTO request_event (request_id, kind, on_date, note, value, letter) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![request, kind.as_str(), on.to_string(), note.trim(), value, letter],
    )?;
    Ok(())
}
