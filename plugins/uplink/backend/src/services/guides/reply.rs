//! What Claude returns for one service, and the checks it must pass before any
//! of it is kept (GM-37, D-GM-063). Carried over from the catalog tool's
//! `response` and `checks`, which leave with it in 37d. A page is never read
//! here: a source must be a page Claude itself fetched.

use serde::Deserialize;
use serde_json::{json, Value};
use url::Url;

use crate::services::catalog::{GuideBody, GuideLink, GuideSection, GuideSource, TaskId};
use crate::services::web_address::{page_key, under_domain};

const MAX_SECTIONS: usize = 12;
const MAX_STEPS: usize = 20;
const MAX_LINKS: usize = 6;
const MAX_SOURCES: usize = 10;
const MAX_TEXT: usize = 2_000;
/// The longest Other emails line.
const MAX_LINE: usize = 300;

#[derive(Debug, Clone, Deserialize)]
struct WireLink {
    label: String,
    address: String,
}

#[derive(Debug, Clone, Deserialize)]
struct WireSection {
    heading: String,
    text: Option<String>,
    steps: Option<Vec<String>>,
    #[serde(default)]
    links: Vec<WireLink>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum SignInEmail {
    Covered,
    NoSetting,
    NotInSources,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Coverage {
    Covered,
    NotInSources,
}

#[derive(Debug, Clone, Deserialize)]
struct WireTask {
    task: String,
    coverage: Coverage,
    #[serde(default)]
    sections: Vec<WireSection>,
    #[serde(default)]
    sources: Vec<WireLink>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    sections: Vec<WireSection>,
    sources: Vec<WireLink>,
    sign_in_email: SignInEmail,
    #[serde(default)]
    notes: String,
    #[serde(default)]
    help: Option<String>,
    #[serde(default)]
    other_tasks: Vec<WireTask>,
    /// A check's tasks whose guide still matches the pages (GM-39.4).
    #[serde(default)]
    still_matches: Vec<String>,
    /// The tasks the user added, each by the name the request gave (GM-36.4).
    #[serde(default)]
    own_tasks: Vec<WireOwnTask>,
}

#[derive(Debug, Clone, Deserialize)]
struct WireOwnTask {
    name: String,
    coverage: Coverage,
    #[serde(default)]
    sections: Vec<WireSection>,
    #[serde(default)]
    sources: Vec<WireLink>,
}

/// One task's guide as found: its sections and the pages behind them, or a
/// task the pages do not cover.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FoundTask {
    Covered {
        sections: Vec<GuideSection>,
        sources: Vec<GuideSource>,
    },
    NotCovered,
    /// A check found the guide still matches: only its sources are new.
    Matches {
        sources: Vec<GuideSource>,
    },
}

/// What one reply is checked against.
#[derive(Debug, Clone, Copy)]
pub struct Subject<'a> {
    /// The service's own domains; a subdomain counts (D-GM-072).
    pub domains: &'a [String],
    /// The tasks the request asked.
    pub asked: &'a [TaskId],
    /// Every address Claude read in this task.
    pub fetched: &'a [String],
    /// The tasks a check asked about; empty for a run that finds guides.
    pub checking: &'a [TaskId],
    /// The tasks the user added that were asked, as (tab id, name).
    pub own: &'a [(String, String)],
}

