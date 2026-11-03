//! A small Gmail-shaped mailbox in GreenMail, for Gmail over IMAP (GM-26,
//! the D14 door). Gmail keeps one copy of a message in All Mail and shows it
//! in each label's folder too, so the same message, with the same
//! Message-ID, is put in each folder it belongs to. Spam is not in All Mail,
//! as in Gmail.
//!
//! GreenMail has no `X-GM-LABELS` and no special-use flags, so the folders
//! carry Gmail's own names, which the plugin reads as labels.

use crate::greenmail;

/// One message: its folders, whether it was read, and its text.
pub struct Seeded {
    pub folders: &'static [&'static str],
    pub seen: bool,
    pub raw: String,
}

fn message(n: u32, from: &str, subject: &str, date: &str) -> String {
    format!(
        "Message-ID: <dlph-gmail-{n}@gmail.test>\r\n\
         From: {from}\r\n\
         To: Tomas Okafor <tomas.okafor@gmail.test>\r\n\
         Subject: {subject}\r\n\
         Date: {date}\r\n\
         \r\n\
         DLPH-CANARY-BODY-{n}\r\n"
    )
}

/// The mailbox: six messages across Inbox, Sent, a Receipts label, All Mail
/// only (archived), and Spam.
pub fn mailbox() -> Vec<Seeded> {
    vec![
        Seeded {
            folders: &["INBOX", "[Gmail]/All Mail"],
            seen: true,
            raw: message(
                1,
                "Harbor Weekly <news@harbor-weekly.test>",
                "This week at the harbor",
                "Mon, 05 Oct 2026 09:00:00 +0000",
            ),
        },
        Seeded {
            folders: &["[Gmail]/Sent Mail", "[Gmail]/All Mail"],
            seen: true,
            raw: message(
                2,
                "Tomas Okafor <tomas.okafor@gmail.test>",
                "Lunch on Friday?",
                "Tue, 06 Oct 2026 12:30:00 +0000",
            ),
        },
        Seeded {
            folders: &["Receipts", "[Gmail]/All Mail"],
            seen: true,
            raw: message(
                3,
                "Quill Mark <orders@quill-mark.test>",
                "Your order has shipped",
                "Wed, 07 Oct 2026 15:00:00 +0000",
            ),
        },
        Seeded {
            folders: &["[Gmail]/All Mail"],
            seen: true,
            raw: message(
                4,
                "First Harbor Bank <alerts@first-harbor-bank.test>",
                "Your statement is ready",
                "Thu, 08 Oct 2026 08:00:00 +0000",
            ),
        },
        Seeded {
            folders: &["[Gmail]/Spam"],
            seen: false,
            raw: message(
                5,
                "Prize Desk <win@prize-desk.test>",
                "You won",
                "Fri, 09 Oct 2026 03:00:00 +0000",
            ),
        },
        Seeded {
            folders: &["INBOX", "Receipts", "[Gmail]/All Mail"],
            seen: false,
            raw: message(
                6,
                "Quill Mark <orders@quill-mark.test>",
                "Receipt for order 2041",
                "Sat, 10 Oct 2026 10:00:00 +0000",
            ),
        },
    ]
}

/// Messages per folder in `mailbox`, as Gmail would count them.
pub fn folder_counts() -> Vec<(&'static str, u64)> {
    let mut counts: Vec<(&'static str, u64)> = Vec::new();
    for seeded in mailbox() {
        for folder in seeded.folders {
            match counts.iter_mut().find(|(name, _)| name == folder) {
                Some((_, n)) => *n += 1,
                None => counts.push((folder, 1)),
            }
        }
    }
    counts
}

/// Put the mailbox into `user`'s GreenMail account.
pub fn seed(port: u16, user: &str) -> Result<(), String> {
    for seeded in mailbox() {
        let flags = if seeded.seen { "\\Seen" } else { "" };
        for folder in seeded.folders {
            greenmail::append(port, user, folder, flags, &seeded.raw)?;
        }
    }
    Ok(())
}
