//! Gmail's filters from the archive (GM-12), and the labels from the mail.
//! Gmail writes filters as an Atom feed: one `<entry>` per filter, and one
//! `<apps:property name=".." value=".."/>` per criterion or action. Nothing is
//! recreated anywhere. The user marks each row to recreate or ignore.

use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};

/// One filter, as two plain lines for the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filter {
    /// What it matches, such as `From alerts@chase.com`.
    pub criteria: String,
    /// What it does, such as `Skip the Inbox, label News`.
    pub action: String,
    /// It forwards mail somewhere, which the user should check.
    pub forwards: bool,
}

/// Read a Gmail filter file. Properties this app does not know are left out
/// of the lines. A file that does not parse gives no filters.
pub fn parse(xml: &str) -> Result<Vec<Filter>, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut out = Vec::new();
    let mut current: Option<Vec<(String, String)>> = None;
    loop {
        match reader.read_event().map_err(|err| err.to_string())? {
            Event::Start(e) if local(e.name().as_ref()) == "entry" => current = Some(Vec::new()),
            Event::End(e) if local(e.name().as_ref()) == "entry" => {
                if let Some(props) = current.take() {
                    if let Some(filter) = describe(&props) {
                        out.push(filter);
                    }
                }
            }
            Event::Empty(e) | Event::Start(e) if local(e.name().as_ref()) == "property" => {
                let Some(props) = current.as_mut() else {
                    continue;
                };
                let (mut name, mut value) = (None, None);
                for attr in e.attributes().flatten() {
                    let text = attr
                        .normalized_value(XmlVersion::Implicit1_0)
                        .map_err(|err| err.to_string())?
                        .into_owned();
                    match attr.key.as_ref() {
                        "name" => name = Some(text),
                        "value" => value = Some(text),
                        _ => {}
                    }
                }
                if let (Some(name), Some(value)) = (name, value) {
                    props.push((name, value));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(out)
}

/// A name without its namespace prefix, such as `entry` for `atom:entry`.
fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, local)| local)
}

