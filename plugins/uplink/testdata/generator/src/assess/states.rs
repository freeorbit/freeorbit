//! The `gmail-assess-` states of `assess/states.md` (GM-01, GM-02): Mara
//! with DS-GM-27 `small` unless the row says otherwise, from an empty app home,
//! AI off, no model. Each archive sits in a folder named with the path
//! canary (R-GM-96) inside the app home, where the file picker finds it.

use std::path::PathBuf;

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink as uplink;

use super::{build, write_parts, Form, Profile};
use crate::scenarios::gmail_prepare_started;
use crate::testkit::Scenario;
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;
/// The folder the archives sit in, named with the path canary (R-GM-96).
pub const PATH_FOLDER: &str = "DLPH-D27-CANARY-PATH-1";

/// Every DS-GM-27, DS-GM-28, and DS-GM-29 state, which open on the fixed today.
#[cfg(test)]
pub const NAMES: &[&str] = &[
    "gmail-assess-picked",
    "gmail-assess-parts-missing",
    "gmail-assess-empty",
    "gmail-assess-ines",
    "gmail-assess-summary",
    "gmail-assess-forgotten",
    "gmail-assess-files",
    "gmail-assess-files-gap",
    "gmail-assess-files-refused",
    "gmail-assess-files-replace",
    "gmail-assess-file-gone",
    "gmail-imap-offered",
    "gmail-imap-refused",
    "gmail-imap-connected",
    "gmail-imap-scanned",
    "gmail-imap-disconnected",
    "gmail-imap-at-setup",
    "gmail-imap-over-takeout",
    "gmail-discover-ready",
    "gmail-discover-paused",
    "gmail-discover-scanned",
    "gmail-discover-arranged",
    "gmail-discover-added",
];

/// Uplink's assess scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    let mut list = vec![
        Scenario {
            name: "gmail-assess-picked",
            about: "DS-GM-27 small is picked from the DLPH-D27-CANARY-PATH-1 folder. Its name and size are shown, and nothing is read.",
            states: &["gmail-assess-picked"],
            build: picked,
        },
        Scenario {
            name: "gmail-assess-parts-missing",
            about: "DS-GM-27 large's part 002 is chosen, then 001 beside it offered and added; 003 is absent. Read: the summary names the files read, since a missing last part cannot be seen.",
            states: &["gmail-assess-parts-missing"],
            build: parts_missing,
        },
        Scenario {
            name: "gmail-assess-empty",
            about: "DS-GM-27 empty is read: the summary of zeros, with continue and stop.",
            states: &["gmail-assess-empty"],
            build: empty,
        },
        Scenario {
            name: "gmail-assess-ines",
            about: "DS-GM-27 ines is read: Ines Varga's 7 messages from 2 services, no contacts, and no calendar.",
            states: &["gmail-assess-ines"],
            build: ines,
        },
        Scenario {
            name: "gmail-assess-summary",
            about: "DS-GM-27 small is read and the summary is shown, with Spam, Trash, and Drafts counted. The user has not chosen to continue.",
            states: &["gmail-assess-summary"],
            build: summary,
        },
        Scenario {
            name: "gmail-assess-forgotten",
            about: "From gmail-assess-summary: stopped with forget asked, so the path and summary are gone. The archive is unchanged.",
            states: &["gmail-assess-forgotten"],
            build: forgotten,
        },
    ];
    list.extend(super::files::all());
    list.extend(super::imap::all());
    list
}

fn io(err: String) -> CoreError {
    CoreError::Io(std::io::Error::other(err))
}

/// Write a DS-GM-27 profile into the canary folder, and return its parts' paths.
pub(crate) fn write_d27(
    core: &Core,
    profile: Profile,
    form: Form,
) -> Result<Vec<PathBuf>, CoreError> {
    let folder = core.data_dir().join(PATH_FOLDER);
    write_parts(&build(profile, DEFAULT_SEED), form, &folder).map_err(io)
}

/// Prepare started and the first part of `profile` picked.
fn pick(core: &Core, profile: Profile) -> Result<PathBuf, CoreError> {
    gmail_prepare_started(core)?;
    let parts = write_d27(core, profile, Form::Zip)?;
    super::files::choose(core, &parts)?;
    Ok(parts[0].clone())
}

fn read(core: &Core, profile: Profile) -> Result<(), CoreError> {
    pick(core, profile)?;
    uplink::read_takeout(&core.context(UPLINK)?, &mut || false)?;
    core.set_journey_place(UPLINK, "prepare", "")?;
    Ok(())
}

fn picked(core: &Core) -> Result<(), CoreError> {
    pick(core, Profile::Small)?;
    Ok(())
}

fn parts_missing(core: &Core) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    let parts = write_d27(core, Profile::Large, Form::Zip)?;
    std::fs::remove_file(&parts[2])?;
    super::files::choose(core, &parts[1..2])?;
    super::files::add_offered(core)?;
    uplink::read_takeout(&core.context(UPLINK)?, &mut || false)?;
    core.set_journey_place(UPLINK, "prepare", "")?;
    Ok(())
}

fn empty(core: &Core) -> Result<(), CoreError> {
    read(core, Profile::Empty)
}

pub(crate) fn ines(core: &Core) -> Result<(), CoreError> {
    read(core, Profile::Ines)
}

pub(crate) fn summary(core: &Core) -> Result<(), CoreError> {
    read(core, Profile::Small)
}

/// Stop with forget, as `forget_archive_steps` does: what was read, then the file.
fn forgotten(core: &Core) -> Result<(), CoreError> {
    summary(core)?;
    uplink::clear_takeout(&core.context(UPLINK)?)?;
    core.forget_file(UPLINK, uplink::FILE_KEY)?;
    Ok(())
}
