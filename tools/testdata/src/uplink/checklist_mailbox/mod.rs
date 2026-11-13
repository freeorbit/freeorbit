//! D23, the checklist mailbox (GM-16, GM-17, GM-18, GM-27, GM-31, GM-33,
//! GM-34). Mara's Takeout with S1 to S11 in mail, S12 added by name, and in
//! `small` and `typical` the generated `.test` extras. Seed 20261028, fixed
//! today 2026-11-13 (R-67). The same seed and profile give the same bytes.
//!
//! Every message carries a `DLPH-D23-` marker. Each service plants a body,
//! subject, address, and unsubscribe canary, `DLPH-D23-CANARY-<KIND>-<n>`
//! with `n` its S number. The unsubscribe canary sits in a body link, which
//! the scan never reads; `optout-canary-trail` moves it into S7's header.

mod messages;
pub mod optout;
pub mod services;
mod stamp;

use serde_json::json;

use super::takeout::{Built, Manifest};
use crate::Rng;
pub(crate) use messages::{render, Message};
pub use services::{Service, Style, EXTRA_TASK, LOYALTY_TASK, SPOTIFY};
pub(crate) use stamp::Stamp;

/// D23's fixed today (R-67).
pub const TODAY: &str = "2026-11-13";
pub(crate) const MBOX: &str = "Takeout/Mail/All mail Including Spam and Trash.mbox";
pub(crate) const MARA: &str = "Mara Lindqvist <mara.lindqvist@gmail.test>";
/// The canary kinds each service plants (R-21).
pub const CANARY_KINDS: [&str; 4] = ["BODY", "SUBJECT", "ADDRESS", "UNSUBSCRIBE"];

/// D23's size profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Tiny,
    Small,
    Typical,
}

impl Profile {
    pub const ALL: [Profile; 3] = [Profile::Tiny, Profile::Small, Profile::Typical];

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|profile| profile.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Tiny => "tiny",
            Self::Small => "small",
            Self::Typical => "typical",
        }
    }

    /// Services on the checklist, S12 included.
    pub fn services(self) -> usize {
        match self {
            Self::Tiny => 12,
            Self::Small => 40,
            Self::Typical => 180,
        }
    }

    /// Generated `.test` services past S1 to S12.
    pub fn extras(self) -> usize {
        self.services() - 12
    }
}

/// Every service of a profile: S1 to S12, then the extras.
pub fn services(profile: Profile) -> Vec<Service> {
    let mut all = services::named_services();
    all.extend(services::extras(profile.extras()));
    all
}

/// The profile's messages, in the order the mbox holds them.
pub(crate) fn messages(profile: Profile, seed: u64) -> Vec<Message> {
    let mut out = Vec::new();
    for service in services(profile) {
        if service.hosts.is_empty() {
            continue;
        }
        let mut rng = Rng::new(seed ^ (u64::from(service.number) << 20));
        out.extend(messages::for_service(&service, &mut rng));
    }
    out
}

/// Pack messages as a Takeout with one mbox and no contacts or calendar.
pub(crate) fn takeout(messages: &[Message], profile: &str, services: usize, seed: u64) -> Built {
    Built {
        files: vec![(MBOX.to_owned(), render(messages))],
        manifest: Manifest {
            seed,
            profile: profile.to_owned(),
            messages: messages.len() as u64,
            services: services as u64,
            contacts: 0,
            calendars: 0,
            events: 0,
        },
    }
}

/// The profile's Takeout, as Prepare picks it.
pub fn build(profile: Profile, seed: u64) -> Built {
    takeout(
        &messages(profile, seed),
        &format!("d23-{}", profile.name()),
        profile.services(),
        seed,
    )
}

/// The ground-truth manifest: counts, and each service with its category,
/// mail domains, message count, and whether v1 has a guide. It names no
/// address, subject, body, or canary.
pub fn manifest_json(profile: Profile, seed: u64) -> String {
    let all = messages(profile, seed);
    let rows: Vec<_> = services(profile)
        .iter()
        .map(|service| {
            let count = all.iter().filter(|m| m.service == service.number).count();
            let mut row = json!({
                "number": service.number,
                "name": service.name,
                "category": service.category,
                "domains": service.hosts,
                "messages": count,
                "guide_v1": service.guide,
                "added_by_name": service.hosts.is_empty(),
            });
            if let Some(task) = service.added_task {
                row["added_task"] = json!(task);
            }
            row
        })
        .collect();
    let extras = services::extras(profile.extras());
    let value = json!({
        "dataset": "D23",
        "seed": seed,
        "profile": profile.name(),
        "today": TODAY,
        "persona": "Mara Lindqvist",
        "messages": all.len(),
        "services": profile.services(),
        "services_in_mail": rows.iter().filter(|row| row["added_by_name"] == false).count(),
        "change_email_only": services::change_email_only(&extras),
        "rows": rows,
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

/// The fixture catalog's generated files for a profile's extras (R-41, R-65).
pub fn extra_catalog_files(profile: Profile) -> Vec<(String, String)> {
    let extras = services::extras(profile.extras());
    let only = services::change_email_only(&extras);
    extras
        .iter()
        .filter_map(|service| services::extra_catalog_file(service, Some(service.number) == only))
        .collect()
}

#[cfg(test)]
mod tests;
