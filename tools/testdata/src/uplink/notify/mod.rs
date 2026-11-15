//! DS-GM-36, the contacts to tell (`notify/`, GM-19, GM-20). DS-GM-27 `tiny` with its
//! contacts file replaced by the hand-written cards C1 to C12; `small` and
//! `typical` keep DS-GM-27's 60 or 400 cards and add C1 to C12. Each card's note
//! holds its contact canary (R-GM-144), and the cards mix vCard 3.0 and 4.0,
//! preferred emails, a card with none, a malformed one, an IDN domain, a
//! non-ASCII local part, a case-only twin, and Mara's own (R-GM-138).

pub(crate) mod fixtures;
pub(crate) mod states;

use serde_json::json;

use super::assess::{self, people, Profile as D27};

/// The cards `gmail-notify-twelve-picked` selects, beside 6 of DS-GM-27's contacts.
pub const TWELVE: [u32; 6] = [1, 2, 3, 4, 7, 12];
pub const TWELVE_FROM_D27: usize = 6;
/// The edited subject of `gmail-notify-picked`.
pub const SUBJECT: &str = "New address · 新しいアドレス";
/// The edited body: a line holding only `.`, a line starting `From `, and both addresses.
pub const BODY: &str = "Hi,\n\nI have moved from mara.lindqvist@gmail.test to mara.lindqvist@newmail.example.net.\n.\nFrom now on, please write to the new one.\n\nMara";

/// One card of `notify/data.md`.
pub struct Card {
    pub number: u32,
    pub name: &'static str,
    /// Its EMAIL lines, as written.
    pub emails: &'static [&'static str],
    pub four: bool,
    /// The address it is told at, when it can be told (R-GM-138).
    pub told_at: Option<&'static str>,
}

/// C1 to C12.
pub const CARDS: [Card; 12] = [
    Card {
        number: 1,
        name: "Ada Brennan",
        emails: &["EMAIL;TYPE=INTERNET:ada.brennan@example.com"],
        four: false,
        told_at: Some("ada.brennan@example.com"),
    },
    Card {
        number: 2,
        name: "Zoë Ñúñez-Gómez",
        emails: &[
            "EMAIL;TYPE=INTERNET:zoe@example.org",
            "EMAIL;TYPE=INTERNET,pref:zoe.nunez@example.org",
        ],
        four: false,
        told_at: Some("zoe.nunez@example.org"),
    },
    Card {
        number: 3,
        name: "Анна Петрова",
        emails: &["EMAIL:anna.p@example.net", "EMAIL;PREF=1:anna@example.net"],
        four: true,
        told_at: Some("anna@example.net"),
    },
    Card {
        number: 4,
        name: "山田 花子",
        emails: &[
            "EMAIL;TYPE=INTERNET:hanako@example.com",
            "EMAIL;TYPE=INTERNET:h.yamada@example.org",
        ],
        four: false,
        told_at: Some("hanako@example.com"),
    },
    Card {
        number: 5,
        name: "ليلى حداد",
        emails: &["EMAIL:leila@bücher.test"],
        four: true,
        told_at: Some("leila@bücher.test"),
    },
    Card {
        number: 6,
        name: "Moonbeam",
        emails: &[],
        four: false,
        told_at: None,
    },
    Card {
        number: 7,
        name: "Maximiliana Theodora von Achternbusch-Pfeilschifter",
        emails: &["EMAIL;TYPE=INTERNET:max.vab@northwind-logistics.test"],
        four: false,
        told_at: Some("max.vab@northwind-logistics.test"),
    },
    Card {
        number: 8,
        name: "Ada Brennan (work)",
        emails: &["EMAIL;TYPE=INTERNET:ADA.BRENNAN@example.com"],
        four: false,
        told_at: None,
    },
    Card {
        number: 9,
        name: "Kim Lowe",
        emails: &["EMAIL;TYPE=INTERNET:kim lowe at example.net"],
        four: false,
        told_at: None,
    },
    Card {
        number: 10,
        name: "Jürgen Falk",
        emails: &["EMAIL:jürgen@example.net"],
        four: true,
        told_at: Some("jürgen@example.net"),
    },
    Card {
        number: 11,
        name: "Mara Lindqvist",
        emails: &[
            "EMAIL;TYPE=INTERNET:mara.lindqvist@gmail.test",
            "EMAIL;TYPE=INTERNET:mara.lindqvist@newmail.example.net",
        ],
        four: false,
        told_at: None,
    },
    Card {
        number: 12,
        name: "Ola Brandt",
        emails: &["EMAIL;TYPE=INTERNET:ola.brandt@acme-wid\r\n gets.test"],
        four: false,
        told_at: Some("ola.brandt@acme-widgets.test"),
    },
];

/// The five `gmail-notify-picked` selects.
pub const PICKED: [u32; 5] = [1, 2, 3, 4, 7];

