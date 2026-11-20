//! The record as CSV (DR-16): one row per request, every request or the ones
//! a removal takes. Each row holds what was asked, the dates and status, the
//! history in date order with the user's notes, and each letter as sent in
//! its own column, so no cell passes a spreadsheet's 32,767-character limit
//! (decided 2026-11-05). The file goes only to the path the user picked.

use std::io::Write;

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Deserialize;
use specta::Type;

use crate::companies::mine::Contact;
use crate::dates::Date;
use crate::requests::{
    request, requests, CloseOutcome, Event, EventKind, RequestView, SentBy, Status,
};

/// The save target the user picks for Export.
pub const EXPORT_FILE: &str = "export-file";

/// What goes in an export or a removal: one request, or a company with all its requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[serde(rename = "DownlinkTarget")]
pub enum Target {
    Request { id: u32 },
    Company { id: u32 },
}

const HEADER: &str = "Company,Contact,Asked for,Correction,Law,Status,Sent on,Sent by,Received on,Due,Reference,My name,My account,Check again on,History,Letter as sent,Reminder as sent,Complaint as sent";

/// Write the requests to the file the user picked under [`EXPORT_FILE`]. None is every request.
pub fn write_export(
    ctx: &PluginContext,
    target: Option<Target>,
    today: Date,
) -> Result<(), PluginError> {
    let text = export(ctx, target, today)?;
    ctx.save_file(EXPORT_FILE, |out| Ok(out.write_all(text.as_bytes())?))
}

/// The requests as CSV per RFC 4180, in the Requests list's order.
pub fn export(
    ctx: &PluginContext,
    target: Option<Target>,
    today: Date,
) -> Result<String, PluginError> {
    let mut out = format!("{HEADER}\r\n");
    for row in requests(ctx, today)? {
        let Some(id) = row.request else { continue };
        let wanted = match target {
            None => true,
            Some(Target::Request { id: one }) => one == id,
            Some(Target::Company { id: company }) => company == row.company.id,
        };
        if !wanted {
            continue;
        }
        let view = request(ctx, id, today)?;
        let cells = line(&view, &row.asked, row.late_days);
        out.push_str(
            &cells
                .iter()
                .map(|cell| csv_cell(cell))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push_str("\r\n");
    }
    Ok(out)
}

fn line(view: &RequestView, asked: &[String], late_days: Option<i32>) -> Vec<String> {
    let date = |day: Option<Date>| day.map(|day| day.to_string()).unwrap_or_default();
    let letter_of = |kind: EventKind| {
        view.events
            .iter()
            .filter(|event| event.kind == kind)
            .filter_map(|event| event.letter.clone())
            .collect::<Vec<_>>()
            .join("\n\n")
    };
    let letter = match view.sent_on {
        Some(_) => view.letter.clone(),
        None if view.rights.is_empty() => String::new(),
        None => format!("Not sent yet.\n{}", view.letter),
    };
    vec![
        view.company.name.clone(),
        contact(&view.company.contact),
        asked.join("; "),
        view.correction.clone(),
        view.law.clone().unwrap_or_else(|| "By hand".into()),
        status(view, late_days),
        date(view.sent_on),
        view.sent_by.map(sent_by).unwrap_or_default().into(),
        date(view.deadline.as_ref().map(|line| line.received)),
        date(view.deadline.as_ref().and_then(|line| line.due)),
        view.details.reference.clone(),
        // Every field kept goes in the file, the details too (DR-16).
        view.details.name.clone(),
        view.details.account.clone(),
        date(view.follow.check_on),
        history(view),
        letter,
        letter_of(EventKind::ReminderSent),
        letter_of(EventKind::ComplaintSent),
    ]
}

fn contact(contact: &Contact) -> String {
    [&contact.email, &contact.form, &contact.postal]
        .into_iter()
        .flatten()
        .filter(|value| !value.trim().is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join("; ")
}

fn sent_by(by: SentBy) -> &'static str {
    match by {
        SentBy::Email => "Email",
        SentBy::Form => "Form",
        SentBy::Post => "Post",
    }
}

fn status(view: &RequestView, late_days: Option<i32>) -> String {
    let words = match view.status {
        Status::Closed => match view.follow.closed.as_ref().map(|closed| closed.outcome) {
            Some(CloseOutcome::GivenUp) => "Closed: given up",
            _ => "Closed as done",
        },
        status => status_words(status),
    };
    match late_days {
        Some(days) if days > 0 => format!("{words}, late by {days} days"),
        _ => words.to_owned(),
    }
}

/// A status in the Wait page's words (D-DR-066); the export says how a
/// request closed where the page says only Closed.
fn status_words(status: Status) -> &'static str {
    match status {
        Status::NotSent => "Not sent",
        Status::Sent => "Sent",
        Status::Acknowledged => "Acknowledged",
        Status::WaitingOnId => "Waiting on your ID",
        Status::Extended => "Extended",
        Status::AnsweredInFull => "Answered in full",
        Status::AnsweredInPart => "Answered in part",
        Status::Refused => "Refused",
        Status::Closed => "Closed",
    }
}

