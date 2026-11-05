//! Following a request up: the reminder, the complaint to the regulator,
//! closing and reopening, and the check after an erasure (DR-12 to DR-15).

use freeorbit_plugin_api::rusqlite::{params, Connection};
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::letter::{long_date, name_or_blank, Details};
use super::progress::{ordered, ticks, Deadline, Event, EventKind, Status};
use super::store::{insert_event, rights_text, stored};
use super::view::{request, RequestView};
use super::{insert_request, SentBy};
use crate::dates::Date;
use crate::laws::{Law, RightId};
use crate::residence::RegulatorView;

/// Days after a reminder before the complaint is suggested (DR-12, decided 2026-11-05).
pub const COMPLAIN_AFTER_DAYS: i64 = 14;
/// Months from closing an erasure to the default check (DR-15).
pub const CHECK_AFTER_MONTHS: u32 = 6;

/// The default check after a close, and the months it is from the close (DR-15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DefaultCheck {
    pub on: Date,
    pub months: u32,
}

impl DefaultCheck {
    /// The default check for a request closed on `closed_on`.
    pub fn after(closed_on: Date) -> Self {
        DefaultCheck {
            on: default_check(closed_on),
            months: CHECK_AFTER_MONTHS,
        }
    }
}

/// What Follow up offers now: a reminder, a complaint, and from when the
/// complaint is suggested. The list and the request both read it (MOD-069).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Offers {
    pub can_remind: bool,
    pub can_complain: bool,
    pub complain_from: Option<Date>,
}

/// What Follow up offers a sent request under a law with this status (DR-12, DR-13).
pub(super) fn offers(status: Status, late: bool, events: &[Event]) -> Offers {
    let sorted = ordered(events);
    let last = |kind| sorted.iter().rev().find(|event| event.kind == kind);
    let reminder = last(EventKind::ReminderSent);
    let open = closed_of(events).is_none();
    let part = status == Status::AnsweredInPart;
    Offers {
        // An extension the user doubts can be answered with a reminder too (dr-requests-extended).
        can_remind: open && reminder.is_none() && (late || part || status == Status::Extended),
        can_complain: open
            && last(EventKind::ComplaintSent).is_none()
            // "Complain now instead" is offered wherever a reminder is (decided 2026-11-05).
            && (late || part || matches!(status, Status::Refused | Status::Extended)),
        complain_from: reminder.map(|event| event.on.add_days(COMPLAIN_AFTER_DAYS)),
    }
}

/// How a request was closed (DR-14).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum CloseOutcome {
    Done,
    GivenUp,
}

impl CloseOutcome {
    fn as_str(self) -> &'static str {
        match self {
            CloseOutcome::Done => "done",
            CloseOutcome::GivenUp => "given-up",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        [CloseOutcome::Done, CloseOutcome::GivenUp]
            .into_iter()
            .find(|outcome| outcome.as_str() == text)
    }
}

/// When and how a request was closed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Closed {
    pub outcome: CloseOutcome,
    pub on: Date,
    pub note: String,
}

/// One thing a regulator usually wants with a complaint, and whether Downlink kept a copy (DR-13).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    pub what: String,
    /// Downlink has the letter as sent. Otherwise the user keeps it, or there is none.
    pub kept: bool,
    /// A line on where it is, such as "You keep their reply".
    pub note: String,
}

/// What the Follow up stage shows for one request (DR-12 to DR-15).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FollowView {
    /// The reminder, filled in from the request, for the user to edit and send.
    pub reminder: String,
    /// The complaint, filled in from the request's history.
    pub complaint: String,
    pub reminded_on: Option<Date>,
    pub complained_on: Option<Date>,
    pub complaint_reference: Option<String>,
    /// From this day the complaint is suggested, two weeks after the reminder.
    pub complain_from: Option<Date>,
    /// A reminder is offered: late, extended, or answered in part, and none sent yet.
    pub can_remind: bool,
    /// A complaint is offered: late, refused, extended, or answered in part, and none sent yet.
    pub can_complain: bool,
    /// The regulator for where the user lives now (DR-02).
    pub regulator: Option<RegulatorView>,
    pub attachments: Vec<Attachment>,
    pub closed: Option<Closed>,
    /// The check after a closed erasure, when one is set (DR-15).
    pub check_on: Option<Date>,
    /// The request asked for erasure, so closing it as done offers a check.
    pub erasure: bool,
}

