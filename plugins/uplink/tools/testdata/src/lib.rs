//! Synthetic data for Uplink: datasets DS-GM-23 to DS-GM-41, each in its flow's
//! module, the Takeout packing they share, and the Gmail journey scenarios.
//!
//! `SPEC_UPDATED` is the `Updated:` line in
//! `docs/plugins/uplink/test-data/README.md`. `GENERATOR_UPDATED` is the day
//! this code was brought in line with that spec. `SPEC_FINGERPRINT` is a hash
//! of the spec folder without its rules or gaps, so a later edit on the same day
//! still fails the check in `stamp.rs`.

pub const SPEC_UPDATED: &str = "2026-12-02";
/// The day this generator last matched the spec. Known gaps: the shipped
/// guides in `updates::shipped::KNOWN_GAPS`, DS-GM-30's five one-gap
/// provider lists for the build check, and in `gmail-gtab-ship-list` DS-GM-40's
/// GT18 and its moved and new GT1s, which the plugin's ship tests hold (37s).
pub const GENERATOR_UPDATED: &str = "2026-12-02";
pub const SPEC_FINGERPRINT: &str = "51fa59d3e8183100";

pub mod testkit;

pub(crate) use freeorbit_testdata_base::{
    greenmail, stand_in, MailServerSeed, ProfileInfo, Rng, Stamp, TestDataPlugin, DEFAULT_SEED,
};
#[cfg(test)]
pub(crate) use freeorbit_testdata_base::{stub_model, TEST_SECRETS_FILE};
pub(crate) use testkit::open;

mod app_states;
mod ask;
pub mod assess;
pub mod authoring;
pub mod checklist_mailbox;
pub mod discover;
pub mod fixtures;
pub mod forwarding;
pub mod guides_tab;
mod live_states;
pub mod local;
mod model_states;
pub mod move_mail;
pub mod new_provider;
pub mod notify;
#[cfg(test)]
mod plugin_tests;
mod prepared;
pub mod provider;
pub mod retire;
pub mod scenarios;
pub mod shared_states;
pub mod suggest;
pub mod takeout;
pub mod updates;

use std::path::Path;

use freeorbit_core::Core;

/// The test states' zone and today (D-GM-106).
pub(crate) fn sydney() -> freeorbit_uplink::Clock {
    freeorbit_uplink::Clock::fixed("Australia/Sydney", checklist_mailbox::TODAY)
        .expect("the system has the Australia/Sydney zone")
}

/// The scan as the test states run it, its mail's days read in Sydney.
pub(crate) fn read_scan(
    ctx: &freeorbit_plugin_api::PluginContext,
    pause: &mut dyn FnMut() -> bool,
) -> Result<freeorbit_plugin_api::JobRun, freeorbit_plugin_api::PluginError> {
    freeorbit_uplink::read_scan_in(ctx, &sydney(), pause)
}

