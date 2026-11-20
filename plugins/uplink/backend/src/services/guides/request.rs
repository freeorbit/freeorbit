//! One service's fixed request to Claude (D-GM-071). It is built only from
//! this struct, so there is nowhere for mail, a subject, a count, or an
//! address to go (GM-37.1, SEC-MIN).

use std::num::NonZeroU64;

use freeorbit_plugin_api::WebTask;
use serde::Serialize;

use super::check::Current;
use super::reply::schema;
use crate::services::catalog::{GuideSection, TaskId};

/// The manifest's tool line for Claude's web tools.
pub const TOOL_LINE: &str = "claude-web";
const PROMPT: &str = include_str!("../../../../data/guides-prompt.md");
/// A name can come from a stranger's mail, so it has a limit (SEC-PROMPT).
const MAX_NAME_CHARS: usize = 80;
/// Searches and page reads one service may use.
const MAX_SEARCHES: u32 = 3;
const MAX_FETCHES: u32 = 4;

/// A name as the request sends it, within its limit. The reply is matched
/// against this same form (STD-017).
pub fn sent_name(name: &str) -> String {
    name.chars().take(MAX_NAME_CHARS).collect()
}

/// What Claude is told about one service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Request {
    pub service: String,
    pub domains: Vec<String>,
    pub category: String,
    pub tasks: Vec<String>,
    /// A check's guides as the user has them now, and why each may be stale
    /// (GM-39.4). A flag's reason is never here (GM-39.2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<Vec<CheckWire>>,
    /// Tasks the user added, by the names they gave them (GM-36.4,
    /// D-GM-133). Never their guides.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub own_tasks: Vec<String>,
}

/// One guide a check sends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CheckWire {
    pub task: String,
    pub sections: Vec<GuideSection>,
    pub why: String,
}

impl Request {
    /// The request for one service.
    pub fn new(name: &str, domains: &[String], category: &str, tasks: &[TaskId]) -> Self {
        Self {
            service: name.chars().take(MAX_NAME_CHARS).collect(),
            domains: domains.to_vec(),
            category: category.to_owned(),
            tasks: tasks.iter().map(|t| t.id().to_owned()).collect(),
            check: None,
            own_tasks: Vec::new(),
        }
    }

    /// Ask the tasks the user added too, by name, each within the name limit.
    pub fn with_own(mut self, names: Vec<String>) -> Self {
        self.own_tasks = names.iter().map(|n| sent_name(n)).collect();
        self
    }

    /// The request for a check of these guides.
    pub fn check(name: &str, domains: &[String], category: &str, current: &[Current]) -> Self {
        let tasks: Vec<TaskId> = current.iter().map(|c| c.task).collect();
        let mut request = Self::new(name, domains, category, &tasks);
        request.check = Some(
            current
                .iter()
                .map(|c| CheckWire {
                    task: c.task.id().to_owned(),
                    sections: c.sections.clone(),
                    why: if c.flagged {
                        "The user flagged it as wrong.".to_owned()
                    } else {
                        "It was checked more than 12 months ago.".to_owned()
                    },
                })
                .collect(),
        );
        request
    }

    /// The web task core runs, held to `share` of the cap: page reads only
    /// on the service's domains.
    pub fn web_task(&self, share: NonZeroU64) -> WebTask {
        WebTask {
            tool_use: TOOL_LINE.to_owned(),
            system: PROMPT.to_owned(),
            data: serde_json::to_string_pretty(self).unwrap_or_default(),
            schema: schema().to_string(),
            max_searches: MAX_SEARCHES,
            max_fetches: MAX_FETCHES,
            fetch_domains: self.domains.clone(),
            max_cost_micros: share,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // GM-37.1, R-GM-22, R-GM-26: a request holds the name, domains, category,
    // and task names, and nothing else: no mail, and no own guide.
    #[test]
    fn a_request_holds_only_what_the_confirmation_lists() {
        let long = "A".repeat(200);
        let request = Request::new(
            &long,
            &["northbank.test".to_owned()],
            "Finance",
            &[TaskId::ChangeEmail, TaskId::OtherEmails],
        );
        let task = request.web_task(NonZeroU64::MIN);
        let data: serde_json::Value = serde_json::from_str(&task.data).unwrap();
        let keys: Vec<&str> = data
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["category", "domains", "service", "tasks"]);
        assert_eq!(
            data["service"].as_str().unwrap().chars().count(),
            MAX_NAME_CHARS
        );
        assert_eq!(
            data["tasks"],
            serde_json::json!(["change-email", "other-emails"])
        );
        assert_eq!(task.fetch_domains, ["northbank.test"]);
        assert_eq!(task.tool_use, TOOL_LINE);
    }

    // GM-36.4, D-GM-133: a task the user added is asked by its name, held
    // to the name limit; with none, the request has no such field.
    #[test]
    fn an_added_task_is_asked_by_name() {
        let request = Request::new("Northbank", &["northbank.test".to_owned()], "Finance", &[])
            .with_own(vec!["Close my loyalty card".into(), "B".repeat(200)]);
        let data: serde_json::Value =
            serde_json::from_str(&request.web_task(NonZeroU64::MIN).data).unwrap();
        assert_eq!(data["own_tasks"][0], "Close my loyalty card");
        assert_eq!(
            data["own_tasks"][1].as_str().unwrap().chars().count(),
            MAX_NAME_CHARS
        );
    }

    // GM-39.2, GM-39.4, R-GM-22: a check adds the current sections and why
    // they may be stale; a flag says only that it was flagged, never why.
    #[test]
    fn a_check_sends_the_sections_and_why_but_no_reason() {
        use crate::services::catalog::GuideBody;
        use crate::services::guide_store::flags::GuideWhich;
        let current = Current {
            task: TaskId::ChangeEmail,
            which: GuideWhich::Ours,
            sections: vec![GuideSection {
                heading: "Steps".into(),
                body: GuideBody::Paragraph {
                    text: "Open Settings.".into(),
                },
                links: Vec::new(),
            }],
            flagged: true,
        };
        let task = Request::check(
            "Northbank",
            &["northbank.test".to_owned()],
            "Finance",
            &[current],
        )
        .web_task(NonZeroU64::MIN);
        let data: serde_json::Value = serde_json::from_str(&task.data).unwrap();
        assert_eq!(data["tasks"], serde_json::json!(["change-email"]));
        assert_eq!(data["check"][0]["why"], "The user flagged it as wrong.");
        assert_eq!(data["check"][0]["sections"][0]["heading"], "Steps");
        let keys: Vec<&str> = data["check"][0]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["sections", "task", "why"]);
    }
}
