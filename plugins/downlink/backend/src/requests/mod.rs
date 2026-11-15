//! Requests (DR-06 to DR-08): what the user asks a company for, the letter,
//! and the day they sent it. The plugin never sends anything. Writes are
//! here; how a request is stored is in `store`, and what the page shows in `view`.

mod files;
mod follow;
mod follow_letters;
pub(crate) mod letter;
mod moves;
mod progress;
mod rows;
mod store;
mod view;

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension};
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::dates::Date;
use crate::laws::RightId;
use crate::residence::Residence;
pub use files::{save_follow_file, save_letter_file, LETTER_FILE};
pub use follow::{
    check_again, close, default_check, reopen, set_check, Attachment, CloseOutcome, Closed,
    DefaultCheck, FollowView,
};
pub use letter::{Details, LetterCheck};
pub(crate) use moves::follow_move;
pub use moves::MoveNote;
pub use progress::{Deadline, Event, EventKind, Status};
pub use rows::{requests, RequestRow};
use store::{insert_event, law_of, rights_text, stored, Stored};
pub use view::{
    due_for, letter_check, new_choices, request, request_exists, ways, AnswerCount, Due,
    LastAnswer, NewChoices, Offer, Periods, RequestView, RightChoice,
};

/// How the user sent a letter, which decides the day the company got it (DR-09).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum SentBy {
    Email,
    Form,
    Post,
}

impl SentBy {
    fn as_str(self) -> &'static str {
        match self {
            SentBy::Email => "email",
            SentBy::Form => "form",
            SentBy::Post => "post",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        match text {
            "email" => Some(SentBy::Email),
            "form" => Some(SentBy::Form),
            "post" => Some(SentBy::Post),
            _ => None,
        }
    }
}

/// Start a request to a company, under the law for where the user lives.
/// Where that is not covered, the request is kept by hand, with no law (DR-02).
pub fn start_request(
    ctx: &PluginContext,
    company_id: u32,
    today: Date,
) -> Result<u32, PluginError> {
    let lives = crate::residence(ctx)?;
    ctx.with_db(|conn| insert_request(conn, lives.as_ref(), company_id, today))
}

/// Add an empty request to a company on the list, under the law for where
/// the user lives. Shared by a new request and the check's (ERR-012).
pub(super) fn insert_request(
    conn: &Connection,
    lives: Option<&Residence>,
    company_id: u32,
    today: Date,
) -> Result<u32, PluginError> {
    let lives = lives.ok_or_else(|| {
        PluginError::Other("Say where you live first. It decides the law a letter uses.".into())
    })?;
    let known: Option<u32> = conn
        .query_row(
            "SELECT id FROM company WHERE id = ?1",
            [company_id],
            |row| row.get(0),
        )
        .optional()?;
    if known.is_none() {
        return Err(PluginError::Other(
            "That company is no longer on your list.".into(),
        ));
    }
    conn.execute(
        "INSERT INTO request (company_id, rights, law_id, country, state, created)
         VALUES (?1, '', ?2, ?3, ?4, ?5)",
        params![
            company_id,
            lives.law.as_ref().map(|law| &law.id),
            lives.country,
            lives.state,
            today.to_string()
        ],
    )?;
    u32::try_from(conn.last_insert_rowid())
        .map_err(|_| PluginError::Other("There are too many requests to add more.".into()))
}

fn not_sent(row: &Stored) -> Result<(), PluginError> {
    if row.sent_on.is_some() {
        return Err(PluginError::Other(
            "This letter is already sent. Make a new request to ask for more.".into(),
        ));
    }
    Ok(())
}

