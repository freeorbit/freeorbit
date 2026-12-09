//! The Requests part's SQL and row mapping (FREE-STORE, D-APP-087): the
//! tables `request`, `request_right`, `request_event`, and `company_detail`,
//! as docs/plugins/downlink/data-model.md#requests says. The pages see an
//! event's one `value`; here it is the column its kind keeps (D-DR-067).

use std::collections::HashMap;

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Row};
use freeorbit_plugin_api::PluginError;

use super::letter::Details;
use super::progress::{ticks, Event, EventKind};
use super::view::Offer;
use super::{Draft, SentBy};
use crate::dates::Date;
use crate::laws::RightId;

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
    /// The law's name, or None for by hand.
    pub(super) fn law(&self) -> Option<&str> {
        match self {
            WrittenUnder::Law(name) => Some(name),
            WrittenUnder::ByHand => None,
        }
    }
}

pub(super) const SELECT: &str = "SELECT id, company_id, \
     (SELECT group_concat(kind) FROM request_right WHERE request_id = request.id), \
     correction, law_code, letter, is_edited, sent_on, sent_by, received_on, check_on, sent_to, \
     id_reply_draft, complaint_draft, is_moved, moved_from_law FROM request";

/// One `request` row, in the column order of [`SELECT`].
pub(super) fn read(row: &Row<'_>) -> freeorbit_plugin_api::rusqlite::Result<Stored> {
    let rights: Option<String> = row.get(2)?;
    let sent_on: Option<String> = row.get(7)?;
    let sent_by: Option<String> = row.get(8)?;
    let received_on: Option<String> = row.get(9)?;
    let check_on: Option<String> = row.get(10)?;
    let moved_from_law: Option<String> = row.get(15)?;
    let mut rights: Vec<RightId> = rights
        .unwrap_or_default()
        .split(',')
        .filter_map(RightId::parse)
        .collect();
    rights.sort_by_key(|right| RightId::ALL.iter().position(|all| all == right));
    Ok(Stored {
        id: row.get(0)?,
        company_id: row.get(1)?,
        rights,
        correction: row.get(3)?,
        law_id: row.get(4)?,
        letter: row.get(5)?,
        edited: row.get(6)?,
        sent_on: sent_on.and_then(|text| text.parse().ok()),
        sent_by: sent_by.as_deref().and_then(SentBy::parse),
        received_on: received_on.and_then(|text| text.parse().ok()),
        check_on: check_on.and_then(|text| text.parse().ok()),
        sent_to: row.get(11)?,
        id_reply_draft: row.get(12)?,
        complaint_draft: row.get(13)?,
        moved_from: row
            .get::<_, bool>(14)?
            .then(|| moved_from_law.map_or(WrittenUnder::ByHand, WrittenUnder::Law)),
    })
}

/// The request with this id, or "That request is no longer here."
pub(super) fn stored(conn: &Connection, id: u32) -> Result<Stored, PluginError> {
    // SELECT is a constant above (FREE-SQL).
    conn.query_row(&format!("{SELECT} WHERE id = ?1"), [id], read)
        .optional()?
        .ok_or_else(|| PluginError::Other("That request is no longer here.".into()))
}

