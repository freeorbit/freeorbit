//! What the Requests page shows: the list, and one request with its letter
//! as the user sees it now (DR-06 to DR-08).

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use super::follow::{closed_of, follow_view, hand_follow_view, FollowView};
use super::follow_letters::Source;
use super::letter::{
    blanks_in, check, check_by, compose_by, compose_plain, letter_due, long_date, name_or_blank,
    plain_reminder, Details, LetterCheck, BLANK_WORDS,
};
use super::moves::{move_note, MoveNote};
use super::progress::{
    answered_in_full, came, days_late, deadline, ordered, owes_answer, received, status, Deadline,
    Event, EventKind, Status,
};
use super::store::{details_for, events_for, offer_for, stored, Stored};
use super::SentBy;
use crate::companies::mine::{my_company, Contact, MyCompany};
use crate::dates::Date;
use crate::laws::law_of;
use crate::laws::{plain, shipped, IdRule, Law, RightId};
use crate::residence::RegulatorView;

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
        due: letter_due(law, sent, Some(by)),
    }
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
    /// The template filled in, for "Use the template": the law's, or the
    /// plain letter for a request by hand.
    pub template: String,
    pub edited: bool,
    /// Where I live changed under my own wording, so the letter says to check it (DR-02).
    pub move_note: Option<MoveNote>,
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
    /// What proof of who I am does to the deadline: pause or restart (DR-11, D-DR-074).
    pub id_rule: IdRule,
    /// What the reminder's help says comes next (DR-12, D-DR-079).
    pub reminder_words: String,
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
pub(super) fn progress_of(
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

/// The letter as the user sees it, the template it starts from, and the blanks left (DR-07).
pub(super) struct Letter {
    pub(super) text: String,
    template: String,
    check: LetterCheck,
    blanks: Vec<String>,
}

/// The request's letter: the template filled in, or the user's own words once
/// edited or sent. The template is the law's, or the plain letter for a
/// request kept by hand. Blanks are the details still open.
pub(super) fn letter_of(
    law: Option<&Law>,
    company: &str,
    row: &Stored,
    details: &Details,
    today: Date,
) -> Letter {
    let written = row.sent_on.unwrap_or(today);
    // A letter saved for post and not edited since keeps the text it was saved with (D-DR-085).
    let saved = row.letter.is_some() && !row.edited && row.sent_on.is_none();
    let by = if saved {
        Some(SentBy::Post)
    } else {
        row.sent_by
    };
    let composed = match law {
        Some(law) => compose_by(
            law,
            company,
            &row.rights,
            &row.correction,
            details,
            written,
            by,
        ),
        None => compose_plain(
            plain(),
            company,
            &row.rights,
            &row.correction,
            details,
            written,
        ),
    };
    let template = composed.text.clone();
    let text = match (&row.letter, row.edited || row.sent_on.is_some() || saved) {
        (Some(own), true) => own.clone(),
        _ => template.clone(),
    };
    // An edited letter is read for the blanks still in it, so a leftover
    // "[your name]" is named before it goes (DR-07, D-DR-047).
    let blanks = if row.edited {
        blanks_in(&text)
    } else {
        composed.blanks
    };
    // Only the user's own words can drop what the template says; the template,
    // or the letter saved for post from it, names it all (D-DR-085).
    let check = law
        .filter(|_| row.edited)
        .map(|law| check_by(law, &row.rights, &text, written, by))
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
            .replace("{id_basis}", id_basis(law, row.sent_by))
            .replace("{name}", &name_or_blank(details)),
        _ => String::new(),
    }
}

/// What the ID reply says the company already has: the account's address
/// for a request sent by email, or matching details for post and forms (D-DR-078).
fn id_basis(law: &Law, by: Option<SentBy>) -> &str {
    match by {
        Some(SentBy::Email) => law.letter.id_basis_email.trim(),
        _ => law.letter.id_basis_other.trim(),
    }
}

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
    ctx.with_db(|conn| super::store::exists(conn, id))
}

/// A request with what its follow-up letters are filled from.
struct Asked<'a> {
    row: &'a Stored,
    law: Option<&'a Law>,
    company: &'a MyCompany,
    details: &'a Details,
    events: &'a [Event],
}

/// The reminder, the complaint, and closing, for a request as it stands:
/// under a law, kept by hand, or not sent yet (DR-12 to DR-15).
fn follow_of(
    asked: &Asked<'_>,
    (state, line, late): (Status, Option<&Deadline>, bool),
    regulator: Option<&RegulatorView>,
    today: Date,
) -> FollowView {
    let Asked {
        row,
        law,
        company,
        details,
        events,
    } = *asked;
    let answers = items_of(law, &row.rights);
    let empty = FollowView::empty(
        row.check_on,
        row.rights.contains(&RightId::Erasure),
        closed_of(events),
    );
    let mut follow = match (law, row.sent_on, row.sent_by) {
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
                details,
                sent,
                sent_by,
                deadline: line,
                status: state,
                late,
                events,
                answer_items: &answers,
                regulator,
                today,
            },
            row.check_on,
        ),
        // Kept by hand: a plain reminder, and no complaint (DR-07).
        (None, Some(sent), Some(_)) => hand_follow_view(
            empty,
            plain_reminder(plain(), &company.name, &row.rights, details, sent),
            state,
            events,
        ),
        _ => empty,
    };
    // An unsent complaint the user edited keeps the edit (DR-13, D-DR-052).
    if let Some(draft) = row.complaint_draft.clone() {
        if follow.complained_on.is_none() {
            follow.complaint = draft;
            follow.complaint_edited = true;
        }
    }
    follow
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
    let lives = crate::residence(ctx)?;
    let move_note = move_note(&row, law, lives.as_ref());
    let regulator = lives.and_then(|lives| lives.regulator);
    let asked = Asked {
        row: &row,
        law,
        company: &company,
        details: &details,
        events: &events,
    };
    let follow = follow_of(
        &asked,
        (state, line.as_ref(), late.is_some()),
        regulator.as_ref(),
        today,
    );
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
        move_note,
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
            id_rule: law.rule.id_rule,
            reminder_words: law.rule.reminder_words.clone(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_id_reply_says_what_the_company_has_by_how_the_request_went() {
        // DR-11.4 (D-DR-078)
        let law = shipped().law("gdpr").unwrap();
        assert!(id_basis(law, Some(SentBy::Email)).starts_with("I am writing from the address"));
        for by in [SentBy::Post, SentBy::Form] {
            assert!(id_basis(law, Some(by)).starts_with("The details in my request match"));
        }
    }
}
