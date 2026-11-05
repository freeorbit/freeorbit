//! The request letter (DR-07): the law's template filled in for one company,
//! the details the user gives, and the user's own edits.

use serde::Serialize;
use specta::Type;

use crate::dates::{due_date, Date};
use crate::laws::{Law, RightId};

/// What the user gives so the company can find them, kept per company (DR-07).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, serde::Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    pub name: String,
    pub account: String,
    /// A customer number or other reference the company already has.
    pub reference: String,
}

/// Blanks the user was asked to fill and has not, in the words the page shows.
pub const BLANK_NAME: &str = "your name";
pub const BLANK_ACCOUNT: &str = "the address you use with them";
pub const BLANK_CORRECTION: &str = "what is wrong, and what it should say";

/// A letter built from the template, and the blanks still open in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composed {
    pub text: String,
    pub blanks: Vec<&'static str>,
}

/// The user's details a letter under a law needs and does not have yet, in
/// the order the letter asks for them (DR-07).
pub fn details_blanks(details: &Details) -> Vec<&'static str> {
    [
        (BLANK_NAME, &details.name),
        (BLANK_ACCOUNT, &details.account),
    ]
    .into_iter()
    .filter(|(_, value)| value.trim().is_empty())
    .map(|(blank, _)| blank)
    .collect()
}

/// The user's name for a letter, or its blank in brackets, "[your name]".
pub fn name_or_blank(details: &Details) -> String {
    let name = details.name.trim();
    if name.is_empty() {
        format!("[{BLANK_NAME}]")
    } else {
        name.to_owned()
    }
}

fn or_blank(value: &str, blank: &'static str, open: &mut Vec<&'static str>) -> String {
    let value = value.trim();
    if value.is_empty() {
        open.push(blank);
        format!("[{blank}]")
    } else {
        value.to_owned()
    }
}

/// The law's letter for these rights, filled in. `written` is the day the
/// letter is written, from which the due date in it is worked out.
pub fn compose(
    law: &Law,
    company: &str,
    rights: &[RightId],
    correction: &str,
    details: &Details,
    written: Date,
) -> Composed {
    let mut blanks = Vec::new();
    let name = or_blank(&details.name, BLANK_NAME, &mut blanks);
    let account = or_blank(&details.account, BLANK_ACCOUNT, &mut blanks);
    let due = due_date(written, law.rule.months);
    // The letter says when it was written, above the greeting (DR-07, E2E-010).
    let mut parts = vec![
        long_date(written),
        law.letter.opening.replace("{company}", company.trim()),
    ];
    for right in law.rights.iter().filter(|right| rights.contains(&right.id)) {
        let mut part = right.part.trim().to_owned();
        if part.contains("{correction}") {
            part = part.replace(
                "{correction}",
                &or_blank(correction, BLANK_CORRECTION, &mut blanks),
            );
        }
        parts.push(part);
    }
    let mut details_part = law
        .letter
        .details
        .trim()
        .replace("{name}", &name)
        .replace("{account}", &account);
    if !details.reference.trim().is_empty() {
        details_part.push('\n');
        details_part.push_str(
            &law.letter
                .reference
                .replace("{reference}", details.reference.trim()),
        );
    }
    parts.push(details_part);
    parts.push(
        law.letter
            .closing
            .trim()
            .replace("{due_date}", &long_date(due)),
    );
    parts.push(law.letter.sign_off.trim().replace("{name}", &name));
    Composed {
        text: parts.join("\n\n"),
        blanks,
    }
}

/// "4 December 2026", as a letter writes a date.
pub fn long_date(date: Date) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let text = date.to_string();
    let mut parts = text.split('-');
    let (year, month, day) = (
        parts.next().unwrap_or_default(),
        parts
            .next()
            .and_then(|month| month.parse::<usize>().ok())
            .unwrap_or(1),
        parts
            .next()
            .and_then(|day| day.parse::<u32>().ok())
            .unwrap_or(1),
    );
    format!("{day} {} {year}", MONTHS[month.clamp(1, 12) - 1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::laws::shipped;

    fn gdpr() -> &'static Law {
        shipped().law("gdpr").unwrap()
    }

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    #[test]
    fn a_letter_names_each_right_chosen_in_order_with_the_deadline() {
        let details = Details {
            name: "Sam Rivera".into(),
            account: "sam@example.org".into(),
            reference: String::new(),
        };
        let letter = compose(
            gdpr(),
            "Streamly",
            &[RightId::Correction, RightId::Access],
            "My address is 14 Kade Street, not 4.",
            &details,
            day("2026-11-04"),
        );
        assert!(letter.blanks.is_empty());
        let text = &letter.text;
        assert!(text.starts_with("4 November 2026\n\nDear Streamly privacy team,"));
        let access = text.find("article 15").unwrap();
        let correction = text.find("article 16").unwrap();
        assert!(access < correction, "access comes before correction");
        assert!(!text.contains("article 17"));
        assert!(text.contains("My address is 14 Kade Street, not 4."));
        assert!(text.contains("My name: Sam Rivera\nThe address I use with you: sam@example.org"));
        assert!(text.contains("by 4 December 2026"));
        assert!(text.ends_with("Kind regards,\nSam Rivera"));
        assert!(!text.contains("reference"));
    }

    #[test]
    fn a_blank_the_user_was_asked_to_fill_shows_in_brackets_and_is_named() {
        let letter = compose(
            gdpr(),
            "Streamly",
            &[RightId::Correction],
            "  ",
            &Details::default(),
            day("2026-11-04"),
        );
        assert_eq!(letter.blanks, [BLANK_NAME, BLANK_ACCOUNT, BLANK_CORRECTION]);
        assert!(letter.text.contains("[your name]"));
        assert!(letter
            .text
            .contains("[what is wrong, and what it should say]"));
    }

    #[test]
    fn a_reference_is_added_only_when_given() {
        let details = Details {
            reference: "TEST-CUST-000417".into(),
            ..Details::default()
        };
        let letter = compose(
            gdpr(),
            "Streamly",
            &[RightId::Access],
            "",
            &details,
            day("2026-11-04"),
        );
        assert!(letter
            .text
            .contains("My reference with you: TEST-CUST-000417"));
    }

    #[test]
    fn the_due_date_in_the_letter_leaves_a_weekend() {
        // 14 June 2026 is a Sunday.
        let letter = compose(
            gdpr(),
            "A",
            &[RightId::Access],
            "",
            &Details::default(),
            day("2026-05-14"),
        );
        assert!(letter.text.contains("by 15 June 2026"));
        assert_eq!(long_date(day("2028-02-29")), "29 February 2028");
    }
}
