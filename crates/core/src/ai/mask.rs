//! Personal details sent to a model as placeholders, and filled back in after
//! (D-DR-039, D-DR-045, D-DR-053, D-DR-054). A plugin names the details; this
//! picks a token that is not already in the text, so the user's own
//! placeholder-shaped words are left alone, and says which placeholder an
//! answer dropped, added, or changed.
//!
//! A detail is found however it is written (SEC-091): composed and decomposed
//! letters match, letter case is compared a character at a time, any run of
//! white space stands for a space, and a name's words each have a placeholder
//! of their own. Text around a detail goes exactly as typed.

use crate::ai::types::Filled;
use freeorbit_plugin_api::Masked;
use serde::Serialize;
use specta::Type;
use unicode_normalization::UnicodeNormalization;

/// What happened to one placeholder in a model's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Change {
    Dropped,
    Added,
    Changed,
}

/// One placeholder the answer did not keep as it was sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PlaceholderChange {
    /// The detail in the plugin's words, or the changed token as it came back.
    pub detail: String,
    pub change: Change,
}

/// One detail, or one word of it, and the token it goes as.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    token: String,
    /// The value in NFC, as filled back in.
    value: String,
    /// The value's words in NFD, matched in order across any white space.
    words: Vec<Vec<char>>,
    detail: String,
}

/// The details for one action, each with the token it goes as.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Masks(Vec<Entry>);

/// A word shorter than this is not masked on its own.
const SHORTEST_WORD: usize = 2;

impl Masks {
    /// Tokens for `details`, none of them already in `texts`. A blank detail
    /// sends nothing, so it needs no token. `keep` is the masks made before for
    /// the same topic: a value they hold keeps its token where it can.
    pub(crate) fn new(details: Vec<Masked>, texts: &[&str], keep: &Masks) -> Self {
        let texts: Vec<String> = texts.iter().map(|text| (*text).to_owned()).collect();
        let free = |token: &str| texts.iter().all(|text| !text.contains(token));
        let mut entries: Vec<Entry> = Vec::new();
        for detail in details {
            let value = nfc(detail.value.trim());
            if value.is_empty() {
                continue;
            }
            let mut wanted = vec![(detail.token.clone(), value.clone())];
            let words: Vec<&str> = value.split_whitespace().collect();
            if detail.words && words.len() > 1 {
                let base = detail.token.trim_end_matches(']');
                for (n, word) in words.iter().enumerate() {
                    if word.chars().count() >= SHORTEST_WORD {
                        wanted.push((format!("{base} PART {}]", n + 1), (*word).to_owned()));
                    }
                }
            }
            for (token, value) in wanted {
                let taken = |candidate: &str| entries.iter().any(|e| e.token == candidate);
                let kept = keep
                    .0
                    .iter()
                    .find(|entry| {
                        entry.value == value && free(&entry.token) && !taken(&entry.token)
                    })
                    .map(|entry| entry.token.clone());
                let base = token.trim_end_matches(']').to_owned();
                let token = kept.unwrap_or_else(|| {
                    std::iter::once(token.clone())
                        .chain((2..).map(|n| format!("{base} {n}]")))
                        .find(|candidate| free(candidate) && !taken(candidate))
                        .unwrap_or(token)
                });
                entries.push(Entry {
                    words: value
                        .split_whitespace()
                        .map(|word| word.nfd().collect())
                        .collect(),
                    token,
                    value,
                    detail: detail.detail.clone(),
                });
            }
        }
        Self(entries)
    }

