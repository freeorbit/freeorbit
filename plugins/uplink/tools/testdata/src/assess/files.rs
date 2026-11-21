//! The chosen-files states of `assess/data.md` (GM-01, 37o): files chosen
//! one by one, the export's other files offered, a part left out, another
//! export's mail refused or waiting to replace, and a chosen file moved
//! away (D-GM-149 to D-GM-155 and D-GM-164 to D-GM-167).

use std::path::PathBuf;

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink as uplink;

use super::exports::write_exports;
use super::states::{summary, write_d27};
use super::{Form, Profile, PATH_FOLDER};
use crate::scenarios::gmail_prepare_started;
use crate::testkit::Scenario;
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;

/// The chosen-files scenarios.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-assess-files",
            about: "DS-GM-27 large's 001 is chosen, then contacts-only added. 002 and 003 are offered, not added. Each file shows its name, size, and what it holds. Nothing is read.",
            states: &["gmail-assess-files"],
            build: files,
        },
        Scenario {
            name: "gmail-assess-files-gap",
            about: "DS-GM-27 large's 001 and 003 are chosen. 002 is named missing before the read, with Read anyway.",
            states: &["gmail-assess-files-gap"],
            build: files_gap,
        },
        Scenario {
            name: "gmail-assess-files-refused",
            about: "DS-GM-27 small is chosen, then later added and refused: it holds mail from another export. Nothing is read.",
            states: &["gmail-assess-files-refused"],
            build: files_refused,
        },
        Scenario {
            name: "gmail-assess-files-replace",
            about: "From gmail-assess-summary: later is added. It holds another export's mail, so the step asks to replace the mail.",
            states: &["gmail-assess-files-replace"],
            build: files_replace,
        },
        Scenario {
            name: "gmail-assess-file-gone",
            about: "From gmail-assess-summary: the small archive is moved out of its folder. The step names it and offers to choose it again or forget the archive.",
            states: &["gmail-assess-file-gone"],
            build: file_gone,
        },
    ]
}

/// Choose files as Prepare does: core adds them, Uplink keeps what its rules
/// allow, and once the read has run, reads the new ones alone (D-GM-152).
pub(crate) fn choose(core: &Core, paths: &[PathBuf]) -> Result<uplink::FilesAdded, CoreError> {
    let added = core.add_files(UPLINK, uplink::FILE_KEY, paths)?;
    after_add(core, &added)
}

/// Add the export's other files the step offers, as "Add them" does.
pub(crate) fn add_offered(core: &Core) -> Result<uplink::FilesAdded, CoreError> {
    let added = core.add_offered(UPLINK, uplink::FILE_KEY)?;
    after_add(core, &added)
}

fn after_add(
    core: &Core,
    added: &[freeorbit_plugin_api::ApprovedFile],
) -> Result<uplink::FilesAdded, CoreError> {
    let ctx = core.context(UPLINK)?;
    let outcome = uplink::takeout_files_added(&ctx, added)?;
    core.apply(UPLINK, &outcome.steps)?;
    if outcome.read_new {
        uplink::read_takeout(&ctx, &mut || false)?;
    }
    Ok(outcome)
}

fn other(err: String) -> CoreError {
    CoreError::Io(std::io::Error::other(err))
}

fn files(core: &Core) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    let large = write_d27(core, Profile::Large, Form::Zip)?;
    let (_, contacts_only) = write_exports(core.data_dir(), DEFAULT_SEED).map_err(other)?;
    choose(core, &large[..1])?;
    choose(core, &[contacts_only])?;
    Ok(())
}

fn files_gap(core: &Core) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    let large = write_d27(core, Profile::Large, Form::Zip)?;
    std::fs::remove_file(&large[1])?;
    choose(core, &[large[0].clone(), large[2].clone()])?;
    Ok(())
}

fn files_refused(core: &Core) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    let small = write_d27(core, Profile::Small, Form::Zip)?;
    let (later, _) = write_exports(core.data_dir(), DEFAULT_SEED).map_err(other)?;
    choose(core, &small)?;
    choose(core, &[later])?;
    Ok(())
}

fn files_replace(core: &Core) -> Result<(), CoreError> {
    summary(core)?;
    let (later, _) = write_exports(core.data_dir(), DEFAULT_SEED).map_err(other)?;
    choose(core, &[later])?;
    Ok(())
}

