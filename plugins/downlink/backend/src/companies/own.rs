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

/// A domain after the @: a domain literal such as `[192.0.2.1]`, or dotted
/// labels with none empty, so `privacy@mosspike..test` is refused (D-DR-051).
fn domain_ok(domain: &str) -> bool {
    if let Some(inner) = domain.strip_prefix('[').and_then(|d| d.strip_suffix(']')) {
        return !inner.is_empty() && !inner.contains(char::is_whitespace);
    }
    domain.contains('.')
        && domain.split('.').all(|label| !label.is_empty())
        && !domain.contains(char::is_whitespace)
}

fn email_ok(email: &str) -> bool {
    let Some((local, domain)) = email.rsplit_once('@') else {
        return false;
    };
    local_ok(local)
        && domain_ok(domain)
        && (local.starts_with('"') || !local.contains('@'))
        && !email.contains(['<', '>', ','])
}

/// An https address with a host: a dotted name, or an IP. A user name or a
/// port is fine (D-DR-051).
fn form_ok(form: &str) -> bool {
    if form.contains(char::is_whitespace) {
        return false;
    }
    let Ok(url) = url::Url::parse(form) else {
        return false;
    };
    url.scheme() == "https"
        && match url.host() {
            Some(url::Host::Domain(name)) => name.contains('.'),
            Some(url::Host::Ipv4(_) | url::Host::Ipv6(_)) => true,
            None => false,
        }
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
        // C-DR-132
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

    /// The `typed-text`, `company-name`, `email-address`, and `form-url`
    /// input classes of the test data's formats.md and `prepare/by-hand.md`
    /// that the check alone decides (DR-04, R-DR-42, R-DR-43, R-DR-50, R-DR-63): each row
    /// is the field it is typed in, its value, and whether the check finds a
    /// problem with that field.
    #[test]
    fn each_typed_class_is_checked_as_its_row_says() {
        // C-DR-131, C-DR-132
        const WHITE_SPACE: [char; 25] = [
            '\u{9}', '\u{a}', '\u{b}', '\u{c}', '\u{d}', ' ', '\u{85}', '\u{a0}', '\u{1680}',
            '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}',
            '\u{2007}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}',
            '\u{205f}', '\u{3000}',
        ];
        let mixed =
            |n: usize| -> String { "نور ☕ e\u{301}".chars().cycle().take(n).collect() };
        let mut rows: Vec<(&str, &str, String, bool)> = WHITE_SPACE
            .iter()
            .map(|c| {
                (
                    "typed-text / Empty or blanks only",
                    "name",
                    c.to_string(),
                    true,
                )
            })
            .collect();
        rows.push((
            "typed-text / Empty or blanks only",
            "name",
            String::new(),
            true,
        ));
        rows.push((
            "typed-text / Empty or blanks only",
            "name",
            WHITE_SPACE.iter().collect(),
            true,
        ));
        for mark in [
            '\u{200b}', '\u{200c}', '\u{200d}', '\u{2060}', '\u{feff}', '\u{180e}',
        ] {
            rows.push((
                "typed-text / Zero-width marks",
                "name",
                mark.to_string(),
                false,
            ));
            rows.push((
                "typed-text / Zero-width marks",
                "name",
                format!("{mark}Moss & Pike{mark}"),
                false,
            ));
        }
        rows.extend([
            ("typed-text / Long", "postal", mixed(5_000), false),
            (
                "typed-text / Markup and hidden marks",
                "name",
                "<b>Moss</b> & Pike".into(),
                false,
            ),
            (
                "typed-text / Markup and hidden marks",
                "name",
                "\u{202e}ekiP & ssoM".into(),
                false,
            ),
            (
                "typed-text / Markup and hidden marks",
                "name",
                "[x](javascript:alert(1))".into(),
                false,
            ),
            (
                "company-name / At and past the limit",
                "name",
                mixed(200),
                false,
            ),
            (
                "company-name / At and past the limit",
                "name",
                mixed(201),
                true,
            ),
            (
                "company-name / At and past the limit",
                "name",
                mixed(10_000),
                true,
            ),
        ]);
        for email in [
            "privacy@",
            "@mosspike.test",
            "a@@mosspike.test",
            "a b@mosspike.test",
            "privacy@mosspike..test",
            "privacy@.mosspike.test",
            "privacy@mosspike.test.",
        ] {
            rows.push(("email-address / Malformed", "email", email.into(), true));
        }
        for email in [
            "a+tag@sub.mosspike.test",
            "\"a b\"@mosspike.test",
            "privacy@[192.0.2.1]",
        ] {
            rows.push((
                "email-address / Unusual but valid",
                "email",
                email.into(),
                false,
            ));
        }
        for email in [
            "privacy@bücher.test",
            "josé@bücher.test",
            "privacy@xn--bcher-kva.test",
        ] {
            rows.push((
                "email-address / Internationalized",
                "email",
                email.into(),
                false,
            ));
        }
        for form in [
            "http://mosspike.test/f",
            "http://brightkettle.test/privacy",
            "mosspike.test/f",
            "https:// mosspike.test",
            "javascript:alert(1)",
            "data:text/html,x",
        ] {
            rows.push(("form-url / Not an https URL", "form", form.into(), true));
        }
        for form in [
            "https://user@mosspike.test/f",
            "https://mosspike.test:8443/f",
            "https://192.0.2.7/privacy",
            "https://[2001:db8::7]/privacy",
            "HTTPS://MossPike.TEST/f",
            "https://bücher.test/privacy",
            "https://xn--bcher-kva.test/privacy",
        ] {
            rows.push((
                "form-url / Case and internationalized",
                "form",
                form.into(),
                false,
            ));
        }
        for (class, field, value, refused) in rows {
            let mut typed = own("Moss & Pike", "privacy@mosspike.test", "", "");
            match field {
                "name" => typed.name = value.clone(),
                "email" => typed.email = value.clone(),
                "form" => typed.form = value.clone(),
                _ => typed.postal = value.clone(),
            }
            let problems = check_own(&typed);
            let found = match field {
                "name" => problems.name.is_some(),
                "email" => problems.email.is_some(),
                "form" => problems.form.is_some(),
                _ => !problems.is_clear(),
            };
            let short: String = value.chars().take(30).collect();
            assert_eq!(found, refused, "{class}: {short:?}");
        }
    }
}
