//! DS-GM-27's two later exports (`assess/data.md`, Exports): `later`, the
//! `small` mailbox exported again a day on with 12 newer messages, mail only;
//! and `contacts-only`, two hours after it, with 8 contacts and 1 calendar.
//! Both sit in a second canary folder (R-GM-96), so a run can choose files
//! of more than one export (D-GM-151).

use std::path::{Path, PathBuf};

use super::{mbox, messages, people, write_file, zip_bytes, Owner, Profile, MARA, MBOX};

/// The second export folder, named with its own path canary (R-GM-96).
pub const PATH_FOLDER_2: &str = "DLPH-D27-CANARY-PATH-2";
/// `later`'s file: one part, a day after DS-GM-27's stamp (R-GM-95).
pub const LATER: &str = "takeout-20261029T000000Z-001.zip";
/// `contacts-only`'s file: one part, two hours after `later`.
pub const CONTACTS_ONLY: &str = "takeout-20261029T020000Z-001.zip";
/// How many newer messages `later` adds, each marked `DLPH-D27-LATER-<n>`.
pub const LATER_MESSAGES: u64 = 12;
/// How many contacts `contacts-only` holds, each marked `DLPH-D27-CONTACTS-<n>`.
pub const CONTACTS_ONLY_CARDS: u64 = 8;

/// The 12 newer messages, after `small`'s.
fn newer(seed: u64) -> String {
    let _ = seed;
    (1..=LATER_MESSAGES)
        .map(|n| {
            format!(
                "From news@lumen-credit.test Thu Oct 29 09:{n:02}:00 2026\n\
                 From: Lumen Credit Union <news@lumen-credit.test>\n\
                 To: {MARA}\n\
                 Date: Thu, 29 Oct 2026 09:{n:02}:00 +1100\n\
                 Subject: DLPH-D27-LATER-{n}\n\
                 Message-ID: <dlph-d27-later-{n}@lumen-credit.test>\n\
                 \n\
                 Newer mail, after the first export.\n\n"
            )
        })
        .collect()
}

/// `later`'s files: `small`'s mailbox and the newer messages, no contacts.
pub fn later(seed: u64) -> Vec<(String, Vec<u8>)> {
    let mut mail = mbox(&messages(Profile::Small, seed), Owner::Mara);
    mail.extend_from_slice(newer(seed).as_bytes());
    vec![(MBOX.to_owned(), mail)]
}

/// `contacts-only`'s files: 8 contacts and 1 calendar not in `small`.
pub fn contacts_only() -> Vec<(String, Vec<u8>)> {
    let mut cards = String::new();
    for n in 1..=CONTACTS_ONLY_CARDS {
        cards.push_str(&format!(
            "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Contact {n} DLPH-D27-CONTACTS-{n}\r\n\
             EMAIL;TYPE=INTERNET:contact-{n}@example.org\r\nEND:VCARD\r\n"
        ));
    }
    vec![
        (people::CONTACTS.to_owned(), cards.into_bytes()),
        (
            "Takeout/Calendar/DLPH-D27-CONTACTS calendar.ics".to_owned(),
            people::calendar(99, 1),
        ),
    ]
}

/// Write both exports into the second canary folder, and return
/// `later`'s and `contacts-only`'s paths.
pub fn write_exports(home: &Path, seed: u64) -> Result<(PathBuf, PathBuf), String> {
    let folder = home.join(PATH_FOLDER_2);
    let later_path = folder.join(LATER);
    write_file(&later_path, &zip_bytes(&later(seed), seed)?)?;
    let contacts_path = folder.join(CONTACTS_ONLY);
    write_file(&contacts_path, &zip_bytes(&contacts_only(), seed)?)?;
    Ok((later_path, contacts_path))
}
