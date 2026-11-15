//! Downlink's assistant actions (DR-18 to DR-20). Each adds only the request on
//! screen and its law. None can tick the list, mark a status, or change the
//! letter: the reworded letter waits on the page until the user takes it.
//!
//! A subject is the request id and the day the page works from, "12/2026-05-14".
//! The rights action adds the step on screen, "12/wait/2026-05-14".

use freeorbit_plugin_api::{AssistantDraft, AssistantTopic, Masked, PluginContext, PluginError};

use crate::dates::Date;
use crate::laws::{Law, Right};
use crate::requests::{self, Event, EventKind, RequestView, Status};

pub const REPLY_ACTION: &str = "read-reply";
pub const RIGHTS_ACTION: &str = "ask-rights";
pub const REWORD_ACTION: &str = "reword-letter";

const REWORD_WARNING: &str = "Rewording can change what the letter asks for in law, and can drop a line the law needs. Check the new letter, and \"Use the template\" brings the original back.";

const REWORD_INSTRUCTIONS: &str = "Rewrite the letter as the user asks. Keep every request it makes, each article number, and the date the answer is due, unless the user asks to change them. Keep the name, the address, and any reference exactly as given. Reply with only the letter, with no comment about it. Add no facts that were not given.";

/// What the panel shows and sends for an action, when the subject is still there.
pub fn topic(
    ctx: &PluginContext,
    action_id: &str,
    subject: &str,
) -> Result<Option<AssistantTopic>, PluginError> {
    let Some(subject) = Subject::parse(action_id, subject) else {
        return Ok(None);
    };
    let Some(view) = view(ctx, &subject)? else {
        return Ok(None);
    };
    let law = view.law.as_deref().and_then(law_named);
    Ok(match action_id {
        REPLY_ACTION => Some(reply_topic(&view, law)),
        RIGHTS_ACTION => Some(rights_topic(&view, law, subject.step)),
        REWORD_ACTION => reword_topic(&view, law),
        _ => None,
    })
}

/// The letter to reword (DR-20). None for a request sent, kept by hand, or gone.
pub fn draft(
    ctx: &PluginContext,
    action_id: &str,
    subject: &str,
) -> Result<Option<AssistantDraft>, PluginError> {
    if action_id != REWORD_ACTION {
        return Ok(None);
    }
    let Some(subject) = Subject::parse(action_id, subject) else {
        return Ok(None);
    };
    let Some(view) = view(ctx, &subject)? else {
        return Ok(None);
    };
    if !rewordable(&view, view.law.as_deref().and_then(law_named)) {
        return Ok(None);
    }
    Ok(Some(AssistantDraft {
        instructions: REWORD_INSTRUCTIONS.to_owned(),
        request: format!("The letter as it stands:\n{}", view.letter),
    }))
}

/// The details every action sends as placeholders: my name, account, and
/// reference, in a letter, a pasted reply, or a question (D-DR-039, D-DR-045,
/// D-DR-053, D-DR-065).
pub fn masked(
    ctx: &PluginContext,
    action_id: &str,
    subject: &str,
) -> Result<Vec<Masked>, PluginError> {
    let Some(subject) = Subject::parse(action_id, subject) else {
        return Ok(Vec::new());
    };
    let Some(view) = view(ctx, &subject)? else {
        return Ok(Vec::new());
    };
    let d = &view.details;
    // A name's words are masked on their own too, as "Dear Rhea" (SEC-091).
    Ok([
        ("[MY NAME]", &d.name, "your name", true),
        (
            "[MY ACCOUNT]",
            &d.account,
            "the address you use with them",
            false,
        ),
        ("[REFERENCE 1]", &d.reference, "your reference", false),
    ]
    .into_iter()
    .map(|(token, value, detail, words)| Masked {
        token: token.to_owned(),
        value: value.clone(),
        detail: detail.to_owned(),
        words,
    })
    .collect())
}

/// The request and day a subject names, and the step for the rights action.
struct Subject {
    id: u32,
    step: Step,
    today: Date,
}