/// One line per thing that happened, in date order and, on one day, the order
/// entered. The letter going comes first on its day.
fn history(view: &RequestView) -> String {
    let mut events: Vec<&Event> = view.events.iter().collect();
    events.sort_by_key(|event| (event.on, event.id));
    let sent = view.sent_on.map(|on| {
        let by = view
            .sent_by
            .map(|by| format!(" by {}", sent_by(by).to_lowercase()));
        format!("{on} Letter sent{}.", by.unwrap_or_default())
    });
    sent.into_iter()
        .chain(
            events
                .into_iter()
                .map(|event| format!("{} {}", event.on, event_words(view, event))),
        )
        .collect::<Vec<_>>()
        .join("\n")
}

fn event_words(view: &RequestView, event: &Event) -> String {
    let answer = view
        .answers
        .iter()
        .find(|count| count.event == event.id)
        .filter(|count| !count.full)
        .map(|count| (count.came, count.of));
    let what = event_line(
        event.kind,
        event.value.as_deref().unwrap_or_default(),
        event.letter.as_deref(),
        answer,
    );
    match event.note.trim() {
        "" => what,
        note => format!("{what} Note: {note}"),
    }
}

/// One event in the Wait timeline's words (D-DR-066), with its date as
/// written in `value`. `answer` is what came of how many, for a part answer,
/// and `undone` the kind an undo took back. `history-lines.txt` holds the
/// timeline to the same words.
fn event_line(
    kind: EventKind,
    value: &str,
    undone: Option<&str>,
    answer: Option<(u32, u32)>,
) -> String {
    match kind {
        EventKind::Acknowledged if !value.is_empty() => format!("Acknowledged. Reference {value}."),
        EventKind::Acknowledged => "Acknowledged.".into(),
        EventKind::IdAsked => "Asked for my ID.".into(),
        EventKind::ProofSent => "Proof sent. The deadline started again.".into(),
        EventKind::IdReplySent => "Replied that the proof asked for is too much.".into(),
        EventKind::Extended if !value.is_empty() => format!("Claimed more time, to {value}."),
        EventKind::Extended => "Claimed more time.".into(),
        EventKind::Answered => match answer {
            Some((came, of)) => format!("Answered in part: {came} of {of}."),
            None => "Answered in full.".into(),
        },
        EventKind::Refused if !value.is_empty() => format!("Refused: \"{value}\"."),
        EventKind::Refused => "Refused.".into(),
        EventKind::ReminderSent => "Reminder sent.".into(),
        EventKind::ComplaintSent if !value.is_empty() => {
            format!("Complaint sent to the regulator. Reference {value}.")
        }
        EventKind::ComplaintSent => "Complaint sent to the regulator.".into(),
        EventKind::RegulatorReplied => "The regulator replied.".into(),
        EventKind::Closed if value == "given-up" => "Closed: given up.".into(),
        EventKind::Closed => "Closed as done.".into(),
        EventKind::Reopened => "Reopened.".into(),
        EventKind::Undone => format!("Undid: {}.", undone_words(undone)),
    }
}

/// What an undo took back, from the kind it stored, such as "reminder-sent".
fn undone_words(kind: Option<&str>) -> &'static str {
    match kind.unwrap_or_default() {
        "acknowledged" => "acknowledged",
        "id-asked" => "asked for my ID",
        "proof-sent" => "proof sent",
        "id-reply-sent" => "the reply about proof",
        "extended" => "more time claimed",
        "answered" => "the answer",
        "refused" => "refused",
        "reminder-sent" => "reminder sent",
        "complaint-sent" => "complaint sent",
        "regulator-replied" => "the regulator's reply",
        _ => "a change",
    }
}

