//! Synthetic data for De-Google Gmail. Takeout profiles, the enumerated scan
//! mailbox, and the Gmail journey scenarios live here.
//!
//! `SPEC_UPDATED` is the `Updated:` line in
//! `docs/plugins/degoogle-gmail/test-data.md`. `GENERATOR_UPDATED` is the day
//! this code was brought in line with that spec. `SPEC_FINGERPRINT` is a hash
//! of every byte of the spec, so a later edit on the same day still fails
//! the check in `stamp.rs`.

pub const SPEC_UPDATED: &str = "2026-10-30";
pub const GENERATOR_UPDATED: &str = "2026-10-30";
pub const SPEC_FINGERPRINT: &str = "3abdaf90b50856a5";

pub mod addresses;
#[cfg(test)]
mod copy;
pub mod d17;
#[cfg(test)]
mod finish;
pub mod fixtures;
#[cfg(test)]
mod gmail_imap;
pub mod gmail_mailbox;
pub mod guides;
pub mod local;
#[cfg(test)]
mod moving;
pub mod providers;
pub mod scenarios;
pub mod stragglers;
pub mod takeout;
#[cfg(test)]
mod tell;

#[cfg(test)]
mod scan;

use std::path::Path;

use dealphabet_core::Core;

use crate::{greenmail, MailServerSeed, ProfileInfo, TestDataPlugin};

const PROFILES: &[ProfileInfo] = &[
    ProfileInfo {
        name: "tiny",
        about: "25 messages, 6 contacts",
    },
    ProfileInfo {
        name: "small",
        about: "600 messages, 60 contacts",
    },
    ProfileInfo {
        name: "typical",
        about: "9,000 messages, 400 contacts",
    },
    ProfileInfo {
        name: "large",
        about: "60,000 messages, slow to make",
    },
    ProfileInfo {
        name: "huge",
        about: "250,000 messages, slow to make",
    },
    ProfileInfo {
        name: "empty",
        about: "an empty mailbox",
    },
];

/// The Gmail side for GM-26: a Gmail-shaped mailbox on the mail server.
pub const GMAIL_USER: &str = "tomas.okafor@gmail.test";

pub fn plugin() -> TestDataPlugin {
    TestDataPlugin {
        id: "degoogle-gmail",
        name: "De-Google Gmail",
        profiles: PROFILES,
        generate,
        write_fixtures: fixtures::write_fixtures,
        shape_check,
        choose_archive,
        scenarios: scenarios::all,
        scenario_hint: scenarios::mail_server,
        mail_server_seed: Some(MailServerSeed {
            users: &[GMAIL_USER],
            fill: fill_mail_server,
        }),
    }
}

fn generate(profile: &str, format: &str, out: &Path, seed: u64) -> Result<(), String> {
    let profile = takeout::Profile::parse(profile).ok_or_else(|| {
        let names: Vec<_> = PROFILES.iter().map(|p| p.name).collect();
        format!("profile must be one of: {}", names.join(", "))
    })?;
    let built = takeout::build(profile, seed);
    match format {
        "zip" => takeout::write_zip(&built, out)?,
        "tgz" => takeout::write_tgz(&built, out)?,
        _ => return Err("format must be zip or tgz".into()),
    }
    let manifest = out.with_extension(format!(
        "{}.manifest.json",
        out.extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or_default()
    ));
    std::fs::write(&manifest, built.manifest.json()).map_err(|err| err.to_string())?;
    println!(
        "wrote {} ({}, seed {seed}) and {}",
        out.display(),
        profile.name(),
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
    Ok(format!(
        "The Gmail side (GM-26) is a Gmail-shaped mailbox. Connect Gmail on Prepare with:\n  \
         server:   127.0.0.1:{port}\n  sign in:  {GMAIL_USER}\n  password: {}",
        greenmail::PASSWORD
    ))
}

/// Choose a Takeout archive as on Prepare, and read it with `read_it`.
fn choose_archive(core: &Core, path: &Path, read_it: bool) -> Result<String, String> {
    let gmail = plugin().id;
    core.note_file(gmail, dealphabet_degoogle_gmail::FILE_KEY, path)
        .map_err(|e| e.to_string())?;
    let ctx = core.context(gmail).map_err(|e| e.to_string())?;
    dealphabet_degoogle_gmail::clear_takeout(&ctx).map_err(|e| e.to_string())?;
    if !read_it {
        return Ok(format!("chose {}", path.display()));
    }
    Ok(
        match dealphabet_degoogle_gmail::read_takeout(&ctx, &mut || false) {
            Ok(_) => format!("read {}", path.display()),
            Err(err) => format!("chose {}, and reading it failed: {err}", path.display()),
        },
    )
}
