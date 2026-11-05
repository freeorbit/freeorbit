//! Checking a company the user adds or edits (DR-04): a name, and at least
//! one way to reach them that looks right.

use serde::{Deserialize, Serialize};
use specta::Type;

/// What the user typed for a company of their own (DR-04).
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OwnCompany {
    pub name: String,
    pub email: String,
    pub form: String,
    pub postal: String,
}

/// What is wrong with an own company, field by field. All None means it can be saved.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OwnProblems {
    pub name: Option<String>,
    pub email: Option<String>,
    pub form: Option<String>,
    /// Set when none of the three ways to reach them is given.
    pub contact: Option<String>,
}

impl OwnProblems {
    pub(super) fn is_clear(&self) -> bool {
        *self == OwnProblems::default()
    }
}

pub(super) fn blank_to_none(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// The longest company name kept, in characters (E2E-016).
pub const NAME_MAX: usize = 200;

/// A local part in quotes, such as `"data protection"`, may hold spaces (RFC 5322).
fn local_ok(local: &str) -> bool {
    if let Some(inner) = local
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    {
        return !inner.is_empty() && !inner.contains(['"', '\\', '\n', '\r']);
    }
    !local.is_empty() && !local.contains(char::is_whitespace) && !local.contains('"')
}

fn email_ok(email: &str) -> bool {
    let Some((local, domain)) = email.rsplit_once('@') else {
        return false;
    };
    local_ok(local)
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains(char::is_whitespace)
        && (local.starts_with('"') || !local.contains('@'))
        && !email.contains(['<', '>', ','])
}

fn form_ok(form: &str) -> bool {
    let lower = form.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    host.contains('.') && !form.contains(char::is_whitespace)
}

/// What is wrong with an own company, if anything, so the page can say it under each field (DR-04).
pub fn check_own(input: &OwnCompany) -> OwnProblems {
    let (email, form, postal) = (
        blank_to_none(&input.email),
        blank_to_none(&input.form),
        blank_to_none(&input.postal),
    );
    OwnProblems {
        name: match blank_to_none(&input.name) {
            None => Some("Give the company's name.".to_owned()),
            Some(name) if name.chars().count() > NAME_MAX => Some(format!(
                "This name is too long. Keep it to {NAME_MAX} characters."
            )),
            Some(_) => None,
        },
        email: email.as_deref().filter(|email| !email_ok(email)).map(|_| {
            "This is not an email address. It needs a name, an @, and a domain, such as privacy@company.example."
                .to_owned()
        }),
        form: form.as_deref().filter(|form| !form_ok(form)).map(|_| {
            "This is not a web address. It starts with https://, such as https://company.example/privacy."
                .to_owned()
        }),
        contact: (email.is_none() && form.is_none() && postal.is_none())
            .then(|| "Give at least one of the three.".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own(name: &str, email: &str, form: &str, postal: &str) -> OwnCompany {
        OwnCompany {
            name: name.into(),
            email: email.into(),
            form: form.into(),
            postal: postal.into(),
        }
    }

    #[test]
    fn an_own_company_needs_a_name_and_a_contact_and_says_what_is_wrong() {
        let problems = check_own(&own("  ", " ", "", ""));
        assert!(problems.name.is_some() && problems.contact.is_some());
        let problems = check_own(&own(
            "Halcyon Gym",
            "privacy at halcyongym",
            "halcyongym.example/form",
            "",
        ));
        assert!(problems
            .email
            .unwrap()
            .starts_with("This is not an email address."));
        assert!(problems
            .form
            .unwrap()
            .starts_with("This is not a web address."));
        assert!(problems.contact.is_none());
        for good in [
            own("Halcyon Gym", "dpo+dsar@eu.halcyongym.example", "", ""),
            own(
                "Halcyon Gym",
                "\"data protection\"@halcyongym.example",
                "",
                "",
            ),
            own("Halcyon Gym", "", "https://halcyongym.example/privacy", ""),
            own("Halcyon Gym", "", "", "1 Test Street, Nowhere"),
        ] {
            assert_eq!(check_own(&good), OwnProblems::default());
        }
    }

    #[test]
    fn plain_http_spaces_outside_quotes_and_overlong_names_are_refused() {
        // E2E-014: the message says a web address starts with https://.
        let problems = check_own(&own(
            "Halcyon Gym",
            "",
            "http://halcyongym.example/privacy",
            "",
        ));
        assert!(problems.form.is_some());
        for bad in [
            "data protection@halcyongym.example",
            "\"\"@halcyongym.example",
            "a\"b@halcyongym.example",
        ] {
            assert!(
                check_own(&own("Halcyon Gym", bad, "", "")).email.is_some(),
                "{bad}"
            );
        }
        // E2E-016: a name is kept to NAME_MAX characters, counted as characters, not bytes.
        let long = "ß".repeat(NAME_MAX);
        assert!(check_own(&own(&long, "a@halcyongym.example", "", ""))
            .name
            .is_none());
        let longer = "A".repeat(NAME_MAX + 1);
        assert!(check_own(&own(&longer, "a@halcyongym.example", "", ""))
            .name
            .unwrap()
            .starts_with("This name is too long."));
    }
}