/// One CSV cell. A cell a spreadsheet would run as a formula gets a leading
/// quote mark. Copied from Uplink's export until a third user needs it.
fn csv_cell(value: &str) -> String {
    let mut value = value.to_owned();
    if value.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        value.insert(0, '\'');
    }
    if value.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::laws::RightId;
    use crate::requests::{mark, set_rights, start_request};
    use crate::test_support::{add, day, noted, sent};
    use crate::{installed, set_residence, ID};

    /// Every event kind and status. A new one fails to compile in `listed`
    /// until it is here and in `history-lines.txt`.
    const KINDS: [EventKind; 13] = [
        EventKind::Acknowledged,
        EventKind::IdAsked,
        EventKind::ProofSent,
        EventKind::IdReplySent,
        EventKind::Extended,
        EventKind::Answered,
        EventKind::Refused,
        EventKind::ReminderSent,
        EventKind::ComplaintSent,
        EventKind::RegulatorReplied,
        EventKind::Closed,
        EventKind::Reopened,
        EventKind::Undone,
    ];
    const STATUSES: [Status; 9] = [
        Status::NotSent,
        Status::Sent,
        Status::Acknowledged,
        Status::WaitingOnId,
        Status::Extended,
        Status::AnsweredInFull,
        Status::AnsweredInPart,
        Status::Refused,
        Status::Closed,
    ];
    #[allow(dead_code)]
    fn listed(kind: EventKind, status: Status) {
        match kind {
            EventKind::Acknowledged
            | EventKind::IdAsked
            | EventKind::ProofSent
            | EventKind::IdReplySent
            | EventKind::Extended
            | EventKind::Answered
            | EventKind::Refused
            | EventKind::ReminderSent
            | EventKind::ComplaintSent
            | EventKind::RegulatorReplied
            | EventKind::Closed
            | EventKind::Reopened
            | EventKind::Undone => {}
        }
        match status {
            Status::NotSent
            | Status::Sent
            | Status::Acknowledged
            | Status::WaitingOnId
            | Status::Extended
            | Status::AnsweredInFull
            | Status::AnsweredInPart
            | Status::Refused
            | Status::Closed => {}
        }
    }

    /// The kebab-case name a kind or status has in the bindings.
    fn name(value: impl serde::Serialize) -> String {
        #[derive(serde::Serialize)]
        struct Named<T> {
            n: T,
        }
        let text = toml::to_string(&Named { n: value }).unwrap();
        text.trim()
            .trim_start_matches("n = ")
            .trim_matches('"')
            .to_owned()
    }

    /// D-DR-066, MOD-185: the export words each status and event as the Wait
    /// timeline does; progressLines.test.ts checks the timeline against the
    /// same file.
    #[test]
    fn the_export_words_history_as_the_timeline_does() {
        let golden = include_str!("../tests/history-lines.txt");
        let rows: Vec<Vec<&str>> = golden
            .lines()
            .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
            .map(|line| line.splitn(4, '|').map(str::trim).collect())
            .collect();
        let mut kinds = std::collections::BTreeSet::new();
        let mut statuses = std::collections::BTreeSet::new();
        for row in &rows {
            let [what, kind, value, words] = row[..] else {
                panic!("{row:?}")
            };
            if what == "status" {
                let status = STATUSES.into_iter().find(|s| name(s) == kind).expect(kind);
                assert_eq!(status_words(status), words, "{kind}");
                statuses.insert(kind);
                continue;
            }
            let event = KINDS.into_iter().find(|k| name(k) == kind).expect(kind);
            let (value, undone, answer) = match event {
                EventKind::Answered => {
                    let part = value
                        .split_once('/')
                        .map(|(came, of)| (came.parse().unwrap(), of.parse().unwrap()));
                    ("", None, part)
                }
                EventKind::Undone => ("", Some(value).filter(|v| !v.is_empty()), None),
                _ => (value, None, None),
            };
            assert_eq!(
                event_line(event, value, undone, answer),
                words.replace("{date}", value),
                "{kind} {value}"
            );
            kinds.insert(kind);
        }
        assert_eq!(kinds.len(), KINDS.len(), "every event kind has a line");
        assert_eq!(statuses.len(), STATUSES.len(), "every status has its words");
    }

    /// RFC 4180 back into rows, to prove the file round-trips.
    fn parse(text: &str) -> Vec<Vec<String>> {
        let (mut rows, mut row, mut cell) = (Vec::new(), Vec::new(), String::new());
        let (mut quoted, mut chars) = (false, text.chars().peekable());
        while let Some(c) = chars.next() {
            match (quoted, c) {
                (true, '"') if chars.peek() == Some(&'"') => {
                    chars.next();
                    cell.push('"');
                }
                (true, '"') => quoted = false,
                (true, c) => cell.push(c),
                (false, '"') => quoted = true,
                (false, ',') => row.push(std::mem::take(&mut cell)),
                (false, '\r') if chars.peek() == Some(&'\n') => {
                    chars.next();
                    row.push(std::mem::take(&mut cell));
                    rows.push(std::mem::take(&mut row));
                }
                (false, c) => cell.push(c),
            }
        }
        rows
    }

    #[test]
    fn the_export_holds_every_request_as_sent_in_date_order() {
        // DR-16.3, DR-16.1, DR-16.2, R-DR-38, R-DR-80
        // DS-DR-13 with X1 to X13: quoting, formulas, scripts, long letters, out-of-order events.
        let (dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "GB", None).unwrap();
        let tricky = add(&ctx, "=SUM(A1)");
        let letter = "Dear team,\r\nI ask for \"a copy\", please.\nΚαλημέρα مرحبا 🚀 e\u{301}\nDLCANARY-D13-1";
        let id = sent(&ctx, tricky, letter, "+44 ref");
        let today = day("2026-03-01");
        let mut extended = noted(
            EventKind::Extended,
            "2026-01-20",
            "@ they need more time",
            None,
        );
        extended.value = Some("2026-04-05".into());
        mark(&ctx, id, &extended, today).unwrap();
        // Entered after, dated before: the export puts it first.
        mark(
            &ctx,
            id,
            &noted(
                EventKind::Acknowledged,
                "2026-01-10",
                "DLCANARY-D13-2",
                None,
            ),
            today,
        )
        .unwrap();
        let long = |n: &str| format!("{n} {}", "x".repeat(20_000));
        mark(
            &ctx,
            id,
            &noted(
                EventKind::ReminderSent,
                "2026-01-25",
                "",
                Some(long("Reminder")),
            ),
            today,
        )
        .unwrap();
        mark(
            &ctx,
            id,
            &noted(
                EventKind::ComplaintSent,
                "2026-01-25",
                "",
                Some(long("Complaint")),
            ),
            today,
        )
        .unwrap();
        let plain = add(&ctx, "Lumen Grocer");
        let draft = start_request(&ctx, plain, today).unwrap();
        set_rights(
            &ctx,
            draft,
            &[RightId::Correction],
            "-1 is my flat, DLCANARY-D13-3",
            today,
        )
        .unwrap();
        add(&ctx, "Not asked yet");

        let path = dir.path().join("requests.csv");
        core.note_save_target(ID, EXPORT_FILE, &path, false)
            .unwrap();
        write_export(&core.context(ID).unwrap(), None, today).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let rows = parse(&text);
        assert_eq!(rows.len(), 3, "the header and one row per request");
        assert_eq!(rows[0].join(","), HEADER);
        assert!(rows.iter().all(|row| row.len() == rows[0].len()));
        let row = rows
            .iter()
            .find(|row| row[0] == "'=SUM(A1)")
            .expect("formula guarded");
        assert_eq!(row[15], letter, "the letter as sent round-trips");
        assert_eq!(
            (row[11].as_str(), row[12].as_str()),
            ("Sam Rivera", "sam@example.org")
        );
        assert_eq!(row[10], "'+44 ref");
        assert_eq!(row[6], "2026-01-05");
        let history: Vec<&str> = row[14].lines().collect();
        assert_eq!(history[0], "2026-01-05 Letter sent by email.");
        assert!(
            history[1].starts_with("2026-01-10 Acknowledged.")
                && history[1].contains("DLCANARY-D13-2")
        );
        assert!(
            history[2].starts_with("2026-01-20 Claimed more time, to 2026-04-05.")
                && history[2].ends_with("Note: @ they need more time")
        );
        assert_eq!(
            &history[3..],
            [
                "2026-01-25 Reminder sent.",
                "2026-01-25 Complaint sent to the regulator."
            ]
        );
        assert!(row[16].starts_with("Reminder ") && row[17].starts_with("Complaint "));
        assert!(row.iter().all(|cell| cell.chars().count() < 32_767));
        let draft_row = rows.iter().find(|row| row[0] == "Lumen Grocer").unwrap();
        assert_eq!(draft_row[3], "'-1 is my flat, DLCANARY-D13-3");
        assert_eq!(draft_row[5], "Not sent");
        assert!(draft_row[15].starts_with("Not sent yet."));

        // One request alone, as Export first writes it.
        let one = export(&ctx, Some(Target::Request { id: draft }), today).unwrap();
        assert_eq!(parse(&one).len(), 2);
        let company = export(&ctx, Some(Target::Company { id: tricky }), today).unwrap();
        assert_eq!(parse(&company)[1][0], "'=SUM(A1)");
    }

    /// An export that fails leaves no file, not even a partial one (D-DR-052).
    #[test]
    fn a_failed_export_leaves_no_partial_file() {
        // DR-16.2
        let (dir, core) = installed();
        // A folder where the file goes makes the last step of the write fail.
        let path = dir.path().join("requests.csv");
        std::fs::create_dir(&path).unwrap();
        core.note_save_target(ID, EXPORT_FILE, &path, false)
            .unwrap();
        let today: Date = "2026-06-01".parse().unwrap();
        assert!(write_export(&core.context(ID).unwrap(), None, today).is_err());
        assert!(path.is_dir());
        assert!(!dir.path().join("requests.csv.part").exists());
    }
}
