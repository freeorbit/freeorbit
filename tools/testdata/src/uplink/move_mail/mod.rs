//! D32, the move to Fastmail; D33, mail saved as a file for Proton; and
//! D34, the move from IMAP (`move/`, GM-07 to GM-10).
//!
//! D32 is D27's archive with core.md's user labels on its mail: D27 as
//! built carries none, and Move's folders are those labels (R-117). Each
//! profile's messages keep D23's mail and markers; what D32 adds, the
//! fault label's name and the scratch path, carries `DLPH-D32-` (R-107).
//! About 35% of Inbox mail gets a user label, 5% three, and 10% leaves the
//! Inbox, so it counts as Archived. The largest nested label is the fault
//! label, where `drop` cuts the copy at 40% (R-116).
//!
//! D33 is D27 `small` or `ines` as it is, saved as one mbox; D34 is D28
//! `small` over the Gmail stand-in. Both have their own scratch path.

pub(crate) mod fixtures;
pub(crate) mod frozen;
pub(crate) mod states;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use super::assess::{self, Archive, Owner, Place};
use super::checklist_mailbox::Message;
use crate::Rng;

/// Where Move saves files under the app home, one per dataset (R-107, R-122).
pub const SCRATCH_D32: &str = "DLPH-D32-SCRATCH";
pub const SCRATCH_D33: &str = "DLPH-D33-SCRATCH";
pub const SCRATCH_D34: &str = "DLPH-D34-SCRATCH";
/// The largest nested user label, where the faults strike (R-116).
pub const FAULT_LABEL: &str = "Receipts/2026 DLPH-D32-FAULT-1";
/// How many fewer messages `gmail-move-file-counts-typed` types than it saved.
pub const TYPED_FEWER: u64 = 88;
/// The extra label `gmail-move-mail-copied` leaves out, besides Spam and Trash.
pub const LEFT_OUT: &str = "Books";
/// Folders Move leaves unticked at the start (R-117, D-GM-027).
pub const UNTICKED: [&str; 2] = ["Spam", "Trash"];

/// `small`'s twelve user labels, three nested; the fault label is first.
const SMALL_LABELS: [&str; 12] = [
    FAULT_LABEL,
    "Family",
    "Friends",
    "Travel",
    "Travel/2025",
    "Receipts",
    "Work",
    "Work/Projects",
    "Health",
    "Home",
    LEFT_OUT,
    "Clubs",
];

/// D32's profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Empty,
    Small,
    Typical,
    Large,
    Ines,
}

impl Profile {
    pub const EVERY: [Profile; 5] = [
        Profile::Empty,
        Profile::Small,
        Profile::Typical,
        Profile::Large,
        Profile::Ines,
    ];

    pub fn parse(name: &str) -> Option<Self> {
        Self::EVERY.into_iter().find(|p| p.name() == name)
    }

    pub fn name(self) -> &'static str {
        self.d27().name()
    }

    /// The D27 archive it labels.
    pub fn d27(self) -> assess::Profile {
        match self {
            Profile::Empty => assess::Profile::Empty,
            Profile::Small => assess::Profile::Small,
            Profile::Typical => assess::Profile::Typical,
            Profile::Large => assess::Profile::Large,
            Profile::Ines => assess::Profile::Ines,
        }
    }

    /// Its user labels: core.md's 12, 30 with 5 nested, or 120.
    pub fn labels(self) -> Vec<String> {
        let count = match self {
            Profile::Empty | Profile::Ines => 0,
            Profile::Small => 12,
            Profile::Typical => 30,
            Profile::Large => 120,
        };
        let mut labels: Vec<String> = SMALL_LABELS.iter().map(|l| (*l).to_owned()).collect();
        let mut n = 1;
        while labels.len() < count {
            let label = if labels.len() < 30 && n <= 2 {
                format!("Projects/Part {n}")
            } else {
                format!("Label {n}")
            };
            labels.push(label);
            n += 1;
        }
        labels.truncate(count);
        labels
    }
}

/// The user labels of a message's `X-Gmail-Labels`, in order.
fn add_label(message: &mut Message, label: &str) {
    if !message.labels.split(',').any(|l| l == label) {
        message.labels.push(',');
        message.labels.push_str(label);
    }
}

