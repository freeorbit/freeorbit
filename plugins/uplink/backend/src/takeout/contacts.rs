//! Contacts from the archive's vCard files, for picking who to tell (GM-19).
//! Only the name and the email addresses are kept. They stay on this
//! computer.

use std::collections::BTreeSet;

/// Most addresses kept from one card. Google allows far fewer.
const MAX_CARD_EMAILS: usize = 100;

/// One contact: a name to show, and its email addresses, the first one
/// preferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contact {
    pub name: String,
    pub emails: Vec<String>,
}

/// Read every card in a vCard file. A card with no name shows its first
/// address. A card with neither is left out. Folded lines are joined as they
/// pass, since one held `String` per line costs far more than the file.
pub fn parse(text: &str) -> Vec<Contact> {
    let mut cards = Cards::default();
    let mut line: Option<String> = None;
    for raw in text.lines() {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if let (Some(rest), Some(line)) = (raw.strip_prefix([' ', '\t']), line.as_mut()) {
            line.push_str(rest);
        } else if let Some(done) = line.replace(raw.to_owned()) {
            cards.read_line(&done);
        }
    }
    if let Some(done) = line {
        cards.read_line(&done);
    }
    cards.out
}

/// How strongly an EMAIL line's parameters mark it preferred, lower first:
/// `PREF=n` (vCard 4.0), or `pref` among the TYPE values (vCard 3.0) as 1.
fn preference(key: &str) -> Option<u32> {
    let mut rank = None;
    for param in key.split(';').skip(1) {
        let Some((name, value)) = param.split_once('=') else {
            continue;
        };
        if name.eq_ignore_ascii_case("PREF") {
            rank = value.trim().parse().ok().or(rank);
        } else if name.eq_ignore_ascii_case("TYPE")
            && value
                .split(',')
                .any(|kind| kind.trim_matches('"').eq_ignore_ascii_case("pref"))
        {
            rank = rank.or(Some(1));
        }
    }
    rank
}

/// The cards read so far, and the one being read.
#[derive(Default)]
struct Cards {
    out: Vec<Contact>,
    name: String,
    emails: Vec<String>,
    /// The card's preferred address so far, by its index in `emails`, and
    /// its rank: 1 for vCard 3.0's `TYPE=pref`, or vCard 4.0's `PREF=n`.
    preferred: Option<(usize, u32)>,
    inside: bool,
}

impl Cards {
    /// Take in one whole unfolded line.
    fn read_line(&mut self, line: &str) {
        let Some((key, value)) = line.split_once(':') else {
            return;
        };
        let property = key.split(';').next().unwrap_or("").to_ascii_uppercase();
        let property = property.rsplit('.').next().unwrap_or(&property).to_owned();
        match property.as_str() {
            "BEGIN" if value.eq_ignore_ascii_case("VCARD") => {
                self.inside = true;
                self.name.clear();
                self.emails.clear();
                self.preferred = None;
            }
            "END" if value.eq_ignore_ascii_case("VCARD") && self.inside => {
                self.inside = false;
                self.finish_card();
            }
            "FN" if self.inside => self.name = unescape(&decoded(key, value)),
            "EMAIL" if self.inside => self.add_email(value, preference(key)),
            _ => {}
        }
    }

    /// Keep an address not already on the card. Past `MAX_CARD_EMAILS` the rest
    /// are dropped, which also keeps this check from growing with the card.
    fn add_email(&mut self, value: &str, rank: Option<u32>) {
        let address = value.trim().trim_start_matches("mailto:").trim();
        if self.emails.len() < MAX_CARD_EMAILS
            && address.contains('@')
            && !self.emails.iter().any(|e| e.eq_ignore_ascii_case(address))
        {
            if let Some(rank) = rank {
                if self.preferred.is_none_or(|(_, best)| rank < best) {
                    self.preferred = Some((self.emails.len(), rank));
                }
            }
            self.emails.push(address.to_owned());
        }
    }