const PROFILES: &[ProfileInfo] = &[
    ProfileInfo {
        name: "d23-tiny",
        about: "DS-GM-23 checklist mailbox, 12 services",
        slow: false,
    },
    ProfileInfo {
        name: "d23-small",
        about: "DS-GM-23 checklist mailbox, 40 services",
        slow: false,
    },
    ProfileInfo {
        name: "d23-typical",
        about: "DS-GM-23 checklist mailbox, 180 services",
        slow: false,
    },
    ProfileInfo {
        name: "d23-large",
        about: "DS-GM-23 checklist mailbox, 600 services and 60,000 messages, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "d27-empty",
        about: "DS-GM-27 Assess archive: an empty Takeout skeleton",
        slow: false,
    },
    ProfileInfo {
        name: "d27-tiny",
        about: "DS-GM-27 Assess archive: DS-GM-23 tiny, 6 contacts, 1 calendar",
        slow: false,
    },
    ProfileInfo {
        name: "d27-small",
        about: "DS-GM-27 Assess archive: DS-GM-23 small, 60 contacts, 2 calendars",
        slow: false,
    },
    ProfileInfo {
        name: "d27-typical",
        about: "DS-GM-27 Assess archive: DS-GM-23 typical, 400 contacts, 4 calendars",
        slow: false,
    },
    ProfileInfo {
        name: "d27-large",
        about: "DS-GM-27 Assess archive in 3 parts: 60,000 messages, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "d27-huge",
        about: "DS-GM-27 Assess archive in 10 parts: 250,000 messages, opt-in, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "d27-zip64",
        about: "takeout-archive At the 4 GiB entry boundary: DS-GM-27 small with its mbox past 4.5 GB, in Zip64, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "d27-ines",
        about: "DS-GM-27 Assess archive: Ines Varga, 7 messages, no contacts or calendar",
        slow: false,
    },
    ProfileInfo {
        name: "d32-small",
        about: "DS-GM-32 Move archive: DS-GM-27 small with 12 user labels",
        slow: false,
    },
    ProfileInfo {
        name: "d32-typical",
        about: "DS-GM-32 Move archive: DS-GM-27 typical with 30 user labels",
        slow: false,
    },
    ProfileInfo {
        name: "d32-large",
        about: "DS-GM-32 Move archive in 3 parts: DS-GM-27 large with 120 user labels, slow to make",
        slow: true,
    },
    ProfileInfo {
        name: "d35-tiny",
        about: "DS-GM-35 filters archive: DS-GM-27 tiny with 4 labels and filters L1 to L8",
        slow: false,
    },
    ProfileInfo {
        name: "d35-nofilters",
        about: "DS-GM-35 filters archive with no filter export",
        slow: false,
    },
    ProfileInfo {
        name: "d36-tiny",
        about: "DS-GM-36 contacts to tell: DS-GM-27 tiny with cards C1 to C12",
        slow: false,
    },
    ProfileInfo {
        name: "d36-typical",
        about: "DS-GM-36 contacts to tell: DS-GM-27 typical's 400 cards and C1 to C12",
        slow: false,
    },
    ProfileInfo {
        name: "d37-newer-takeout",
        about: "DS-GM-37 newer Takeout: DS-GM-27 tiny exported again with N2, N3, and N6",
        slow: false,
    },
    ProfileInfo {
        name: "d29-tiny",
        about: "DS-GM-29 scan-rules mailbox: 27 rows",
        slow: false,
    },
    ProfileInfo {
        name: "d29-small",
        about: "DS-GM-29 scan-rules mailbox with DS-GM-23 small's extras",
        slow: false,
    },
    ProfileInfo {
        name: "d29-large",
        about: "DS-GM-29 scan-rules mailbox with one 20,000-message organization",
        slow: false,
    },
];

/// The new mailbox the watch reads on the shared and screens' GreenMail,
/// which holds DS-GM-37's mail (GM-21). It is its own user, so its mail never
/// reaches the copy's counts.
pub const WATCH_USER: &str = "watch@newmail.example.net";

pub fn plugin() -> TestDataPlugin {
    TestDataPlugin {
        id: freeorbit_uplink::ID,
        name: "Uplink",
        stamp: Stamp {
            spec_updated: SPEC_UPDATED,
            generator_updated: GENERATOR_UPDATED,
            spec_fingerprint: SPEC_FINGERPRINT,
        },
        profiles: PROFILES,
        generate,
        formats: &["zip", "tgz"],
        write_fixtures: fixtures::write_fixtures,
        shape_check: Some(shape_check),
        choose_archive: Some(choose_archive),
        scenarios: scenarios::all,
        scenario_hint: scenarios::mail_server,
        scenario_today: scenarios::today,
        scenario_ai_on: |name| {
            [
                "gmail-model-",
                "gmail-ask-",
                "gmail-gtab-",
                "gmail-suggest-",
            ]
            .iter()
            .any(|prefix| name.starts_with(prefix))
                || name == "gmail-notify-twelve-ai"
                || name == "gmail-catalog-authoring"
        },
        mail_server_seed: Some(MailServerSeed {
            users: &[
                (assess::imap::USER, assess::imap::PASSWORD),
                (WATCH_USER, greenmail::PASSWORD),
                (live_states::COPIED_USER, greenmail::PASSWORD),
                (live_states::LIVE_WATCH_USER, greenmail::PASSWORD),
                (live_states::RUNNING_USER, greenmail::PASSWORD),
                (live_states::OVERVIEW_RUNNING_USER, greenmail::PASSWORD),
                (live_states::MEDIA_COPY_USER, greenmail::PASSWORD),
            ],
            fill: fill_mail_server,
        }),
        model_script: Some(include_str!("../model.toml")),
    }
}