    /// `text` with each detail, however it is written, as its token, and the
    /// rest as typed. One pass, the longest detail first at each place, so a
    /// token written in is never matched again.
    pub(crate) fn mask(&self, text: &str) -> String {
        let typed: Vec<char> = text.chars().collect();
        // Each typed character decomposed, with the typed character it came from.
        let stream: Vec<(char, usize)> = typed
            .iter()
            .enumerate()
            .flat_map(|(n, c)| c.to_string().nfd().map(move |d| (d, n)).collect::<Vec<_>>())
            .collect();
        let mut longest: Vec<&Entry> = self.0.iter().collect();
        longest.sort_by_key(|entry| std::cmp::Reverse(entry.value.chars().count()));
        let mut out = String::with_capacity(text.len());
        let mut at = 0;
        while at < stream.len() {
            let starts_a_character = at == 0 || stream[at - 1].1 != stream[at].1;
            let found = starts_a_character
                .then(|| {
                    longest.iter().find_map(|entry| {
                        matches_at(&stream, at, &entry.words)
                            .filter(|end| {
                                *end == stream.len() || stream[*end].1 != stream[end - 1].1
                            })
                            .map(|end| (entry, end))
                    })
                })
                .flatten();
            match found {
                Some((entry, end)) => {
                    out.push_str(&entry.token);
                    at = end;
                }
                None => {
                    let n = stream[at].1;
                    out.push(typed[n]);
                    while at < stream.len() && stream[at].1 == n {
                        at += 1;
                    }
                }
            }
        }
        out
    }

    /// `text` with every token, each time it comes, as its detail.
    pub(crate) fn fill(&self, text: &str) -> String {
        // The longest token first, so `[MY NAME PART 1]` is filled whole.
        let mut longest: Vec<&Entry> = self.0.iter().collect();
        longest.sort_by_key(|entry| std::cmp::Reverse(entry.token.len()));
        longest.into_iter().fold(text.to_owned(), |text, entry| {
            text.replace(&entry.token, &entry.value)
        })
    }

    /// Fill the part of `sent` not yet in `text` for good, as a reply streams.
    /// What may still become a token, from a `[` no `]` has closed and no
    /// longer than the longest token, is shown as written and filled again at
    /// the next chunk. The result is `fill(sent)`, but each chunk costs only
    /// its own length (PERF-009).
    pub(crate) fn fill_more(&self, sent: &str, text: &mut String, filled: &mut Filled) {
        let rest = &sent[filled.sent..];
        let longest = self
            .0
            .iter()
            .map(|entry| entry.token.len())
            .max()
            .unwrap_or(0);
        let closed = rest.rfind(']').map_or(0, |at| at + 1);
        let open = rest[closed..]
            .match_indices('[')
            .map(|(at, _)| closed + at)
            .find(|at| rest.len() - at < longest);
        let cut = open.unwrap_or(rest.len());
        text.truncate(filled.text);
        text.push_str(&self.fill(&rest[..cut]));
        filled.sent += cut;
        filled.text = text.len();
        text.push_str(&rest[cut..]);
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The placeholders `answer` did not keep from `sent`: one sent and gone,
    /// one not sent and added, and a bracketed one that looks like a token
    /// but is none of them. A detail is named once for each change.
    pub(crate) fn changes(&self, sent: &str, answer: &str) -> Vec<PlaceholderChange> {
        let mut changes: Vec<PlaceholderChange> = Vec::new();
        let mut note = |detail: &str, change: Change| {
            if !changes
                .iter()
                .any(|c| c.detail == detail && c.change == change)
            {
                changes.push(PlaceholderChange {
                    detail: detail.to_owned(),
                    change,
                });
            }
        };
        for entry in &self.0 {
            match (sent.contains(&entry.token), answer.contains(&entry.token)) {
                (true, false) => note(&entry.detail, Change::Dropped),
                (false, true) => note(&entry.detail, Change::Added),
                _ => {}
            }
        }
        for found in bracketed(answer) {
            let known = self.0.iter().any(|entry| entry.token == found);
            if !known && looks_like_a_token(&self.0, found) && !sent.contains(found) {
                note(found, Change::Changed);
            }
        }
        changes
    }
}

fn nfc(text: &str) -> String {
    text.nfc().collect()
}

/// Where a match of `words` that starts at `at` in the decomposed `text`
/// ends: each word's letters in any case, with one or more white-space
/// characters between words.
fn matches_at(text: &[(char, usize)], at: usize, words: &[Vec<char>]) -> Option<usize> {
    let mut i = at;
    for (n, word) in words.iter().enumerate() {
        if n > 0 {
            let start = i;
            while i < text.len() && text[i].0.is_whitespace() {
                i += 1;
            }
            if i == start {
                return None;
            }
        }
        for wanted in word {
            let (got, _) = text.get(i)?;
            if !same_letter(*got, *wanted) {
                return None;
            }
            i += 1;
        }
    }
    (i > at).then_some(i)
}

/// The same letter in either case, compared both ways, so `İ` meets `i̇` and
/// `ẞ` meets `ß`.
fn same_letter(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase()) || a.to_uppercase().eq(b.to_uppercase())
}