    /// Keep the card that just ended, if it has anything to show.
    fn finish_card(&mut self) {
        let mut emails = std::mem::take(&mut self.emails);
        // The preferred address goes first, so it is the one told (E2E-051).
        if let Some((at, _)) = self.preferred.take() {
            let address = emails.remove(at);
            emails.insert(0, address);
        }
        let name = self.name.trim();
        match emails.first() {
            Some(first) => {
                let name = if name.is_empty() { first } else { name }.to_owned();
                self.out.push(Contact { name, emails });
            }
            None if !name.is_empty() => {
                self.out.push(Contact {
                    name: name.to_owned(),
                    emails,
                });
            }
            None => {}
        }
    }
}

/// Each vCard file's contacts, kept up to a total across the whole archive.
pub(crate) struct ContactFiles {
    files: Vec<(bool, Vec<Contact>)>,
    room: u64,
}

impl ContactFiles {
    /// An empty pick that keeps at most `max_kept` cards.
    pub(crate) fn new(max_kept: u64) -> Self {
        Self {
            files: Vec::new(),
            room: max_kept,
        }
    }

    /// Add one file's cards. `all` marks an "All Contacts" file. False when
    /// they go past the total.
    pub(crate) fn add(&mut self, all: bool, cards: Vec<Contact>) -> bool {
        let kept: u64 = cards.iter().map(kept_bytes).sum();
        let Some(room) = self.room.checked_sub(kept) else {
            return false;
        };
        self.room = room;
        self.files.push((all, cards));
        true
    }

    /// The "All Contacts" files when there are any, else every file, with a
    /// contact listed once by its first address.
    pub(crate) fn pick(self) -> Vec<Contact> {
        let any_all = self.files.iter().any(|(all, _)| *all);
        let mut seen = BTreeSet::new();
        self.files
            .into_iter()
            .filter(|(all, _)| *all || !any_all)
            .flat_map(|(_, cards)| cards)
            .filter(|card| match card.emails.first() {
                Some(first) => seen.insert(first.to_ascii_lowercase()),
                None => true,
            })
            .collect()
    }
}

/// About what one contact costs in memory, a card's own overhead included.
fn kept_bytes(card: &Contact) -> u64 {
    let text: usize = card.emails.iter().map(|email| email.len() + 24).sum();
    (card.name.len() + text + 64) as u64
}