impl Subject {
    fn parse(action_id: &str, text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split('/').collect();
        let (id, step, today) = match (action_id, parts.as_slice()) {
            (RIGHTS_ACTION, [id, step, today]) => (id, Step::parse(step)?, today),
            (REPLY_ACTION | REWORD_ACTION, [id, today]) => (id, Step::Wait, today),
            _ => return None,
        };
        Some(Self {
            id: id.parse().ok()?,
            step,
            today: today.parse().ok()?,
        })
    }
}

/// The request as the page shows it. None once it has been removed. Any
/// other failure is passed on, not read as gone (ERR-017).
fn view(ctx: &PluginContext, subject: &Subject) -> Result<Option<RequestView>, PluginError> {
    if !requests::request_exists(ctx, subject.id)? {
        return Ok(None);
    }
    requests::request(ctx, subject.id, subject.today).map(Some)
}

fn law_named(name: &str) -> Option<&'static Law> {
    crate::laws::shipped()
        .laws
        .iter()
        .find(|law| law.name == name)
}

/// The rights asked, from the law, in the order a letter names them.
fn rights_of<'a>(view: &RequestView, law: Option<&'a Law>) -> Vec<&'a Right> {
    law.map(|law| {
        law.rights
            .iter()
            .filter(|right| view.rights.contains(&right.id))
            .collect()
    })
    .unwrap_or_default()
}

fn law_line(law: Option<&Law>) -> String {
    match law {
        Some(law) => format!("Law: the {} ({}).", law.full_name, law.name),
        None => "Law: none named. The user keeps this request by hand.".to_owned(),
    }
}

/// DR-18: what was asked and DR-10's list. The pasted reply goes in the
/// question, so it is never part of the topic and never stored.
fn reply_topic(view: &RequestView, law: Option<&Law>) -> AssistantTopic {
    let mut lines = vec![
        format!("One request to {}.", view.company.name),
        law_line(law),
        format!("Asked for: {}.", asked(view, law)),
    ];
    // The dates and the status, so a reading can say whether a reply is on
    // time (DR-18). No name, account, reference, note, or letter goes in.
    if let Some(sent) = view.sent_on {
        lines.push(format!("Sent on {sent}."));
    }
    if let Some(due) = view.deadline.as_ref().and_then(|line| line.due) {
        lines.push(format!("Due on {due}."));
    }
    lines.push(format!("Status: {}.", status_words(view.status)));
    lines.push("A full answer contains each of these:".to_owned());
    lines.extend(view.answer_items.iter().map(|item| format!("- {item}")));
    AssistantTopic {
        label: format!("{}, this request", view.company.name),
        placeholder: "Paste a reply or ask about it".to_owned(),
        note: "A reading, not a ruling. Your ticks and the status are not changed, and the pasted text is not kept.".to_owned(),
        prompts: Vec::new(),
        context: lines.join("\n"),
        warning: None,
        rewrites: false,
    }
}

fn asked(view: &RequestView, law: Option<&Law>) -> String {
    let rights = rights_of(view, law);
    if rights.is_empty() {
        return view
            .choices
            .iter()
            .filter(|choice| view.rights.contains(&choice.id))
            .map(|choice| choice.label.clone())
            .collect::<Vec<_>>()
            .join(", ");
    }
    rights
        .iter()
        .map(|right| format!("{} (article {})", right.label, right.article))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The step on screen, which picks the suggested prompts (DR-19).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Ask,
    Send,
    Wait,
    Follow,
}

impl Step {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "ask" | "letter" => Some(Step::Ask),
            "send" => Some(Step::Send),
            "wait" => Some(Step::Wait),
            "follow" => Some(Step::Follow),
            _ => None,
        }
    }

    /// Follows the company's name after "About:".
    fn label(self) -> &'static str {
        match self {
            Step::Ask => "the request",
            Step::Send => "sending it",
            Step::Wait => "the deadline",
            Step::Follow => "following up",
        }
    }

    fn words(self) -> &'static str {
        match self {
            Step::Ask => "Ask: choosing what to ask for and writing the letter",
            Step::Send => "Send: sending the letter and noting the day",
            Step::Wait => "Wait: waiting for the answer by the due date",
            Step::Follow => "Follow up: a reminder, a complaint to the regulator, or closing it",
        }
    }

    fn prompts(self) -> [&'static str; 2] {
        match self {
            Step::Ask => [
                "Do I need to give a reason?",
                "What can they ask me for to prove it is me?",
            ],
            Step::Send => [
                "Which way of sending is best?",
                "When does the deadline start?",
            ],
            Step::Wait => [
                "What happens if they ignore me?",
                "Can they charge me for this?",
            ],
            Step::Follow => ["What can the regulator do?", "Can I ask again later?"],
        }
    }
}

