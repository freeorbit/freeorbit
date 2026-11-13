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
/// `gmail-ask-claude` with it, is not yet here. Chunk 38d1 added D27 and D28
/// (`assess/`) and D29 (`discover/`) beside the older data, with D23's
/// `large` and `huge`, their states and stored fixtures, and S12 Spotify's
/// shipped guide as a known gap. Chunk 38d2 moved the Assess, IMAP-door, and
/// Discover states and tests to D27 to D29, and `gmail-ask-why` to D29;
/// D02 to D04 and D18 retired, with their fixtures and the states only they
/// built. The shared and screens' GreenMail serve D28 for Tomás's Gmail.
/// Chunk 38e built D30 to D39 beside the older data (`provider/`,
/// `move_mail/`, `forwarding/`, `notify/`, `retire/`, `new_provider.rs`),
/// with 51 states and their stored fixtures; D39 is the in-process mailbox
/// stand-in. 38e2 moves the consumers and retires the older datasets.
pub const GENERATOR_UPDATED: &str = "2026-11-13";
pub const SPEC_FINGERPRINT: &str = "d933e7c8c696c550";

pub mod addresses;
mod ask;
pub mod assess;
pub mod checklist_mailbox;
pub mod discover;
pub mod fixtures;
pub mod forwarding;
mod frame_states;
pub mod gmail_mailbox;
mod journey_states;
mod live_states;
pub mod local;
mod mail_server_states;
mod model_states;
pub mod move_mail;
pub mod new_provider;
pub mod notify;
#[cfg(test)]
mod plugin_tests;
mod prepared;
pub mod provider;
pub mod providers;
pub mod retire;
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
    ProfileInfo {
        name: "d23-large",
        about: "D23 checklist mailbox, 600 services and 60,000 messages, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "d27-empty",
        about: "D27 Assess archive: an empty Takeout skeleton",
        slow: false,
    },
    ProfileInfo {
        name: "d27-tiny",
        about: "D27 Assess archive: D23 tiny, 6 contacts, 1 calendar",
        slow: false,
    },
    ProfileInfo {
        name: "d27-small",
        about: "D27 Assess archive: D23 small, 60 contacts, 2 calendars",
        slow: false,
    },
    ProfileInfo {
        name: "d27-typical",
        about: "D27 Assess archive: D23 typical, 400 contacts, 4 calendars",
        slow: false,
    },
    ProfileInfo {
        name: "d27-large",
        about: "D27 Assess archive in 3 parts: 60,000 messages, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "d27-huge",
        about: "D27 Assess archive in 10 parts: 250,000 messages, opt-in, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "d27-zip64",
        about: "arc-zip64: D27 small with its mbox past 4.5 GB, in Zip64, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "d27-ines",
        about: "D27 Assess archive: Ines Varga, 7 messages, no contacts or calendar",
        slow: false,
    },
    ProfileInfo {
        name: "d32-small",
        about: "D32 Move archive: D27 small with 12 user labels",
        slow: false,
    },
    ProfileInfo {
        name: "d32-typical",
        about: "D32 Move archive: D27 typical with 30 user labels",
        slow: false,
    },
    ProfileInfo {
        name: "d32-large",
        about: "D32 Move archive in 3 parts: D27 large with 120 user labels, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "d35-tiny",
        about: "D35 filters archive: D27 tiny with 4 labels and filters L1 to L8",
        slow: false,
    },
    ProfileInfo {
        name: "d35-nofilters",
        about: "D35 filters archive with no filter export",
        slow: false,
    },
    ProfileInfo {
        name: "d36-tiny",
        about: "D36 contacts to tell: D27 tiny with cards C1 to C12",
        slow: false,
    },
    ProfileInfo {
        name: "d36-typical",
        about: "D36 contacts to tell: D27 typical's 400 cards and C1 to C12",
        slow: false,
    },
    ProfileInfo {
        name: "d37-newer-takeout",
        about: "D37 newer Takeout: D27 tiny exported again with N2, N3, and N6",
        slow: false,
    },
    ProfileInfo {
        name: "d29-tiny",
        about: "D29 scan-rules mailbox: 22 rows",
        slow: false,
    },
    ProfileInfo {
        name: "d29-small",
        about: "D29 scan-rules mailbox with D23 small's extras",
        slow: false,
    },
    ProfileInfo {
        name: "d29-large",
        about: "D29 scan-rules mailbox with one 20,000-message organization",
        slow: false,
    },
];