/// Choose what to ask for (DR-06). A correction keeps its text.
pub fn set_rights(
    ctx: &PluginContext,
    id: u32,
    rights: &[RightId],
    correction: &str,
    today: Date,
) -> Result<RequestView, PluginError> {
    let company_id = ctx.with_db(|conn| {
        let row = stored(conn, id)?;
        not_sent(&row)?;
        Ok(row.company_id)
    })?;
    if let Some(right) = open_of_kind(ctx, company_id, id, rights, today)? {
        return Err(PluginError::Other(format!(
            "There is already an open request for {} to this company. A new one waits until it closes.",
            right.plain()
        )));
    }
    ctx.with_db(|conn| {
        conn.execute(
            "UPDATE request SET rights = ?2, correction = ?3 WHERE id = ?1",
            params![id, rights_text(rights), correction.trim()],
        )?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// Keep the details the company needs to find the user, for this company (DR-07).
pub fn set_details(
    ctx: &PluginContext,
    id: u32,
    details: &Details,
    today: Date,
) -> Result<RequestView, PluginError> {
    ctx.with_db(|conn| {
        let row = stored(conn, id)?;
        not_sent(&row)?;
        conn.execute(
            "INSERT INTO company_detail (company_id, name, account, updated) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(company_id) DO UPDATE SET name = excluded.name, account = excluded.account,
               updated = excluded.updated",
            params![row.company_id, details.name.trim(), details.account.trim(), today.to_string()],
        )?;
        let reference = details.reference.trim();
        conn.execute(
            "UPDATE company SET reference = ?2 WHERE id = ?1",
            params![row.company_id, (!reference.is_empty()).then_some(reference)],
        )?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// Keep the user's own wording, or go back to the template with None (DR-07).
pub fn set_letter(
    ctx: &PluginContext,
    id: u32,
    text: Option<&str>,
    today: Date,
) -> Result<RequestView, PluginError> {
    ctx.with_db(|conn| {
        not_sent(&stored(conn, id)?)?;
        conn.execute(
            // Saving the letter, or going back to the template, answers the
            // note to check it after a move (DR-02).
            "UPDATE request SET letter = ?2, edited = ?3, moved_from = NULL WHERE id = ?1",
            params![id, text, i64::from(text.is_some())],
        )?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// Mark the letter sent on a day, keeping it as it is now (DR-08). The
/// deadline starts from it (DR-09).
pub fn mark_sent(
    ctx: &PluginContext,
    id: u32,
    sent: Date,
    by: SentBy,
    today: Date,
) -> Result<RequestView, PluginError> {
    let view = request(ctx, id, today)?;
    if view.sent_on.is_some() {
        return Err(PluginError::Other(
            "This letter is already marked sent.".into(),
        ));
    }
    if sent > today {
        return Err(PluginError::Other(
            "The day it went cannot be after today.".into(),
        ));
    }
    if view.letter.trim().is_empty() {
        return Err(PluginError::Other("Write the letter first.".into()));
    }
    // The guard sits in the write too, so a second Mark sent changes nothing (ERR-009).
    // The address it goes to is kept with it, so a later edit of the
    // company's contact leaves this request's as it was (DR-04).
    let contact = &view.company.contact;
    let sent_to = match by {
        SentBy::Email => contact.email.as_deref(),
        SentBy::Form => contact.form.as_deref(),
        SentBy::Post => contact.postal.as_deref(),
    };
    let changed = ctx.with_db(|conn| {
        Ok(conn.execute(
            "UPDATE request SET letter = ?2, sent_on = ?3, sent_by = ?4, sent_to = ?5
             WHERE id = ?1 AND sent_on IS NULL",
            params![id, view.letter, sent.to_string(), by.as_str(), sent_to],
        )?)
    })?;
    if changed == 0 {
        return Err(PluginError::Other(
            "This letter is already marked sent.".into(),
        ));
    }
    request(ctx, id, today)
}

/// What the user marks a company did, with its own field (DR-10, DR-11).
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestMark {
    pub kind: EventKind,
    pub on: Date,
    pub note: String,
    /// A reference (Acknowledged), the company's date (Extended), or the reason (Refused).
    pub value: Option<String>,
    /// For Answered: the numbers of the full answer's items that came.
    pub ticks: Vec<u32>,
    /// For ReminderSent and ComplaintSent: the letter as the user sent it (DR-13).
    pub letter: Option<String>,
}

/// Record what the company did, or the user's reply about proof (DR-10, DR-11).
/// The status and the due date follow from it.
pub fn mark(
    ctx: &PluginContext,
    id: u32,
    mark: &RequestMark,
    today: Date,
) -> Result<RequestView, PluginError> {
    let view = request(ctx, id, today)?;
    let sent = view
        .sent_on
        .ok_or_else(|| PluginError::Other("Mark the letter sent first.".into()))?;
    if mark.on > today {
        return Err(PluginError::Other("The day cannot be after today.".into()));
    }
    if mark.on < sent {
        return Err(PluginError::Other(
            "The day cannot be before the letter went.".into(),
        ));
    }
    // Proof, or a reply about it, answers the request for proof, so it cannot come before it (E2E-005).
    if matches!(mark.kind, EventKind::ProofSent | EventKind::IdReplySent)
        && view.status == Status::WaitingOnId
        && paused_on(&view).is_some_and(|from| mark.on < from)
    {
        return Err(PluginError::Other(
            "The day cannot be before they asked for proof.".into(),
        ));
    }
    if view.status == Status::Closed && mark.kind != EventKind::RegulatorReplied {
        return Err(PluginError::Other("Reopen the request first.".into()));
    }
    let value = mark_value(&view, mark, today)?;
    let letter = matches!(
        mark.kind,
        EventKind::ReminderSent | EventKind::ComplaintSent
    )
    .then(|| mark.letter.as_deref().unwrap_or_default().trim().to_owned());
    ctx.with_db(|conn| {
        let tx = conn.unchecked_transaction()?;
        insert_event(
            &tx,
            id,
            mark.kind,
            mark.on,
            &mark.note,
            value.as_deref(),
            letter.as_deref(),
        )?;
        // A reference the company gives goes in later letters to them (DR-10).
        if let (EventKind::Acknowledged, Some(reference)) = (mark.kind, &value) {
            tx.execute(
                "UPDATE company SET reference = ?2 WHERE id = ?1",
                params![view.company.id, reference],
            )?;
        }
        tx.commit()?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// A text the user edits before sending and wants kept (DR-11, DR-13).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum Draft {
    IdReply,
    Complaint,
}

/// Keep the user's edit of the ID reply or the complaint, or go back to the
/// filled-in text with None. A sent one is not changed.
pub fn set_draft(
    ctx: &PluginContext,
    id: u32,
    which: Draft,
    text: Option<&str>,
    today: Date,
) -> Result<RequestView, PluginError> {
    let view = request(ctx, id, today)?;
    if view.sent_on.is_none() {
        return Err(PluginError::Other("Mark the letter sent first.".into()));
    }
    if which == Draft::Complaint && view.follow.complained_on.is_some() {
        return Err(PluginError::Other(
            "The complaint is already marked sent.".into(),
        ));
    }
    let column = match which {
        Draft::IdReply => "id_reply_draft",
        Draft::Complaint => "complaint_draft",
    };
    let text = text
        .map(str::trim_end)
        .filter(|text| !text.trim().is_empty());
    ctx.with_db(|conn| {
        conn.execute(
            &format!("UPDATE request SET {column} = ?2 WHERE id = ?1"),
            params![id, text],
        )?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// Take back the last change recorded on a request (DR-10). The history
/// shows the undo, and it survives a restart, since it is an event too.
/// A close or a reopen is taken back with its own button.
pub fn undo(ctx: &PluginContext, id: u32, today: Date) -> Result<RequestView, PluginError> {
    let view = request(ctx, id, today)?;
    let last = view
        .events
        .iter()
        .max_by_key(|event| event.id)
        .ok_or_else(|| PluginError::Other("There is nothing to undo.".into()))?;
    // Undo takes back one change; a second undo in a row is not offered.
    if last.kind == EventKind::Undone {
        return Err(PluginError::Other(
            "That change is already undone. Undo takes back one change.".into(),
        ));
    }
    if matches!(last.kind, EventKind::Closed | EventKind::Reopened) {
        return Err(PluginError::Other(
            "Use Reopen, or Close, to take that back.".into(),
        ));
    }
    let (target, kind) = (last.id.to_string(), last.kind.as_str());
    ctx.with_db(|conn| {
        insert_event(
            conn,
            id,
            EventKind::Undone,
            today,
            "",
            Some(&target),
            Some(kind),
        )
    })?;
    request(ctx, id, today)
}

/// The open requests to a company, other than `except`, that ask for any of
/// `rights`: one open request of each kind at a time (DR-06, DR-14).
pub(super) fn open_of_kind(
    ctx: &PluginContext,
    company_id: u32,
    except: u32,
    rights: &[RightId],
    today: Date,
) -> Result<Option<RightId>, PluginError> {
    let others: Vec<u32> = ctx.with_db(|conn| {
        let mut statement =
            conn.prepare("SELECT id FROM request WHERE company_id = ?1 AND id != ?2")?;
        let rows = statement.query_map(params![company_id, except], |row| row.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    })?;
    for other in others {
        let view = request(ctx, other, today)?;
        if view.status == Status::Closed {
            continue;
        }
        if let Some(right) = rights.iter().find(|right| view.rights.contains(right)) {
            return Ok(Some(*right));
        }
    }
    Ok(None)
}

/// The day of the latest request for proof, or the day the letter went.
fn paused_on(view: &RequestView) -> Option<Date> {
    view.events
        .iter()
        .filter(|event| event.kind == EventKind::IdAsked)
        .map(|event| event.on)
        .max()
        .or(view.sent_on)
}

/// Whether `mark` may be recorded on the request as it stands, and the value
/// it stores: the company's date, the ticks, or the trimmed reference or reason.
fn mark_value(
    view: &RequestView,
    mark: &RequestMark,
    today: Date,
) -> Result<Option<String>, PluginError> {
    let waiting = view.status == Status::WaitingOnId;
    let follow = &view.follow;
    let value = match mark.kind {
        EventKind::Closed | EventKind::Reopened | EventKind::Undone => {
            return Err(PluginError::Other(
                "Close, reopen, or undo with its own button.".into(),
            ));
        }
        // The plugin suggests one reminder; more can be sent by hand (DR-12).
        EventKind::ReminderSent if !follow.can_remind && !follow.remind_again => {
            return Err(PluginError::Other(
                "A reminder is for a late request, or one answered in part.".into(),
            ));
        }
        // Kept by hand, no law names a regulator to complain to (DR-07).
        EventKind::ComplaintSent if view.law.is_none() => {
            return Err(PluginError::Other(
                "A request kept by hand has no complaint. No law this version covers applies to it.".into(),
            ));
        }
        // A complaint can be started at any time; it is only suggested in DR-13's cases.
        EventKind::ComplaintSent if follow.complained_on.is_some() => {
            return Err(PluginError::Other(
                "The complaint for this request is already marked sent.".into(),
            ));
        }
        EventKind::RegulatorReplied if follow.complained_on.is_none() => {
            return Err(PluginError::Other("Mark the complaint sent first.".into()));
        }
        EventKind::ProofSent | EventKind::IdReplySent if !waiting => {
            return Err(PluginError::Other(
                "This request is not waiting on proof of who you are.".into(),
            ));
        }
        EventKind::IdReplySent
            if view.events.iter().any(|event| {
                event.kind == EventKind::IdReplySent
                    && paused_on(view).is_some_and(|from| event.on >= from)
            }) =>
        {
            return Err(PluginError::Other(
                "The reply to this request for proof is already marked sent.".into(),
            ));
        }
        EventKind::Extended => {
            let asked: Date = mark
                .value
                .as_deref()
                .and_then(|text| text.parse().ok())
                .ok_or_else(|| PluginError::Other("Give the new due date they gave.".into()))?;
            if asked <= today {
                return Err(PluginError::Other(
                    "The new due date must be after today.".into(),
                ));
            }
            Some(asked.to_string())
        }
        EventKind::Answered => {
            let mut ticks: Vec<u32> = mark
                .ticks
                .iter()
                .copied()
                .filter(|tick| (*tick as usize) < view.answer_items.len())
                .collect();
            ticks.sort_unstable();
            ticks.dedup();
            Some(
                ticks
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            )
        }
        _ => mark
            .value
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned),
    };
    Ok(value)
}

/// Change the day the letter went and the day the company got it (DR-08, DR-09).
/// None for `received` goes back to the law's rule.
pub fn set_dates(
    ctx: &PluginContext,
    id: u32,
    sent: Date,
    received: Option<Date>,
    today: Date,
) -> Result<RequestView, PluginError> {
    if sent > today || received.is_some_and(|day| day > today) {
        return Err(PluginError::Other("A day cannot be after today.".into()));
    }
    if received.is_some_and(|day| day < sent) {
        return Err(PluginError::Other(
            "They cannot get it before it went.".into(),
        ));
    }
    ctx.with_db(|conn| {
        let row = stored(conn, id)?;
        if row.sent_on.is_none() {
            return Err(PluginError::Other("Mark the letter sent first.".into()));
        }
        let first: Option<String> = conn
            .query_row(
                "SELECT MIN(on_date) FROM request_event WHERE request_id = ?1",
                [id],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        if first
            .and_then(|text| text.parse::<Date>().ok())
            .is_some_and(|first| first < sent)
        {
            return Err(PluginError::Other(
                "Something the company did is marked before that day. Change that first.".into(),
            ));
        }
        conn.execute(
            "UPDATE request SET sent_on = ?2, received_on = ?3 WHERE id = ?1",
            params![id, sent.to_string(), received.map(|day| day.to_string())],
        )?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// When a letter sent on a day, by one way, would be due. None for a request by hand (DR-08).
pub fn due_preview(
    ctx: &PluginContext,
    id: u32,
    sent: Date,
    by: SentBy,
) -> Result<Option<Due>, PluginError> {
    let law_id = ctx.with_db(|conn| Ok(stored(conn, id)?.law_id))?;
    Ok(law_of(law_id.as_deref()).map(|law| due_for(law, sent, by)))
}

#[cfg(test)]
mod move_tests;

#[cfg(test)]
mod tests {
    use super::letter::{BLANK_ACCOUNT, BLANK_NAME};
    use super::*;
    use crate::companies::mine::Contact;
    use crate::companies::own::OwnCompany;
    use crate::{installed, save_own, set_residence, OwnSaved, ID};

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    fn add(ctx: &PluginContext, name: &str, email: &str, postal: &str) -> u32 {
        let own = OwnCompany {
            name: name.into(),
            email: email.into(),
            form: String::new(),
            postal: postal.into(),
        };
        match save_own(ctx, None, &own, day("2026-11-04")).unwrap() {
            OwnSaved::Saved { company, .. } => company.id,
            other => panic!("{other:?}"),
        }
    }

    fn details(name: &str, account: &str) -> Details {
        Details {
            name: name.into(),
            account: account.into(),
            reference: String::new(),
        }
    }

    #[test]
    fn a_request_is_chosen_written_and_sent_and_keeps_its_letter() {
        // DR-07.4, DR-07.9
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "NL", None).unwrap();
        let company = add(&ctx, "Streamly", "privacy@streamly.example", "");
        let today = day("2026-11-04");
        let id = start_request(&ctx, company, today).unwrap();
        let view = set_rights(
            &ctx,
            id,
            &[RightId::Access, RightId::Correction],
            "4 Kade Street is 14",
            today,
        )
        .unwrap();
        assert_eq!(view.law.as_deref(), Some("GDPR"));
        assert_eq!(view.blanks, [BLANK_NAME, BLANK_ACCOUNT]);
        let view = set_details(&ctx, id, &details("Sam Rivera", "sam@example.org"), today).unwrap();
        assert!(view.blanks.is_empty());
        assert!(view.letter.contains("4 Kade Street is 14"));
        // An edit is kept, and Use the template puts the template back.
        let edited = set_letter(&ctx, id, Some("My own words."), today).unwrap();
        assert!(edited.edited && edited.letter == "My own words.");
        let back = set_letter(&ctx, id, None, today).unwrap();
        assert_eq!(back.letter, back.template);
        // Marking it sent keeps the letter as it was, and works out the due date.
        let sent = mark_sent(&ctx, id, day("2026-11-02"), SentBy::Email, today).unwrap();
        assert_eq!(
            sent.deadline.as_ref().and_then(|line| line.due),
            Some(day("2026-12-02"))
        );
        let kept = sent.letter.clone();
        set_details(&ctx, id, &details("Someone Else", "x@example.org"), today).unwrap_err();
        assert_eq!(request(&ctx, id, day("2026-11-20")).unwrap().letter, kept);
        assert!(mark_sent(&ctx, id, today, SentBy::Email, today).is_err());
        let rows = requests(&ctx, today).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].sent_on, Some(day("2026-11-02")));
    }

    #[test]
    fn a_sent_date_cannot_be_after_today_and_post_has_a_guessed_arrival() {
        // DR-09.1
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "GB", None).unwrap();
        let company = add(&ctx, "Upstream Books", "", "12 Mill Lane, Leeds");
        let today = day("2026-06-01");
        let id = start_request(&ctx, company, today).unwrap();
        set_rights(&ctx, id, &[RightId::Access], "", today).unwrap();
        assert!(mark_sent(&ctx, id, day("2026-06-02"), SentBy::Post, today).is_err());
        let sent = mark_sent(&ctx, id, today, SentBy::Post, today).unwrap();
        let line = sent.deadline.unwrap();
        assert!(line.received_is_guess);
        assert_eq!(line.received, day("2026-06-04"));
        assert_eq!(
            line.due,
            Some(day("2026-07-06")),
            "4 July 2026 is a Saturday"
        );
    }

    #[test]
    fn details_are_kept_per_company_and_offered_for_another() {
        // DR-07.3
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "NL", None).unwrap();
        let today = day("2026-11-04");
        let first = add(&ctx, "Brightcart", "privacy@brightcart.example", "");
        let second = add(&ctx, "Streamly", "privacy@streamly.example", "");
        let one = start_request(&ctx, first, today).unwrap();
        set_details(&ctx, one, &details("Sam Rivera", "sam@example.org"), today).unwrap();
        let two = start_request(&ctx, second, today).unwrap();
        let view = request(&ctx, two, today).unwrap();
        assert!(view.details.name.is_empty(), "offered, not filled");
        let offer = view.offer.unwrap();
        assert_eq!(
            (offer.company.as_str(), offer.name.as_str()),
            ("Brightcart", "Sam Rivera")
        );
        // A second request to the same company is its own, with the details already kept.
        let again = start_request(&ctx, first, today).unwrap();
        let view = request(&ctx, again, today).unwrap();
        assert_eq!(view.details.name, "Sam Rivera");
        assert!(view.offer.is_none());
        assert_eq!(
            requests(&ctx, today)
                .unwrap()
                .iter()
                .filter(|row| row.company.id == first)
                .count(),
            2
        );
    }

    #[test]
    fn where_no_law_covers_the_request_is_kept_by_hand_with_no_due_date() {
        // DR-02.3
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "CH", None).unwrap();
        let company = add(&ctx, "Streamly", "privacy@streamly.example", "");
        let today = day("2026-11-04");
        let id = start_request(&ctx, company, today).unwrap();
        let ready = |ctx: &PluginContext| {
            requests(ctx, today)
                .unwrap()
                .into_iter()
                .find(|row| row.request == Some(id))
                .unwrap()
                .letter_ready
        };
        assert!(!ready(&ctx), "nothing asked for yet");
        let view = set_rights(&ctx, id, &[RightId::Access], "", today).unwrap();
        // DR-07.8: by hand, the letter is the plain one, with no law in it.
        assert!(view.law.is_none() && !view.edited);
        assert_eq!(view.letter, view.template);
        assert!(view.letter.contains("Dear Streamly privacy team,"));
        assert!(view
            .letter
            .contains("send me a copy of it.\n\nMy name: [your name]"));
        assert!(view.letter.contains("Please answer as soon as you can."));
        assert!(!view.letter.contains("GDPR") && !view.letter.contains("article"));
        assert!(
            view.check.missing.is_empty(),
            "no law, so no required lines"
        );
        assert!(!ready(&ctx), "a name and an address are still asked for");
        set_details(
            &ctx,
            id,
            &details("Lukas Brändli", "lukas@example.com"),
            today,
        )
        .unwrap();
        assert!(ready(&ctx));
        let own = set_letter(&ctx, id, Some("Dear Streamly, my own letter."), today).unwrap();
        assert_eq!(own.letter, "Dear Streamly, my own letter.");
        assert!(own.template.contains("Dear Streamly privacy team,"));
        let sent = mark_sent(&ctx, id, today, SentBy::Email, today).unwrap();
        assert!(sent.deadline.is_none());
        // Moving to a covered country later does not give this request a law (DR-02).
        set_residence(&ctx, "NL", None).unwrap();
        assert!(request(&ctx, id, today).unwrap().law.is_none());
    }

    #[test]
    fn the_last_answer_is_the_latest_by_date_and_counts_what_is_missing() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "GB", None).unwrap();
        let company = add(&ctx, "Bright Kettle", "privacy@brightkettle.example", "");
        let sent = day("2026-04-01");
        let id = start_request(&ctx, company, sent).unwrap();
        set_rights(&ctx, id, &[RightId::Access], "", sent).unwrap();
        mark_sent(&ctx, id, sent, SentBy::Email, sent).unwrap();
        let answer = |on: &str, ticks: &[u32]| RequestMark {
            kind: EventKind::Answered,
            on: day(on),
            note: String::new(),
            value: None,
            ticks: ticks.to_vec(),
            letter: None,
        };
        let today = day("2026-05-14");
        mark(&ctx, id, &answer("2026-05-10", &[0, 1, 2, 3, 4, 5]), today).unwrap();
        // An older answer entered after a newer one does not become the last one.
        let view = mark(&ctx, id, &answer("2026-04-20", &[0]), today).unwrap();
        let last = view.last_answer.unwrap();
        assert_eq!(
            (last.on, last.missing, last.late),
            (day("2026-05-10"), 0, true)
        );
        assert_eq!(view.status, Status::AnsweredInFull);
        assert!(!view.owes_answer);
        assert_eq!(
            view.periods.map(|p| (p.months, p.extension_months)),
            Some((1, 2))
        );
    }

    #[test]
    fn a_sent_request_keeps_the_law_it_was_sent_under() {
        // DR-02.4
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "GB", None).unwrap();
        let company = add(&ctx, "Bright Kettle", "privacy@brightkettle.example", "");
        let today = day("2026-04-08");
        let id = start_request(&ctx, company, today).unwrap();
        set_rights(&ctx, id, &[RightId::Access], "", today).unwrap();
        mark_sent(&ctx, id, today, SentBy::Email, today).unwrap();
        set_residence(&ctx, "IE", None).unwrap();
        let view = request(&ctx, id, day("2026-05-14")).unwrap();
        assert_eq!(view.law.as_deref(), Some("UK GDPR"));
        assert_eq!(view.deadline.unwrap().due, Some(day("2026-05-08")));
    }

    #[test]
    fn save_the_letter_writes_it_to_the_file_the_user_picked() {
        let (dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "GB", None).unwrap();
        let company = add(&ctx, "Upstream Books", "", "12 Mill Lane, Leeds");
        let today = day("2026-06-01");
        let id = start_request(&ctx, company, today).unwrap();
        set_rights(&ctx, id, &[RightId::Access], "", today).unwrap();
        let path = dir.path().join("Letter to Upstream Books.txt");
        core.note_save_target(ID, LETTER_FILE, &path, false)
            .unwrap();
        save_letter_file(&core.context(ID).unwrap(), id, today).unwrap();
        let written = std::fs::read_to_string(&path).unwrap();
        assert!(written.starts_with("1 June 2026\n\nDear Upstream Books privacy team,"));
        assert!(written.contains("UK GDPR"));
    }

    /// A letter save that fails leaves no partial file (D-DR-052).
    #[test]
    fn a_failed_letter_save_leaves_no_partial_file() {
        let (dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        // A folder where the file goes makes the last step of the write fail.
        let path = dir.path().join("Reminder.txt");
        std::fs::create_dir(&path).unwrap();
        core.note_save_target(ID, LETTER_FILE, &path, false)
            .unwrap();
        assert!(save_follow_file(&ctx, "Dear privacy team,").is_err());
        assert!(path.is_dir());
        assert!(!dir.path().join("Reminder.txt.part").exists());
    }

    #[test]
    fn an_answer_marked_on_a_request_kept_by_hand_is_full() {
        // UI-009: no law, so no list of things to tick, and the timeline agrees.
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "CH", None).unwrap();
        let company = add(&ctx, "Streamly", "privacy@streamly.example", "");
        let today = day("2026-11-04");
        let id = start_request(&ctx, company, today).unwrap();
        set_rights(&ctx, id, &[RightId::Access], "", today).unwrap();
        set_letter(&ctx, id, Some("Dear Streamly, my own letter."), today).unwrap();
        mark_sent(&ctx, id, day("2026-10-01"), SentBy::Email, today).unwrap();
        let view = mark(
            &ctx,
            id,
            &marked(EventKind::Answered, "2026-10-20", None, &[0, 3]),
            today,
        )
        .unwrap();
        assert_eq!(view.status, Status::AnsweredInFull);
        assert_eq!(view.last_answer.as_ref().map(|last| last.missing), Some(0));
        assert_eq!(view.answers.len(), 1);
        assert!(view.answers[0].full && view.answers[0].of == 0);
        let row = requests(&ctx, today)
            .unwrap()
            .into_iter()
            .find(|row| row.request == Some(id))
            .unwrap();
        assert_eq!(row.status, Status::AnsweredInFull);
        assert!(!row.can_remind && !row.can_complain, "no follow-up by hand");
    }

    #[test]
    fn the_list_offers_the_follow_up_the_request_does() {
        // MOD-069: reminded, then answered in full, so no complaint is offered anywhere.
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let id = late_request(&ctx);
        let today = day("2026-05-14");
        let row_of = |ctx: &PluginContext| {
            requests(ctx, today)
                .unwrap()
                .into_iter()
                .find(|row| row.request == Some(id))
                .unwrap()
        };
        let mut reminder = marked(EventKind::ReminderSent, "2026-04-27", None, &[]);
        reminder.letter = Some("My reminder".into());
        let view = mark(&ctx, id, &reminder, today).unwrap();
        let row = row_of(&ctx);
        assert_eq!(
            (row.can_remind, row.can_complain, row.complain_from),
            (
                view.follow.can_remind,
                view.follow.can_complain,
                view.follow.complain_from
            )
        );
        assert!(row.can_complain);
        let all: Vec<u32> = (0..view.answer_items.len() as u32).collect();
        let view = mark(
            &ctx,
            id,
            &marked(EventKind::Answered, "2026-05-12", None, &all),
            today,
        )
        .unwrap();
        assert_eq!(view.status, Status::AnsweredInFull);
        let row = row_of(&ctx);
        assert!(!row.can_complain && !view.follow.can_complain);
        assert_eq!(row.complain_from, Some(day("2026-05-11")));
    }

    fn sent_request(ctx: &PluginContext, sent: &str) -> u32 {
        set_residence(ctx, "GB", None).unwrap();
        let company = add(ctx, "Northwind Air", "dpo@northwind.example", "");
        let id = start_request(ctx, company, day(sent)).unwrap();
        set_rights(ctx, id, &[RightId::Access], "", day(sent)).unwrap();
        mark_sent(ctx, id, day(sent), SentBy::Email, day(sent)).unwrap();
        id
    }

    fn marked(kind: EventKind, on: &str, value: Option<&str>, ticks: &[u32]) -> RequestMark {
        RequestMark {
            kind,
            on: day(on),
            note: String::new(),
            value: value.map(str::to_owned),
            ticks: ticks.to_vec(),
            letter: None,
        }
    }

    /// A GB access request to Brightcart, sent 30 Mar 2026 by email, due 30 Apr.
    fn late_request(ctx: &PluginContext) -> u32 {
        set_residence(ctx, "GB", None).unwrap();
        let company = add(ctx, "Brightcart", "privacy@brightcart.example", "");
        let sent = day("2026-03-30");
        let id = start_request(ctx, company, sent).unwrap();
        set_rights(ctx, id, &[RightId::Access], "", sent).unwrap();
        set_details(
            ctx,
            id,
            &Details {
                name: "Rhea Marlow".into(),
                account: "rhea@example.com".into(),
                reference: String::new(),
            },
            sent,
        )
        .unwrap();
        mark_sent(ctx, id, sent, SentBy::Email, sent).unwrap();
        id
    }

    #[test]
    fn a_late_request_gets_a_reminder_that_keeps_the_due_date() {
        // DR-12.2, DR-12.3, DR-12.7, R-DR-76
        // F1, then a reminder (DR-12).
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let id = late_request(&ctx);
        let today = day("2026-05-14");
        let view = request(&ctx, id, today).unwrap();
        assert!(view.follow.can_remind && view.follow.can_complain);
        let letter = &view.follow.reminder;
        assert!(
            letter.contains("30 March 2026") && letter.contains("30 April 2026"),
            "{letter}"
        );
        assert!(
            letter.contains("article 15 of the UK GDPR")
                && letter.contains("for a copy of the personal data you hold about me")
                && letter.contains("Rhea Marlow"),
            "{letter}"
        );
        let mut sent = marked(EventKind::ReminderSent, "2026-04-27", None, &[]);
        sent.letter = Some("My reminder as sent".into());
        let view = mark(&ctx, id, &sent, today).unwrap();
        assert_eq!(
            view.deadline.unwrap().due,
            Some(day("2026-04-30")),
            "a reminder does not move the due date"
        );
        assert_eq!(view.follow.reminded_on, Some(day("2026-04-27")));
        assert_eq!(view.follow.complain_from, Some(day("2026-05-11")));
        assert!(!view.follow.can_remind, "one reminder is suggested");
        assert!(view.follow.remind_again, "more go by hand");
        assert!(view
            .follow
            .attachments
            .iter()
            .any(|a| a.what == "Your reminder, as sent on 27 Apr" && a.kept));
        assert_eq!(
            view.events.last().unwrap().letter.as_deref(),
            Some("My reminder as sent")
        );
        // DR-12: another reminder can be sent by hand.
        let again = mark(&ctx, id, &sent, today).unwrap();
        assert_eq!(
            again
                .events
                .iter()
                .filter(|event| event.kind == EventKind::ReminderSent)
                .count(),
            2
        );
    }

    #[test]
    fn a_complaint_holds_the_history_and_keeps_the_regulators_reference() {
        // DR-13.3, DR-13.5, DR-12.2, DR-10.4, DR-10.10, R-DR-76
        // F2, then the complaint (DR-13).
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let id = late_request(&ctx);
        let today = day("2026-05-14");
        mark(
            &ctx,
            id,
            &marked(EventKind::Answered, "2026-04-20", None, &[0, 1]),
            today,
        )
        .unwrap();
        let part = request(&ctx, id, today).unwrap();
        assert!(
            part.follow.can_remind && part.follow.can_complain,
            "a part answer offers a reminder, or a complaint at once"
        );
        assert!(
            part.follow
                .reminder
                .contains("but left out who they shared it with"),
            "{}",
            part.follow.reminder
        );
        mark(
            &ctx,
            id,
            &marked(EventKind::ReminderSent, "2026-04-27", None, &[]),
            today,
        )
        .unwrap();
        let view = request(&ctx, id, today).unwrap();
        assert!(view.follow.can_complain);
        let complaint = &view.follow.complaint;
        assert!(
            complaint.starts_with("To the Information Commissioner")
                && complaint.contains("which answered only part of my request for a copy"),
            "{complaint}"
        );
        for line in [
            "30 Mar 2026: I sent the request by email to privacy@brightcart.example.",
            "20 Apr 2026: They answered in part, leaving out",
            "27 Apr 2026: I sent a reminder.",
        ] {
            assert!(complaint.contains(line), "{line} in {complaint}");
        }
        assert_eq!(
            view.follow
                .regulator
                .as_ref()
                .map(|r| r.complaint_page.starts_with("https://")),
            Some(true)
        );
        let view = mark(
            &ctx,
            id,
            &marked(
                EventKind::ComplaintSent,
                "2026-05-14",
                Some("TEST-REG-20417"),
                &[],
            ),
            today,
        )
        .unwrap();
        assert_eq!(
            view.follow.complaint_reference.as_deref(),
            Some("TEST-REG-20417")
        );
        assert!(!view.follow.can_complain);
        mark(
            &ctx,
            id,
            &marked(EventKind::RegulatorReplied, "2026-05-14", None, &[]),
            today,
        )
        .unwrap();
    }

    /// The `regulator-reference` input classes of the test data's
    /// `follow-up/complain.md` (DR-13, R-DR-14, R-DR-58, R-DR-147): the reference noted
    /// with a sent complaint is kept as typed, and the complaint stays sent.
    #[test]
    fn each_regulator_reference_class_is_kept_as_typed() {
        // DR-13.5
        let long = format!("TEST-REG-DLCANARY-D28-9{}", "9".repeat(500 - 23));
        let rows: [(&str, Option<&str>); 3] = [
            ("Empty", None),
            ("Long", Some(&long)),
            (
                "Markup and controls",
                Some("TEST-REG-<b>1</b>\u{202e}[x](javascript:alert(1))"),
            ),
        ];
        assert_eq!(long.chars().count(), 500);
        for (class, reference) in rows {
            let (_dir, core) = installed();
            let ctx = core.context(ID).unwrap();
            let id = late_request(&ctx);
            let today = day("2026-05-14");
            let sent = marked(EventKind::ComplaintSent, "2026-05-14", reference, &[]);
            let view = mark(&ctx, id, &sent, today).unwrap();
            assert_eq!(
                view.follow.complaint_reference.as_deref(),
                reference,
                "{class}"
            );
            assert!(
                !view.follow.can_complain,
                "{class}: the complaint stays sent"
            );
        }
    }

    #[test]
    fn closing_leaves_the_counts_and_reopening_restores_it() {
        // DR-14.1, DR-14.3
        // K2 and K7 (DR-14).
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let id = late_request(&ctx);
        let today = day("2026-05-14");
        let view = close(
            &ctx,
            id,
            CloseOutcome::GivenUp,
            "DLCANARY-D11-1",
            None,
            today,
        )
        .unwrap();
        assert_eq!(view.status, Status::Closed);
        assert_eq!(
            view.late_days, None,
            "a closed request leaves the late list"
        );
        assert_eq!(
            view.follow
                .closed
                .as_ref()
                .map(|c| (c.outcome, c.note.as_str())),
            Some((CloseOutcome::GivenUp, "DLCANARY-D11-1"))
        );
        assert!(mark(
            &ctx,
            id,
            &marked(EventKind::Acknowledged, "2026-05-14", None, &[]),
            today
        )
        .is_err());
        assert!(close(&ctx, id, CloseOutcome::Done, "", None, today).is_err());
        let view = reopen(&ctx, id, today).unwrap();
        assert_eq!(view.status, Status::Sent);
        assert_eq!(view.late_days, Some(14));
    }

    #[test]
    fn an_erasure_closed_as_done_has_a_check_that_moves_drops_and_asks_again() {
        // DR-15.4
        // K3 to K6 (DR-15).
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "GB", None).unwrap();
        let company = add(&ctx, "Orbit Mobile", "privacy@orbit.example", "");
        let sent = day("2025-10-01");
        let id = start_request(&ctx, company, sent).unwrap();
        set_rights(&ctx, id, &[RightId::Erasure], "", sent).unwrap();
        mark_sent(&ctx, id, sent, SentBy::Email, sent).unwrap();
        let closed_on = day("2025-11-12");
        assert_eq!(default_check(closed_on), day("2026-05-12"));
        assert_eq!(
            default_check(day("2026-03-31")),
            day("2026-09-30"),
            "the month-end case"
        );
        let view = close(
            &ctx,
            id,
            CloseOutcome::Done,
            "",
            Some(default_check(closed_on)),
            closed_on,
        )
        .unwrap();
        assert_eq!(view.follow.check_on, Some(day("2026-05-12")));
        let today = day("2026-05-12");
        let view = set_check(&ctx, id, Some(day("2026-08-27")), today).unwrap();
        assert_eq!(view.follow.check_on, Some(day("2026-08-27")));
        assert_eq!(
            set_check(&ctx, id, None, today).unwrap().follow.check_on,
            None
        );
        set_check(&ctx, id, Some(day("2026-08-27")), today).unwrap();
        let fresh = check_again(&ctx, id, today).unwrap();
        assert_eq!(
            request(&ctx, id, today).unwrap().follow.check_on,
            None,
            "the check is done, so it is dropped with the new request"
        );
        assert_ne!(fresh.id, id);
        assert_eq!(fresh.rights, [RightId::Access]);
        assert_eq!(fresh.company.name, "Orbit Mobile");
        // MOD-184: with that access request open, a second check makes no second one.
        set_check(&ctx, id, Some(day("2026-08-27")), today).unwrap();
        assert!(check_again(&ctx, id, today).is_err());
    }

    #[test]
    fn marks_change_the_status_and_due_date_and_keep_their_dates() {
        // DR-10.2, DR-10.6
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let id = sent_request(&ctx, "2026-03-16");
        let today = day("2026-05-14");
        let view = mark(
            &ctx,
            id,
            &marked(
                EventKind::Acknowledged,
                "2026-03-17",
                Some("TEST-REF-88123"),
                &[],
            ),
            today,
        )
        .unwrap();
        assert_eq!(view.status, Status::Acknowledged);
        // The reference goes in the next letter to that company (DR-10).
        let again = start_request(&ctx, view.company.id, today).unwrap();
        set_rights(&ctx, again, &[RightId::Erasure], "", today).unwrap();
        assert!(request(&ctx, again, today)
            .unwrap()
            .letter
            .contains("TEST-REF-88123"));
        // E2E-007: and in the reminder and the complaint about this one.
        assert!(view
            .follow
            .reminder
            .contains("My reference with you: TEST-REF-88123"));
        assert!(view.follow.complaint.contains(&format!(
            "My reference with {}: TEST-REF-88123",
            view.company.name
        )));
        let view = mark(
            &ctx,
            id,
            &marked(EventKind::Extended, "2026-04-01", Some("2026-07-31"), &[]),
            today,
        )
        .unwrap();
        let line = view.deadline.unwrap();
        assert_eq!(
            (line.due, line.claimed),
            (Some(day("2026-06-16")), Some(day("2026-07-31")))
        );
        assert_eq!(view.late_days, None);
        let view = mark(
            &ctx,
            id,
            &marked(EventKind::Answered, "2026-04-30", None, &[0, 1, 9]),
            today,
        )
        .unwrap();
        assert_eq!(view.status, Status::AnsweredInPart);
        assert_eq!(
            view.events.last().unwrap().value.as_deref(),
            Some("0,1"),
            "an unknown tick is dropped"
        );
        // E2E-008: the reminder names the due date as well as what is missing.
        assert!(
            view.follow.reminder.contains(
                "The law gave you until 16 June 2026 to answer. You answered on 30 April 2026"
            ),
            "{}",
            view.follow.reminder
        );
        // E2E-009: a refusal's reason goes to the regulator, and the request is "my" data.
        let view = mark(
            &ctx,
            id,
            &marked(
                EventKind::Refused,
                "2026-05-01",
                Some("cannot identify you"),
                &[],
            ),
            today,
        )
        .unwrap();
        let complaint = &view.follow.complaint;
        assert!(
            complaint.contains("They refused, saying: \"cannot identify you\"."),
            "{complaint}"
        );
        assert!(
            complaint.contains("my request for a copy of my personal data")
                && !complaint.contains("you hold"),
            "{complaint}"
        );
        // A day after today, or before the letter went, is refused.
        assert!(mark(
            &ctx,
            id,
            &marked(EventKind::Refused, "2026-05-15", None, &[]),
            today
        )
        .is_err());
        assert!(mark(
            &ctx,
            id,
            &marked(EventKind::Refused, "2026-03-01", None, &[]),
            today
        )
        .is_err());
        assert!(mark(
            &ctx,
            id,
            &marked(EventKind::Extended, "2026-04-01", None, &[]),
            today
        )
        .is_err());
    }

    #[test]
    fn proof_and_the_reply_about_it_need_a_request_for_proof() {
        // DR-11.4
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let id = sent_request(&ctx, "2026-03-02");
        let today = day("2026-05-14");
        assert!(mark(
            &ctx,
            id,
            &marked(EventKind::ProofSent, "2026-03-20", None, &[]),
            today
        )
        .is_err());
        let view = mark(
            &ctx,
            id,
            &marked(EventKind::IdAsked, "2026-03-09", None, &[]),
            today,
        )
        .unwrap();
        assert_eq!((view.status, view.late_days), (Status::WaitingOnId, None));
        assert!(view
            .id_reply
            .starts_with("Dear Northwind Air privacy team,"));
        assert!(view.id_reply.contains("2 March 2026"));
        let view = mark(
            &ctx,
            id,
            &marked(EventKind::IdReplySent, "2026-03-12", None, &[]),
            today,
        )
        .unwrap();
        assert_eq!(
            view.status,
            Status::WaitingOnId,
            "the clock stays paused (R9)"
        );
        // E2E-006: the same reply is not marked twice.
        assert!(mark(
            &ctx,
            id,
            &marked(EventKind::IdReplySent, "2026-03-13", None, &[]),
            today
        )
        .is_err());
        // E2E-005: proof dated before they asked for it is refused.
        assert!(mark(
            &ctx,
            id,
            &marked(EventKind::ProofSent, "2026-03-05", None, &[]),
            today
        )
        .is_err());
        // E2E-011: a second ask while paused is recorded, and keeps it paused.
        let view = mark(
            &ctx,
            id,
            &marked(EventKind::IdAsked, "2026-03-15", None, &[]),
            today,
        )
        .unwrap();
        assert_eq!(view.status, Status::WaitingOnId);
        assert!(mark(
            &ctx,
            id,
            &marked(EventKind::ProofSent, "2026-03-14", None, &[]),
            today
        )
        .is_err());
        let view = mark(
            &ctx,
            id,
            &marked(EventKind::ProofSent, "2026-03-20", None, &[]),
            today,
        )
        .unwrap();
        assert_eq!(view.deadline.unwrap().due, Some(day("2026-04-20")));
        assert_eq!(view.late_days, Some(24));
    }

    #[test]
    fn changing_the_dates_moves_the_due_date_and_keeps_events_after_the_letter() {
        // DR-09.2
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let id = sent_request(&ctx, "2026-05-14");
        let today = day("2026-05-14");
        let view = set_dates(&ctx, id, day("2026-05-11"), None, today).unwrap();
        assert_eq!(view.deadline.unwrap().due, Some(day("2026-06-11")));
        let view = set_dates(&ctx, id, day("2026-05-11"), Some(day("2026-05-13")), today).unwrap();
        assert_eq!(
            view.deadline.unwrap().due,
            Some(day("2026-06-15")),
            "13 Jun 2026 is a Saturday"
        );
        assert!(set_dates(&ctx, id, day("2026-05-12"), Some(day("2026-05-11")), today).is_err());
        assert!(set_dates(&ctx, id, day("2026-05-15"), None, today).is_err());
        mark(
            &ctx,
            id,
            &marked(EventKind::Acknowledged, "2026-05-12", None, &[]),
            today,
        )
        .unwrap();
        assert!(set_dates(&ctx, id, day("2026-05-13"), None, today).is_err());
    }

    #[test]
    fn only_the_ways_a_company_has_are_offered() {
        // DR-08.1
        let contact = Contact {
            email: None,
            form: Some("https://a.example/form".into()),
            postal: Some("1 Street".into()),
        };
        assert_eq!(ways(&contact), [SentBy::Form, SentBy::Post]);
    }

    mod chunk_38h {
        use super::*;
        use crate::export::tests::{add, day, marked, sent};
        use crate::{installed, set_residence, ID};

        fn ready() -> (tempfile::TempDir, freeorbit_core::Core) {
            let (dir, core) = installed();
            set_residence(&core.context(ID).unwrap(), "GB", None).unwrap();
            (dir, core)
        }

        /// DR-06: one open request of each kind to a company; another kind is fine.
        #[test]
        fn a_second_open_request_of_one_kind_waits() {
            // DR-06.7, DR-06.4
            let (_dir, core) = ready();
            let ctx = core.context(ID).unwrap();
            let kettle = add(&ctx, "Bright Kettle");
            let today = day("2026-03-01");
            sent(&ctx, kettle, "Letter", "");
            let second = start_request(&ctx, kettle, today).unwrap();
            let refused = set_rights(&ctx, second, &[RightId::Access], "", today).unwrap_err();
            assert!(refused.to_string().contains("waits until it closes"));
            set_rights(&ctx, second, &[RightId::Erasure], "", today).unwrap();
        }

        /// DR-14, DR-15: reopening waits while the same kind is open, and an
        /// erasure keeps its check date.
        #[test]
        fn reopening_waits_for_an_open_one_and_keeps_the_check() {
            // DR-15.7
            let (_dir, core) = ready();
            let ctx = core.context(ID).unwrap();
            let kettle = add(&ctx, "Bright Kettle");
            let today = day("2026-03-01");
            let first = sent(&ctx, kettle, "Letter", "");
            set_rights(&ctx, first, &[RightId::Erasure], "", today).ok();
            let erasure = start_request(&ctx, kettle, today).unwrap();
            set_rights(&ctx, erasure, &[RightId::Erasure], "", today).unwrap();
            set_letter(&ctx, erasure, Some("Erase it"), today).unwrap();
            mark_sent(&ctx, erasure, today, SentBy::Email, today).unwrap();
            let check = day("2026-09-01");
            close(&ctx, erasure, CloseOutcome::Done, "", Some(check), today).unwrap();
            let open = reopen(&ctx, erasure, today).unwrap();
            assert_eq!(open.follow.check_on, Some(check), "the check date stays");
            close(&ctx, erasure, CloseOutcome::Done, "", Some(check), today).unwrap();
            let again = start_request(&ctx, kettle, today).unwrap();
            set_rights(&ctx, again, &[RightId::Erasure], "", today).unwrap();
            let waits = reopen(&ctx, erasure, today).unwrap_err();
            assert!(waits
                .to_string()
                .contains("Another open request for deleting your data"));
        }

        /// DR-10: undo takes back the last change, the history shows it, and
        /// it holds after a restart, since it is stored.
        #[test]
        fn undo_takes_back_the_last_change_and_is_kept() {
            let (dir, core) = ready();
            let ctx = core.context(ID).unwrap();
            let kettle = add(&ctx, "Bright Kettle");
            let id = sent(&ctx, kettle, "Letter", "");
            let today = day("2026-01-20");
            assert!(undo(&ctx, id, today).is_err(), "nothing to undo yet");
            let acked = mark(
                &ctx,
                id,
                &marked(EventKind::Acknowledged, "2026-01-10", "", None),
                today,
            )
            .unwrap();
            assert_eq!(acked.status, Status::Acknowledged);
            let undone = undo(&ctx, id, today).unwrap();
            assert_eq!(undone.status, Status::Sent);
            assert!(undo(&ctx, id, today).is_err(), "one undo in a row");
            assert_eq!(
                undone
                    .events
                    .iter()
                    .map(|event| event.kind)
                    .collect::<Vec<_>>(),
                [EventKind::Undone]
            );
            drop(ctx);
            drop(core);
            let core = freeorbit_core::Core::open(
                dir.path(),
                vec![std::sync::Arc::new(crate::Downlink::new())],
                std::sync::Arc::new(freeorbit_core::MemorySecrets::default()),
            )
            .unwrap();
            let ctx = core.context(ID).unwrap();
            assert_eq!(request(&ctx, id, today).unwrap().status, Status::Sent);
        }

        /// DR-10, DR-11: an extension needs a date after today, and proof
        /// starts a new period that drops the time claimed before it.
        #[test]
        fn extensions_need_a_later_day_and_proof_drops_them() {
            // DR-11.8, R-DR-73, R-DR-102
            let (_dir, core) = ready();
            let ctx = core.context(ID).unwrap();
            let kettle = add(&ctx, "Bright Kettle");
            let id = sent(&ctx, kettle, "Letter", "");
            let today = day("2026-01-20");
            let mut extended = marked(EventKind::Extended, "2026-01-20", "", None);
            extended.value = Some("2026-01-20".into());
            assert!(mark(&ctx, id, &extended, today).is_err());
            extended.value = Some("2026-04-05".into());
            mark(&ctx, id, &extended, today).unwrap();
            mark(
                &ctx,
                id,
                &marked(EventKind::IdAsked, "2026-01-20", "", None),
                today,
            )
            .unwrap();
            let proof = mark(
                &ctx,
                id,
                &marked(EventKind::ProofSent, "2026-01-20", "", None),
                today,
            )
            .unwrap();
            assert_eq!(proof.status, Status::Extended);
            let line = proof.deadline.unwrap();
            assert_eq!((line.claimed, line.due), (None, Some(day("2026-02-20"))));
        }

        /// DR-04: the address a request went to stays when the company's
        /// contact is edited later, and the complaint names it.
        #[test]
        fn a_sent_request_keeps_the_address_it_went_to() {
            let (_dir, core) = ready();
            let ctx = core.context(ID).unwrap();
            let kettle = add(&ctx, "Bright Kettle");
            let id = sent(&ctx, kettle, "Letter", "");
            let edit = crate::companies::own::OwnCompany {
                name: "Bright Kettle".into(),
                email: "new@company.example".into(),
                form: String::new(),
                postal: String::new(),
            };
            crate::save_own(&ctx, Some(kettle), &edit, day("2026-03-01")).unwrap();
            let view = request(&ctx, id, day("2026-03-01")).unwrap();
            assert!(view.follow.complaint.contains("privacy@company.example"));
            assert!(!view.follow.complaint.contains("new@company.example"));
        }

        /// DR-11, DR-13: an edited ID reply and an unsent complaint keep the
        /// edit; None goes back to the filled-in text.
        #[test]
        fn edited_drafts_are_kept_until_sent() {
            // DR-13.3
            let (_dir, core) = ready();
            let ctx = core.context(ID).unwrap();
            let kettle = add(&ctx, "Bright Kettle");
            let id = sent(&ctx, kettle, "Letter", "");
            let today = day("2026-03-01");
            let filled = request(&ctx, id, today).unwrap().follow.complaint;
            let kept = set_draft(&ctx, id, Draft::Complaint, Some("My complaint"), today).unwrap();
            assert_eq!(
                (kept.follow.complaint.as_str(), kept.follow.complaint_edited),
                ("My complaint", true)
            );
            let reply = set_draft(&ctx, id, Draft::IdReply, Some("My reply"), today).unwrap();
            assert_eq!(
                (reply.id_reply.as_str(), reply.id_reply_edited),
                ("My reply", true)
            );
            let back = set_draft(&ctx, id, Draft::Complaint, None, today).unwrap();
            assert_eq!(back.follow.complaint, filled);
        }
    }
}
