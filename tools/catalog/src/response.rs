//! What a model must return for one service, in `<id>.response.json`. Unknown
//! fields are refused, so a field the tool does not read cannot pass unseen.

use dealphabet_degoogle_gmail::{GuideBody, GuideLink, GuideSection};
use serde::{Deserialize, Serialize};

/// The largest response file read.
pub const MAX_RESPONSE_BYTES: u64 = 256 * 1024;

/// A label and an `https` address: a link button, or a source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireLink {
    pub label: String,
    pub address: String,
}

/// A guide section as JSON. It has `text` or `steps`, never both, as the
/// service file does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireSection {
    pub heading: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<WireLink>,
}

/// What the guide says about changing the sign-in email.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SignInEmail {
    /// A section says how, and it names the email.
    Covered,
    /// The service has no such setting.
    NoSetting,
    /// The sources do not say. `notes` must say so.
    NotInSources,
}

/// One service's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Response {
    /// The id in the request. It must match the file's name.
    pub id: String,
    /// True when the current sections still hold. `sections` is then empty,
    /// and only the checked date, the sources, and the hashes change.
    #[serde(default)]
    pub unchanged: bool,
    /// A category from the request's list. Required for a new service. A
    /// refresh keeps its category, so it leaves this out.
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub sections: Vec<WireSection>,
    /// The pages read. Required even when `unchanged` is true.
    pub sources: Vec<WireLink>,
    pub sign_in_email: SignInEmail,
    /// Why no source is on a domain of the service, when none is.
    #[serde(default)]
    pub off_domain_reason: Option<String>,
    /// Anything Ken should read in review.
    #[serde(default)]
    pub notes: String,
}

impl Response {
    /// Parse a response file. The reason names what is wrong.
    pub fn parse(text: &str) -> Result<Self, serde_json::Error> {
        let mut response: Self = serde_json::from_str(text)?;
        response.category = response.category.filter(|name| !name.trim().is_empty());
        Ok(response)
    }
}

/// The shape of a response, as a request carries it to the model. A test holds
/// it to `Response`, so the two cannot drift.
pub const RESPONSE_SHAPE: &str = r#"{
  "id": "the id in the request",
  "unchanged": false,
  "category": "one of categories, for a new service only",
  "sections": [
    {
      "heading": "Change your email",
      "steps": ["One action per step."],
      "links": [{ "label": "Account", "address": "https://help.service.test/account" }]
    },
    { "heading": "Good to know", "text": "One paragraph. A section has text or steps, not both." }
  ],
  "sources": [{ "label": "Help Center", "address": "https://help.service.test/email" }],
  "sign_in_email": "covered, no-setting, or not-in-sources",
  "off_domain_reason": "why no source is on the service's domains, only when none is",
  "notes": "anything the reviewer should know"
}"#;

/// A plugin section as JSON, so a request shows the same shape a response has.
pub fn wire_section(section: &GuideSection) -> WireSection {
    let (text, steps) = match &section.body {
        GuideBody::Paragraph { text } => (Some(text.clone()), None),
        GuideBody::Steps { steps } => (None, Some(steps.clone())),
    };
    WireSection {
        heading: section.heading.clone(),
        text,
        steps,
        links: section
            .links
            .iter()
            .map(|link| WireLink {
                label: link.label.clone(),
                address: link.address.clone(),
            })
            .collect(),
    }
}

/// A checked section as the plugin holds it, trimmed as the loader trims.
/// None when it does not have exactly one of text and steps.
pub fn guide_section(section: &WireSection) -> Option<GuideSection> {
    let body = match (&section.text, &section.steps) {
        (Some(text), None) => GuideBody::Paragraph {
            text: text.trim().to_owned(),
        },
        (None, Some(steps)) => GuideBody::Steps {
            steps: steps.iter().map(|step| step.trim().to_owned()).collect(),
        },
        _ => return None,
    };
    Some(GuideSection {
        heading: section.heading.trim().to_owned(),
        body,
        links: section
            .links
            .iter()
            .map(|link| GuideLink {
                label: link.label.trim().to_owned(),
                address: link.address.trim().to_owned(),
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_documented_shape_parses_but_for_its_placeholder_enum() {
        let shape = RESPONSE_SHAPE.replace("covered, no-setting, or not-in-sources", "covered");
        let response = Response::parse(&shape).unwrap();
        assert_eq!(response.sections.len(), 2);
        assert_eq!(response.sign_in_email, SignInEmail::Covered);
    }

    #[test]
    fn an_empty_category_counts_as_left_out() {
        let shape = RESPONSE_SHAPE.replace("covered, no-setting, or not-in-sources", "covered");
        let empty = shape.replace("one of categories, for a new service only", "");
        assert_eq!(Response::parse(&empty).unwrap().category, None);
    }

    #[test]
    fn an_extra_field_is_refused_at_every_level() {
        let shape = RESPONSE_SHAPE.replace("covered, no-setting, or not-in-sources", "covered");
        for extra in [
            shape.replacen("\"id\":", "\"extra\": 1, \"id\":", 1),
            shape.replacen("\"heading\":", "\"extra\": 1, \"heading\":", 1),
            shape.replacen("\"label\": \"Help", "\"extra\": 1, \"label\": \"Help", 1),
        ] {
            assert!(Response::parse(&extra).is_err(), "{extra}");
        }
    }
}
