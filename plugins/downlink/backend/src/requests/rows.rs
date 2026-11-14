//! The Requests list: a row per request, and per company with none yet
//! (DR-01, DR-06, DR-08).

use std::collections::HashMap;

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use super::follow::{closed_of, offers, CloseOutcome, Offers};
use super::letter::{details_blanks, Details};
use super::progress::{ordered, Event, EventKind, Status};
use super::store::{all_details, all_events, law_of, read, Stored, SELECT};
use super::view::{choices, progress_of};
use crate::companies::mine::{my_companies, MyCompany};
use crate::dates::Date;
use crate::laws::{Law, RightId};

/// One row of the Requests list: a request, or a company with none yet.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestRow {
    pub company: MyCompany,
    /// None for a company not asked yet.
    pub request: Option<u32>,
    pub rights: Vec<RightId>,
    /// What was asked, in the law's words, such as "A copy of my data".
    pub asked: Vec<String>,
    /// Kept by hand, with no law and no due date.
    pub by_hand: bool,
    pub sent_on: Option<Date>,
    pub due: Option<Date>,
    pub status: Status,
    /// Days past the due date with no answer, worked out from today (DR-01).
    pub late_days: Option<i32>,
    /// The letter has no blank the user was asked to fill.
    pub letter_ready: bool,
    /// When the reminder went, if one did (DR-12).
    pub reminded_on: Option<Date>,
    /// A reminder is offered now, as on the request's Follow up stage (MOD-069).
    pub can_remind: bool,
    /// A complaint is offered now, as on the request's Follow up stage (MOD-069).
    pub can_complain: bool,
    /// From this day the complaint is suggested, two weeks after the reminder.
    pub complain_from: Option<Date>,
    /// The check after a closed erasure, when one is set (DR-15).
    pub check_on: Option<Date>,
    /// When the complaint went, if one did (DR-13).
    pub complained_on: Option<Date>,
    /// How it ended, when it is closed (DR-14).
    pub closed: Option<CloseOutcome>,
}

/// Whether a letter has nothing left for the user to fill in: a name and an
/// address, under a law or by hand, since both start from a template (DR-07).
fn letter_ready(row: &Stored, details: &Details) -> bool {
    !row.rights.is_empty() && details_blanks(details).is_empty()
}

/// What Follow up offers a row, as `follow_view` works it out for the request.
/// Only a request sent under a law has a follow-up (DR-12, DR-13).
fn row_offers(
    law: Option<&Law>,
    row: &Stored,
    state: Status,
    late: bool,
    events: &[Event],
) -> Offers {
    match (law, row.sent_on, row.sent_by) {
        (Some(_), Some(_), Some(_)) => offers(state, late, events),
        _ => Offers::default(),
    }
}

/// Every request, and every company with none yet, as of `today` (DR-01, DR-06, DR-08).
pub fn requests(ctx: &PluginContext, today: Date) -> Result<Vec<RequestRow>, PluginError> {
    let companies = my_companies(ctx)?;
    // Three queries in all, then each company's requests by its id (MOD-066).
    let (stored, details, mut events) = ctx.with_db(|conn| {
        let mut statement = conn.prepare(&format!("{SELECT} ORDER BY id"))?;
        let rows: Vec<Stored> = statement.query_map([], read)?.collect::<Result<_, _>>()?;
        Ok((rows, all_details(conn)?, all_events(conn)?))
    })?;
    let mut by_company: HashMap<u32, Vec<Stored>> = HashMap::new();
    for row in stored {
        by_company.entry(row.company_id).or_default().push(row);
    }
    let none = Details::default();
    let mut rows = Vec::new();
    for company in &companies {
        let mine = by_company.remove(&company.id).unwrap_or_default();
        let details = details.get(&company.id).unwrap_or(&none);
        if mine.is_empty() {
            rows.push(RequestRow {
                company: company.clone(),
                request: None,
                rights: Vec::new(),
                asked: Vec::new(),
                by_hand: false,
                sent_on: None,
                due: None,
                status: Status::NotSent,
                late_days: None,
                letter_ready: false,
                reminded_on: None,
                can_remind: false,
                can_complain: false,
                complain_from: None,
                check_on: None,
                complained_on: None,
                closed: None,
            });
        }
        for row in mine {
            let events = events.remove(&row.id).unwrap_or_default();
            let row = &row;
            let law = law_of(row.law_id.as_deref());
            let (state, line, late) = progress_of(law, row, &events, today);
            let offered = row_offers(law, row, state, late.is_some(), &events);
            rows.push(RequestRow {
                company: company.clone(),
                request: Some(row.id),
                rights: row.rights.clone(),
                asked: choices(law)
                    .into_iter()
                    .filter(|choice| row.rights.contains(&choice.id))
                    .map(|choice| choice.label)
                    .collect(),
                by_hand: law.is_none(),
                sent_on: row.sent_on,
                due: line.and_then(|line| line.due),
                status: state,
                late_days: late,
                letter_ready: letter_ready(row, details),
                reminded_on: ordered(&events)
                    .into_iter()
                    .rfind(|event| event.kind == EventKind::ReminderSent)
                    .map(|event| event.on),
                can_remind: offered.can_remind,
                can_complain: offered.can_complain,
                complain_from: offered.complain_from,
                check_on: row.check_on,
                complained_on: ordered(&events)
                    .into_iter()
                    .rfind(|event| event.kind == EventKind::ComplaintSent)
                    .map(|event| event.on),
                closed: closed_of(&events).map(|closed| closed.outcome),
            });
        }
    }
    Ok(rows)
}
