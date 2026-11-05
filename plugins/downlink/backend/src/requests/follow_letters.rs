//! The reminder and complaint letters a request is followed up with, and
//! what a complaint should attach (DR-12, DR-13).

use super::follow::Attachment;
use super::letter::{long_date, name_or_blank, Details};
use super::progress::{ordered, ticks, Deadline, Event, EventKind, Status};
use super::SentBy;
use crate::dates::Date;
use crate::laws::{Law, RightId};
use crate::residence::RegulatorView;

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
pub(super) fn attachments(source: &Source<'_>) -> Vec<Attachment> {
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
