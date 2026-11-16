//! One service's fixed request to Claude (D-GM-071). It is built only from
//! this struct, so there is nowhere for mail, a subject, a count, or an
//! address to go (GM-37.1, SEC-MIN).

use freeorbit_plugin_api::WebTask;
use serde::Serialize;

use super::reply::schema;
use crate::services::catalog::TaskId;

/// The manifest's tool line for Claude's web tools.
pub const TOOL_LINE: &str = "claude-web";
const PROMPT: &str = include_str!("../../../../data/guides-prompt.md");
/// A name can come from a stranger's mail, so it has a limit (SEC-PROMPT).
const MAX_NAME_CHARS: usize = 80;
/// Searches and page reads one service may use.
const MAX_SEARCHES: u32 = 3;
const MAX_FETCHES: u32 = 4;

/// What Claude is told about one service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Request {
    pub service: String,
    pub domains: Vec<String>,
    pub category: String,
    pub tasks: Vec<String>,
}

impl Request {
    /// The request for one service.
    pub fn new(name: &str, domains: &[String], category: &str, tasks: &[TaskId]) -> Self {
        Self {
            service: name.chars().take(MAX_NAME_CHARS).collect(),
            domains: domains.to_vec(),
            category: category.to_owned(),
            tasks: tasks.iter().map(|t| t.id().to_owned()).collect(),
        }
    }

    /// The web task core runs: page reads only on the service's domains.
    pub fn task(&self) -> WebTask {
        WebTask {
            tool_use: TOOL_LINE.to_owned(),
            system: PROMPT.to_owned(),
            data: serde_json::to_string_pretty(self).unwrap_or_default(),
            schema: schema().to_string(),
            max_searches: MAX_SEARCHES,
            max_fetches: MAX_FETCHES,
            fetch_domains: self.domains.clone(),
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
        let task = request.task();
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
}