impl FollowView {
    /// For a request not sent, or kept by hand: no letters, but it can still be closed (DR-14).
    pub(super) fn empty(check_on: Option<Date>, erasure: bool, closed: Option<Closed>) -> Self {
        FollowView {
            reminder: String::new(),
            complaint: String::new(),
            reminded_on: None,
            complained_on: None,
            complaint_reference: None,
            complain_from: None,
            can_remind: false,
            can_complain: false,
            regulator: None,
            attachments: Vec::new(),
            closed,
            check_on,
            erasure,
        }
    }
}

/// Everything a follow-up letter needs from the request.
pub(super) struct Source<'a> {
    pub law: &'a Law,
    pub company: &'a str,
    pub contact: Option<&'a str>,
    pub rights: &'a [RightId],
    pub details: &'a Details,
    pub sent: Date,
    pub sent_by: SentBy,
    pub deadline: Option<&'a Deadline>,
    pub status: Status,
    pub late: bool,
    pub events: &'a [Event],
    pub answer_items: &'a [String],
    pub regulator: Option<&'a RegulatorView>,
    pub today: Date,
}

/// The follow-up view for a sent request under a law.
pub(super) fn follow_view(source: &Source<'_>, check_on: Option<Date>) -> FollowView {
    let last = |kind| {
        ordered(source.events)
            .into_iter()
            .rfind(|event| event.kind == kind)
            .cloned()
    };
    let reminder = last(EventKind::ReminderSent);
    let complaint = last(EventKind::ComplaintSent);
    let offered = offers(source.status, source.late, source.events);
    FollowView {
        reminder: reminder_letter(source),
        complaint: complaint_letter(source),
        reminded_on: reminder.as_ref().map(|event| event.on),
        complained_on: complaint.as_ref().map(|event| event.on),
        complaint_reference: complaint.and_then(|event| event.value),
        complain_from: offered.complain_from,
        can_remind: offered.can_remind,
        can_complain: offered.can_complain,
        regulator: source.regulator.cloned(),
        attachments: attachments(source),
        closed: closed_of(source.events),
        check_on,
        erasure: source.rights.contains(&RightId::Erasure),
    }
}

/// The latest close, unless the request was reopened after it.
pub(super) fn closed_of(events: &[Event]) -> Option<Closed> {
    let mut closed = None;
    for event in ordered(events) {
        match event.kind {
            EventKind::Closed => {
                closed = Some(Closed {
                    outcome: event
                        .value
                        .as_deref()
                        .and_then(CloseOutcome::parse)
                        .unwrap_or(CloseOutcome::Done),
                    on: event.on,
                    note: event.note.clone(),
                })
            }
            EventKind::Reopened => closed = None,
            _ => {}
        }
    }
    closed
}

/// What was asked, as a letter says it after "for": to the company from each
/// right's `asked`, or to the regulator from its `complained` (E2E-009).
fn asked(source: &Source<'_>, to_regulator: bool) -> String {
    let phrases: Vec<&str> = source
        .law
        .rights
        .iter()
        .filter(|right| source.rights.contains(&right.id))
        .map(|right| {
            if to_regulator {
                right.complained.as_str()
            } else {
                right.asked.as_str()
            }
        })
        .collect();
    phrases.join(", and for ")
}

/// "29 Sep 2026", as the history lines in a complaint give it.
fn short_date(date: Date) -> String {
    let full = long_date(date);
    let mut parts = full.splitn(3, ' ');
    let (day, month, year) = (
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
    );
    format!("{day} {} {year}", &month[..month.len().min(3)])
}

