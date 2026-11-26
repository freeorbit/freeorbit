//! Claude's reply to one request, read as outside input (GM-42.4, GM-42.5):
//! only an answer for a service that was sent, naming one of the categories,
//! is kept. Anything else leaves that service as it was.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::request::{answer_categories, Sent};
use crate::services::catalog::Category;

/// A reply larger than this is refused whole, as GM-29's is (D-GM-213).
pub const MAX_REPLY_BYTES: usize = 262_144;

/// One service's answer, as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub key: String,
    pub category: Category,
    /// `yes`, `no`, or `unsure`; a missing or odd answer is unsure (D-GM-192).
    pub account: &'static str,
}

/// A category as Claude named it, blind to capitals and to spaces at either
/// end (D-GM-212); never Unsorted (D-GM-211).
fn category(value: Option<&Value>) -> Option<Category> {
    let id = value?.as_str()?.trim().to_lowercase();
    answer_categories()
        .contains(&id.as_str())
        .then(|| Category::parse(&id))
        .flatten()
}

fn account(value: Option<&Value>) -> &'static str {
    match value
        .and_then(Value::as_str)
        .map(|text| text.trim().to_lowercase())
        .as_deref()
    {
        Some("yes") => "yes",
        Some("no") => "no",
        _ => "unsure",
    }
}

/// The answers to keep from one reply to `sent`. A service answered twice
/// in two ways is left as it was.
pub fn read(reply: &str, sent: &[Sent]) -> Vec<Answer> {
    if reply.len() > MAX_REPLY_BYTES {
        return Vec::new();
    }
    let Ok(value) = serde_json::from_str::<Value>(reply) else {
        return Vec::new();
    };
    let Some(items) = value.get("services").and_then(Value::as_array) else {
        return Vec::new();
    };
    let asked: BTreeSet<&str> = sent.iter().map(|s| s.key.as_str()).collect();
    let mut answers: BTreeMap<String, Option<Answer>> = BTreeMap::new();
    for item in items {
        let Some(key) = item.get("key").and_then(Value::as_str).map(str::trim) else {
            continue;
        };
        if !asked.contains(key) {
            continue;
        }
        let Some(category) = category(item.get("category")) else {
            continue;
        };
        let answer = Answer {
            key: key.to_owned(),
            category,
            account: account(item.get("account")),
        };
        match answers.get(key) {
            None => {
                answers.insert(key.to_owned(), Some(answer));
            }
            Some(Some(kept)) if kept.category != answer.category => {
                answers.insert(key.to_owned(), None);
            }
            Some(_) => {}
        }
    }
    answers.into_values().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sent() -> Vec<Sent> {
        ["harborhealth.example", "pactline.example", "mixed.example"]
            .into_iter()
            .map(|key| Sent::new(key, "Name", vec![key.to_owned()]))
            .collect()
    }

    fn one(category: &str, account: Value) -> String {
        serde_json::json!({ "services": [
            { "key": "harborhealth.example", "category": category, "account": account }
        ]})
        .to_string()
    }

    // GM-42.5, suggest-answer "Not a category" and D-GM-211: anything but an
    // answer category leaves the service as it was.
    #[test]
    fn a_category_not_in_the_set_is_left_out() {
        for bad in [
            "Insurance",
            "Finanzen",
            "Unsorted",
            "unsorted",
            "Finance, Health",
            "<script>Finance</script>",
            "",
            "7",
        ] {
            assert!(read(&one(bad, "yes".into()), &sent()).is_empty(), "{bad}");
        }
        let null =
            serde_json::json!({ "services": [{ "key": "harborhealth.example", "category": null }]});
        assert!(read(&null.to_string(), &sent()).is_empty());
    }

    // D-GM-212: capitals and spaces at either end still name the category.
    #[test]
    fn capitals_and_spaces_still_name_a_category() {
        for good in ["finance", " Finance ", "FINANCE"] {
            assert_eq!(
                read(&one(good, "yes".into()), &sent())[0].category,
                Category::Finance,
                "{good}"
            );
        }
    }

    // GM-42.9, D-GM-192: an odd account answer counts as unsure.
    #[test]
    fn an_odd_account_answer_is_unsure() {
        for (value, want) in [
            (Value::from("yes"), "yes"),
            (Value::from(" NO "), "no"),
            (Value::from("maybe"), "unsure"),
            (Value::from(true), "unsure"),
            (Value::from("I think so"), "unsure"),
            (Value::Null, "unsure"),
        ] {
            assert_eq!(
                read(&one("health", value.clone()), &sent())[0].account,
                want,
                "{value}"
            );
        }
    }

    // GM-42.5, GM-42.13, D-GM-213: a reply not in the shape, too large, or
    // answering a service not sent changes nothing; two different answers
    // for one service leave it as it was.
    #[test]
    fn an_odd_reply_keeps_nothing_it_should_not() {
        assert!(read("Harbor Health is Finance.", &sent()).is_empty());
        assert!(read(
            "{\"services\": [{\"key\": \"harborhealth.example\",",
            &sent()
        )
        .is_empty());
        assert!(read(&serde_json::json!({ "answers": [] }).to_string(), &sent()).is_empty());
        let unasked = serde_json::json!({ "services": [{ "key": "github.com", "category": "work", "account": "yes" }]});
        assert!(read(&unasked.to_string(), &sent()).is_empty());
        let twice = serde_json::json!({ "services": [
            { "key": "mixed.example", "category": "finance", "account": "yes" },
            { "key": "mixed.example", "category": "health", "account": "yes" },
            { "key": "pactline.example", "category": "work", "account": "no" }
        ]});
        let kept = read(&twice.to_string(), &sent());
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].key, "pactline.example");
        let huge = format!(
            "{{\"services\": [], \"pad\": \"{}\"}}",
            "x".repeat(MAX_REPLY_BYTES)
        );
        assert!(read(&huge, &sent()).is_empty());
    }
}