/// Every request not sent yet (DR-02).
pub(super) fn unsent(conn: &Connection) -> Result<Vec<Stored>, PluginError> {
    // SELECT is a constant above (FREE-SQL).
    let mut statement = conn.prepare(&format!("{SELECT} WHERE sent_on IS NULL"))?;
    let rows = statement.query_map([], read)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Every request, in the order made (MOD-066, MOD-257).
pub(super) fn all_requests(conn: &Connection) -> Result<Vec<Stored>, PluginError> {
    // SELECT is a constant above (FREE-SQL).
    let mut statement = conn.prepare(&format!("{SELECT} ORDER BY id"))?;
    let rows = statement.query_map([], read)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The ids of a company's requests other than `except`.
pub(super) fn others_of(
    conn: &Connection,
    company_id: u32,
    except: u32,
) -> Result<Vec<u32>, PluginError> {
    let mut statement =
        conn.prepare("SELECT id FROM request WHERE company_id = ?1 AND id != ?2")?;
    let rows = statement.query_map(params![company_id, except], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The company a request is to, if the request is still here.
pub(crate) fn company_of(conn: &Connection, id: u32) -> Result<Option<u32>, PluginError> {
    Ok(conn
        .query_row(
            "SELECT company_id FROM request WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .optional()?)
}

/// Whether a request is still here, with its company on the list (ERR-017).
pub(super) fn exists(conn: &Connection, id: u32) -> Result<bool, PluginError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM request JOIN company ON company.id = request.company_id
                        WHERE request.id = ?1)",
        [id],
        |row| row.get(0),
    )?)
}

/// Start a request under where the user lives; its new id.
pub(super) fn insert(
    conn: &Connection,
    company_id: u32,
    law_id: Option<&str>,
    country: &str,
    state: Option<&str>,
    created: Date,
) -> Result<u32, PluginError> {
    conn.execute(
        "INSERT INTO request (company_id, law_code, country_code, state_code, created_on)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![company_id, law_id, country, state, created.to_string()],
    )?;
    u32::try_from(conn.last_insert_rowid())
        .map_err(|_| PluginError::Other("There are too many requests to add more.".into()))
}

/// What a request asks for, and the correction it names (DR-06).
pub(super) fn set_rights(
    conn: &Connection,
    id: u32,
    rights: &[RightId],
    correction: &str,
) -> Result<(), PluginError> {
    conn.execute("DELETE FROM request_right WHERE request_id = ?1", [id])?;
    let mut statement =
        conn.prepare("INSERT INTO request_right (request_id, kind) VALUES (?1, ?2)")?;
    for right in RightId::ALL
        .into_iter()
        .filter(|right| rights.contains(right))
    {
        statement.execute(params![id, right.as_str()])?;
    }
    conn.execute(
        "UPDATE request SET correction = ?2 WHERE id = ?1",
        params![id, correction],
    )?;
    Ok(())
}

/// Keep the user's words, or None for the template. Either answers the note
/// to check the letter after a move (DR-02, DR-07).
pub(super) fn set_letter(
    conn: &Connection,
    id: u32,
    text: Option<&str>,
) -> Result<(), PluginError> {
    conn.execute(
        "UPDATE request SET letter = ?2, is_edited = ?3, is_moved = 0, moved_from_law = NULL
         WHERE id = ?1",
        params![id, text, text.is_some()],
    )?;
    Ok(())
}

/// Keep the letter as it was saved for post, so marking it sent later stores
/// the same text and it is never drafted again (DR-07, D-DR-085). An edit
/// stays an edit.
pub(super) fn keep_saved_letter(conn: &Connection, id: u32, text: &str) -> Result<(), PluginError> {
    conn.execute(
        "UPDATE request SET letter = ?2 WHERE id = ?1 AND sent_on IS NULL",
        params![id, text],
    )?;
    Ok(())
}

/// Mark a request sent, keeping the letter and the address it went to. False
/// when it was already sent, so a second Mark sent changes nothing (ERR-009).
pub(super) fn mark_sent(
    conn: &Connection,
    id: u32,
    letter: &str,
    sent: Date,
    by: SentBy,
    sent_to: Option<&str>,
) -> Result<bool, PluginError> {
    let changed = conn.execute(
        "UPDATE request SET letter = ?2, sent_on = ?3, sent_by = ?4, sent_to = ?5
         WHERE id = ?1 AND sent_on IS NULL",
        params![id, letter, sent.to_string(), by.as_str(), sent_to],
    )?;
    Ok(changed > 0)
}

/// Keep the user's edit of the ID reply or the complaint, or None to drop it (DR-11, DR-13).
pub(super) fn set_draft(
    conn: &Connection,
    id: u32,
    which: Draft,
    text: Option<&str>,
) -> Result<(), PluginError> {
    let sql = match which {
        Draft::IdReply => "UPDATE request SET id_reply_draft = ?2 WHERE id = ?1",
        Draft::Complaint => "UPDATE request SET complaint_draft = ?2 WHERE id = ?1",
    };
    conn.execute(sql, params![id, text])?;
    Ok(())
}

/// When to check again after a closed erasure, or None (DR-15).
pub(super) fn set_check_day(
    conn: &Connection,
    id: u32,
    check_on: Option<Date>,
) -> Result<(), PluginError> {
    conn.execute(
        "UPDATE request SET check_on = ?2 WHERE id = ?1",
        params![id, check_on.map(|day| day.to_string())],
    )?;
    Ok(())
}

/// The day the letter went and the day the company got it (DR-08, DR-09).
pub(super) fn set_dates(
    conn: &Connection,
    id: u32,
    sent: Date,
    received: Option<Date>,
) -> Result<(), PluginError> {
    conn.execute(
        "UPDATE request SET sent_on = ?2, received_on = ?3 WHERE id = ?1",
        params![id, sent.to_string(), received.map(|day| day.to_string())],
    )?;
    Ok(())
}

/// An unsent request under where the user lives now, remembering what an
/// edited letter was written under (DR-02).
pub(super) fn move_unsent(
    conn: &Connection,
    id: u32,
    law_id: Option<&str>,
    country: &str,
    state: Option<&str>,
    moved_from: Option<&WrittenUnder>,
) -> Result<(), PluginError> {
    // Called once per unsent request in one move, so the statement is cached (PERF-051).
    conn.prepare_cached(
        // A letter saved for post but not edited is drafted again under the new law.
        "UPDATE request SET law_code = ?2, country_code = ?3, state_code = ?4, is_moved = ?5,
             moved_from_law = ?6, letter = CASE WHEN is_edited THEN letter END
         WHERE id = ?1 AND sent_on IS NULL",
    )?
    .execute(params![
        id,
        law_id,
        country,
        state,
        moved_from.is_some(),
        moved_from.and_then(WrittenUnder::law)
    ])?;
    Ok(())
}

/// How many requests a removal takes, how many were sent, and the earliest
/// check among them (DR-17): one request, or every request to a company.
pub(crate) fn removal_counts(
    conn: &Connection,
    request: Option<u32>,
    company: u32,
) -> Result<(u32, u32, Option<String>), PluginError> {
    let read = |row: &Row<'_>| Ok((row.get(0)?, row.get(1)?, row.get(2)?));
    Ok(match request {
        Some(id) => conn.query_row(
            "SELECT COUNT(*), COUNT(sent_on), MIN(check_on) FROM request WHERE id = ?1",
            [id],
            read,
        )?,
        None => conn.query_row(
            "SELECT COUNT(*), COUNT(sent_on), MIN(check_on) FROM request WHERE company_id = ?1",
            [company],
            read,
        )?,
    })
}

/// Remove a request; its rights and events go by cascade (DR-17).
pub(crate) fn delete(conn: &Connection, id: u32) -> Result<(), PluginError> {
    conn.execute("DELETE FROM request WHERE id = ?1", [id])?;
    Ok(())
}

/// The details kept for a company, and its reference. Empty where none are kept.
pub(super) fn details_for(conn: &Connection, company_id: u32) -> Result<Details, PluginError> {
    let found: Option<(Option<String>, Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT company_detail.holder_name, company_detail.account, company.reference
             FROM company LEFT JOIN company_detail ON company_detail.company_id = company.id
             WHERE company.id = ?1",
            [company_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let (name, account, reference) = found.unwrap_or_default();
    Ok(Details {
        name: name.unwrap_or_default(),
        account: account.unwrap_or_default(),
        reference: reference.unwrap_or_default(),
    })
}

/// Keep the name and account a company knows the user by (DR-07).
pub(super) fn save_details(
    conn: &Connection,
    company_id: u32,
    name: &str,
    account: &str,
) -> Result<(), PluginError> {
    conn.execute(
        "INSERT INTO company_detail (company_id, holder_name, account) VALUES (?1, ?2, ?3)
         ON CONFLICT(company_id) DO UPDATE SET holder_name = excluded.holder_name,
             account = excluded.account",
        params![company_id, name, account],
    )?;
    Ok(())
}

/// The name and address most recently used with another company, if any were
/// filled in, to offer on a letter that has none yet (DR-07).
pub(super) fn offer_for(conn: &Connection, company_id: u32) -> Result<Option<Offer>, PluginError> {
    Ok(conn
        .query_row(
            "SELECT company.name, company_detail.holder_name, company_detail.account
             FROM company_detail JOIN company ON company.id = company_detail.company_id
             WHERE company_detail.company_id != ?1
               AND (company_detail.holder_name != '' OR company_detail.account != '')
             ORDER BY company_detail.updated_at DESC, company_detail.company_id DESC LIMIT 1",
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
        "SELECT company.id, company_detail.holder_name, company_detail.account, company.reference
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

/// An event's columns as the pages see them: request, id, kind, day, note,
/// its one value, and its letter. The checks let only the column its kind
/// keeps be set, so `coalesce` reads that one; an undo's letter is the kind
/// of the event it took back (DR-10).
const EVENTS: &str = "SELECT event.request_id, event.id, event.kind, event.happened_on, event.note, \
     coalesce(event.reference, event.extended_to_on, \
         (SELECT group_concat(value) FROM json_each(event.answered_ticks)), \
         event.refusal_reason, event.outcome, CAST(event.undone_event_id AS TEXT)), \
     coalesce(undone.kind, event.letter) \
     FROM request_event AS event LEFT JOIN request_event AS undone ON undone.id = event.undone_event_id";

/// What happened to every request, in one query, each in the order entered (MOD-066).
pub(super) fn all_events(conn: &Connection) -> Result<HashMap<u32, Vec<Event>>, PluginError> {
    // EVENTS is a constant above (FREE-SQL).
    let mut statement = conn.prepare(&format!("{EVENTS} ORDER BY event.id"))?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, u32>(0)?, event_row(row)?)))?;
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

/// One event, from the columns of [`EVENTS`]. A kind or a day this build
/// cannot read is skipped.
fn event_row(row: &Row<'_>) -> freeorbit_plugin_api::rusqlite::Result<Option<Event>> {
    let kind: String = row.get(2)?;
    let on: String = row.get(3)?;
    Ok(match (EventKind::parse(&kind), on.parse()) {
        (Some(kind), Ok(on)) => Some(Event {
            id: row.get(1)?,
            kind,
            on,
            note: row.get(4)?,
            value: row.get(5)?,
            letter: row.get(6)?,
        }),
        _ => None,
    })
}

/// What happened to a request, in the order it was entered.
pub(super) fn events_for(conn: &Connection, request: u32) -> Result<Vec<Event>, PluginError> {
    // EVENTS is a constant above (FREE-SQL).
    let mut statement = conn.prepare(&format!(
        "{EVENTS} WHERE event.request_id = ?1 ORDER BY event.id"
    ))?;
    let rows = statement.query_map([request], event_row)?;
    let mut events = Vec::new();
    for event in rows {
        events.extend(event?);
    }
    Ok(without_undone(events))
}

/// The day of a request's first event, if it has one.
pub(super) fn first_event_day(
    conn: &Connection,
    request: u32,
) -> Result<Option<String>, PluginError> {
    Ok(conn.query_row(
        "SELECT MIN(happened_on) FROM request_event WHERE request_id = ?1",
        [request],
        |row| row.get(0),
    )?)
}

/// How many events a request has, undone ones too: a mark compares it
/// before and in its write, so two quick marks cannot both pass (ERR-082).
pub(super) fn event_count(conn: &Connection, request: u32) -> Result<u32, PluginError> {
    Ok(conn.query_row(
        "SELECT count(*) FROM request_event WHERE request_id = ?1",
        [request],
        |row| row.get(0),
    )?)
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

/// Record one event on a request. `value` goes in the column its kind
/// keeps, and `letter` is the letter as sent, for a reminder or a complaint
/// (DR-13); an undo names the event it takes back in `value` (D-DR-067).
pub(super) fn insert_event(
    conn: &Connection,
    request: u32,
    kind: EventKind,
    on: Date,
    note: &str,
    value: Option<&str>,
    letter: Option<&str>,
) -> Result<(), PluginError> {
    let only = |kinds: &[EventKind]| value.filter(|_| kinds.contains(&kind));
    let answered = (kind == EventKind::Answered).then(|| {
        let list: Vec<String> = ticks(value).iter().map(u32::to_string).collect();
        format!("[{}]", list.join(","))
    });
    let undone: Option<u32> = only(&[EventKind::Undone]).and_then(|id| id.parse().ok());
    let letter =
        letter.filter(|_| matches!(kind, EventKind::ReminderSent | EventKind::ComplaintSent));
    conn.execute(
        "INSERT INTO request_event (request_id, kind, happened_on, note, reference, extended_to_on,
             answered_ticks, refusal_reason, outcome, undone_event_id, letter)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            request,
            kind.as_str(),
            on.to_string(),
            note.trim(),
            only(&[EventKind::Acknowledged, EventKind::ComplaintSent]),
            only(&[EventKind::Extended]),
            answered,
            only(&[EventKind::Refused]),
            only(&[EventKind::Closed]),
            undone,
            letter
        ],
    )?;
    Ok(())
}