/// A value as text, with a vCard 2.1 or 3.0 `ENCODING=QUOTED-PRINTABLE`
/// undone, in its CHARSET (Latin-1, or else UTF-8). `=` with no two hex
/// digits after it is kept, so a bad value is text, never a panic.
fn decoded(key: &str, value: &str) -> String {
    let param = |name: &str| {
        key.split(';').skip(1).find_map(|p| {
            let (k, v) = p.split_once('=')?;
            k.trim()
                .eq_ignore_ascii_case(name)
                .then(|| v.trim().to_owned())
        })
    };
    let quoted = param("ENCODING").is_some_and(|e| e.eq_ignore_ascii_case("QUOTED-PRINTABLE"));
    if !quoted {
        return value.to_owned();
    }
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
        match (
            bytes[i],
            bytes.get(i + 1).copied().and_then(hex),
            bytes.get(i + 2).copied().and_then(hex),
        ) {
            (b'=', Some(high), Some(low)) => {
                out.push((high << 4) | low);
                i += 3;
            }
            (byte, _, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    let latin1 = param("CHARSET")
        .is_some_and(|c| c.eq_ignore_ascii_case("ISO-8859-1") || c.eq_ignore_ascii_case("LATIN1"));
    if latin1 {
        out.iter().map(|b| char::from(*b)).collect()
    } else {
        String::from_utf8_lossy(&out).into_owned()
    }
}

/// The vCard escapes undone, and any control character, such as a decoded CR
/// or LF, turned into a space, so a name never breaks a mail header
/// (DEP-021, SEC-PARSE).
fn unescape(value: &str) -> String {
    value
        .replace("\\,", ",")
        .replace("\\;", ";")
        .replace("\\n", " ")
        .replace("\\N", " ")
        .replace("\\\\", "\\")
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An older export's quoted-printable name reads as the name (notify
    /// data C12).
    #[test]
    fn a_quoted_printable_name_is_decoded() {
        let cards = parse(
            "BEGIN:VCARD\nVERSION:3.0\nFN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:=4F=6C=61 Brandt\nEMAIL:ola@example.test\nEND:VCARD\n\
             BEGIN:VCARD\nFN;ENCODING=QUOTED-PRINTABLE;CHARSET=ISO-8859-1:Ren=E9 =ZZ\nEMAIL:rene@example.test\nEND:VCARD\n",
        );
        let names: Vec<&str> = cards.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Ola Brandt", "René =ZZ"]);
    }

    /// A quoted-printable CR LF in a name becomes spaces, not a line break
    /// in the mail header (DEP-021).
    #[test]
    fn a_decoded_line_break_in_a_name_is_a_space() {
        let cards = parse(
            "BEGIN:VCARD\nFN;ENCODING=QUOTED-PRINTABLE:Ana=0D=0ABcc: x\nEMAIL:ana@example.test\nEND:VCARD\n",
        );
        assert_eq!(cards[0].name, "Ana  Bcc: x");
    }

    #[test]
    fn cards_give_names_and_addresses() {
        let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Lena Okafor\r\nEMAIL;TYPE=INTERNET:lena@example.org\r\nEMAIL:lena.work@example.org\r\nEND:VCARD\r\n\
                    BEGIN:VCARD\nFN:Grandad\nTEL:+61 400 000 000\nEND:VCARD\n\
                    BEGIN:VCARD\nitem1.EMAIL:only@example.net\nEND:VCARD\n\
                    BEGIN:VCARD\nFN:Long\n  Name\\, Jr\nEMAIL:long@example.com\nEND:VCARD\n";
        let cards = parse(text);
        assert_eq!(cards.len(), 4);
        assert_eq!(
            cards[0].emails,
            ["lena@example.org", "lena.work@example.org"]
        );
        assert!(cards[1].emails.is_empty());
        assert_eq!(cards[2].name, "only@example.net");
        assert_eq!(cards[3].name, "Long Name, Jr");
    }

    #[test]
    fn the_preferred_email_comes_first_in_either_vcard_version() {
        // R-GM-50
        let text = "BEGIN:VCARD\nVERSION:3.0\nFN:A\nEMAIL;TYPE=INTERNET:a.work@example.org\nEMAIL;TYPE=INTERNET,pref:a@example.org\nEND:VCARD\n\
                    BEGIN:VCARD\nVERSION:4.0\nFN:B\nEMAIL;PREF=2:b.work@example.org\nEMAIL;PREF=1:b@example.org\nEND:VCARD\n\
                    BEGIN:VCARD\nFN:C\nEMAIL:c@example.org\nEMAIL:c.work@example.org\nEND:VCARD\n";
        let cards = parse(text);
        assert_eq!(cards[0].emails, ["a@example.org", "a.work@example.org"]);
        assert_eq!(cards[1].emails, ["b@example.org", "b.work@example.org"]);
        assert_eq!(
            cards[2].emails[0], "c@example.org",
            "no mark keeps the first"
        );
    }

    #[test]
    fn a_card_keeps_at_most_its_cap_of_addresses() {
        let mut text = String::from("BEGIN:VCARD\nFN:Many\n");
        for n in 0..=MAX_CARD_EMAILS {
            text.push_str(&format!("EMAIL:person{n}@example.test\n"));
        }
        text.push_str("END:VCARD\n");
        let cards = parse(&text);
        assert_eq!(cards[0].emails.len(), MAX_CARD_EMAILS);
        assert_eq!(cards[0].emails[0], "person0@example.test");
    }

    // GM-01.11
    #[test]
    fn contacts_past_the_archive_total_are_refused() {
        let cards = || parse("BEGIN:VCARD\nFN:Ana\nEMAIL:ana@example.test\nEND:VCARD\n");
        let one = cards().iter().map(kept_bytes).sum::<u64>();
        let mut files = ContactFiles::new(2 * one);
        assert!(files.add(false, cards()));
        assert!(files.add(false, cards()));
        assert!(!files.add(false, cards()));
    }
}