fn file_gone(core: &Core) -> Result<(), CoreError> {
    summary(core)?;
    let folder = core.data_dir().join(PATH_FOLDER);
    let moved = core.data_dir().join("moved-away");
    std::fs::create_dir_all(&moved)?;
    for entry in std::fs::read_dir(&folder)? {
        let path = entry?.path();
        if let Some(name) = path.file_name() {
            std::fs::rename(&path, moved.join(name))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use freeorbit_uplink as uplink;

    use super::super::exports::{
        write_exports, CONTACTS_ONLY, CONTACTS_ONLY_CARDS, LATER, LATER_MESSAGES,
    };
    use super::super::{build, counts, Profile, PATH_FOLDER};
    use super::{add_offered, choose, UPLINK};
    use crate::testkit::build as build_state;
    use crate::DEFAULT_SEED;

    fn status(core: &freeorbit_core::Core) -> uplink::PrepareStatus {
        let ctx = core.context(UPLINK).unwrap();
        // As Prepare does before it shows the step: retired files go (D-GM-166).
        core.apply(UPLINK, &uplink::retired_takeout_file_steps(&ctx).unwrap())
            .unwrap();
        uplink::prepare_status(&ctx, None, None).unwrap()
    }

    fn names(status: &uplink::PrepareStatus) -> Vec<&str> {
        status.files.iter().map(|f| f.name.as_str()).collect()
    }

    fn kinds(status: &uplink::PrepareStatus, name: &str) -> Option<Vec<String>> {
        status
            .files
            .iter()
            .find(|f| f.name == name)
            .unwrap()
            .kinds
            .clone()
    }

    fn read(core: &freeorbit_core::Core) {
        uplink::read_takeout(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
    }

    // GM-01.2, GM-01.3, D-GM-153, D-GM-154: each file names what it holds;
    // the export's other parts are offered and not added; nothing is read.
    #[test]
    fn chosen_files_show_what_they_hold_and_offer_the_rest() {
        let (_dir, core) = build_state("gmail-assess-files");
        let status = status(&core);
        assert_eq!(
            names(&status),
            ["takeout-20261028T000000Z-001.zip", CONTACTS_ONLY]
        );
        let both = Some(vec!["calendars".to_owned(), "contacts".to_owned()]);
        assert_eq!(
            kinds(&status, "takeout-20261028T000000Z-001.zip"),
            both,
            "large's 001 holds no mail"
        );
        assert_eq!(kinds(&status, CONTACTS_ONLY), both);
        let offered: Vec<&str> = status.offered.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(
            offered,
            [
                "takeout-20261028T000000Z-002.zip",
                "takeout-20261028T000000Z-003.zip"
            ]
        );
        assert!(status.files.iter().all(|f| !f.read));
        assert!(uplink::takeout_summary(&core.context(UPLINK).unwrap())
            .unwrap()
            .is_none());

        // `arc-two-exports`: the offer taken, then read; mail from large only,
        // contacts from both exports.
        add_offered(&core).unwrap();
        read(&core);
        let summary = uplink::takeout_summary(&core.context(UPLINK).unwrap())
            .unwrap()
            .unwrap();
        let large = counts(&build(Profile::Large, DEFAULT_SEED));
        assert_eq!(summary.messages, large.messages);
        assert_eq!(summary.contacts, large.contacts + CONTACTS_ONLY_CARDS);
        assert!(status_after(&core).iter().all(|f| f.read));
    }

    fn status_after(core: &freeorbit_core::Core) -> Vec<uplink::ChosenFile> {
        status(core).files
    }

    // GM-01.8, D-GM-150: a part left out is named before the read, and the
    // read can go on without it.
    #[test]
    fn a_part_left_out_is_named_and_can_be_read_anyway() {
        let (_dir, core) = build_state("gmail-assess-files-gap");
        assert_eq!(status(&core).gaps, ["takeout-20261028T000000Z-002.zip"]);
        read(&core);
        let summary = uplink::takeout_summary(&core.context(UPLINK).unwrap())
            .unwrap()
            .unwrap();
        let large = counts(&build(Profile::Large, DEFAULT_SEED));
        assert!(
            summary.messages > 0 && summary.messages < large.messages,
            "002's mail is not read"
        );
    }

    // GM-01.14, D-GM-151: another export's mail is refused before the read,
    // with why; nothing is read from it.
    #[test]
    fn another_exports_mail_is_refused_before_the_read() {
        let (_dir, core) = build_state("gmail-assess-files-refused");
        let status = status(&core);
        assert_eq!(names(&status), ["takeout-20261028T000000Z-001.zip"]);
        assert_eq!(status.refused.len(), 1);
        assert!(
            status.refused[0].starts_with(LATER) && status.refused[0].contains("another export")
        );
        read(&core);
        let summary = uplink::takeout_summary(&core.context(UPLINK).unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(
            summary.messages,
            counts(&build(Profile::Small, DEFAULT_SEED)).messages
        );
    }

    // GM-01.15, D-GM-152, D-GM-164: a file added after the read is read alone.
    #[test]
    fn a_file_added_after_the_read_is_read_alone() {
        let (dir, core) = build_state("gmail-assess-summary");
        let before = uplink::takeout_summary(&core.context(UPLINK).unwrap())
            .unwrap()
            .unwrap();
        let (_, contacts_only) = write_exports(dir.path(), DEFAULT_SEED).unwrap();
        let added = choose(&core, &[contacts_only]).unwrap();
        assert!(added.refused.is_empty() && added.read_new);
        let after = uplink::takeout_summary(&core.context(UPLINK).unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(after.messages, before.messages, "no mail read again");
        assert_eq!(after.contacts, before.contacts + CONTACTS_ONLY_CARDS);
        assert_eq!(after.calendars, before.calendars + 1);
    }

    // GM-01.15, GM-01.16, D-GM-166: another export's mail after the read
    // asks first; keeping changes nothing, and replacing reads the new
    // export and forgets the old one's files.
    #[test]
    fn another_exports_mail_after_the_read_asks_to_replace() {
        let small = counts(&build(Profile::Small, DEFAULT_SEED)).messages;
        let (_dir, core) = build_state("gmail-assess-files-replace");
        let ask = status(&core).replace.expect("the step asks to replace");
        assert_eq!((ask.name.as_str(), ask.messages), (LATER, small));
        core.apply(
            UPLINK,
            &uplink::keep_takeout_mail_steps(&core.context(UPLINK).unwrap()).unwrap(),
        )
        .unwrap();
        let kept = status(&core);
        assert!(kept.replace.is_none());
        assert_eq!(names(&kept), ["takeout-20261028T000000Z-001.zip"]);

        let (_dir, core) = build_state("gmail-assess-files-replace");
        let ctx = core.context(UPLINK).unwrap();
        core.apply(UPLINK, &uplink::replace_takeout_mail_steps(&ctx).unwrap())
            .unwrap();
        // GM-01.16: a replacement read cut short leaves the mail from before.
        assert_eq!(
            uplink::read_takeout(&ctx, &mut || true).unwrap(),
            freeorbit_plugin_api::JobRun::Paused
        );
        assert_eq!(
            uplink::takeout_summary(&ctx).unwrap().unwrap().messages,
            small
        );
        read(&core);
        assert_eq!(
            uplink::takeout_summary(&ctx).unwrap().unwrap().messages,
            small + LATER_MESSAGES
        );
        assert_eq!(
            names(&status(&core)),
            [LATER],
            "the old export's file is forgotten"
        );
    }

    // D-GM-165: once Accounts' scan has run, a file with mail is refused.
    #[test]
    fn mail_cannot_be_added_once_the_scan_has_run() {
        let (dir, core) = build_state("gmail-assess-summary");
        crate::read_scan(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
        let (later, contacts_only) = write_exports(dir.path(), DEFAULT_SEED).unwrap();
        let refused = choose(&core, &[later]).unwrap().refused;
        assert!(refused.len() == 1 && refused[0].contains("already scanned"));
        assert!(
            choose(&core, &[contacts_only]).unwrap().refused.is_empty(),
            "no mail, so added"
        );
    }

    // GM-01.13: a moved file is named, with the way back; chosen again by
    // name, it takes its old entry's place and keeps what was read.
    #[test]
    fn a_moved_file_is_named_and_can_be_chosen_again() {
        let (dir, core) = build_state("gmail-assess-file-gone");
        let before = status(&core);
        assert!(before.file_missing && before.files[0].missing);
        let name = before.files[0].name.clone();
        assert!(!dir.path().join(PATH_FOLDER).join(&name).exists());
        let added = choose(&core, &[dir.path().join("moved-away").join(&name)]).unwrap();
        assert!(added.refused.is_empty());
        let after = status(&core);
        assert_eq!(
            names(&after),
            [name.as_str()],
            "listed once, not added beside"
        );
        assert!(
            !after.file_missing && after.files[0].read,
            "what was read is kept"
        );
        assert_eq!(after.summary, before.summary);
    }

    // GM-01.12, D-GM-166: Gmail connected over a Takeout takes the mail,
    // and the Takeout's files and summary are forgotten at once.
    #[test]
    fn gmail_over_a_takeout_forgets_the_takeout() {
        let (_dir, core) = build_state("gmail-imap-over-takeout");
        let status = status(&core);
        assert!(status.mail_from_gmail && status.files.is_empty());
        let summary = status.summary.unwrap();
        assert_eq!(
            summary.messages,
            counts(&build(Profile::Small, DEFAULT_SEED)).messages
        );
        assert_eq!(
            (summary.contacts, summary.calendars),
            (0, 0),
            "IMAP carries no contacts"
        );
    }
}