/// D14's Gmail side for GM-26, a Gmail-shaped mailbox. Only
/// `gmail-advanced-imap` and `gmail-imap-copied` serve it, each on a GreenMail
/// of its own; the shared and screens' GreenMail serve D28 for this login.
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
            users: &[
                (assess::imap::USER, assess::imap::PASSWORD),
                (WATCH_USER, greenmail::PASSWORD),
            ],
            fill: fill_mail_server,
        }),
        model_script: Some(include_str!("../../models/uplink.toml")),
    }
}

fn generate(profile: &str, format: &str, out: &Path, seed: u64) -> Result<(), String> {
    if profile == "d27-zip64" {
        let messages = assess::fixtures::write_zip64(out, assess::fixtures::ZIP64_PADDING)?;
        println!(
            "wrote {} (arc-zip64, {messages} messages, seed {seed})",
            out.display()
        );
        return Ok(());
    }
    if let Some(d27) = profile
        .strip_prefix("d27-")
        .and_then(assess::Profile::parse)
    {
        return assess::generate(d27, format, out, seed);
    }
    if let Some(d32) = profile
        .strip_prefix("d32-")
        .and_then(move_mail::Profile::parse)
    {
        return move_mail::generate(d32, format, out, seed);
    }
    if let Some(d35) = profile
        .strip_prefix("d35-")
        .and_then(forwarding::Profile::parse)
    {
        let manifest = forwarding::manifest_json(d35, seed);
        return write_files(
            &forwarding::files(d35, seed),
            &manifest,
            profile,
            format,
            out,
            seed,
        );
    }
    if let Some(d36) = profile
        .strip_prefix("d36-")
        .and_then(notify::Profile::parse)
    {
        let manifest = notify::manifest_json(d36, seed);
        return write_files(
            &notify::files(d36, seed),
            &manifest,
            profile,
            format,
            out,
            seed,
        );
    }
    if profile == "d37-newer-takeout" {
        let manifest = retire::d37_manifest_json();
        return write_files(
            &retire::newer_takeout(seed),
            &manifest,
            profile,
            format,
            out,
            seed,
        );
    }
    if let Some(d29) = profile
        .strip_prefix("d29-")
        .and_then(discover::Profile::parse)
    {
        return discover::generate(d29, format, out, seed);
    }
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

/// Write one archive of `files` in `format` and its manifest beside it.
fn write_files(
    files: &[(String, Vec<u8>)],
    manifest_text: &str,
    profile: &str,
    format: &str,
    out: &Path,
    seed: u64,
) -> Result<(), String> {
    let archive = assess::Archive {
        profile: assess::Profile::Tiny,
        seed,
        parts: vec![files.to_vec()],
    };
    let form = assess::Form::parse(format).ok_or("format must be zip or tgz")?;
    write_parts_beside(&archive, form, out, profile, seed)?;
    let manifest = out.with_extension(format!("{}.manifest.json", form.extension()));
    takeout::write_file(&manifest, manifest_text.as_bytes())?;
    println!("wrote {}", manifest.display());
    Ok(())
}

/// Write each part of `archive` at `out`, or beside it as `<out>-NNN.<ext>`
/// when there are several.
pub(crate) fn write_parts_beside(
    archive: &assess::Archive,
    form: assess::Form,
    out: &Path,
    profile: &str,
    seed: u64,
) -> Result<(), String> {
    let packed = assess::pack(archive, form)?;
    let many = packed.len() > 1;
    for (n, (_, bytes)) in packed.iter().enumerate() {
        let path = if many {
            let stem = out.with_extension("");
            std::path::PathBuf::from(format!(
                "{}-{:03}.{}",
                stem.display(),
                n + 1,
                form.extension()
            ))
        } else {
            out.to_owned()
        };
        takeout::write_file(&path, bytes)?;
        println!("wrote {} ({profile}, seed {seed})", path.display());
    }
    Ok(())
}

fn shape_check(path: &Path) -> Result<String, String> {
    takeout::shape_report(path)
}

/// Fill D28's Gmail and the D09 watch mailbox, and say how to connect.
fn fill_mail_server(port: u16) -> Result<String, String> {
    assess::imap::seed(port, assess::Profile::Small)?;
    for (n, mail) in stragglers::watch_mailbox().iter().enumerate() {
        let raw = stragglers::forwarded(mail, n, WATCH_USER);
        greenmail::append(port, WATCH_USER, "INBOX", "", &raw)?;
    }
    Ok(format!(
        "The Gmail side (GM-26) is D28 small. Connect Gmail on Prepare with:\n  \
         server:   127.0.0.1:{port}\n  sign in:  {}\n  password: {}\n\
         The D09 new mailbox holds the forwarded stragglers and the late batch. On the \
         Monitor and finished states, connect on Move with:\n  \
         server:   127.0.0.1:{port}\n  sign in:  {WATCH_USER}\n  password: {}",
        assess::imap::USER,
        assess::imap::PASSWORD,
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
