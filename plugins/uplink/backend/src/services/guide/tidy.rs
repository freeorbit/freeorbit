//! Link addresses and the tidying a guide gets before it is saved (GM-31).

use freeorbit_plugin_api::PluginError;

use super::*;

/// What a link is called: its label, or its address when the label is blank.
pub(crate) fn label_or_address(label: &str, address: &str) -> String {
    match label.trim() {
        "" => address.trim().to_owned(),
        label => label.to_owned(),
    }
}

/// A web address for a link button. One typed with no scheme gets
/// `https://`. Any other scheme is refused (GM-31).
pub fn web_address(value: &str) -> Option<String> {
    let value = value.trim();
    if is_web_address(value) {
        return Some(value.to_owned());
    }
    if has_scheme(value) {
        return None;
    }
    let address = format!("https://{value}");
    is_web_address(&address).then_some(address)
}

/// A button's address: a web address, or a `mailto:` one as typed. The guide
/// opens https and mailto, and shows any other address as text (D-APP-058).
fn button_address(value: &str) -> Option<String> {
    let value = value.trim();
    let mail = value
        .get(..7)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("mailto:"));
    if mail {
        let rest = &value[7..];
        return (!rest.is_empty() && !rest.starts_with('?') && !rest.contains(char::is_whitespace))
            .then(|| value.to_owned());
    }
    web_address(value)
}

/// `mailto:` and `javascript:` have a scheme. `chase.com:443/x` does not,
/// because a scheme has no dot.
pub(super) fn has_scheme(value: &str) -> bool {
    let Some((scheme, _)) = value.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-')
}

/// Drop what is blank from a guide. None when nothing is left.
pub(super) fn tidy(guide: OwnGuide) -> Result<Option<OwnGuide>, PluginError> {
    match guide {
        OwnGuide::Note { note } => Ok((!note.trim().is_empty()).then_some(OwnGuide::Note { note })),
        OwnGuide::Sections { sections, sources } => {
            let mut kept = Vec::new();
            for section in sections {
                if let Some(section) = tidy_section(section)? {
                    kept.push(section);
                }
            }
            Ok((!kept.is_empty()).then_some(OwnGuide::Sections {
                sections: kept,
                sources: sources
                    .into_iter()
                    .filter(|source| is_web_address(&source.address))
                    .collect(),
            }))
        }
    }
}

/// Trim a section and drop its blank buttons. A bad button address is refused.
pub(super) fn tidy_section(section: GuideSection) -> Result<Option<GuideSection>, PluginError> {
    let heading = section.heading.trim().to_owned();
    let body = match section.body {
        GuideBody::Paragraph { text } => GuideBody::Paragraph {
            text: text.trim().to_owned(),
        },
        GuideBody::Steps { steps } => GuideBody::Steps {
            steps: steps
                .iter()
                .map(|step| step.trim().to_owned())
                .filter(|step| !step.is_empty())
                .collect(),
        },
    };
    let mut links = Vec::new();
    for link in section.links {
        let label = link.label.trim();
        let typed = link.address.trim();
        if label.is_empty() && typed.is_empty() {
            continue;
        }
        let address = button_address(typed).ok_or_else(|| {
            PluginError::Other(format!(
                "Use a web or mailto address for the button `{label}`."
            ))
        })?;
        let label = label_or_address(label, &address);
        links.push(GuideLink { label, address });
    }
    let empty_body = match &body {
        GuideBody::Paragraph { text } => text.is_empty(),
        GuideBody::Steps { steps } => steps.is_empty(),
    };
    if heading.is_empty() && empty_body && links.is_empty() {
        return Ok(None);
    }
    Ok(Some(GuideSection {
        heading,
        body,
        links,
    }))
}
