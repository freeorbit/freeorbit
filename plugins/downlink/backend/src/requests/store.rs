//! How a request is stored: its row in the plugin's database, and the
//! details kept per company (DR-06 to DR-08).

use freeorbit_plugin_api::rusqlite::{Connection, OptionalExtension};
use freeorbit_plugin_api::PluginError;

use super::letter::Details;
use super::progress::{Event, EventKind};
use super::view::Offer;
use super::SentBy;
use crate::companies::mine::MyCompany;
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
}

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

pub(super) const SELECT: &str = "SELECT id, company_id, rights, correction, law_id, letter, edited, sent_on, sent_by, received_on FROM request";

pub(super) fn read(
    row: &freeorbit_plugin_api::rusqlite::Row<'_>,
) -> freeorbit_plugin_api::rusqlite::Result<Stored> {
    let rights: String = row.get(2)?;
    let sent_on: Option<String> = row.get(7)?;
    let sent_by: Option<String> = row.get(8)?;
    let received_on: Option<String> = row.get(9)?;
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
    })
}

pub(super) fn stored(conn: &Connection, id: u32) -> Result<Stored, PluginError> {
    conn.query_row(&format!("{SELECT} WHERE id = ?1"), [id], read)
        .optional()?
        .ok_or_else(|| PluginError::Other("That request is no longer here.".into()))
}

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

pub(super) fn company_of(companies: &[MyCompany], id: u32) -> Result<MyCompany, PluginError> {
    companies
        .iter()
        .find(|company| company.id == id)
        .cloned()
        .ok_or_else(|| PluginError::Other("That company is no longer on your list.".into()))
}

pub(super) fn law_of(law_id: Option<&str>) -> Option<&'static Law> {
    law_id.and_then(|id| shipped().law(id))
}

/// What happened to a request, in the order it was entered.
pub(super) fn events_for(conn: &Connection, request: u32) -> Result<Vec<Event>, PluginError> {
    let mut statement = conn.prepare(
        "SELECT id, kind, on_date, note, value FROM request_event WHERE request_id = ?1 ORDER BY id",
    )?;
    let rows = statement.query_map([request], |row| {
        let kind: String = row.get(1)?;
        let on: String = row.get(2)?;
        Ok((
            row.get::<_, u32>(0)?,
            kind,
            on,
            row.get::<_, String>(3)?,
            row.get::<_, Option<String>>(4)?,
        ))
    })?;
    let mut events = Vec::new();
    for row in rows {
        let (id, kind, on, note, value) = row?;
        if let (Some(kind), Ok(on)) = (EventKind::parse(&kind), on.parse()) {
            events.push(Event {
                id,
                kind,
                on,
                note,
                value,
            });
        }
    }
    Ok(events)
}