/// "29 Sep", as the attachments list gives it (dr-requests-complaint).
fn day_month(date: Date) -> String {
    short_date(date)
        .rsplit_once(' ')
        .map(|(day, _)| day.to_owned())
        .unwrap_or_default()
}

/// What the company did wrong, after "which", for the complaint's first line.
fn wrong(source: &Source<'_>) -> &'static str {
    match source.status {
        Status::Refused => "refused",
        Status::AnsweredInPart => "answered only part of",
        _ => "has not answered",
    }
}

fn articles(source: &Source<'_>) -> String {
    let names: Vec<&str> = source
        .law
        .rights
        .iter()
        .filter(|right| source.rights.contains(&right.id))
        .map(|right| right.article.as_str())
        .collect();
    match names.as_slice() {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// What went wrong, as one or two sentences in the reminder.
fn problem(source: &Source<'_>) -> String {
    let events = ordered(source.events);
    let answered = events
        .iter()
        .rev()
        .find(|event| event.kind == EventKind::Answered);
    let refused = events
        .iter()
        .rev()
        .find(|event| event.kind == EventKind::Refused);
    if let (Status::Refused, Some(refused)) = (source.status, refused) {
        let reason = refused
            .value
            .as_deref()
            .map(|why| format!(", saying: \"{why}\""))
            .unwrap_or_default();
        return format!("On {} you refused it{reason}.", long_date(refused.on));
    }
    // The reminder names the due date whatever went wrong (DR-12, E2E-008).
    let due = source
        .deadline
        .and_then(|line| line.due)
        .map(|due| format!("The law gave you until {} to answer. ", long_date(due)))
        .unwrap_or_default();
    if let (Status::AnsweredInPart, Some(answered)) = (source.status, answered) {
        return format!(
            "{due}You answered on {}, but left out {}.",
            long_date(answered.on),
            missing(source, answered).join(", ").to_lowercase()
        );
    }
    format!("{due}I have not had an answer.")
}

/// The full answer's things that did not come in this answer.
fn missing<'a>(source: &Source<'a>, answered: &Event) -> Vec<&'a str> {
    let came = ticks(answered.value.as_deref());
    source
        .answer_items
        .iter()
        .enumerate()
        .filter(|(index, _)| !came.contains(&(*index as u32)))
        .map(|(_, item)| item.as_str())
        .collect()
}

fn fill(template: &str, source: &Source<'_>) -> String {
    let name = name_or_blank(source.details);
    let account = if source.details.account.trim().is_empty() {
        "[your address]"
    } else {
        source.details.account.trim()
    };
    template
        .trim()
        .replace("{company}", source.company)
        .replace(
            "{company_contact}",
            &source
                .contact
                .map(|to| format!(" at {to}"))
                .unwrap_or_default(),
        )
        .replace("{sent_date}", &long_date(source.sent))
        .replace("{articles}", &articles(source))
        .replace("{asked}", &asked(source, false))
        .replace("{complained}", &asked(source, true))
        .replace("{wrong}", wrong(source))
        .replace("{problem}", &problem(source))
        .replace("{history}", &history(source))
        // A name that starts "The" reads "Dear Information Commissioner's Office".
        .replace(
            "{regulator}",
            source
                .regulator
                .map(|r| r.name.strip_prefix("The ").unwrap_or(&r.name))
                .unwrap_or("[the regulator]"),
        )
        // A reference the company gave goes in each later letter to them (DR-10, E2E-007).
        .replace("{reference_line}", &reference_line(source, false))
        .replace("{company_reference_line}", &reference_line(source, true))
        .replace("{account}", account)
        .replace("{name}", &name)
}

/// The reference line from the law file, "\nMy reference with you: X" for the
/// company or "with Kestrel Bank" for the regulator, or nothing when none is kept.
fn reference_line(source: &Source<'_>, to_regulator: bool) -> String {
    let reference = source.details.reference.trim();
    if reference.is_empty() {
        return String::new();
    }
    let letter = &source.law.letter;
    let line = if to_regulator {
        letter
            .reference_regulator
            .replace("{company}", source.company)
    } else {
        letter.reference.clone()
    };
    format!("\n{}", line.replace("{reference}", reference))
}

pub(super) fn reminder_letter(source: &Source<'_>) -> String {
    fill(&source.law.letter.reminder, source)
}

pub(super) fn complaint_letter(source: &Source<'_>) -> String {
    fill(&source.law.letter.complaint, source)
}

/// Each date in the request's history, one line each, in date order (DR-13).
fn history(source: &Source<'_>) -> String {
    let way = match source.sent_by {
        SentBy::Email => "by email",
        SentBy::Form => "through their web form",
        SentBy::Post => "by post",
    };
    let to = source
        .contact
        .map(|to| format!(" to {to}"))
        .unwrap_or_default();
    let mut lines = vec![(source.sent, format!("I sent the request {way}{to}."))];
    for event in ordered(source.events) {
        let line = match event.kind {
            EventKind::Acknowledged => Some("They acknowledged it.".to_owned()),
            EventKind::IdAsked => Some("They asked for proof of who I am.".to_owned()),
            EventKind::ProofSent => Some("I sent proof of who I am.".to_owned()),
            EventKind::IdReplySent => {
                Some("I replied that the proof they asked for was more than they need.".to_owned())
            }
            EventKind::Extended => Some("They said they needed more time.".to_owned()),
            EventKind::Answered => Some(if missing(source, event).is_empty() {
                "They answered.".to_owned()
            } else {
                format!(
                    "They answered in part, leaving out {}.",
                    missing(source, event).join(", ").to_lowercase()
                )
            }),
            // What they gave as the reason goes to the regulator too (DR-13, E2E-009).
            EventKind::Refused => Some(match event.value.as_deref() {
                Some(why) if !why.trim().is_empty() => {
                    format!("They refused, saying: \"{}\".", why.trim())
                }
                _ => "They refused.".to_owned(),
            }),
            EventKind::ReminderSent => Some("I sent a reminder.".to_owned()),
            _ => None,
        };
        if let Some(line) = line {
            lines.push((event.on, line));
        }
    }
    if source.late {
        if let Some(due) = source.deadline.and_then(|line| line.due) {
            // A late answer in part still owes the rest (E2E-004).
            let (passed, still) = if source.status == Status::AnsweredInPart {
                (
                    "The deadline passed without the rest.",
                    "Still not the rest.",
                )
            } else {
                ("The deadline passed with no answer.", "Still no answer.")
            };
            lines.push((due, passed.to_owned()));
            lines.push((source.today, still.to_owned()));
        }
    }
    lines.sort_by_key(|(on, _)| *on);
    lines
        .into_iter()
        .map(|(on, line)| format!("{}: {line}", short_date(on)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// What a regulator usually wants attached, and which Downlink kept (DR-13).
fn attachments(source: &Source<'_>) -> Vec<Attachment> {
    let events = ordered(source.events);
    let reminder = events
        .iter()
        .rev()
        .find(|event| event.kind == EventKind::ReminderSent);
    let replied = events.iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Answered
                | EventKind::Refused
                | EventKind::Extended
                | EventKind::Acknowledged
        )
    });
    let kept = "Downlink kept it. Save it to attach.";
    vec![
        Attachment {
            what: format!("Your request, as sent on {}", day_month(source.sent)),
            kept: true,
            note: kept.into(),
        },
        match reminder {
            Some(sent) => Attachment {
                what: format!("Your reminder, as sent on {}", day_month(sent.on)),
                kept: true,
                note: kept.into(),
            },
            None => Attachment {
                what: "A reminder".into(),
                kept: false,
                note: "You did not send one. It is not required.".into(),
            },
        },
        Attachment {
            what: format!("Any reply from {}", source.company),
            kept: false,
            note: if replied {
                "You keep replies yourself."
            } else {
                "None came. You keep replies yourself."
            }
            .into(),
        },
    ]
}

/// Close a sent request as done or given up, with an optional note and, for
/// an erasure closed as done, the day to check again (DR-14, DR-15).
pub fn close(
    ctx: &PluginContext,
    id: u32,
    outcome: CloseOutcome,
    note: &str,
    check_on: Option<Date>,
    today: Date,
) -> Result<RequestView, PluginError> {
    let view = request(ctx, id, today)?;
    if view.sent_on.is_none() {
        return Err(PluginError::Other("Mark the letter sent first.".into()));
    }
    if view.status == Status::Closed {
        return Err(PluginError::Other("This request is already closed.".into()));
    }
    let check = match (outcome, view.follow.erasure, check_on) {
        (CloseOutcome::Done, true, Some(day)) if day <= today => {
            return Err(PluginError::Other(
                "Pick a day after today for the check.".into(),
            ))
        }
        (CloseOutcome::Done, true, day) => day,
        _ => None,
    };
    // The close and its check go in together, or neither does (ERR-012).
    ctx.with_db(|conn| {
        let tx = conn.unchecked_transaction()?;
        insert_event(
            &tx,
            id,
            EventKind::Closed,
            today,
            note,
            Some(outcome.as_str()),
            None,
        )?;
        set_check_day(&tx, id, check)?;
        tx.commit()?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// Open a closed request again. It goes back to the status it had (DR-14).
pub fn reopen(ctx: &PluginContext, id: u32, today: Date) -> Result<RequestView, PluginError> {
    let view = request(ctx, id, today)?;
    if view.status != Status::Closed {
        return Err(PluginError::Other("This request is not closed.".into()));
    }
    ctx.with_db(|conn| {
        let tx = conn.unchecked_transaction()?;
        insert_event(&tx, id, EventKind::Reopened, today, "", None, None)?;
        set_check_day(&tx, id, None)?;
        tx.commit()?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// Move the check after a closed erasure, or drop it with None (DR-15).
pub fn set_check(
    ctx: &PluginContext,
    id: u32,
    check_on: Option<Date>,
    today: Date,
) -> Result<RequestView, PluginError> {
    let view = request(ctx, id, today)?;
    let done_erasure = view.follow.erasure
        && view
            .follow
            .closed
            .as_ref()
            .is_some_and(|closed| closed.outcome == CloseOutcome::Done);
    if !done_erasure {
        return Err(PluginError::Other(
            "Only an erasure closed as done has a check.".into(),
        ));
    }
    if check_on.is_some_and(|day| day < today) {
        return Err(PluginError::Other(
            "The check cannot be before today.".into(),
        ));
    }
    ctx.with_db(|conn| set_check_day(conn, id, check_on))?;
    request(ctx, id, today)
}

/// The check's new access request to the same company, with the details
/// filled in. The check is done, so it is dropped (DR-15).
pub fn check_again(ctx: &PluginContext, id: u32, today: Date) -> Result<RequestView, PluginError> {
    let lives = crate::residence(ctx)?;
    // The new request, what it asks, and dropping the check go in together (ERR-012).
    let fresh = ctx.with_db(|conn| {
        let tx = conn.unchecked_transaction()?;
        let company = stored(&tx, id)?.company_id;
        let fresh = insert_request(&tx, lives.as_ref(), company, today)?;
        tx.execute(
            "UPDATE request SET rights = ?2 WHERE id = ?1",
            params![fresh, rights_text(&[RightId::Access])],
        )?;
        set_check_day(&tx, id, None)?;
        tx.commit()?;
        Ok(fresh)
    })?;
    request(ctx, fresh, today)
}

fn set_check_day(conn: &Connection, id: u32, check_on: Option<Date>) -> Result<(), PluginError> {
    conn.execute(
        "UPDATE request SET check_on = ?2 WHERE id = ?1",
        params![id, check_on.map(|day| day.to_string())],
    )?;
    Ok(())
}

/// The default check: six months after closing, the month-end case kept by `add_months`.
pub fn default_check(closed_on: Date) -> Date {
    closed_on.add_months(CHECK_AFTER_MONTHS)
}