/// DR-19: the law, the step, and the request on screen.
fn rights_topic(view: &RequestView, law: Option<&Law>, step: Step) -> AssistantTopic {
    let mut lines = vec![
        format!("One request to {}.", view.company.name),
        law_line(law),
        format!("Step on screen: {}.", step.words()),
        format!("Status: {}.", status_words(view.status)),
    ];
    if let Some(words) = &view.rule_words {
        lines.push(format!("Deadline rule: {words}"));
    }
    if let Some(law) = law {
        lines.push(format!("More time: {}", law.rule.extension_words));
    }
    for right in rights_of(view, law) {
        lines.push(format!(
            "Asked for: {}, under article {}. It gets: {} {}",
            right.label, right.article, right.gets, right.does_not
        ));
    }
    if let Some(sent) = view.sent_on {
        lines.push(format!("Sent on {sent}."));
    }
    if let Some(due) = view.deadline.as_ref().and_then(|deadline| deadline.due) {
        lines.push(format!("Due on {due}."));
    }
    lines.extend(view.events.iter().map(event_line));
    let note = match law {
        Some(law) => format!(
            "Not legal advice. Based on the {} and this request.",
            law.name
        ),
        None => "Not legal advice. This request names no law.".to_owned(),
    };
    AssistantTopic {
        label: format!("{}, {}", view.company.name, step.label()),
        placeholder: "Ask about your rights".to_owned(),
        note,
        prompts: step.prompts().map(str::to_owned).to_vec(),
        context: lines.join("\n"),
        warning: None,
        rewrites: false,
    }
}

fn status_words(status: Status) -> &'static str {
    match status {
        Status::NotSent => "not sent yet",
        Status::Sent => "sent, no answer yet",
        Status::Acknowledged => "acknowledged",
        Status::WaitingOnId => "the company asked for proof of identity",
        Status::Extended => "the company claimed more time",
        Status::AnsweredInFull => "answered in full",
        Status::AnsweredInPart => "answered in part",
        Status::Refused => "refused",
        Status::Closed => "closed",
    }
}

/// What happened, by kind and day. Notes and letters stay out.
fn event_line(event: &Event) -> String {
    let what = match event.kind {
        EventKind::Acknowledged => "The company acknowledged it",
        EventKind::IdAsked => "The company asked for proof of identity",
        EventKind::ProofSent => "The user sent proof of identity",
        EventKind::IdReplySent => "The user replied that no more proof is needed",
        EventKind::Extended => "The company claimed more time",
        EventKind::Answered => "The company answered",
        EventKind::Refused => "The company refused",
        EventKind::ReminderSent => "The user sent a reminder",
        EventKind::ComplaintSent => "The user complained to the regulator",
        EventKind::RegulatorReplied => "The regulator replied",
        EventKind::Closed => "The user closed the request",
        EventKind::Reopened => "The user opened it again",
        EventKind::Undone => "The user took back a change",
    };
    format!("{} on {}.", what, event.on)
}

/// Only an unsent letter under a law can be reworded: "Use the template" needs
/// one. Its name, account, and reference go as placeholders (`masked`).
fn rewordable(view: &RequestView, law: Option<&Law>) -> bool {
    law.is_some() && view.sent_on.is_none() && !view.template.is_empty()
}

/// DR-20: the warning before it runs, and the letter as it stands.
fn reword_topic(view: &RequestView, law: Option<&Law>) -> Option<AssistantTopic> {
    rewordable(view, law).then(|| AssistantTopic {
        label: format!("{}, the letter", view.company.name),
        placeholder: "Ask for a change".to_owned(),
        note: "The reworded letter is beside yours. Nothing changes until you choose Use this."
            .to_owned(),
        prompts: Vec::new(),
        context: format!("The letter as it stands:\n{}", view.letter),
        warning: Some(REWORD_WARNING.to_owned()),
        rewrites: true,
    })
}
