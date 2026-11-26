//! The importance score (GM-15, D-GM-187): worked out on each read from what
//! the scan saw and today's date, never stored. It orders services inside a
//! category and the first ticks of Find new (GM-36), and its reasons show on
//! the row (GM-15.8).

use std::collections::BTreeSet;

use jiff::civil::Date;

/// A service's score and the words that say why, in the order the row shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Score {
    pub points: i32,
    pub reasons: Vec<String>,
}

/// What the score reads of one service.
pub struct Facts<'a> {
    pub kinds: &'a BTreeSet<String>,
    /// The first and last mail's day, `YYYY-MM-DD`.
    pub first: Option<&'a str>,
    pub last: Option<&'a str>,
    /// The assistant said the user likely holds an account there (GM-15.9).
    /// False until CH-42 stores the assistant's answers (MOD-332).
    pub assistant_account: bool,
}

use crate::services::placement::kind;

const ACCOUNT: &[&str] = &[kind::SIGNUP, kind::WELCOME, kind::VERIFY, kind::SECURITY];
const BILLS: &[&str] = &[kind::STATEMENT, kind::INVOICE];
const PURCHASES: &[&str] = &[
    kind::RECEIPT,
    kind::ORDER,
    kind::SHIPPING,
    kind::SUBSCRIPTION,
];

fn has(kinds: &BTreeSet<String>, any: &[&str]) -> bool {
    any.iter().any(|kind| kinds.contains(*kind))
}

/// Whole years from `from` to `to`, or None when a day cannot be read.
fn years(from: &str, to: &str) -> Option<i64> {
    let from: Date = from.parse().ok()?;
    let to: Date = to.parse().ok()?;
    let span = from.until((jiff::Unit::Year, to)).ok()?;
    Some(i64::from(span.get_years()))
}

/// The score on `today`, `YYYY-MM-DD`, by GM-15.6 and GM-15.7.
pub fn score(facts: &Facts, today: &str) -> Score {
    let kinds = facts.kinds;
    let mut points = 0;
    let mut reasons = Vec::new();
    let bills = has(kinds, BILLS);
    if bills {
        points += 3;
        reasons.push("bills");
    }
    if has(kinds, ACCOUNT) || facts.assistant_account {
        points += 3;
        reasons.push("account");
    }
    if !bills && has(kinds, PURCHASES) {
        points += 2;
        reasons.push("purchases");
    }
    if kinds.contains(kind::WROTE) {
        points += 2;
        reasons.push("you wrote");
    }
    if kinds.contains(kind::WROTE_TEAM) {
        points += 2;
        reasons.push("to their team");
    }
    let quiet = facts.last.and_then(|last| years(last, today));
    let mut since = None;
    match quiet {
        Some(0) => {
            points += 2;
            reasons.push("active");
        }
        Some(1 | 2) => points += 1,
        Some(age) if age >= 5 => {
            points -= 3;
            since = facts.last.map(|last| format!("not since {}", &last[..4]));
        }
        _ => {}
    }
    if let (Some(first), Some(last)) = (facts.first, facts.last) {
        if years(first, last).is_some_and(|span| span >= 2) {
            points += 1;
        }
    }
    if kinds.len() == 1 && kinds.contains(kind::NEWSLETTER) {
        points -= 3;
        reasons.push("list mail only");
    }
    let mut words: Vec<String> = reasons.into_iter().map(str::to_owned).collect();
    words.extend(since);
    if let Some(first) = words.first_mut() {
        let mut chars = first.chars();
        if let Some(c) = chars.next() {
            *first = c.to_uppercase().chain(chars).collect();
        }
    }
    Score {
        points,
        reasons: words,
    }
}

/// Whether a service's only kind is mail the user wrote to a person, which
/// Find new's first ticks pass over (GM-36.11, D-GM-195).
pub fn only_wrote(kinds: &BTreeSet<String>, assistant_account: bool) -> bool {
    !assistant_account && kinds.len() == 1 && kinds.contains(kind::WROTE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(tokens: &[&str]) -> BTreeSet<String> {
        tokens.iter().map(|token| (*token).to_owned()).collect()
    }

    fn at(tokens: &[&str], first: &str, last: &str) -> Score {
        let kinds = kinds(tokens);
        score(
            &Facts {
                kinds: &kinds,
                first: Some(first),
                last: Some(last),
                assistant_account: false,
            },
            "2026-11-13",
        )
    }

    // GM-15.6, GM-15.7, GM-15.8: DS-GM-29's rows give their spec's scores.
    #[test]
    fn the_planted_rows_score_as_the_spec_says() {
        assert_eq!(at(&["statement"], "2010-01-01", "2026-10-20").points, 6);
        assert_eq!(
            at(&["order", "shipping"], "2024-03-01", "2026-10-20").points,
            5
        );
        assert_eq!(at(&["subscription"], "2023-01-01", "2024-08-20").points, 3);
        assert_eq!(at(&["newsletter"], "2014-02-01", "2020-06-20").points, -5);
        assert_eq!(
            at(&["invoice", "order"], "2025-12-01", "2026-02-20").points,
            5
        );
        assert_eq!(
            at(
                &["signup", "welcome", "verify", "security"],
                "2026-05-01",
                "2026-09-20"
            )
            .points,
            5
        );
        assert_eq!(at(&[], "2019-02-01", "2019-08-20").points, -3);
        assert_eq!(
            at(&["wrote", "wrote-team"], "2026-03-10", "2026-03-10").points,
            6
        );
        assert_eq!(
            at(
                &["statement", "welcome", "security"],
                "2017-03-01",
                "2018-09-20"
            )
            .points,
            3
        );
    }

    // GM-15.8: the reasons read as the row shows them.
    #[test]
    fn the_reasons_read_in_order() {
        assert_eq!(
            at(&["statement", "welcome"], "2025-01-01", "2026-10-20").reasons,
            ["Bills", "account", "active"]
        );
        assert_eq!(
            at(&["signup"], "2015-01-01", "2019-06-20").reasons,
            ["Account", "not since 2019"]
        );
        assert_eq!(
            at(&["newsletter"], "2026-01-01", "2026-10-20").reasons,
            ["Active", "list mail only"]
        );
    }

    // GM-15.9: the assistant's yes counts as an account kind.
    #[test]
    fn the_assistants_yes_counts_as_an_account() {
        let none = kinds(&["wrote"]);
        let facts = Facts {
            kinds: &none,
            first: Some("2026-01-01"),
            last: Some("2026-10-01"),
            assistant_account: true,
        };
        assert_eq!(score(&facts, "2026-11-13").points, 7);
        assert!(!only_wrote(&none, true));
        assert!(only_wrote(&none, false));
        assert!(!only_wrote(&kinds(&["wrote", "wrote-team"]), false));
    }
}
