//! What the stand-in answers: each plugin's script, matched by what the user said.

use serde_json::Value;

/// What the stand-in says when no script line matches, so a missing line shows on screen.
pub const UNSCRIPTED: &str = "The stand-in model has no answer scripted for this question.";
pub(super) const UNSCRIPTED_SEARCH: &str = "No results.";

/// One scripted answer: the reply when every `contains` is in the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub contains: Vec<String>,
    pub reply: String,
}

/// What the stand-in answers, from every plugin's script.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Script {
    pub answers: Vec<Line>,
    /// What the search tool returns, matched by its query.
    pub searches: Vec<Line>,
    /// What the page reader returns, matched by the page's address.
    pub pages: Vec<Line>,
}

fn lines(table: &toml::Table, key: &str, reply: &str) -> Result<Vec<Line>, String> {
    let Some(items) = table.get(key) else {
        return Ok(Vec::new());
    };
    let items = items
        .as_array()
        .ok_or_else(|| format!("{key} is a list of tables"))?;
    items
        .iter()
        .map(|item| {
            let contains = item
                .get("contains")
                .and_then(toml::Value::as_array)
                .ok_or_else(|| format!("each {key} has a contains list"))?
                .iter()
                .map(|text| text.as_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()
                .filter(|texts| !texts.is_empty())
                .ok_or_else(|| format!("each {key} contains one text or more"))?;
            let reply = item
                .get(reply)
                .and_then(toml::Value::as_str)
                .ok_or_else(|| format!("each {key} has a {reply}"))?
                .to_owned();
            Ok(Line { contains, reply })
        })
        .collect()
}

impl Script {
    /// Read one plugin's script: `[[answer]]` with `contains` and `reply`,
    /// `[[search]]` and `[[page]]` with `contains` and `text`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let table: toml::Table = text.parse().map_err(|err| format!("{err}"))?;
        Ok(Self {
            answers: lines(&table, "answer", "reply")?,
            searches: lines(&table, "search", "text")?,
            pages: lines(&table, "page", "text")?,
        })
    }

    /// Every plugin's script, in plugin order.
    pub fn all() -> Result<Self, String> {
        let mut all = Self::default();
        for plugin in crate::test_data_plugins() {
            let Some(text) = plugin.model_script else {
                continue;
            };
            let script = Self::parse(text).map_err(|err| format!("{}: {err}", plugin.id))?;
            all.answers.extend(script.answers);
            all.searches.extend(script.searches);
            all.pages.extend(script.pages);
        }
        Ok(all)
    }
}

pub(super) fn first<'a>(lines: &'a [Line], text: &str, fallback: &'a str) -> &'a str {
    lines
        .iter()
        .find(|line| line.contains.iter().all(|part| text.contains(part)))
        .map_or(fallback, |line| line.reply.as_str())
}

/// The text of a message, whether it is one string or a list of parts.
fn message_text(message: &Value) -> String {
    match &message["content"] {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// The last thing the user said in a chat request.
pub fn last_user_text(request: &Value) -> String {
    request["messages"]
        .as_array()
        .and_then(|messages| messages.iter().rev().find(|m| m["role"] == "user"))
        .map(message_text)
        .unwrap_or_default()
}

/// Every message in a chat request, in order.
pub(super) fn whole_text(request: &Value) -> String {
    request["messages"]
        .as_array()
        .map(|messages| {
            messages
                .iter()
                .map(message_text)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

/// The scripted reply to a chat request: the first line that matches the
/// user's last message, or else the first that matches the whole
/// conversation, since a button's request keeps its facts in the
/// instructions.
pub fn reply<'a>(script: &'a Script, request: &Value) -> &'a str {
    let last = first(&script.answers, &last_user_text(request), UNSCRIPTED);
    match last == UNSCRIPTED {
        true => first(&script.answers, &whole_text(request), UNSCRIPTED),
        false => last,
    }
}