/// The JSON Schema the reply must follow, sent with every request. It has no
/// union types and no optional fields, and names a link and a section once in
/// `$defs`: the API compiles the schema into a grammar, and a section copied
/// into three places with nullable fields made one too large to compile. A
/// section leaves `text` or `steps` empty instead, and `help` is empty when
/// there is none.
pub fn schema() -> Value {
    let links = json!({ "type": "array", "items": { "$ref": "#/$defs/link" } });
    let sections = json!({ "type": "array", "items": { "$ref": "#/$defs/section" } });
    let coverage = json!({ "type": "string", "enum": ["covered", "not-in-sources"] });
    json!({
        "$defs": {
            "link": {
                "type": "object", "additionalProperties": false,
                "required": ["label", "address"],
                "properties": { "label": { "type": "string" }, "address": { "type": "string" } },
            },
            "section": {
                "type": "object", "additionalProperties": false,
                "required": ["heading", "text", "steps", "links"],
                "properties": {
                    "heading": { "type": "string" },
                    "text": { "type": "string" },
                    "steps": { "type": "array", "items": { "type": "string" } },
                    "links": links,
                },
            },
        },
        "type": "object", "additionalProperties": false,
        "required": ["sections", "sources", "sign_in_email", "notes", "help", "other_tasks", "still_matches", "own_tasks"],
        "properties": {
            "sections": sections,
            "sources": links,
            "sign_in_email": { "type": "string", "enum": ["covered", "no-setting", "not-in-sources"] },
            "notes": { "type": "string" },
            "help": { "type": "string" },
            "own_tasks": { "type": "array", "items": {
                "type": "object", "additionalProperties": false,
                "required": ["name", "coverage", "sections", "sources"],
                "properties": {
                    "name": { "type": "string" },
                    "coverage": coverage,
                    "sections": sections,
                    "sources": links,
                },
            } },
            "still_matches": { "type": "array", "items": { "type": "string", "enum": ["change-email", "other-emails", "unsubscribe", "delete-account"] } },
            "other_tasks": { "type": "array", "items": {
                "type": "object", "additionalProperties": false,
                "required": ["task", "coverage", "sections", "sources"],
                "properties": {
                    "task": { "type": "string", "enum": ["other-emails", "unsubscribe", "delete-account"] },
                    "coverage": coverage,
                    "sections": sections,
                    "sources": links,
                },
            } },
        },
    })
}

/// Why a reply was not kept, in words the service's row shows.
pub type NotKept = String;

/// Check one reply and give each task asked its guide. The first failure
/// keeps nothing, and says why (GM-37.11, GM-37.15).
pub fn check_reply(json: &str, subject: Subject<'_>) -> Result<Vec<(String, FoundTask)>, NotKept> {
    let reply: Reply = serde_json::from_str(json)
        .map_err(|_| "The reply was not in the shape asked.".to_owned())?;
    let matches: Vec<TaskId> = reply
        .still_matches
        .iter()
        .map(|id| TaskId::parse(id).filter(|t| subject.checking.contains(t)))
        .collect::<Option<_>>()
        .ok_or_else(|| "It said a guide still matches that was not checked.".to_owned())?;
    let mut found = Vec::new();
    if matches.contains(&TaskId::ChangeEmail) {
        let sources = sources(&reply.sources, subject, "Change email")?;
        found.push((
            TaskId::ChangeEmail.id().to_owned(),
            FoundTask::Matches { sources },
        ));
    } else if subject.asked.contains(&TaskId::ChangeEmail) && change_email_gap(&reply)? {
        // GM-37.20: the pages did not cover it, and the reply said so. A
        // check keeps the guide it had: one missed search never wipes it
        // (G-GM-37).
        if subject.checking.contains(&TaskId::ChangeEmail) {
            return Err(
                "Its pages no longer say how to change the email, so the guide stays as it was."
                    .to_owned(),
            );
        }
        found.push((TaskId::ChangeEmail.id().to_owned(), FoundTask::NotCovered));
    } else if subject.asked.contains(&TaskId::ChangeEmail) {
        let sections = sections(&reply.sections, subject)?;
        check_sign_in_email(&reply, &sections)?;
        let sources = sources(&reply.sources, subject, "Change email")?;
        found.push((
            TaskId::ChangeEmail.id().to_owned(),
            FoundTask::Covered { sections, sources },
        ));
    }
    for task in subject
        .asked
        .iter()
        .copied()
        .filter(|t| *t != TaskId::ChangeEmail)
    {
        let answers: Vec<&WireTask> = reply
            .other_tasks
            .iter()
            .filter(|a| a.task == task.id())
            .collect();
        let [answer] = answers.as_slice() else {
            return Err(format!("The reply did not answer {} once.", task.label()));
        };
        if matches.contains(&task) {
            let sources = sources(&answer.sources, subject, task.label())?;
            found.push((task.id().to_owned(), FoundTask::Matches { sources }));
            continue;
        }
        found.push((task.id().to_owned(), one_task(task, answer, subject)?));
    }
    // GM-36.4: each task the user added is answered once, by its name.
    for (id, name) in subject.own {
        let answers: Vec<&WireOwnTask> = reply
            .own_tasks
            .iter()
            .filter(|a| a.name.trim().eq_ignore_ascii_case(name.trim()))
            .collect();
        let [answer] = answers.as_slice() else {
            return Err(format!("The reply did not answer {name} once."));
        };
        let wire = WireTask {
            task: id.clone(),
            coverage: answer.coverage,
            sections: answer.sections.clone(),
            sources: answer.sources.clone(),
        };
        found.push((id.clone(), own_task(name, &wire, subject)?));
    }
    if let Some(help) = reply
        .help
        .as_deref()
        .map(str::trim)
        .filter(|h| !h.is_empty())
    {
        on_domains(help, subject.domains)
            .ok_or_else(|| "Its help page is not on the service's domains.".to_owned())?;
    }
    Ok(found)
}