/// A profile's mail with its user labels, in mbox order (R-38).
pub(crate) fn messages(profile: Profile, seed: u64) -> Vec<Message> {
    let mut mail = assess::messages(profile.d27(), seed);
    let labels = profile.labels();
    if labels.is_empty() {
        return mail;
    }
    let mut rng = Rng::new(seed ^ 0xD32);
    for message in mail.iter_mut().filter(|m| assess::place(m) == Place::Inbox) {
        let roll = rng.below(100);
        let other = |rng: &mut Rng| labels[1 + rng.below(labels.len() as u64 - 1) as usize].clone();
        if roll < 12 {
            add_label(message, FAULT_LABEL);
        } else if roll < 35 {
            let label = other(&mut rng);
            add_label(message, &label);
        }
        if roll < 5 {
            for _ in 0..2 {
                let label = other(&mut rng);
                add_label(message, &label);
            }
        }
        if (35..45).contains(&roll) {
            message.labels = message
                .labels
                .split(',')
                .filter(|l| *l != "Inbox")
                .collect::<Vec<_>>()
                .join(",");
        }
    }
    mail
}

/// Build a profile: D27's archive, with each part's mbox holding the
/// labelled mail, split at the same message boundaries.
pub fn build(profile: Profile, seed: u64) -> Archive {
    let mut archive = assess::build(profile.d27(), seed);
    let mail = messages(profile, seed);
    let owner = if profile == Profile::Ines {
        Owner::Ines
    } else {
        Owner::Mara
    };
    let count = archive.parts.len();
    let each = mail.len().div_ceil(count).max(1);
    for (n, part) in archive.parts.iter_mut().enumerate() {
        let start = (n * each).min(mail.len());
        let end = ((n + 1) * each).min(mail.len());
        if let Some(mbox) = part.iter_mut().find(|(name, _)| name == assess::MBOX) {
            mbox.1 = assess::mbox(&mail[start..end], owner);
        }
    }
    archive
}

/// Is this label a flag, not a folder (R-117)?
fn is_flag(label: &str) -> bool {
    matches!(
        label,
        "All Mail" | "Important" | "Starred" | "Unread" | "Opened"
    ) || label.starts_with("Category ")
}

/// The folders a message is in (R-117): its labels but the flags, or
/// Archived when none is left.
pub(crate) fn folders_of(message: &Message) -> Vec<String> {
    let mut folders: Vec<String> = message
        .labels
        .split(',')
        .map(str::trim)
        .filter(|l| !l.is_empty() && !is_flag(l))
        .map(str::to_owned)
        .collect();
    folders.sort();
    folders.dedup();
    if folders.is_empty() {
        folders.push("Archived".to_owned());
    }
    folders
}

/// The manifest's folder list: each folder and its messages (R-117, R-118).
pub fn folder_counts(profile: Profile, seed: u64) -> BTreeMap<String, u64> {
    let mut counts = BTreeMap::new();
    for message in messages(profile, seed) {
        for folder in folders_of(&message) {
            *counts.entry(folder).or_default() += 1;
        }
    }
    counts
}

/// What a copy of the ticked folders must leave at the provider: messages
/// selected (in a ticked folder at all) and copies, one per ticked folder
/// each is in (R-153).
pub fn selected(profile: Profile, seed: u64, unticked: &[&str]) -> (u64, u64) {
    let mut messages_in = 0;
    let mut copies = 0;
    for message in messages(profile, seed) {
        let ticked = folders_of(&message)
            .into_iter()
            .filter(|f| !unticked.contains(&f.as_str()))
            .count() as u64;
        messages_in += u64::from(ticked > 0);
        copies += ticked;
    }
    (messages_in, copies)
}

/// The Message-ID of a message, as the mbox writes it.
pub(crate) fn message_id(message: &Message) -> String {
    format!(
        "DLPH-D23-{}-{}@{}",
        message.service, message.index, message.host
    )
}

/// The Inbox messages `lose` and `refuse-one` strike: the first two that
/// are in the Inbox alone (R-116, R-152).
pub fn struck(profile: Profile, seed: u64) -> (String, String) {
    let alone: Vec<String> = messages(profile, seed)
        .iter()
        .filter(|m| folders_of(m) == ["Inbox"])
        .take(2)
        .map(message_id)
        .collect();
    (alone[0].clone(), alone[1].clone())
}

/// The fault label and the APPEND count where `drop` cuts it in `small`:
/// 40% of its messages.
pub fn fault_point(seed: u64) -> (String, usize) {
    let count = folder_counts(Profile::Small, seed)
        .get(FAULT_LABEL)
        .copied()
        .unwrap_or(0) as usize;
    (FAULT_LABEL.to_owned(), count * 2 / 5)
}

/// The folder `hold` holds, and the share of the selected copies the
/// stand-in keeps before it holds it (R-159).
pub const HOLD_FOLDER: &str = "Archived";
pub const HOLD_PERCENT: u64 = 62;

