//! Following a request up: the reminder, the complaint to the regulator,
//! closing and reopening, and the check after an erasure (DR-12 to DR-15).
//! The letters themselves are in `follow_letters`.

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::follow_letters::{attachments, complaint_letter, reminder_letter, Source};
use super::insert_request;
use super::progress::{ordered, Event, EventKind, Status};
use super::store::{self, insert_event, stored};
use super::view::{request, RequestView};
use crate::dates::Date;
use crate::laws::RightId;
use crate::residence::RegulatorView;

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
/// The complaint is suggested `wait_days` after the reminder: the law's
/// `complaint_wait_days`, 14 under the GDPR and 30 in the UK (D-DR-079).
pub(super) fn offers(status: Status, late: bool, events: &[Event], wait_days: u32) -> Offers {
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
        complain_from: reminder.map(|event| event.on.add_days(i64::from(wait_days))),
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
    /// The complaint, filled in from the request's history, or the user's kept edit.
    pub complaint: String,
    /// The complaint holds the user's edit, kept before sending (DR-13).
    pub complaint_edited: bool,
    pub reminded_on: Option<Date>,
    pub complained_on: Option<Date>,
    pub complaint_reference: Option<String>,
    /// From this day the complaint is suggested: the law's wait after the reminder (D-DR-079).
    pub complain_from: Option<Date>,
    /// A reminder is offered: late, extended, or answered in part, and none sent yet.
    pub can_remind: bool,
    /// A complaint is offered: late, refused, extended, or answered in part, and none sent yet.
    pub can_complain: bool,
    /// A reminder was sent and the request is open, so another can be sent
    /// by hand; the plugin suggests only one (DR-12).
    pub remind_again: bool,
    /// The request is sent and open with no complaint yet, so one can be
    /// started at any time, suggested or not (DR-12).
    pub complain_any: bool,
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
            complaint_edited: false,
            reminded_on: None,
            complained_on: None,
            complaint_reference: None,
            complain_from: None,
            can_remind: false,
            can_complain: false,
            remind_again: false,
            complain_any: false,
            regulator: None,
            attachments: Vec::new(),
            closed,
            check_on,
            erasure,
        }
    }
}

/// The follow-up view for a sent request kept by hand: a plain reminder,
/// offered any time while it is open and not answered, and never a complaint.
/// With no due date it is never late, so the list suggests nothing (DR-07, D-DR-062).
pub(super) fn hand_follow_view(
    empty: FollowView,
    reminder: String,
    status: Status,
    events: &[Event],
) -> FollowView {
    let reminded = ordered(events)
        .into_iter()
        .rfind(|event| event.kind == EventKind::ReminderSent)
        .map(|event| event.on);
    let open = empty.closed.is_none() && status != Status::AnsweredInFull;
    FollowView {
        reminder,
        reminded_on: reminded,
        can_remind: open && reminded.is_none(),
        remind_again: open && reminded.is_some(),
        ..empty
    }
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
    let offered = offers(
        source.status,
        source.late,
        source.events,
        source.law.rule.complaint_wait_days,
    );
    FollowView {
        reminder: reminder_letter(source),
        complaint: complaint_letter(source),
        complaint_edited: false,
        reminded_on: reminder.as_ref().map(|event| event.on),
        complained_on: complaint.as_ref().map(|event| event.on),
        complaint_reference: complaint.as_ref().and_then(|event| event.value.clone()),
        complain_from: offered.complain_from,
        can_remind: offered.can_remind,
        can_complain: offered.can_complain,
        remind_again: closed_of(source.events).is_none() && reminder.is_some(),
        complain_any: closed_of(source.events).is_none() && complaint.is_none(),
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
    ctx.with_tx(|tx| {
        insert_event(
            tx,
            id,
            EventKind::Closed,
            today,
            note,
            Some(outcome.as_str()),
            None,
        )?;
        store::set_check_day(tx, id, check)?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// Open a closed request again. It goes back to the status it had, and an
/// erasure keeps its check date (DR-14, DR-15). It waits, and says why,
/// while another open request of the same kind is with that company.
pub fn reopen(ctx: &PluginContext, id: u32, today: Date) -> Result<RequestView, PluginError> {
    let view = request(ctx, id, today)?;
    if view.status != Status::Closed {
        return Err(PluginError::Other("This request is not closed.".into()));
    }
    if let Some(right) = super::open_of_kind(ctx, view.company.id, id, &view.rights, today)? {
        return Err(PluginError::Other(format!(
            "Another open request for {} is with this company. Close it first, or keep this one closed.",
            right.plain()
        )));
    }
    ctx.with_db(|conn| insert_event(conn, id, EventKind::Reopened, today, "", None, None))?;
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
    ctx.with_db(|conn| store::set_check_day(conn, id, check_on))?;
    request(ctx, id, today)
}

/// The check's new access request to the same company, with the details
/// filled in. The check is done, so it is dropped (DR-15).
pub fn check_again(ctx: &PluginContext, id: u32, today: Date) -> Result<RequestView, PluginError> {
    // One open request of each kind to a company, as set_rights and reopen keep (MOD-184).
    let view = request(ctx, id, today)?;
    if super::open_of_kind(ctx, view.company.id, id, &[RightId::Access], today)?.is_some() {
        return Err(PluginError::Other(
            "An open request for a copy of your data is already with this company. Open that one instead.".into(),
        ));
    }
    let lives = crate::residence(ctx)?;
    // The new request, what it asks, and dropping the check go in together (ERR-012).
    let fresh = ctx.with_tx(|tx| {
        let company = stored(tx, id)?.company_id;
        let fresh = insert_request(tx, lives.as_ref(), company, today)?;
        store::set_rights(tx, fresh, &[RightId::Access], "")?;
        store::set_check_day(tx, id, None)?;
        Ok(fresh)
    })?;
    request(ctx, fresh, today)
}

/// The default check: six months after closing, the month-end case kept by `add_months`.
pub fn default_check(closed_on: Date) -> Date {
    closed_on.add_months(CHECK_AFTER_MONTHS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::day;

    #[test]
    fn the_complaint_is_suggested_after_the_law_s_wait() {
        // DR-12.4 (D-DR-079): a reminder on 30 April, day 14 counting from it.
        let reminder = [Event {
            id: 1,
            kind: EventKind::ReminderSent,
            on: day("2026-04-30"),
            note: String::new(),
            value: None,
            letter: None,
        }];
        let gdpr = offers(Status::Sent, true, &reminder, 14);
        assert_eq!(gdpr.complain_from, Some(day("2026-05-14")));
        let uk = offers(Status::Sent, true, &reminder, 30);
        assert_eq!(uk.complain_from, Some(day("2026-05-30")));
    }
}