fn generate(profile: &str, format: &str, out: &Path, seed: u64) -> Result<(), String> {
    if profile == "d27-zip64" {
        let messages = assess::fixtures::write_zip64(out, assess::fixtures::ZIP64_PADDING)?;
        println!(
            "wrote {} (the 4 GiB entry boundary, {messages} messages, seed {seed})",
            out.display()
        );
        return Ok(());
    }
    let form = assess::Form::parse(format).ok_or("format must be zip or tgz")?;
    let (parts, manifest) = build_profile(profile, form, seed)?;
    write_archive(&parts, seed, form, out, profile, &manifest)
}

/// A profile's archive parts and its manifest text.
fn build_profile(profile: &str, form: assess::Form, seed: u64) -> Result<Parts, String> {
    let (set, name) = profile.split_once('-').unwrap_or_default();
    let parsed = match set {
        "d27" => assess::Profile::parse(name).map(|p| {
            let archive = assess::build(p, seed);
            assess::manifest_json(&archive, form).map(|text| (archive.parts, text))
        }),
        "d32" => move_mail::Profile::parse(name).map(|p| {
            Ok((
                move_mail::build(p, seed).parts,
                move_mail::manifest_json(p, seed),
            ))
        }),
        "d35" => forwarding::Profile::parse(name).map(|p| {
            Ok((
                vec![forwarding::files(p, seed)],
                forwarding::manifest_json(p, seed),
            ))
        }),
        "d36" => notify::Profile::parse(name)
            .map(|p| Ok((vec![notify::files(p, seed)], notify::manifest_json(p, seed)))),
        "d37" if name == "newer-takeout" => Some(Ok((
            vec![retire::newer_takeout(seed)],
            retire::d37_manifest_json(),
        ))),
        "d29" => discover::Profile::parse(name).map(|p| {
            Ok((
                vec![discover::files(p, seed)],
                discover::manifest_json(p, seed),
            ))
        }),
        "d23" => checklist_mailbox::Profile::parse(name).map(|p| {
            let built = checklist_mailbox::build(p, seed);
            Ok((vec![built.files], checklist_mailbox::manifest_json(p, seed)))
        }),
        _ => None,
    };
    parsed.unwrap_or_else(|| {
        let names: Vec<_> = PROFILES.iter().map(|p| p.name).collect();
        Err(format!("profile must be one of: {}", names.join(", ")))
    })
}

/// An archive's parts, each a list of files, and its manifest text.
type Parts = (Vec<Vec<(String, Vec<u8>)>>, String);

/// Write each part at `out`, or beside it as `<out>-NNN.<ext>` when there
/// are several, and the manifest as `<out>.<ext>.manifest.json`.
fn write_archive(
    parts: &[Vec<(String, Vec<u8>)>],
    seed: u64,
    form: assess::Form,
    out: &Path,
    label: &str,
    manifest_text: &str,
) -> Result<(), String> {
    let packed = assess::pack_parts(parts, seed, form)?;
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
        println!("wrote {} ({label}, seed {seed})", path.display());
    }
    let manifest = out.with_extension(format!("{}.manifest.json", form.extension()));
    takeout::write_file(&manifest, manifest_text.as_bytes())?;
    println!("wrote {}", manifest.display());
    Ok(())
}

fn shape_check(path: &Path) -> Result<String, String> {
    takeout::shape_report(path)
}

/// Fill DS-GM-28's Gmail and the watch mailbox with DS-GM-37's mail, and say how to connect.
fn fill_mail_server(port: u16) -> Result<String, String> {
    assess::imap::seed(port, assess::Profile::Small)?;
    let (now, later) = retire::inbox_later(WATCH_USER);
    for raw in now.iter().chain(&later) {
        greenmail::append(port, WATCH_USER, "INBOX", "", &String::from_utf8_lossy(raw))?;
    }
    Ok(format!(
        "The Gmail side (GM-26) is DS-GM-28 small. Connect Gmail on Prepare with:\n  \
         server:   127.0.0.1:{port}\n  sign in:  {}\n  password: {}\n\
         The watch mailbox holds DS-GM-37's mail after the snapshot. On the watch and \
         finished states, connect on Move with:\n  \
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
    // The export's other numbered parts beside it, as "Add them" adds them.
    core.add_offered(uplink, freeorbit_uplink::FILE_KEY)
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