/// Each `[...]` in `text`, brackets and all.
fn bracketed(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices('[').filter_map(move |(start, _)| {
        let end = text[start..].find(']')? + start + 1;
        let inside = &text[start + 1..end - 1];
        (!inside.is_empty() && !inside.contains('[') && !inside.contains('\n'))
            .then(|| &text[start..end])
    })
}

/// A bracketed word that begins as one of the tokens does, such as
/// `[MY NAM]` or `[REFERENCE 7]`, in any letter case.
fn looks_like_a_token(entries: &[Entry], found: &str) -> bool {
    let found = found.to_lowercase();
    entries.iter().any(|entry| {
        let first = entry
            .token
            .trim_start_matches('[')
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_lowercase();
        !first.is_empty() && found.trim_start_matches('[').starts_with(&first)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn details(name: &str, account: &str, reference: &str) -> Vec<Masked> {
        [
            ("[MY NAME]", name, "your name", true),
            ("[MY ACCOUNT]", account, "your account", false),
            ("[REFERENCE 1]", reference, "your reference", false),
        ]
        .into_iter()
        .map(|(token, value, detail, words)| Masked {
            token: token.into(),
            value: value.into(),
            detail: detail.into(),
            words,
        })
        .collect()
    }

    // PERF-009: a reply filled chunk by chunk reads as one filled at the
    // end, whatever the chunk size, with a token cut across chunks and a
    // bracket that never closes.
    #[test]
    fn a_streamed_reply_fills_as_a_whole_one_does() {
        let masks = made("Rhea Marlow", "rhea@example.test", "AB-12", &[]);
        let reply = "Dear [MY NAME], [see note] ref [REFERENCE 1][MY ACCOUNT]. [ \
                     Signed [MY NAME] [MY NA";
        for size in [1, 2, 3, 5, 8, 64] {
            let (mut sent, mut text, mut filled) =
                (String::new(), String::new(), Filled::default());
            for chunk in reply.as_bytes().chunks(size) {
                sent.push_str(std::str::from_utf8(chunk).unwrap());
                masks.fill_more(&sent, &mut text, &mut filled);
                assert_eq!(text, masks.fill(&sent), "chunks of {size}");
            }
        }
    }

    fn made(name: &str, account: &str, reference: &str, texts: &[&str]) -> Masks {
        Masks::new(details(name, account, reference), texts, &Masks::default())
    }

    #[test]
    fn details_go_as_placeholders_and_come_back_filled_in() {
        // DR-20.7, DR-18.8, DR-19.7: name, account, and reference, in any case.
        let masks = made("Rhea Marlow", "rhea@example.test", "AB-12", &[]);
        let sent = masks.mask("I am rhea marlow, rhea@example.test, ref AB-12. Rhea Marlow.");
        assert_eq!(
            sent,
            "I am [MY NAME], [MY ACCOUNT], ref [REFERENCE 1]. [MY NAME]."
        );
        // DR-20.9: a placeholder that comes back twice is filled both times.
        assert_eq!(
            masks.fill("[MY NAME] wrote; signed [MY NAME]"),
            "Rhea Marlow wrote; signed Rhea Marlow"
        );
    }

    #[test]
    fn a_detail_is_found_however_it_is_written() {
        // SEC-091: other cases, NFD, a name across a line, and a first name alone.
        let masks = made("İbrahim Ørn", "ab@example.test", "KÖ 77", &[]);
        let text =
            "İBRAHIM ØRN wrote.\nİbrahim\n  Ørn again. Dear İbrahim, ref KO\u{308} 77 or kö\t77.";
        let sent = masks.mask(text);
        for gone in ["brah", "BRAH", "rn ", "77"] {
            assert!(!sent.contains(gone), "{gone} in {sent}");
        }
        assert!(sent.contains("Dear [MY NAME PART 1],"), "{sent}");
        assert_eq!(sent.matches("[MY NAME]").count(), 2, "{sent}");
        assert_eq!(sent.matches("[REFERENCE 1]").count(), 2, "{sent}");
        assert_eq!(
            masks.fill("[MY NAME PART 1] [MY NAME PART 2]"),
            "İbrahim Ørn"
        );
    }

    #[test]
    fn the_text_around_a_detail_goes_as_typed() {
        // R-DR-58: only the detail changes; a decomposed word stays decomposed.
        let masks = made("Rhea Marlow", "", "", &[]);
        assert_eq!(
            masks.mask("Bu\u{308}cher for Rhea Marlow"),
            "Bu\u{308}cher for [MY NAME]"
        );
    }

    #[test]
    fn my_own_placeholder_shaped_text_is_left_alone() {
        // DR-20.9, D-DR-054: the token picked is one the text does not hold.
        let letter = "Use [MY NAME] here. From Rhea Marlow.";
        let masks = made("Rhea Marlow", "", "", &[letter]);
        let sent = masks.mask(letter);
        assert_eq!(sent, "Use [MY NAME] here. From [MY NAME 2].");
        assert_eq!(masks.fill(&sent), letter);
    }

    #[test]
    fn a_token_already_in_use_is_kept_for_the_same_value() {
        // SEC-092: masks made again for a later question keep earlier tokens.
        let first = made("Rhea Marlow", "", "", &[]);
        let again = Masks::new(
            details("Rhea Marlow", "rhea@example.test", ""),
            &["new"],
            &first,
        );
        assert_eq!(again.mask("Rhea Marlow"), "[MY NAME]");
        assert_eq!(again.mask("rhea@example.test"), "[MY ACCOUNT]");
    }

    #[test]
    fn a_blank_detail_sends_nothing() {
        let masks = made("", " ", "", &["text"]);
        assert!(masks.is_empty());
        assert_eq!(masks.mask("text"), "text");
    }

    #[test]
    fn an_answer_that_drops_adds_or_changes_a_placeholder_says_which() {
        // DR-20.8: which detail, beside the rights check.
        let masks = made("Rhea Marlow", "rhea@example.test", "AB-12", &[]);
        let sent = "From [MY NAME], [MY ACCOUNT].";
        let answer = "From [MY NAM]. Ref [REFERENCE 1]. Keep [Company].";
        assert_eq!(
            masks.changes(sent, answer),
            [
                PlaceholderChange {
                    detail: "your name".into(),
                    change: Change::Dropped
                },
                PlaceholderChange {
                    detail: "your account".into(),
                    change: Change::Dropped
                },
                PlaceholderChange {
                    detail: "your reference".into(),
                    change: Change::Added
                },
                PlaceholderChange {
                    detail: "[MY NAM]".into(),
                    change: Change::Changed
                },
            ]
        );
        assert!(masks
            .changes(sent, "Yours, [MY NAME] at [MY ACCOUNT]")
            .is_empty());
    }
}
