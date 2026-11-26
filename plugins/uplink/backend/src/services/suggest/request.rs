//! One request of up to 50 services to Claude (GM-42, D-GM-198). It is built
//! only from this struct, so there is nowhere for mail, a subject, a count, a
//! year, or an address to go (GM-42.3, SEC-MIN).

use std::num::NonZeroU64;

use freeorbit_plugin_api::WebTask;
use serde::Serialize;

use crate::services::catalog::Category;

/// The manifest's tool line for Suggest categories, whose Ask each time,
/// Allow, or Off is the user's (D-GM-197).
pub const TOOL_LINE: &str = "suggest-categories";
const PROMPT: &str = include_str!("../../../../data/categories-prompt.md");
/// A name can come from a stranger's mail, so it has a limit (SEC-PROMPT).
const MAX_NAME_CHARS: usize = 80;
/// A domain's longest form, as DNS allows, and the most sent for one
/// service: a domain comes from a stranger's mail (SEC-113, SEC-PROMPT).
const MAX_DOMAIN_CHARS: usize = 253;
const MAX_DOMAINS: usize = 10;
/// Services in one request (D-GM-198).
pub const PER_REQUEST: usize = 50;

/// One service as it is sent: its name from the scan and its domains
/// (GM-42.3, GM-42.10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sent {
    pub key: String,
    pub name: String,
    pub domains: Vec<String>,
}

impl Sent {
    pub fn new(key: &str, name: &str, domains: Vec<String>) -> Self {
        Self {
            key: key.to_owned(),
            name: name.chars().take(MAX_NAME_CHARS).collect(),
            domains: domains
                .into_iter()
                .take(MAX_DOMAINS)
                .map(|domain| domain.chars().take(MAX_DOMAIN_CHARS).collect())
                .collect(),
        }
    }
}

#[derive(Serialize)]
struct Data<'a> {
    services: &'a [Sent],
}

/// The categories an answer may name: every one but Unsorted (D-GM-211).
pub fn answer_categories() -> Vec<&'static str> {
    Category::SUGGESTED
        .into_iter()
        .filter(|category| *category != Category::Unsorted)
        .map(Category::id)
        .collect()
}

/// The reply's schema: for each service its key, a category, and an
/// account answer.
pub fn schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "services": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "key": { "type": "string" },
                        "category": { "type": "string", "enum": answer_categories() },
                        "account": { "type": "string", "enum": ["yes", "no", "unsure"] }
                    },
                    "required": ["key", "category", "account"],
                    "additionalProperties": false
                }
            }
        },
        "required": ["services"],
        "additionalProperties": false
    })
}

/// The web task for these services: no searches and no pages (D-GM-197),
/// held to `cap`.
pub fn web_task(services: &[Sent], cap: NonZeroU64) -> WebTask {
    WebTask {
        tool_use: TOOL_LINE.to_owned(),
        system: PROMPT.to_owned(),
        data: serde_json::to_string_pretty(&Data { services }).unwrap_or_default(),
        schema: schema().to_string(),
        max_searches: 0,
        max_fetches: 0,
        fetch_domains: Vec::new(),
        max_cost_micros: cap,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // GM-42.3, GM-42.10, R-GM-78: a request holds each service's key, name,
    // and domains, and nothing else; the name is held to its limit, and no
    // tool may search or read a page.
    #[test]
    fn a_request_holds_only_names_and_domains() {
        let long = "A".repeat(200);
        let sent = [Sent::new(
            "harborhealth.example",
            &long,
            vec!["harborhealth.example".into(), "harborhealth.test".into()],
        )];
        let task = web_task(&sent, NonZeroU64::MIN);
        let data: serde_json::Value = serde_json::from_str(&task.data).unwrap();
        let keys: Vec<&str> = data["services"][0]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["domains", "key", "name"]);
        assert_eq!(data.as_object().unwrap().len(), 1);
        assert_eq!(
            data["services"][0]["name"]
                .as_str()
                .unwrap()
                .chars()
                .count(),
            MAX_NAME_CHARS
        );
        assert_eq!((task.max_searches, task.max_fetches), (0, 0));
        assert!(task.fetch_domains.is_empty());
        assert_eq!(task.tool_use, TOOL_LINE);
        assert!(!answer_categories().contains(&"unsorted"));
    }

    // SEC-113: each domain and the number of domains are held to a limit.
    #[test]
    fn domains_are_held_to_a_limit() {
        let many: Vec<String> = (0..30)
            .map(|n| format!("{}{n}.test", "d".repeat(300)))
            .collect();
        let sent = Sent::new("Name", "Name", many);
        assert_eq!(sent.domains.len(), MAX_DOMAINS);
        assert!(sent
            .domains
            .iter()
            .all(|d| d.chars().count() == MAX_DOMAIN_CHARS));
    }

    // MOD-340: every category an answer may name passes migration 0007's check.
    #[test]
    fn every_answer_category_passes_the_tables_check() {
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            Ok(crate::services::store::seed_found(
                conn,
                "harbor.test",
                2,
                &[],
            )?)
        })
        .unwrap();
        for category in answer_categories() {
            let answer = [(
                "harbor.test".to_owned(),
                category.to_owned(),
                "yes".to_owned(),
            )];
            ctx.with_db(|conn| {
                Ok(crate::services::store::save_suggestions(
                    conn,
                    &answer,
                    "2026-11-13",
                )?)
            })
            .unwrap_or_else(|err| panic!("{category}: {err}"));
        }
    }
}