fn describe(props: &[(String, String)]) -> Option<Filter> {
    let get = |key: &str| {
        props
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
            .filter(|value| !value.trim().is_empty())
    };
    let yes = |key: &str| get(key).is_some_and(|v| v.eq_ignore_ascii_case("true"));
    let mut criteria = Vec::new();
    if let Some(v) = get("from") {
        criteria.push(format!("From {v}"));
    }
    if let Some(v) = get("to") {
        criteria.push(format!("To {v}"));
    }
    if let Some(v) = get("subject") {
        criteria.push(format!("Subject \"{v}\""));
    }
    if let Some(v) = get("hasTheWord") {
        criteria.push(format!("Has the words \"{v}\""));
    }
    if let Some(v) = get("doesNotHaveTheWord") {
        criteria.push(format!("Without \"{v}\""));
    }
    if yes("hasAttachment") {
        criteria.push("Has an attachment".to_owned());
    }
    if let Some(rule) = size_rule(get("size"), get("sizeOperator"), get("sizeUnit")) {
        criteria.push(rule);
    }
    let mut action = Vec::new();
    if yes("shouldArchive") {
        action.push("Skip the Inbox".to_owned());
    }
    if yes("shouldMarkAsRead") {
        action.push("Mark as read".to_owned());
    }
    if yes("shouldStar") {
        action.push("Star it".to_owned());
    }
    if let Some(v) = get("label") {
        action.push(format!("Label {v}"));
    }
    if yes("shouldNeverSpam") {
        action.push("Never send to Spam".to_owned());
    }
    if yes("shouldAlwaysMarkAsImportant") {
        action.push("Mark as important".to_owned());
    }
    if yes("shouldTrash") {
        action.push("Delete it".to_owned());
    }
    let forward = get("forwardTo");
    if let Some(v) = forward {
        action.push(format!("Forwards to {v}. Check it still makes sense"));
    }
    if criteria.is_empty() && action.is_empty() {
        return None;
    }
    // "Skip the Inbox, label News": later phrases start lower case, and
    // names inside them keep their own case.
    let joined = |list: Vec<String>| {
        list.iter()
            .enumerate()
            .map(|(n, phrase)| {
                if n == 0 {
                    return phrase.clone();
                }
                let mut chars = phrase.chars();
                match chars.next() {
                    Some(first) => first.to_lowercase().chain(chars).collect(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    Some(Filter {
        criteria: if criteria.is_empty() {
            "Every message".to_owned()
        } else {
            criteria.join(", ")
        },
        action: if action.is_empty() {
            "Nothing this app can show".to_owned()
        } else {
            joined(action)
        },
        forwards: forward.is_some(),
    })
}

/// Folders that are Gmail's own, so not labels the user made.
/// A filter's size rule as words, such as "Larger than 10 MB". Gmail keeps
/// the size in bytes and the unit it was typed in; an odd value is no rule.
fn size_rule(size: Option<&str>, operator: Option<&str>, unit: Option<&str>) -> Option<String> {
    let bytes: u64 = size?.trim().parse().ok()?;
    let side = match operator? {
        "s_sl" => "Larger than",
        "s_ss" => "Smaller than",
        _ => return None,
    };
    let (per, name) = match unit.unwrap_or("s_sb") {
        "s_smb" => (1024 * 1024, "MB"),
        "s_skb" => (1024, "KB"),
        _ => (1, "bytes"),
    };
    let amount = bytes as f64 / per as f64;
    let shown = if amount.fract() == 0.0 {
        format!("{amount:.0}")
    } else {
        format!("{amount:.1}")
    };
    Some(format!("{side} {shown} {name}"))
}

/// A Gmail system label, such as INBOX or SENT, which is no folder to list.
pub fn is_system(folder: &str) -> bool {
    matches!(
        folder,
        "Inbox" | "Sent" | "Drafts" | "Spam" | "Trash" | "Archived" | "Chat"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = r#"<?xml version='1.0' encoding='UTF-8'?>
<feed xmlns='http://www.w3.org/2005/Atom' xmlns:apps='http://schemas.google.com/apps/2006'>
  <title>Mail Filters</title>
  <entry>
    <category term='filter'></category>
    <apps:property name='from' value='newsletter@harborweekly.test'/>
    <apps:property name='shouldArchive' value='true'/>
    <apps:property name='label' value='News'/>
  </entry>
  <entry>
    <apps:property name='hasTheWord' value='invoice &amp; receipt'/>
    <apps:property name='label' value='Receipts'/>
  </entry>
  <entry>
    <apps:property name='from' value='alerts@chase.com'/>
    <apps:property name='forwardTo' value='old.forward@example.org'/>
  </entry>
  <entry>
    <apps:property name='sizeOperator' value='s_sl'/>
  </entry>
  <entry>
    <apps:property name='hasAttachment' value='true'/>
    <apps:property name='size' value='10485760'/>
    <apps:property name='sizeOperator' value='s_sl'/>
    <apps:property name='sizeUnit' value='s_smb'/>
    <apps:property name='label' value='Big'/>
  </entry>
</feed>"#;

    #[test]
    fn each_entry_becomes_two_lines() {
        let filters = parse(FEED).unwrap();
        assert_eq!(filters.len(), 4);
        assert_eq!(filters[0].criteria, "From newsletter@harborweekly.test");
        assert_eq!(filters[0].action, "Skip the Inbox, label News");
        assert_eq!(filters[1].criteria, "Has the words \"invoice & receipt\"");
        assert!(filters[2].forwards);
        assert!(filters[2]
            .action
            .starts_with("Forwards to old.forward@example.org"));
        // A size rule shows in its row, as Gmail's own filter list says it.
        assert_eq!(filters[3].criteria, "Has an attachment, Larger than 10 MB");
    }

    #[test]
    fn odd_files_do_not_crash() {
        assert!(parse("not xml at all").unwrap().is_empty());
        let _ = parse("<feed><entry><apps:property name='from' value='a");
        assert!(parse("<feed></feed>").unwrap().is_empty());
    }
}
