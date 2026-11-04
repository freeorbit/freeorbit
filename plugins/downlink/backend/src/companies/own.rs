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

fn email_ok(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.contains(char::is_whitespace)
        && !email.contains(['<', '>', ','])
}

fn form_ok(form: &str) -> bool {
    let lower = form.to_ascii_lowercase();
    let Some(rest) = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
    else {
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
        name: blank_to_none(&input.name)
            .is_none()
            .then(|| "Give the company's name.".to_owned()),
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
            own("Halcyon Gym", "", "https://halcyongym.example/privacy", ""),
            own("Halcyon Gym", "", "", "1 Test Street, Nowhere"),
        ] {
            assert_eq!(check_own(&good), OwnProblems::default());
        }
    }
}