fn one_task(task: TaskId, answer: &WireTask, subject: Subject<'_>) -> Result<FoundTask, NotKept> {
    match answer.coverage {
        Coverage::NotInSources if answer.sections.is_empty() && answer.sources.is_empty() => {
            Ok(FoundTask::NotCovered)
        }
        Coverage::NotInSources => Err(format!(
            "{} is not covered, yet has sections.",
            task.label()
        )),
        Coverage::Covered => {
            let sections = sections(&answer.sections, subject)?;
            if task == TaskId::OtherEmails {
                one_line(&sections)?;
            }
            let sources = sources(&answer.sources, subject, task.label())?;
            Ok(FoundTask::Covered { sections, sources })
        }
    }
}

/// A task the user added, checked as any other task is, without the one-line
/// rule Other emails has.
fn own_task(name: &str, answer: &WireTask, subject: Subject<'_>) -> Result<FoundTask, NotKept> {
    match answer.coverage {
        Coverage::NotInSources if answer.sections.is_empty() && answer.sources.is_empty() => {
            Ok(FoundTask::NotCovered)
        }
        Coverage::NotInSources => Err(format!("{name} is not covered, yet has sections.")),
        Coverage::Covered => {
            let sections = sections(&answer.sections, subject)?;
            let sources = sources(&answer.sources, subject, name)?;
            Ok(FoundTask::Covered { sections, sources })
        }
    }
}

/// Other emails is one line with at most one link (decided 2026-11-07).
fn one_line(sections: &[GuideSection]) -> Result<(), NotKept> {
    match sections {
        [GuideSection {
            body: GuideBody::Paragraph { text },
            links,
            ..
        }] if text.chars().count() <= MAX_LINE && links.len() <= 1 => Ok(()),
        _ => Err("Other emails is one line, with at most one link.".to_owned()),
    }
}

fn sections(wire: &[WireSection], subject: Subject<'_>) -> Result<Vec<GuideSection>, NotKept> {
    if wire.is_empty() || wire.len() > MAX_SECTIONS {
        return Err(format!("A guide needs 1 to {MAX_SECTIONS} sections."));
    }
    wire.iter()
        .map(|section| one_section(section, subject))
        .collect()
}

fn one_section(section: &WireSection, subject: Subject<'_>) -> Result<GuideSection, NotKept> {
    let heading = section.heading.trim();
    let filled = |text: &str| !text.trim().is_empty() && text.len() <= MAX_TEXT;
    if !filled(heading) {
        return Err("Every section needs a heading.".to_owned());
    }
    // An empty text or list of steps is one left out (the schema has no null).
    let text = section
        .text
        .as_deref()
        .filter(|text| !text.trim().is_empty());
    let steps = section.steps.as_deref().filter(|steps| !steps.is_empty());
    let body = match (text, steps) {
        (Some(text), None) if filled(text) => GuideBody::Paragraph {
            text: text.trim().to_owned(),
        },
        (None, Some(steps))
            if !steps.is_empty() && steps.len() <= MAX_STEPS && steps.iter().all(|s| filled(s)) =>
        {
            GuideBody::Steps {
                steps: steps.iter().map(|s| s.trim().to_owned()).collect(),
            }
        }
        _ => return Err(format!("Section {heading} needs text or steps, not both.")),
    };
    if section.links.len() > MAX_LINKS {
        return Err(format!("Section {heading} has too many links."));
    }
    let links = section
        .links
        .iter()
        .map(|link| {
            let address = on_domains(&link.address, subject.domains)
                .ok_or_else(|| "A link is not https on the service's domains.".to_owned())?;
            Ok(GuideLink {
                label: label(&link.label)?,
                address,
            })
        })
        .collect::<Result<_, NotKept>>()?;
    Ok(GuideSection {
        heading: heading.to_owned(),
        body,
        links,
    })
}