/// The card's contact canary (R-GM-144).
pub fn canary(number: u32) -> String {
    format!("DLPH-D36-CANARY-CONTACT-{number}")
}

/// C1 to C12 as one vCard file.
pub fn cards() -> String {
    let mut out = String::new();
    for card in &CARDS {
        out.push_str("BEGIN:VCARD\r\n");
        out.push_str(if card.four {
            "VERSION:4.0\r\n"
        } else {
            "VERSION:3.0\r\n"
        });
        if card.number == 12 {
            // A quoted-printable name, as older exports write it.
            out.push_str("FN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:=4F=6C=61 Brandt\r\n");
            out.push_str("N:Brandt;Ola;;;\r\n");
        } else {
            out.push_str(&format!("FN:{}\r\n", card.name));
            out.push_str(&format!("N:{};;;;\r\n", card.name));
        }
        for email in card.emails {
            out.push_str(email);
            out.push_str("\r\n");
        }
        if card.number == 6 {
            out.push_str("TEL:+1-202-555-0142\r\n");
        }
        out.push_str(&format!(
            "NOTE:{} DLPH-D36-CARD-{}\r\n",
            canary(card.number),
            card.number
        ));
        out.push_str("END:VCARD\r\n");
    }
    out
}

/// DS-GM-36's profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Tiny,
    Small,
    Typical,
}

impl Profile {
    pub const EVERY: [Profile; 3] = [Profile::Tiny, Profile::Small, Profile::Typical];

    pub fn parse(name: &str) -> Option<Self> {
        Self::EVERY.into_iter().find(|p| p.name() == name)
    }

    pub fn name(self) -> &'static str {
        self.d27().name()
    }

    fn d27(self) -> D27 {
        match self {
            Profile::Tiny => D27::Tiny,
            Profile::Small => D27::Small,
            Profile::Typical => D27::Typical,
        }
    }

    /// DS-GM-27's cards it keeps before C1 to C12.
    pub fn kept(self) -> u64 {
        match self {
            Profile::Tiny => 0,
            _ => self.d27().people().contacts,
        }
    }
}

/// A profile's Takeout files: DS-GM-27's, with the contacts file as DS-GM-36 has it.
pub fn files(profile: Profile, seed: u64) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<_> = assess::build(profile.d27(), seed)
        .files()
        .cloned()
        .collect();
    if let Some(contacts) = files.iter_mut().find(|(name, _)| name == people::CONTACTS) {
        let mut text = if profile == Profile::Tiny {
            Vec::new()
        } else {
            contacts.1.clone()
        };
        text.extend_from_slice(cards().as_bytes());
        contacts.1 = text;
    }
    files
}

/// The SMTP replies of DS-GM-39's `smtp-mixed`, by recipient (R-GM-141).
pub fn mixed_replies() -> Vec<(String, Vec<&'static str>)> {
    vec![
        (
            "zoe.nunez@example.org".into(),
            // Reply text is outside text: it holds markup and a link that
            // must never reach the screen (formats.md smtp-reply, R-GM-216).
            vec!["550 5.1.1 <b>No such user</b> <a href=\"javascript:alert(1)\">help</a>"],
        ),
        (
            "hanako@example.com".into(),
            vec!["451 4.3.0 Try again later", "250 2.1.5 OK"],
        ),
        (
            "jürgen@example.net".into(),
            vec!["553 5.6.7 SMTPUTF8 is not supported"],
        ),
    ]
}

/// The manifest: each card, whether it is listed and selectable, and where
/// it is told; the profile's card count. It names no canary.
pub fn manifest_json(profile: Profile, seed: u64) -> String {
    let cards: Vec<_> = CARDS
        .iter()
        .map(|card| {
            json!({
                "card": format!("C{}", card.number),
                "vcard": if card.four { "4.0" } else { "3.0" },
                "listed": !matches!(card.number, 8 | 11),
                "selectable": !matches!(card.number, 6 | 8 | 11),
                "told_at": card.told_at,
            })
        })
        .collect();
    let mut value = json!({
        "dataset": "DS-GM-36",
        "seed": seed,
        "profile": profile.name(),
        "today": assess::TODAY,
        "persona": "Mara Lindqvist",
        "cards_in_file": profile.kept() + CARDS.len() as u64,
        "kept_from_d27": profile.kept(),
        "cards": cards,
        "picked": PICKED.iter().map(|n| format!("C{n}")).collect::<Vec<_>>(),
        "subject": SUBJECT,
    });
    if profile == Profile::Small {
        value["twelve_picked"] = json!({
            "cards": TWELVE.iter().map(|n| format!("C{n}")).collect::<Vec<_>>(),
            "from_d27": TWELVE_FROM_D27,
        });
    }
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

#[cfg(test)]
mod tests;
