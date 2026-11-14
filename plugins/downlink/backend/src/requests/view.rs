//! What the Requests page shows: the list, and one request with its letter
//! as the user sees it now (DR-06 to DR-08).

use std::collections::HashMap;

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use super::follow::{closed_of, follow_view, offers, CloseOutcome, FollowView, Offers};
use super::follow_letters::Source;
use super::letter::{
    blanks_in, check, compose, details_blanks, long_date, name_or_blank, Details, LetterCheck,
    BLANK_WORDS,
};
use super::progress::{
    answered_in_full, came, days_late, deadline, ordered, owes_answer, received, status, Deadline,
    Event, EventKind, Status,
};
use super::store::{
    all_details, all_events, details_for, events_for, law_of, offer_for, read, stored, Stored,
    SELECT,
};
use super::SentBy;
use crate::companies::mine::{my_companies, my_company, Contact, MyCompany};
use crate::dates::{due_date, Date};
use crate::laws::{shipped, Law, RightId};

/// When a sent letter is due, and whether the day the company got it is a guess.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Due {
    pub received: Date,
    /// For post, the day it arrived is a guess from the law's days for post.
    pub received_is_guess: bool,
    pub due: Date,
}

/// The day the company got a letter, and the day an answer is due.
pub fn due_for(law: &Law, sent: Date, by: SentBy) -> Due {
    let (day, guess) = received(law, sent, by, None);
    Due {
        received: day,
        received_is_guess: guess,
        due: due_date(day, law.rule.months),
    }
}

/// Whether a letter has nothing left for the user to fill in: under a law, a
/// name and an address; kept by hand, words of their own (DR-07).
fn letter_ready(law: Option<&Law>, row: &Stored, details: &Details) -> bool {
    if row.rights.is_empty() {
        return false;
    }
    match law {
        Some(_) => details_blanks(details).is_empty(),
        None => row
            .letter
            .as_deref()
            .is_some_and(|text| !text.trim().is_empty()),
    }
}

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

/// A request, open on the Requests page.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestView {
    pub id: u32,
    pub company: MyCompany,
    /// The law's name, or None for a request kept by hand.
    pub law: Option<String>,
    pub rights: Vec<RightId>,
    /// What can be asked, with a line on what each gets and does not (DR-06).
    /// A request by hand takes the wording of the first law, with no article.
    pub choices: Vec<RightChoice>,
    pub correction: String,
    pub details: Details,
    /// The name and address used with another company, offered, not filled (DR-07).
    pub offer: Option<Offer>,
    /// The letter as the user sees it: the template filled in, or their own words.
    pub letter: String,
    /// The template filled in, for "Use the template". Empty for a request by hand.
    pub template: String,
    pub edited: bool,
    /// What the letter in use no longer names of the template's required lines (DR-20).
    pub check: LetterCheck,
    /// Blanks the user was asked to fill and has not.
    pub blanks: Vec<String>,
    pub sent_on: Option<Date>,
    pub sent_by: Option<SentBy>,
    /// The ways the company takes requests, in the order the page offers them (DR-08).
    pub ways: Vec<SentBy>,
    /// The day the company got it, when the user gave one (DR-09).
    pub received_on: Option<Date>,
    pub status: Status,
    /// For a request sent under a law: when it is due, and whether the clock runs.
    pub deadline: Option<Deadline>,
    /// The deadline rule in words, from the law file (DR-09).
    pub rule_words: Option<String>,
    pub late_days: Option<i32>,
    /// What happened, in the order it was entered. The page shows it in date order.
    pub events: Vec<Event>,
    /// What a full answer contains, for the rights asked, in order. Ticks are their numbers (DR-10).
    pub answer_items: Vec<String>,
    /// The reply for when a company asks for more proof than it needs (DR-11):
    /// the user's kept edit, or the template filled in.
    pub id_reply: String,
    /// The ID reply holds the user's edit, kept before sending.
    pub id_reply_edited: bool,
    /// Every blank a template can leave, as words, so the page can name one
    /// left in a text before it is copied, saved, or marked sent (DR-07, DR-12, DR-13).
    pub blank_words: Vec<String>,
    /// The company has not answered at all yet, so the due box counts the days.
    pub owes_answer: bool,
    /// The latest answer by date, when one came (DR-10).
    pub last_answer: Option<LastAnswer>,
    /// Every answer, full or in part, as the status reads it, for the timeline (UI-009).
    pub answers: Vec<AnswerCount>,
    /// The reminder, the complaint, closing, and the check (DR-12 to DR-15).
    pub follow: FollowView,
    /// The law's periods, for the words on the Wait screens. None for a request by hand.
    pub periods: Option<Periods>,
}

