//! The request letter (DR-07): the law's template filled in for one company,
//! the details the user gives, and the user's own edits.

use serde::Serialize;
use specta::Type;

use super::progress::arrives;
use super::SentBy;
use crate::dates::{due_date, Date};
use crate::laws::{Law, Plain, RightId};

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
/// The blank a reminder or complaint leaves for the user's address.
pub const BLANK_ADDRESS: &str = "your address";
/// The blank a complaint leaves for the regulator after a move out of Europe (DR-13).
pub const BLANK_REGULATOR: &str = "the regulator";
/// Every blank a template can leave, each written in brackets in the text.
pub const BLANK_WORDS: [&str; 5] = [
    BLANK_NAME,
    BLANK_ACCOUNT,
    BLANK_CORRECTION,
    BLANK_ADDRESS,
    BLANK_REGULATOR,
];

/// The template blanks still in a text, such as "[your name]", in the order
/// of [`BLANK_WORDS`]. Text the user typed in brackets of their own is left
/// alone (DR-07, DR-12, DR-13).
pub fn blanks_in(text: &str) -> Vec<&'static str> {
    BLANK_WORDS
        .into_iter()
        .filter(|word| text.contains(&format!("[{word}]")))
        .collect()
}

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

/// The due date a letter written on `written` names: a month from the day
/// it reaches the company, which for post is the law's guess of a few days
/// later, as the Wait step counts it (DR-07, D-DR-075).
pub fn letter_due(law: &Law, written: Date, by: Option<SentBy>) -> Date {
    due_date(
        arrives(law, written, by.unwrap_or(SentBy::Email)),
        law.rule.months,
    )
}

#[cfg(test)]
/// The law's letter for these rights, filled in, as sent by email or a web
/// form. `written` is the day the letter is written, from which the due date
/// in it is worked out.
pub fn compose(
    law: &Law,
    company: &str,
    rights: &[RightId],
    correction: &str,
    details: &Details,
    written: Date,
) -> Composed {
    compose_by(law, company, rights, correction, details, written, None)
}

/// The law's letter as it goes by `by`: by post it names the due date from
/// the day it should arrive (D-DR-075).
pub fn compose_by(
    law: &Law,
    company: &str,
    rights: &[RightId],
    correction: &str,
    details: &Details,
    written: Date,
    by: Option<SentBy>,
) -> Composed {
    let mut blanks = Vec::new();
    let name = or_blank(&details.name, BLANK_NAME, &mut blanks);
    let account = or_blank(&details.account, BLANK_ACCOUNT, &mut blanks);
    let due = letter_due(law, written, by);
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

/// The plain letter for a request kept by hand: the same shape as a law's,
/// with no law, no article, and no due date (DR-07).
pub fn compose_plain(
    plain: &Plain,
    company: &str,
    rights: &[RightId],
    correction: &str,
    details: &Details,
    written: Date,
) -> Composed {
    let mut blanks = Vec::new();
    let name = or_blank(&details.name, BLANK_NAME, &mut blanks);
    let account = or_blank(&details.account, BLANK_ACCOUNT, &mut blanks);
    let mut parts = vec![
        long_date(written),
        plain.opening.replace("{company}", company.trim()),
    ];
    for right in plain
        .rights
        .iter()
        .filter(|right| rights.contains(&right.id))
    {
        let mut part = right.part.trim().to_owned();
        if part.contains("{correction}") {
            part = part.replace(
                "{correction}",
                &or_blank(correction, BLANK_CORRECTION, &mut blanks),
            );
        }
        parts.push(part);
    }
    let mut details_part = plain
        .details
        .trim()
        .replace("{name}", &name)
        .replace("{account}", &account);
    if !details.reference.trim().is_empty() {
        details_part.push('\n');
        details_part.push_str(
            &plain
                .reference
                .replace("{reference}", details.reference.trim()),
        );
    }
    parts.push(details_part);
    parts.push(plain.closing.trim().to_owned());
    parts.push(plain.sign_off.trim().replace("{name}", &name));
    Composed {
        text: parts.join("\n\n"),
        blanks,
    }
}

/// The plain reminder for a request kept by hand and sent on `sent` (DR-07).
pub fn plain_reminder(
    plain: &Plain,
    company: &str,
    rights: &[RightId],
    details: &Details,
    sent: Date,
) -> String {
    let asked: Vec<&str> = plain
        .rights
        .iter()
        .filter(|right| rights.contains(&right.id))
        .map(|right| right.asked.as_str())
        .collect();
    let account = if details.account.trim().is_empty() {
        format!("[{BLANK_ADDRESS}]")
    } else {
        details.account.trim().to_owned()
    };
    let reference = details.reference.trim();
    let reference_line = if reference.is_empty() {
        String::new()
    } else {
        format!("\n{}", plain.reference.replace("{reference}", reference))
    };
    plain
        .reminder
        .trim()
        .replace("{company}", company.trim())
        .replace("{sent_date}", &long_date(sent))
        .replace("{asked}", &asked.join(", and for "))
        .replace("{reference_line}", &reference_line)
        .replace("{account}", &account)
        .replace("{name}", &name_or_blank(details))
}

/// What a letter in the user's or a model's words no longer names (DR-20).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LetterCheck {
    /// The chosen rights whose article the letter no longer names, by label.
    pub missing: Vec<String>,
    /// The due date the template gives, when the letter no longer names it.
    pub no_deadline: Option<String>,
}