/// A task's sources: 1 to the limit, each https on the service's domains and
/// a page Claude fetched in this task.
fn sources(
    wire: &[WireLink],
    subject: Subject<'_>,
    task: &str,
) -> Result<Vec<GuideSource>, NotKept> {
    if wire.is_empty() || wire.len() > MAX_SOURCES {
        return Err(format!("{task} needs 1 to {MAX_SOURCES} sources."));
    }
    wire.iter()
        .map(|source| {
            let address = on_domains(&source.address, subject.domains)
                .ok_or_else(|| "A source is not https on the service's domains.".to_owned())?;
            if !subject.fetched.iter().any(|read| same_page(read, &address)) {
                return Err("A source is not a page Claude read.".to_owned());
            }
            Ok(GuideSource {
                label: label(&source.label)?,
                address,
            })
        })
        .collect()
}

fn label(text: &str) -> Result<String, NotKept> {
    let text = text.trim();
    match !text.is_empty() && text.len() <= MAX_TEXT {
        true => Ok(text.to_owned()),
        false => Err("A link needs a label.".to_owned()),
    }
}

/// The address, when it is https on a named host of the service's domains or
/// their subdomains, with no user part to hide the real host.
fn on_domains(address: &str, domains: &[String]) -> Option<String> {
    let url = Url::parse(address.trim()).ok()?;
    let host = url.domain()?.to_ascii_lowercase();
    let plain = url.username().is_empty() && url.password().is_none();
    let ours = domains
        .iter()
        .any(|domain| under_domain(&host, &domain.to_ascii_lowercase()));
    (url.scheme() == "https" && plain && ours).then(|| url.to_string())
}

/// Two addresses name one page when only a trailing slash or a fragment differs.
fn same_page(a: &str, b: &str) -> bool {
    let norm = |s: &str| Url::parse(s.trim()).ok().map(page_key);
    norm(a).is_some() && norm(a) == norm(b)
}

/// Whether Change email is a gap: no sections and no sources, with the sign-in
/// email not in the sources and a note saying so (GM-37.20, D-GM-222). A gap
/// with no note is refused, as a covered answer with no note would be.
fn change_email_gap(reply: &Reply) -> Result<bool, NotKept> {
    if !(reply.sections.is_empty() && reply.sources.is_empty()) {
        return Ok(false);
    }
    match reply.sign_in_email {
        SignInEmail::NotInSources if reply.notes.trim().is_empty() => {
            Err("The reply did not say its pages miss the sign-in email.".to_owned())
        }
        SignInEmail::NotInSources => Ok(true),
        _ => Ok(false),
    }
}