/// How many copies `small`'s provider stand-in keeps before `hold` holds
/// Archived's next APPEND: 62% of the selected copies, rounded up (R-159).
pub fn hold_at(seed: u64) -> usize {
    let (_, copies) = selected(Profile::Small, seed, &UNTICKED);
    (copies * HOLD_PERCENT).div_ceil(100) as usize
}

/// The manifest: folders and counts, what is selected, contacts, events per
/// calendar, the fault label and the struck messages' IDs. It names no
/// address, subject, body, or canary.
pub fn manifest_json(profile: Profile, seed: u64) -> String {
    let archive = build(profile, seed);
    let counts = assess::counts(&archive);
    let folders = folder_counts(profile, seed);
    let (messages_in, copies) = selected(profile, seed, &UNTICKED);
    let calendars: Vec<_> = archive
        .files()
        .filter(|(name, _)| name.starts_with("Takeout/Calendar/"))
        .map(|(name, bytes)| {
            let events = String::from_utf8_lossy(bytes)
                .matches("BEGIN:VEVENT")
                .count();
            json!({ "file": name, "events": events })
        })
        .collect();
    let mut value = json!({
        "dataset": "D32",
        "seed": seed,
        "profile": profile.name(),
        "today": assess::TODAY,
        "provider": "fastmail",
        "messages": counts.messages,
        "folders": folders.iter().map(|(name, n)| json!({ "folder": name, "messages": n, "ticked": !UNTICKED.contains(&name.as_str()) })).collect::<Vec<_>>(),
        "selected_messages": messages_in,
        "selected_copies": copies,
        "contacts": counts.contacts,
        "calendars": calendars,
        "scratch": SCRATCH_D32,
    });
    if profile == Profile::Small {
        let (label, drop_at) = fault_point(seed);
        let (lose, refuse_one) = struck(profile, seed);
        value["faults"] = json!({
            "label": label, "drop_at": drop_at,
            "lose": lose, "refuse_one": refuse_one,
            "hold": { "folder": HOLD_FOLDER, "percent": HOLD_PERCENT, "at": hold_at(seed) },
        });
    }
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

/// D33's manifest: the selected count N and the typed counts, for `small`
/// and `ines`.
pub fn d33_manifest_json(seed: u64) -> String {
    let row = |profile: Profile| {
        let n = selected(profile, seed, &UNTICKED).0;
        json!({
            "profile": profile.name(),
            "selected": n,
            "typed": [n, n - 3, n + 3, n.saturating_sub(TYPED_FEWER)],
        })
    };
    let value = json!({
        "dataset": "D33",
        "seed": seed,
        "provider": "proton",
        "output": "one mbox and the contacts .vcf under the scratch home (R-60, R-120, R-122)",
        "contacts_typed": assess::Profile::Small.people().contacts,
        "scratch": SCRATCH_D33,
        "profiles": [row(Profile::Small), row(Profile::Ines)],
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

/// D34's manifest: D28 `small`'s folders and counts, copied to Fastmail as Tomás.
pub fn d34_manifest_json(seed: u64) -> String {
    let folders: Vec<_> = assess::imap::folder_counts(assess::Profile::Small, seed)
        .into_iter()
        .map(|(folder, n)| json!({ "folder": folder, "messages": n }))
        .collect();
    let value = json!({
        "dataset": "D34",
        "seed": seed,
        "persona": "Tomás Okafor",
        "source": "D28 small over the Gmail stand-in (R-97)",
        "provider": "fastmail",
        "folders": folders,
        "contacts": 0,
        "calendars": 0,
        "scratch": SCRATCH_D34,
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

/// `generate uplink d32-<profile>`: the parts and the manifest, as D27's are.
pub fn generate(
    profile: Profile,
    format: &str,
    out: &std::path::Path,
    seed: u64,
) -> Result<(), String> {
    let form = assess::Form::parse(format).ok_or("format must be zip or tgz")?;
    let archive = build(profile, seed);
    super::write_parts_beside(
        &archive,
        form,
        out,
        &format!("d32-{}", profile.name()),
        seed,
    )?;
    let manifest = out.with_extension(format!("{}.manifest.json", form.extension()));
    super::takeout::write_file(&manifest, manifest_json(profile, seed).as_bytes())?;
    println!("wrote {}", manifest.display());
    Ok(())
}

/// The ticked folders of a list that leaves `unticked` out.
pub fn ticked(folders: &BTreeMap<String, u64>, unticked: &[&str]) -> BTreeSet<String> {
    folders
        .keys()
        .filter(|f| !unticked.contains(&f.as_str()))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests;