/// How far after "article" a number still belongs to it, as in "articles 15 and 16".
const ARTICLE_REACH: usize = 40;

/// Check `text` against the template's required lines: each chosen right's
/// article number after "article", and the due date as the template writes it.
pub fn check(law: &Law, rights: &[RightId], text: &str, written: Date) -> LetterCheck {
    check_by(law, rights, text, written, None)
}

/// The same check for a letter going by `by`, which by post looks for the
/// date from the day it should arrive (D-DR-075).
pub fn check_by(
    law: &Law,
    rights: &[RightId],
    text: &str,
    written: Date,
    by: Option<SentBy>,
) -> LetterCheck {
    let named = article_numbers(text);
    let missing = law
        .rights
        .iter()
        .filter(|right| rights.contains(&right.id) && !named.contains(&right.article.as_str()))
        .map(|right| right.label.clone())
        .collect();
    let due = long_date(letter_due(law, written, by));
    LetterCheck {
        missing,
        no_deadline: (!text.contains(&due)).then_some(due),
    }
}

/// Every number that follows the word "article", in any case.
fn article_numbers(text: &str) -> Vec<&str> {
    let lower = text.to_ascii_lowercase();
    let mut numbers = Vec::new();
    for (at, _) in lower.match_indices("article") {
        let start = at + "article".len();
        let mut end = (start + ARTICLE_REACH).min(text.len());
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let after = &text[start..end];
        numbers.extend(
            after
                .split(|c: char| !c.is_ascii_digit())
                .filter(|part| !part.is_empty()),
        );
    }
    numbers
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
    use crate::test_support::day;

    fn gdpr() -> &'static Law {
        shipped().law("gdpr").unwrap()
    }

    #[test]
    fn a_letter_names_each_right_chosen_in_order_with_the_deadline() {
        // DR-06.2, DR-06.1, DR-07.1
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
        // DR-06.2, DR-07.5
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
        // Only white space is blank, the no-break and ideographic
        // spaces too; a zero-width mark is not.
        let spaces = Details {
            name: "\u{a0}\u{3000} ".into(),
            account: "\u{200b}".into(),
            reference: String::new(),
        };
        let letter = compose(gdpr(), "Streamly", &[], "", &spaces, day("2026-11-04"));
        assert_eq!(letter.blanks, [BLANK_NAME]);
    }

    #[test]
    fn a_reference_is_added_only_when_given() {
        // DR-07.2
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

    fn streamly(written: &str) -> String {
        let details = Details {
            name: "Sam Rivera".into(),
            account: "sam@example.org".into(),
            reference: String::new(),
        };
        let rights = [RightId::Access, RightId::Erasure];
        compose(gdpr(), "Streamly", &rights, "", &details, day(written)).text
    }

    #[test]
    fn the_template_passes_its_own_check() {
        let rights = [RightId::Access, RightId::Erasure];
        let text = streamly("2026-11-04");
        assert_eq!(
            check(gdpr(), &rights, &text, day("2026-11-04")),
            LetterCheck::default()
        );
    }

    #[test]
    fn a_reworded_letter_still_names_articles_however_it_puts_them() {
        let rights = [RightId::Access, RightId::Erasure];
        let written = day("2026-11-04");
        for text in [
            "Hi, under Articles 15 and 17 of the GDPR, by 4 December 2026.",
            "As ARTICLE 15 allows, and article 17(1), by 4 December 2026.",
        ] {
            assert_eq!(
                check(gdpr(), &rights, text, written),
                LetterCheck::default(),
                "{text}"
            );
        }
    }

    #[test]
    fn a_letter_that_drops_a_right_or_the_deadline_says_which() {
        // DR-06.1, DR-07.13
        let rights = [RightId::Access, RightId::Erasure];
        let written = day("2026-11-04");
        let text = streamly("2026-11-04");
        let no_erasure = text.replace("article 17", "the law");
        let check_one = check(gdpr(), &rights, &no_erasure, written);
        assert_eq!(check_one.missing, ["Delete my data"]);
        assert_eq!(check_one.no_deadline, None);

        let no_date = text.replace("4 December 2026", "soon");
        let check_two = check(gdpr(), &rights, &no_date, written);
        assert!(check_two.missing.is_empty());
        assert_eq!(check_two.no_deadline.as_deref(), Some("4 December 2026"));

        // A number far from "article", or a bare number, does not count.
        let far = format!("article {} 15 17 by 4 December 2026", "x".repeat(60));
        assert_eq!(check(gdpr(), &rights, &far, written).missing.len(), 2);
        // A letter that ends right after "article", or cuts a letter in two, is not a panic.
        assert_eq!(check(gdpr(), &rights, "Article", written).missing.len(), 2);
        let wide = format!("article {}15", "é".repeat(20));
        assert_eq!(check(gdpr(), &rights, &wide, written).missing.len(), 2);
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