fn check_sign_in_email(reply: &Reply, sections: &[GuideSection]) -> Result<(), NotKept> {
    let names = |text: &str| {
        let lower = text.to_lowercase();
        lower.contains("email") || lower.contains("e-mail")
    };
    let named = sections.iter().any(|section| {
        names(&section.heading)
            || match &section.body {
                GuideBody::Paragraph { text } => names(text),
                GuideBody::Steps { steps } => steps.iter().any(|step| names(step)),
            }
    });
    match reply.sign_in_email {
        SignInEmail::Covered if !named => {
            Err("The guide does not say how to change the sign-in email.".to_owned())
        }
        SignInEmail::NotInSources if reply.notes.trim().is_empty() => {
            Err("The reply did not say its pages miss the sign-in email.".to_owned())
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The API refused the nested, nullable schema as a grammar too large to
    /// compile. Keep it inside the documented limits: no union types, no
    /// optional fields, and each shape written once.
    #[test]
    fn the_schema_stays_small_enough_to_compile() {
        fn walk(value: &Value, unions: &mut usize, optional: &mut usize) {
            match value {
                Value::Object(map) => {
                    if map.get("type").is_some_and(Value::is_array) || map.contains_key("anyOf") {
                        *unions += 1;
                    }
                    if let Some(Value::Object(props)) = map.get("properties") {
                        let required = map.get("required").and_then(Value::as_array);
                        let listed =
                            |key: &str| required.is_some_and(|r| r.iter().any(|v| v == key));
                        *optional += props.keys().filter(|key| !listed(key)).count();
                    }
                    map.values().for_each(|v| walk(v, unions, optional));
                }
                Value::Array(items) => items.iter().for_each(|v| walk(v, unions, optional)),
                _ => {}
            }
        }
        let schema = schema();
        let (mut unions, mut optional) = (0, 0);
        walk(&schema, &mut unions, &mut optional);
        assert_eq!((unions, optional), (0, 0));
        let text = schema.to_string();
        assert_eq!(
            text.matches("\"heading\":{").count(),
            1,
            "a section is written once"
        );
    }

    // A section may still leave a field out as null: older replies did.
    #[test]
    fn an_empty_or_null_field_is_one_left_out() {
        let read = vec!["https://help.northbank.test/email".to_owned()];
        let domains = vec!["northbank.test".to_owned()];
        let asked = [TaskId::ChangeEmail];
        for (text, steps) in [
            (json!(""), json!(["Change your email in Settings."])),
            (json!(null), json!(["Change your email in Settings."])),
            (json!("Change your email in Settings."), json!([])),
        ] {
            let reply = json!({
                "sections": [{ "heading": "Change it", "text": text, "steps": steps, "links": [] }],
                "sources": [{ "label": "Help", "address": "https://help.northbank.test/email" }],
                "sign_in_email": "covered", "notes": "", "help": "",
                "other_tasks": [], "still_matches": [], "own_tasks": [],
            });
            let found = check_reply(&reply.to_string(), subject(&read, &asked, &domains));
            assert!(found.is_ok(), "{text} {steps}: {found:?}");
        }
    }

    fn subject<'a>(
        fetched: &'a [String],
        asked: &'a [TaskId],
        domains: &'a [String],
    ) -> Subject<'a> {
        Subject {
            domains,
            asked,
            fetched,
            checking: &[],
            own: &[],
        }
    }

    fn good() -> Value {
        json!({
            "sections": [{ "heading": "Change your email", "text": "",
                "steps": ["Change your email in Settings.", "Choose Email, and enter the new one."],
                "links": [{ "label": "Settings", "address": "https://help.northbank.test/settings" }] }],
            "sources": [{ "label": "Help", "address": "https://help.northbank.test/email" }],
            "sign_in_email": "covered", "notes": "", "help": "",
            "other_tasks": [{ "task": "other-emails", "coverage": "covered",
                "sections": [{ "heading": "Alerts", "text": "Alert addresses are under Alerts.", "steps": [], "links": [] }],
                "sources": [{ "label": "Alerts", "address": "https://northbank.test/alerts" }] }],
        })
    }

    // GM-37.10, GM-37.11, GM-37.17: links and sources on the service's domains or
    // subdomains, each source a page Claude read; else nothing is kept.
    #[test]
    fn a_reply_is_kept_only_within_its_domains_and_reads() {
        let domains = vec!["northbank.test".to_owned()];
        let read = vec![
            "https://help.northbank.test/email".to_owned(),
            "https://northbank.test/alerts/".to_owned(),
        ];
        let asked = [TaskId::ChangeEmail, TaskId::OtherEmails];
        let found = check_reply(&good().to_string(), subject(&read, &asked, &domains)).unwrap();
        assert_eq!(found.len(), 2);

        for (path, value, why) in [
            (
                "/sections/0/links/0/address",
                json!("https://elsewhere.test/settings"),
                "link",
            ),
            (
                "/sources/0/address",
                json!("http://help.northbank.test/email"),
                "source",
            ),
            (
                "/sources/0/address",
                json!("https://help.northbank.test/other"),
                "read",
            ),
            (
                "/sources/0/address",
                json!("https://user@help.northbank.test/email"),
                "source",
            ),
        ] {
            let mut reply = good();
            *reply.pointer_mut(path).unwrap() = value;
            let said =
                check_reply(&reply.to_string(), subject(&read, &asked, &domains)).unwrap_err();
            assert!(said.contains(why), "{path}: {said}");
        }
    }

    // GM-37.20: a Change email the pages do not cover is kept as a gap, with
    // the other tasks still checked; with no note, or a covered answer with
    // no sections, nothing is kept.
    #[test]
    fn a_change_email_gap_is_kept_as_not_covered() {
        let domains = vec!["northbank.test".to_owned()];
        let read = vec!["https://northbank.test/alerts/".to_owned()];
        let asked = [TaskId::ChangeEmail, TaskId::OtherEmails];
        let gap = |sign_in: &str, notes: &str| {
            let mut reply = good();
            reply["sections"] = json!([]);
            reply["sources"] = json!([]);
            reply["sign_in_email"] = json!(sign_in);
            reply["notes"] = json!(notes);
            check_reply(&reply.to_string(), subject(&read, &asked, &domains))
        };
        let found = gap("not-in-sources", "The pages say to visit a branch.").unwrap();
        assert_eq!(found[0], ("change-email".to_owned(), FoundTask::NotCovered));
        assert!(matches!(found[1].1, FoundTask::Covered { .. }));
        assert!(gap("not-in-sources", " ")
            .unwrap_err()
            .contains("sign-in email"));
        assert!(gap("covered", "").unwrap_err().contains("1 to 12 sections"));
        // G-GM-37: a check keeps the guide it had.
        let mut reply = good();
        reply["sections"] = json!([]);
        reply["sources"] = json!([]);
        reply["sign_in_email"] = json!("not-in-sources");
        reply["notes"] = json!("No page says.");
        let checking = [TaskId::ChangeEmail];
        let check = Subject {
            checking: &checking,
            ..subject(&read, &asked, &domains)
        };
        assert!(check_reply(&reply.to_string(), check)
            .unwrap_err()
            .contains("stays as it was"));
    }

    // GM-37.15: a reply not in the shape fails, and says so.
    #[test]
    fn a_reply_out_of_shape_or_unanswered_is_not_kept() {
        let domains = vec!["northbank.test".to_owned()];
        let read = vec!["https://help.northbank.test/email".to_owned()];
        assert!(check_reply("not json", subject(&read, &[TaskId::ChangeEmail], &domains)).is_err());
        let mut reply = good();
        reply["other_tasks"] = json!([]);
        let asked = [TaskId::ChangeEmail, TaskId::OtherEmails];
        assert!(
            check_reply(&reply.to_string(), subject(&read, &asked, &domains))
                .unwrap_err()
                .contains("Other emails")
        );
    }

    // GM-36.4, TEST-040: each added task is answered once by its name, any
    // case; a missing or doubled answer, or one not covered yet with
    // sections, keeps nothing.
    #[test]
    fn an_added_task_is_answered_once_by_name() {
        let domains = vec!["northbank.test".to_owned()];
        let read = vec!["https://help.northbank.test/email".to_owned()];
        let own = [("own-1".to_owned(), "Close my card".to_owned())];
        let check = |answers: Value| {
            let mut reply = good();
            reply["sections"] = json!([]);
            reply["sources"] = json!([]);
            reply["other_tasks"] = json!([]);
            reply["own_tasks"] = answers;
            check_reply(
                &reply.to_string(),
                Subject {
                    domains: &domains,
                    asked: &[],
                    fetched: &read,
                    checking: &[],
                    own: &own,
                },
            )
        };
        let answer = |name: &str, coverage: &str, sections: Value| {
            json!({ "name": name, "coverage": coverage, "sections": sections,
                "sources": if coverage == "covered" { json!([{ "label": "Help", "address": "https://help.northbank.test/email" }]) } else { json!([]) } })
        };
        let steps = json!([{ "heading": "Close it", "text": "Open Cards and choose Close.", "steps": [], "links": [] }]);
        let found = check(json!([answer("close MY card", "covered", steps.clone())])).unwrap();
        assert_eq!(found[0].0, "own-1");
        assert!(matches!(found[0].1, FoundTask::Covered { .. }));
        assert!(matches!(
            check(json!([answer(
                "Close my card",
                "not-in-sources",
                json!([])
            )]))
            .unwrap()[0]
                .1,
            FoundTask::NotCovered
        ));
        for bad in [
            json!([]),
            json!([
                answer("Close my card", "covered", steps.clone()),
                answer("Close my card", "covered", steps.clone())
            ]),
            json!([answer("Close my card", "not-in-sources", steps.clone())]),
        ] {
            assert!(check(bad).is_err());
        }
    }
}