/// The latest answer, in date order, as the status reads it (DR-10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LastAnswer {
    pub on: Date,
    /// Which of the full answer's things came, by their numbers.
    pub ticks: Vec<u32>,
    /// How many of the full answer's things did not come.
    pub missing: u32,
    /// It came after the due date.
    pub late: bool,
}

/// One answer as the status reads it: how many of the full answer's things came (UI-009).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AnswerCount {
    /// The Answered event this is for.
    pub event: u32,
    pub came: u32,
    /// How many things a full answer has. 0 for a request kept by hand.
    pub of: u32,
    pub full: bool,
}

/// How long the law gives, in months, and its extension rule in words (DR-09).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Periods {
    pub months: u32,
    pub extension_months: u32,
    pub extension_words: String,
}

/// One right offered on the Ask step (DR-06).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RightChoice {
    pub id: RightId,
    pub label: String,
    pub gets: String,
    pub does_not: String,
    /// None for a request kept by hand.
    pub article: Option<String>,
}

/// The rights a request can ask for. A request kept by hand has no law, so it
/// takes the first law's wording, with no article numbers.
pub(super) fn choices(law: Option<&Law>) -> Vec<RightChoice> {
    let Some(source) = law.or_else(|| shipped().laws.first()) else {
        return Vec::new();
    };
    source
        .rights
        .iter()
        .map(|right| RightChoice {
            id: right.id,
            label: right.label.clone(),
            gets: right.gets.clone(),
            does_not: right.does_not.clone(),
            article: law.map(|_| right.article.clone()),
        })
        .collect()
}

/// What a new request would offer, under the law for where the user lives (DR-06).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NewChoices {
    /// None where the request would be kept by hand.
    pub law: Option<String>,
    pub choices: Vec<RightChoice>,
}

/// The choices for a request not started yet.
pub fn new_choices(ctx: &PluginContext) -> Result<NewChoices, PluginError> {
    let law = crate::residence(ctx)?
        .and_then(|lives| lives.law)
        .and_then(|law| shipped().law(&law.id));
    Ok(NewChoices {
        law: law.map(|law| law.name.clone()),
        choices: choices(law),
    })
}

/// Details used with another company, which the user can choose to use (DR-07).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub company: String,
    pub name: String,
    pub account: String,
}

/// Where a request stands: its status, its deadline, and how late it is on `today`.
/// A request kept by hand has no list of things, so any answer to it is full (UI-009).
fn progress_of(
    law: Option<&Law>,
    row: &Stored,
    events: &[Event],
    today: Date,
) -> (Status, Option<Deadline>, Option<i32>) {
    let items = items_of(law, &row.rights).len();
    let state = status(row.sent_on.is_some(), events, items);
    let line = match (law, row.sent_on, row.sent_by) {
        (Some(law), Some(sent), Some(by)) => Some(deadline(law, sent, by, row.received_on, events)),
        _ => None,
    };
    let late = days_late(state, line.as_ref(), today);
    (state, line, late)
}

/// The latest answer by date, with what is missing from a full one of `items` things.
fn last_answer(events: &[Event], items: usize, line: Option<&Deadline>) -> Option<LastAnswer> {
    let answer = ordered(events)
        .into_iter()
        .rfind(|event| event.kind == EventKind::Answered)?;
    let came = came(answer.value.as_deref(), items);
    let missing = u32::try_from(items.saturating_sub(came.len())).unwrap_or(u32::MAX);
    Some(LastAnswer {
        on: answer.on,
        ticks: came,
        missing,
        late: line
            .and_then(|line| line.due)
            .is_some_and(|due| due < answer.on),
    })
}

