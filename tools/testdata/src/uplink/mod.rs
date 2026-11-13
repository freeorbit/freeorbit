//! Synthetic data for Uplink. Takeout profiles, the enumerated scan
//! mailbox, and the Gmail journey scenarios live here.
//!
//! `SPEC_UPDATED` is the `Updated:` line in
//! `docs/plugins/uplink/test-data/README.md`. `GENERATOR_UPDATED` is the day
//! this code was brought in line with that spec. `SPEC_FINGERPRINT` is a hash
//! of the spec folder without its rules, so a later edit on the same day
//! still fails the check in `stamp.rs`.

pub const SPEC_UPDATED: &str = "2026-11-13";
/// 2026-11-13: D23 and D24 (the updates/ and assistant/ folders), with their
/// states and stored fixtures, and the `-no-model`, `gmail-ask-guides-ask`,
/// `gmail-ask-guides-no-tools`, and `gmail-ask-guides-mine-over-ours` states,
/// with `asst-check-etsy`. D23's S9 and S10 are Facebook and
/// GitHub, and `updates/shipped.rs` checks the shipped guides the states need
/// (R-90). Chunk 38c2 retired D16, D19, D20, and D21, with their fixtures and
/// the states only they built. Chunk 37a's Claude stand-in, and
/// `gmail-ask-claude` with it, is not yet here.
pub const GENERATOR_UPDATED: &str = "2026-11-13";
pub const SPEC_FINGERPRINT: &str = "6127dd1899e7be09";

pub mod addresses;
mod ask;
pub mod checklist_mailbox;
pub mod fixtures;
mod frame_states;
pub mod gmail_mailbox;
mod journey_states;
mod live_states;
pub mod local;
mod mail_server_states;
mod model_states;
#[cfg(test)]
mod plugin_tests;
pub mod providers;
pub mod scan_mailbox;
pub mod scenarios;
pub mod stragglers;
pub mod takeout;
mod updates;

use std::path::Path;

use freeorbit_core::Core;

use crate::{greenmail, MailServerSeed, ProfileInfo, TestDataPlugin};

const PROFILES: &[ProfileInfo] = &[
    ProfileInfo {
        name: "tiny",
        about: "25 messages, 6 contacts",
        slow: false,
    },
    ProfileInfo {
        name: "small",
        about: "600 messages, 60 contacts",
        slow: false,
    },
    ProfileInfo {
        name: "typical",
        about: "9,000 messages, 400 contacts",
        slow: false,
    },
    ProfileInfo {
        name: "large",
        about: "60,000 messages, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "huge",
        about: "250,000 messages, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "empty",
        about: "an empty mailbox",
        slow: false,
    },
    ProfileInfo {
        name: "d23-tiny",
        about: "D23 checklist mailbox, 12 services",
        slow: false,
    },
    ProfileInfo {
        name: "d23-small",
        about: "D23 checklist mailbox, 40 services",
        slow: false,
    },
    ProfileInfo {
        name: "d23-typical",
        about: "D23 checklist mailbox, 180 services",
        slow: false,
    },
];

/// The Gmail side for GM-26: a Gmail-shaped mailbox on the mail server.
pub const GMAIL_USER: &str = "tomas.okafor@gmail.test";
/// D09's new mailbox at Fastmail, which Gmail forwards to (GM-21). It is its
/// own user, so its stragglers never reach the copy's counts.
pub const WATCH_USER: &str = "watch@newmail.example.net";

pub fn plugin() -> TestDataPlugin {
    TestDataPlugin {
        id: freeorbit_uplink::ID,
        name: "Uplink",
        profiles: PROFILES,
        generate,
        formats: &["zip", "tgz"],
        write_fixtures: fixtures::write_fixtures,
        shape_check,
        choose_archive,
        scenarios: scenarios::all,
        scenario_hint: scenarios::mail_server,
        scenario_today: scenarios::today,
        mail_server_seed: Some(MailServerSeed {
            users: &[GMAIL_USER, WATCH_USER],
            fill: fill_mail_server,
        }),
        model_script: Some(include_str!("../../models/uplink.toml")),
    }
}

fn generate(profile: &str, format: &str, out: &Path, seed: u64) -> Result<(), String> {
    if let Some(d23) = profile
        .strip_prefix("d23-")
        .and_then(checklist_mailbox::Profile::parse)
    {
        let built = checklist_mailbox::build(d23, seed);
        let manifest = checklist_mailbox::manifest_json(d23, seed);
        return write_generated(&built, &manifest, profile, format, out, seed);
    }
    let parsed = takeout::Profile::parse(profile).ok_or_else(|| {
        let names: Vec<_> = PROFILES.iter().map(|p| p.name).collect();
        format!("profile must be one of: {}", names.join(", "))
    })?;
    let built = takeout::build(parsed, seed);
    let manifest = built.manifest.json();
    write_generated(&built, &manifest, parsed.name(), format, out, seed)
}

/// Write an archive in `format` and its manifest beside it.
fn write_generated(
    built: &takeout::Built,
    manifest_text: &str,
    profile: &str,
    format: &str,
    out: &Path,
    seed: u64,
) -> Result<(), String> {
    match format {
        "zip" => takeout::write_zip(built, out)?,
        "tgz" => takeout::write_tgz(built, out)?,
        _ => return Err("format must be zip or tgz".into()),
    }
    let manifest = out.with_extension(format!(
        "{}.manifest.json",
        out.extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or_default()
    ));
    std::fs::write(&manifest, manifest_text).map_err(|err| err.to_string())?;
    println!(
        "wrote {} ({profile}, seed {seed}) and {}",
        out.display(),
        manifest.display()
    );
    Ok(())
}

fn shape_check(path: &Path) -> Result<String, String> {
    takeout::shape_report(path)
}

/// Fill the Gmail-shaped mailbox, and say how to connect to it on Prepare.
fn fill_mail_server(port: u16) -> Result<String, String> {
    gmail_mailbox::seed(port, GMAIL_USER)?;
    for (n, mail) in stragglers::watch_mailbox().iter().enumerate() {
        let raw = stragglers::forwarded(mail, n, WATCH_USER);
        greenmail::append(port, WATCH_USER, "INBOX", "", &raw)?;
    }
    Ok(format!(
        "The Gmail side (GM-26) is a Gmail-shaped mailbox. Connect Gmail on Prepare with:\n  \
         server:   127.0.0.1:{port}\n  sign in:  {GMAIL_USER}\n  password: {}\n\
         The D09 new mailbox holds the forwarded stragglers and the late batch. On the \
         Monitor and finished states, connect on Move with:\n  \
         server:   127.0.0.1:{port}\n  sign in:  {WATCH_USER}\n  password: {}",
        greenmail::PASSWORD,
        greenmail::PASSWORD
    ))
}

/// Choose a Takeout archive as on Prepare, and read it with `read_it`.
fn choose_archive(core: &Core, path: &Path, read_it: bool) -> Result<String, String> {
    let uplink = plugin().id;
    core.note_file(uplink, freeorbit_uplink::FILE_KEY, path)
        .map_err(|e| e.to_string())?;
    let ctx = core.context(uplink).map_err(|e| e.to_string())?;
    freeorbit_uplink::clear_takeout(&ctx).map_err(|e| e.to_string())?;
    if !read_it {
        return Ok(format!("chose {}", path.display()));
    }
    Ok(match freeorbit_uplink::read_takeout(&ctx, &mut || false) {
        Ok(_) => format!("read {}", path.display()),
        Err(err) => format!("chose {}, and reading it failed: {err}", path.display()),
    })
}
