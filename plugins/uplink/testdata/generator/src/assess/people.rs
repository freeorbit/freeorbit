//! The contacts and calendars DS-GM-27 adds to DS-GM-23's mail, with core.md's counts
//! for each profile (R-GM-50, R-GM-51). Every card and event carries a `DLPH-D27-`
//! marker (R-GM-29, R-GM-101). The names are core.md's persona list, then
//! numbered people; every address is on a reserved domain (R-GM-19), and
//! every phone number is in the NANP fictional range (R-GM-28).

/// The one contacts file. Takeout also writes a file per group that repeats
/// the cards, and the reader counts every card it sees, so the groups ride
/// on each card's `CATEGORIES` instead and the count stays the manifest's.
pub const CONTACTS: &str = "Takeout/Contacts/All Contacts/All Contacts.vcf";
/// The contact-name canary, a nickname on the first card (R-GM-21).
pub const CONTACT_CANARY: &str = "DLPH-D27-CANARY-CONTACT-1";

/// core.md's persona entries, always first. `tiny` has room for six, so
/// Moonbeam joins from `small` up.
const NAMED: [(&str, &str); 7] = [
    ("Ada Brennan", "ada.brennan@example.com"),
    ("Zoë Ñúñez-Gómez", "zoe.nunez@example.org"),
    ("Анна Петрова", "anna.petrova@example.net"),
    ("山田 花子", "hanako.yamada@example.com"),
    ("ليلى حداد", "layla.haddad@example.org"),
    (
        "Maximiliana Theodora von Achternbusch-Pfeilschifter",
        "maximiliana@example.net",
    ),
    ("Moonbeam", "moonbeam@example.net"),
];

/// Group names, in the order profiles take them.
const GROUPS: [&str; 8] = [
    "Family",
    "Friends",
    "Work",
    "Book club",
    "Neighbours",
    "School",
    "Sport",
    "Travel",
];

/// Calendar names: own, shared, subscribed, and birthdays, then numbered.
const CALENDARS: [&str; 4] = [
    "Mara Lindqvist",
    "Family",
    "Holidays in Australia",
    "Birthdays",
];

/// What one profile carries besides mail, from core.md's size profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct People {
    pub contacts: u64,
    pub groups: u64,
    pub calendars: u64,
    pub events: u64,
}

impl People {
    pub const EMPTY: People = People {
        contacts: 0,
        groups: 0,
        calendars: 0,
        events: 0,
    };
}

/// The card's name for the `n`th contact, 0-based.
fn name_of(n: u64, room_for_moonbeam: bool) -> (String, String) {
    let named = if room_for_moonbeam { 7 } else { 6 };
    if let Some((name, email)) = NAMED.get(n as usize).filter(|_| n < named) {
        return ((*name).to_owned(), (*email).to_owned());
    }
    let host = if n % 4 == 3 {
        ["acme-widgets.test", "northwind-logistics.test"][(n / 4 % 2) as usize]
    } else {
        ["example.com", "example.org", "example.net"][(n % 3) as usize]
    };
    (format!("Person {n}"), format!("person-{n}@{host}"))
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace(',', "\\,")
        .replace(';', "\\;")
}