/// Each answer in `events`, full or in part, out of a full answer of `items` things.
fn answer_counts(events: &[Event], items: usize) -> Vec<AnswerCount> {
    let of = u32::try_from(items).unwrap_or(u32::MAX);
    events
        .iter()
        .filter(|event| event.kind == EventKind::Answered)
        .map(|event| AnswerCount {
            event: event.id,
            came: u32::try_from(came(event.value.as_deref(), items).len()).unwrap_or(u32::MAX),
            of,
            full: answered_in_full(event.value.as_deref(), items),
        })
        .collect()
}

/// What a full answer contains, for the rights asked, in the letter's order
/// (DR-10). None for a request kept by hand, which has no law.
fn items_of(law: Option<&Law>, rights: &[RightId]) -> Vec<String> {
    let Some(law) = law else {
        return Vec::new();
    };
    law.rights
        .iter()
        .filter(|right| rights.contains(&right.id))
        .flat_map(|right| right.answer.iter().cloned())
        .collect()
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
                letter_ready: letter_ready(law, row, details),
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

/// The letter as the user sees it, the template it starts from, and the blanks left (DR-07).
struct Letter {
    text: String,
    template: String,
    check: LetterCheck,
    blanks: Vec<String>,
}

/// The request's letter: the template filled in, or the user's own words once
/// edited or sent. Blanks are the details still open under a law.
fn letter_of(
    law: Option<&Law>,
    company: &str,
    row: &Stored,
    details: &Details,
    today: Date,
) -> Letter {
    let written = row.sent_on.unwrap_or(today);
    let composed =
        law.map(|law| compose(law, company, &row.rights, &row.correction, details, written));
    let template = composed
        .as_ref()
        .map(|composed| composed.text.clone())
        .unwrap_or_default();
    let text = match (&row.letter, row.edited || row.sent_on.is_some()) {
        (Some(own), true) => own.clone(),
        _ => template.clone(),
    };
    // An edited letter is read for the blanks still in it, so a leftover
    // "[your name]" is named before it goes (DR-07, D-DR-047).
    let blanks = match composed {
        Some(composed) if !row.edited => composed.blanks,
        _ => blanks_in(&text),
    };
    let check = law
        .map(|law| check(law, &row.rights, &text, written))
        .unwrap_or_default();
    Letter {
        text,
        template,
        check,
        blanks: blanks.into_iter().map(str::to_owned).collect(),
    }
}

/// The reply for when a company asks for more proof than it needs (DR-11).
/// Empty until a letter under a law is sent.
fn id_reply_of(law: Option<&Law>, company: &str, row: &Stored, details: &Details) -> String {
    match (law, row.sent_on) {
        (Some(law), Some(sent)) => law
            .letter
            .id_reply
            .trim()
            .replace("{company}", company)
            .replace("{sent_date}", &long_date(sent))
            .replace("{name}", &name_or_blank(details)),
        _ => String::new(),
    }
}

/// A request, with its letter as the user sees it now.
/// Check a letter the user has not taken yet, such as a reworded one, against
/// this request's required lines (DR-20). A request by hand has none.
pub fn letter_check(
    ctx: &PluginContext,
    id: u32,
    text: &str,
    today: Date,
) -> Result<LetterCheck, PluginError> {
    let row = ctx.with_db(|conn| stored(conn, id))?;
    let written = row.sent_on.unwrap_or(today);
    Ok(law_of(row.law_id.as_deref())
        .map(|law| check(law, &row.rights, text, written))
        .unwrap_or_default())
}

/// Whether the request is still here, with its company on the list. A caller
/// that treats a gone request as nothing asks this first (ERR-017).
pub fn request_exists(ctx: &PluginContext, id: u32) -> Result<bool, PluginError> {
    ctx.with_db(|conn| {
        Ok(conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM request JOIN company ON company.id = request.company_id WHERE request.id = ?1)",
            [id],
            |row| row.get(0),
        )?)
    })
}

/// One request as the page shows it on `today`: its letter, dates, status, and
/// what happened. Fails with `PluginError::Other` when the request or its
/// company has gone (CMT-020).
pub fn request(ctx: &PluginContext, id: u32, today: Date) -> Result<RequestView, PluginError> {
    let (row, details, offer, events) = ctx.with_db(|conn| {
        let row = stored(conn, id)?;
        let details = details_for(conn, row.company_id)?;
        let offer = if details.name.is_empty() && details.account.is_empty() {
            offer_for(conn, row.company_id)?
        } else {
            None
        };
        let events = events_for(conn, row.id)?;
        Ok((row, details, offer, events))
    })?;
    let company = my_company(ctx, row.company_id)?;
    let law = law_of(row.law_id.as_deref());
    let letter = letter_of(law, &company.name, &row, &details, today);
    let (state, line, late) = progress_of(law, &row, &events, today);
    let id_reply = row
        .id_reply_draft
        .clone()
        .unwrap_or_else(|| id_reply_of(law, &company.name, &row, &details));
    let answers = items_of(law, &row.rights);
    let last_answer = last_answer(&events, answers.len(), line.as_ref());
    let counts = answer_counts(&events, answers.len());
    let regulator = crate::residence(ctx)?.and_then(|lives| lives.regulator);
    let empty = FollowView::empty(
        row.check_on,
        row.rights.contains(&RightId::Erasure),
        closed_of(&events),
    );
    let follow = match (law, row.sent_on, row.sent_by) {
        (Some(law), Some(sent), Some(sent_by)) => follow_view(
            &Source {
                law,
                company: &company.name,
                // The address it went to, kept at Mark sent (DR-04).
                contact: row.sent_to.as_deref().or(company
                    .contact
                    .email
                    .as_deref()
                    .or(company.contact.postal.as_deref())),
                rights: &row.rights,
                details: &details,
                sent,
                sent_by,
                deadline: line.as_ref(),
                status: state,
                late: late.is_some(),
                events: &events,
                answer_items: &answers,
                regulator: regulator.as_ref(),
                today,
            },
            row.check_on,
        ),
        _ => empty,
    };
    // An unsent complaint the user edited keeps the edit (DR-13, D-DR-052).
    let mut follow = follow;
    if let Some(draft) = row.complaint_draft.clone() {
        if follow.complained_on.is_none() {
            follow.complaint = draft;
            follow.complaint_edited = true;
        }
    }
    let company_ways = ways(&company.contact);
    Ok(RequestView {
        id: row.id,
        company,
        law: law.map(|law| law.name.clone()),
        rights: row.rights,
        choices: choices(law),
        correction: row.correction,
        details,
        offer,
        letter: letter.text,
        template: letter.template,
        check: letter.check,
        edited: row.edited,
        blanks: letter.blanks,
        sent_on: row.sent_on,
        sent_by: row.sent_by,
        ways: company_ways,
        received_on: row.received_on,
        status: state,
        deadline: line,
        rule_words: law.map(|law| law.rule.words.clone()),
        late_days: late,
        answer_items: answers,
        events,
        id_reply,
        id_reply_edited: row.id_reply_draft.is_some(),
        blank_words: BLANK_WORDS.iter().map(|word| (*word).to_owned()).collect(),
        owes_answer: owes_answer(state),
        last_answer,
        answers: counts,
        follow,
        periods: law.map(|law| Periods {
            months: law.rule.months,
            extension_months: law.rule.extension_months,
            extension_words: law.rule.extension_words.clone(),
        }),
    })
}

/// The ways a company takes requests, in the order the page offers them (DR-08).
pub fn ways(contact: &Contact) -> Vec<SentBy> {
    [
        (SentBy::Email, contact.email.is_some()),
        (SentBy::Form, contact.form.is_some()),
        (SentBy::Post, contact.postal.is_some()),
    ]
    .into_iter()
    .filter(|(_, has)| *has)
    .map(|(way, _)| way)
    .collect()
}