/// The contacts file: vCard 3.0 as Google writes it, every fifth card 4.0.
/// An empty profile gets an empty file, as core.md says.
pub fn contacts(people: People) -> Vec<u8> {
    let mut out = String::new();
    for n in 0..people.contacts {
        let (name, email) = name_of(n, people.contacts > 6);
        let four = n % 5 == 4;
        out.push_str("BEGIN:VCARD\r\n");
        out.push_str(if four {
            "VERSION:4.0\r\n"
        } else {
            "VERSION:3.0\r\n"
        });
        out.push_str(&format!("FN:{}\r\n", escape(&name)));
        out.push_str(&format!("N:{};;;;\r\n", escape(&name)));
        if n == 0 {
            out.push_str(&format!("NICKNAME:{CONTACT_CANARY}\r\n"));
        }
        let (local, host) = email.split_once('@').unwrap_or((&email, "example.com"));
        if n % 3 == 0 {
            // Two addresses, the second preferred (R-GM-50).
            if four {
                out.push_str(&format!("EMAIL;PREF=2:{local}.home@{host}\r\n"));
                out.push_str(&format!("EMAIL;PREF=1:{email}\r\n"));
            } else {
                out.push_str(&format!("EMAIL;TYPE=INTERNET:{local}.home@{host}\r\n"));
                out.push_str(&format!("EMAIL;TYPE=INTERNET,pref:{email}\r\n"));
            }
        } else if four {
            out.push_str(&format!("EMAIL:{email}\r\n"));
        } else {
            out.push_str(&format!("EMAIL;TYPE=INTERNET:{email}\r\n"));
        }
        out.push_str(&format!("TEL:+1-202-555-01{:02}\r\n", n % 100));
        if people.groups > 0 {
            let group = GROUPS[(n % people.groups) as usize];
            out.push_str(&format!("CATEGORIES:{group},myContacts\r\n"));
        }
        out.push_str(&format!("NOTE:DLPH-D27-CONTACT-{n}\r\n"));
        out.push_str("END:VCARD\r\n");
    }
    out.into_bytes()
}

/// The calendar files' paths and bytes. `events` are shared out in turn.
pub fn calendars(people: People) -> Vec<(String, Vec<u8>)> {
    (0..people.calendars)
        .map(|c| {
            let name = CALENDARS
                .get(c as usize)
                .map_or_else(|| format!("Calendar {}", c + 1), |name| (*name).to_owned());
            let events =
                people.events / people.calendars + u64::from(c < people.events % people.calendars);
            (format!("Takeout/Calendar/{name}.ics"), calendar(c, events))
        })
        .collect()
}

const VTIMEZONE: &str = "BEGIN:VTIMEZONE\r\nTZID:Australia/Sydney\r\n\
BEGIN:STANDARD\r\nDTSTART:20260405T030000\r\nTZOFFSETFROM:+1100\r\nTZOFFSETTO:+1000\r\n\
RRULE:FREQ=YEARLY;BYMONTH=4;BYDAY=1SU\r\nTZNAME:AEST\r\nEND:STANDARD\r\n\
BEGIN:DAYLIGHT\r\nDTSTART:20261004T020000\r\nTZOFFSETFROM:+1000\r\nTZOFFSETTO:+1100\r\n\
RRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=1SU\r\nTZNAME:AEDT\r\nEND:DAYLIGHT\r\nEND:VTIMEZONE\r\n";

/// One iCalendar file with a VTIMEZONE, timed events in Sydney, every
/// seventh a weekly RRULE and every fifth an all-day DATE event (R-GM-51).
pub(crate) fn calendar(index: u64, events: u64) -> Vec<u8> {
    let mut out = String::from(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Freeorbit testdata DS-GM-27//EN\r\nCALSCALE:GREGORIAN\r\n",
    );
    out.push_str(VTIMEZONE);
    for n in 0..events {
        let month = 1 + (n % 12);
        let day = 1 + (n * 7 % 28);
        let year = 2025 + (n / 12 % 2);
        out.push_str("BEGIN:VEVENT\r\n");
        out.push_str(&format!("UID:DLPH-D27-EVENT-{index}-{n}@gmail.test\r\n"));
        out.push_str("DTSTAMP:20261028T000000Z\r\n");
        if n % 5 == 4 {
            out.push_str(&format!("DTSTART;VALUE=DATE:{year}{month:02}{day:02}\r\n"));
        } else {
            let hour = 8 + n % 10;
            out.push_str(&format!(
                "DTSTART;TZID=Australia/Sydney:{year}{month:02}{day:02}T{hour:02}0000\r\n"
            ));
            out.push_str(&format!(
                "DTEND;TZID=Australia/Sydney:{year}{month:02}{day:02}T{:02}0000\r\n",
                hour + 1
            ));
        }
        if n % 7 == 6 {
            out.push_str("RRULE:FREQ=WEEKLY;COUNT=4\r\n");
        }
        out.push_str(&format!("SUMMARY:Event {n} DLPH-D27-EVENT-{index}-{n}\r\n"));
        out.push_str("END:VEVENT\r\n");
    }
    out.push_str("END:VCALENDAR\r\n");
    out.into_bytes()
}
