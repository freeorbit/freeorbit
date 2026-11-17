//! The `gmail-move-` states of `move/states.md`: Mara with DS-GM-32 `small` and
//! Fastmail, from an empty app home, AI off, no model, fixed today
//! 2026-11-13, unless the row says otherwise. The provider stand-in runs
//! while a state is built and stops after, so the app shows the copy's
//! results with the new mailbox unreachable.

use std::collections::BTreeSet;

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink as gmail;
use gmail::{ItemState, MoveItem};

use super::{
    build, fault_point, struck, Profile, LEFT_OUT, SCRATCH_D32, SCRATCH_FILE, SCRATCH_IMAP,
    TYPED_FEWER,
};
use crate::scenarios::Scenario;
use crate::stand_in::mailbox::{Config, Fault, Imap, MailboxStandIn};
use crate::uplink::assess::{self, imap};
use crate::uplink::new_provider::{MARA, PASSWORD, TOMAS};
use crate::uplink::prepared::{copy, folders, other, provider_stand_in, save, set_up, sign_in};
use crate::uplink::scenarios::gmail_prepare_started;
use crate::uplink::takeout::{write_file, zip_bytes};
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;

/// Every state here, which open on the fixed today.
#[cfg(test)]
pub const NAMES: &[&str] = &[
    "gmail-move-choosing",
    "gmail-move-copy-paused",
    "gmail-move-label-dropped",
    "gmail-move-copy-frozen",
    "gmail-move-mail-copied",
    "gmail-move-all-copied",
    "gmail-move-skipped-both",
    "gmail-move-counts-off",
    "gmail-move-file-saved",
    "gmail-move-file-contacts-saved",
    "gmail-move-file-imported",
    "gmail-move-file-counts-typed",
    "gmail-move-imap-copied",
    "gmail-move-imap-ready",
    "gmail-move-empty",
    "gmail-move-ines",
];

/// Uplink's move mail scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-move-choosing",
            about: "DS-GM-32 small read and Fastmail set up at mara.lindqvist@newmail.example.net: Move shows the folder list with Spam and Trash unticked, 60 contacts, and 2 calendars. Nothing started.",
            states: &["gmail-move-choosing"],
            build: choosing,
        },
        Scenario {
            name: "gmail-move-copy-paused",
            about: "DS-GM-32 small: the copy to the provider stand-in paused at about half its copies, every folder partway, and the app restarted.",
            states: &["gmail-move-copy-paused"],
            build: copy_paused,
        },
        Scenario {
            name: "gmail-move-label-dropped",
            about: "DS-GM-32 small with drop: every ticked folder copied, and Receipts/2026 failed when the connection dropped at 40% of it.",
            states: &["gmail-move-label-dropped"],
            build: label_dropped,
        },
        Scenario {
            name: "gmail-move-copy-frozen",
            about: "DS-GM-32 small with hold: contacts written, Inbox copied, and every other selected folder copying until the stand-in held Archived at 62% of the copies; paused there, as the app shows a copy it was running when it starts.",
            states: &["gmail-move-copy-frozen"],
            build: |core| super::frozen::copy_frozen(core).map(drop),
        },
        Scenario {
            name: "gmail-move-mail-copied",
            about: "From gmail-move-choosing: Spam, Trash, and Books left out, the rest copied to the provider stand-in. Contacts and calendars not started.",
            states: &["gmail-move-mail-copied"],
            build: mail_copied,
        },
        Scenario {
            name: "gmail-move-all-copied",
            about: "From gmail-move-mail-copied: contacts written, and one of the 2 calendars. The check not opened.",
            states: &["gmail-move-all-copied"],
            build: all_copied,
        },
        Scenario {
            name: "gmail-move-skipped-both",
            about: "From gmail-move-mail-copied: contacts and calendars skipped.",
            states: &["gmail-move-skipped-both"],
            build: skipped_both,
        },
        Scenario {
            name: "gmail-move-counts-off",
            about: "DS-GM-32 small with lose: every ticked folder copied, one Inbox message answered OK and not kept. The check is open with mail one short.",
            states: &["gmail-move-counts-off"],
            build: counts_off,
        },
        Scenario {
            name: "gmail-move-file-saved",
            about: "DS-GM-32: Proton, DS-GM-27 small saved as one mbox under DLPH-D32-SCRATCH, not marked imported. Contacts and calendars not started.",
            states: &["gmail-move-file-saved"],
            build: file_saved,
        },
        Scenario {
            name: "gmail-move-file-contacts-saved",
            about: "From gmail-move-file-saved: DS-GM-27 small's 60 contacts saved as one .vcf under DLPH-D32-SCRATCH, not marked imported. Contacts open.",
            states: &["gmail-move-file-contacts-saved"],
            build: file_contacts_saved,
        },
        Scenario {
            name: "gmail-move-file-imported",
            about: "From gmail-move-file-saved: marked imported at Proton; no count typed yet.",
            states: &["gmail-move-file-imported"],
            build: file_imported,
        },
        Scenario {
            name: "gmail-move-file-counts-typed",
            about: "From gmail-move-file-imported: mail typed 88 fewer than saved; contacts saved, imported, and typed 60; calendars skipped. The check is open.",
            states: &["gmail-move-file-counts-typed"],
            build: file_counts_typed,
        },
        Scenario {
            name: "gmail-move-imap-copied",
            about: "DS-GM-32: Tomás, DS-GM-28 small read over the Gmail stand-in and copied to the provider stand-in as tomas@okafor.example.org. Contacts and calendars not started.",
            states: &["gmail-move-imap-copied"],
            build: imap_copied,
        },
        Scenario {
            name: "gmail-move-imap-ready",
            about: "From gmail-setup-own-domain-set: Tomás, DS-GM-28 small read over the Gmail stand-in, nothing copied. Move open on Contacts, which needs a Takeout archive.",
            states: &["gmail-move-imap-ready"],
            build: imap_ready,
        },
        Scenario {
            name: "gmail-move-empty",
            about: "DS-GM-32 empty: an empty Takeout read and Fastmail set up; Move has nothing to copy.",
            states: &["gmail-move-empty"],
            build: empty,
        },
        Scenario {
            name: "gmail-move-ines",
            about: "DS-GM-32 ines, from gmail-setup-ines-set: Ines's 7 messages, no contacts, no calendar; on Move.",
            states: &["gmail-move-ines"],
            build: ines,
        },
    ]
}

/// The DS-GM-32 archive's first part's name in the app home.
pub fn file_name(profile: Profile) -> String {
    format!("Takeout-d32-{}.zip", profile.name())
}

/// Read a DS-GM-32 profile, set up Fastmail with Mara's address, and open Move.
pub(crate) fn read_d32(core: &Core, profile: Profile) -> Result<(), CoreError> {
    gmail_prepare_started(core)?;
    let archive = build(profile, DEFAULT_SEED);
    let first = if archive.parts.len() == 1 {
        let path = core.data_dir().join(file_name(profile));
        let files: Vec<_> = archive.files().cloned().collect();
        write_file(&path, &zip_bytes(&files, DEFAULT_SEED).map_err(other)?).map_err(other)?;
        path
    } else {
        let folder = core
            .data_dir()
            .join(format!("Takeout-d32-{}", profile.name()));
        assess::write_parts(&archive, assess::Form::Zip, &folder).map_err(other)?[0].clone()
    };
    core.note_file(UPLINK, gmail::FILE_KEY, &first)?;
    gmail::read_takeout(&core.context(UPLINK)?, &mut || false)?;
    set_up(core, "fastmail", MARA)?;
    core.set_journey_place(UPLINK, "move", "")?;
    Ok(())
}

pub(crate) fn choosing(core: &Core) -> Result<(), CoreError> {
    read_d32(core, Profile::Small)
}

fn copy_paused(core: &Core) -> Result<(), CoreError> {
    // The smallest source that shows a pause (R-GM-237, 37i).
    read_d32(core, Profile::Small)?;
    let server = provider_stand_in(MARA)?;
    sign_in(core, server.imap_port, MARA)?;
    let ctx = core.context(UPLINK)?;
    gmail::copy_begin(&ctx, &folders(core)?.1)?;
    let half = gmail::takeout_summary(&ctx)?.map_or(0, |s| s.messages) / 2;
    let mut calls = 0;
    gmail::run_copy_job(&ctx, &mut || {
        calls += 1;
        calls > half
    })?;
    core.add_paused_job(
        UPLINK,
        gmail::COPY_JOB_KIND,
        gmail::COPY_JOB_TITLE,
        gmail::MOVE_JOB_PART,
    )?;
    Ok(())
}

/// Every ticked folder but the fault label copied, then the fault label
/// alone under `drop`, as R-GM-116's mode does.
fn label_dropped(core: &Core) -> Result<(), CoreError> {
    label_dropped_kept(core).map(drop)
}

/// `gmail-move-label-dropped`, with its stand-in still up.
pub(crate) fn label_dropped_kept(core: &Core) -> Result<MailboxStandIn, CoreError> {
    choosing(core)?;
    let (label, drop_at) = fault_point(DEFAULT_SEED);
    let fault = Fault::Drop {
        folder: label.clone(),
        after: drop_at,
    };
    let server = MailboxStandIn::start(Config::new(MARA, PASSWORD, Imap::Writable(Some(fault))))
        .map_err(other)?;
    sign_in(core, server.imap_port, MARA)?;
    let mut ticked = folders(core)?.1;
    ticked.remove(&label);
    copy(core, &ticked)?;
    copy(core, &BTreeSet::from([label]))?;
    Ok(server)
}

pub(crate) fn mail_copied(core: &Core) -> Result<(), CoreError> {
    mail_copied_kept(core).map(drop)
}

/// `gmail-move-mail-copied`, with its stand-in still up.
pub(crate) fn mail_copied_kept(core: &Core) -> Result<MailboxStandIn, CoreError> {
    choosing(core)?;
    gmail::move_choose(&core.context(UPLINK)?, "folder", LEFT_OUT, false)?;
    let server = provider_stand_in(MARA)?;
    sign_in(core, server.imap_port, MARA)?;
    copy(core, &folders(core)?.1)?;
    core.set_journey_place(UPLINK, "move", "contacts")?;
    Ok(server)
}

fn all_copied(core: &Core) -> Result<(), CoreError> {
    mail_copied(core)?;
    let ctx = core.context(UPLINK)?;
    save(core, MoveItem::Contacts, SCRATCH_D32)?;
    let state = gmail::move_state(&ctx, &[])?;
    let second = state
        .calendars
        .get(1)
        .ok_or_else(|| other("DS-GM-32 small has 2 calendars"))?;
    gmail::move_choose(&ctx, "calendar", &second.name, false)?;
    save(core, MoveItem::Calendar, SCRATCH_D32)?;
    core.set_journey_place(UPLINK, "move", "calendar")?;
    Ok(())
}

fn skipped_both(core: &Core) -> Result<(), CoreError> {
    mail_copied(core)?;
    let ctx = core.context(UPLINK)?;
    gmail::move_mark(&ctx, MoveItem::Contacts, ItemState::Skipped)?;
    gmail::move_mark(&ctx, MoveItem::Calendar, ItemState::Skipped)?;
    core.set_journey_place(UPLINK, "move", "check")?;
    Ok(())
}

fn counts_off(core: &Core) -> Result<(), CoreError> {
    counts_off_kept(core).map(drop)
}

/// `gmail-move-counts-off`, with its stand-in still up.
pub(crate) fn counts_off_kept(core: &Core) -> Result<MailboxStandIn, CoreError> {
    choosing(core)?;
    let (lose, _) = struck(Profile::Small, DEFAULT_SEED);
    let fault = Fault::Lose { message_id: lose };
    let server = MailboxStandIn::start(Config::new(MARA, PASSWORD, Imap::Writable(Some(fault))))
        .map_err(other)?;
    sign_in(core, server.imap_port, MARA)?;
    copy(core, &folders(core)?.1)?;
    if let Some(problem) = gmail::copy_count(&core.context(UPLINK)?)? {
        return Err(other(problem));
    }
    core.set_journey_place(UPLINK, "move", "check")?;
    Ok(server)
}

/// The mail file `gmail-move-file-saved` holds.
#[cfg(test)]
pub fn saved_file(home: &std::path::Path) -> std::path::PathBuf {
    home.join(SCRATCH_FILE).join("mail.mbox")
}

pub(crate) fn file_saved(core: &Core) -> Result<(), CoreError> {
    crate::uplink::provider::states::file_address_set(core)?;
    save(core, MoveItem::Mail, SCRATCH_FILE)?;
    core.set_journey_place(UPLINK, "move", "")?;
    Ok(())
}

/// The contacts file `gmail-move-file-contacts-saved` holds.
#[cfg(test)]
pub fn saved_contacts(home: &std::path::Path) -> std::path::PathBuf {
    home.join(SCRATCH_FILE).join("contacts.vcf")
}

fn file_contacts_saved(core: &Core) -> Result<(), CoreError> {
    file_saved(core)?;
    save(core, MoveItem::Contacts, SCRATCH_FILE)?;
    core.set_journey_place(UPLINK, "move", "contacts")?;
    Ok(())
}

fn file_imported(core: &Core) -> Result<(), CoreError> {
    file_saved(core)?;
    gmail::move_mark(&core.context(UPLINK)?, MoveItem::Mail, ItemState::Imported)?;
    core.set_journey_place(UPLINK, "move", "check")?;
    Ok(())
}

fn file_counts_typed(core: &Core) -> Result<(), CoreError> {
    file_imported(core)?;
    let ctx = core.context(UPLINK)?;
    let saved = gmail::move_state(&ctx, &[])?.mail.saved;
    gmail::move_set_count(
        &ctx,
        MoveItem::Mail,
        Some(saved.saturating_sub(TYPED_FEWER)),
    )?;
    save(core, MoveItem::Contacts, SCRATCH_FILE)?;
    gmail::move_mark(&ctx, MoveItem::Contacts, ItemState::Imported)?;
    let contacts = gmail::move_state(&ctx, &[])?.contacts_item.saved;
    gmail::move_set_count(&ctx, MoveItem::Contacts, Some(contacts))?;
    gmail::move_mark(&ctx, MoveItem::Calendar, ItemState::Skipped)?;
    core.set_journey_place(UPLINK, "move", "check")?;
    Ok(())
}

/// DS-GM-28 small read and scanned over the Gmail stand-in, as Tomás, with
/// Fastmail set up at his own domain. The stand-in is returned to keep it up.
pub(crate) fn tomas_read(
    core: &Core,
) -> Result<crate::stand_in::mailbox::MailboxStandIn, CoreError> {
    let gmail_side = imap::stand_in(assess::Profile::Small)?;
    imap::offered(core)?;
    let ctx = core.context(UPLINK)?;
    core.approve_host(
        UPLINK,
        gmail::GMAIL_IMAP_HOST_ID,
        "127.0.0.1",
        gmail_side.imap_port,
    )?;
    if let Some(problem) = gmail::gmail_imap_connect(&ctx, imap::USER, imap::PASSWORD)?.problem {
        return Err(other(problem));
    }
    gmail::gmail_imap_read(&ctx, &mut || false)?;
    crate::uplink::read_scan(&ctx, &mut || false)?;
    set_up(core, "fastmail", TOMAS)?;
    Ok(gmail_side)
}

fn imap_copied(core: &Core) -> Result<(), CoreError> {
    let _gmail_side = tomas_read(core)?;
    std::fs::create_dir_all(core.data_dir().join(SCRATCH_IMAP))?;
    let server = provider_stand_in(TOMAS)?;
    sign_in(core, server.imap_port, TOMAS)?;
    copy(core, &folders(core)?.1)?;
    core.set_journey_place(UPLINK, "move", "contacts")?;
    Ok(())
}

fn imap_ready(core: &Core) -> Result<(), CoreError> {
    crate::uplink::provider::states::own_domain_set(core)?;
    core.set_journey_place(UPLINK, "move", "contacts")?;
    Ok(())
}

fn empty(core: &Core) -> Result<(), CoreError> {
    read_d32(core, Profile::Empty)
}

fn ines(core: &Core) -> Result<(), CoreError> {
    crate::uplink::provider::states::ines_set(core)?;
    core.set_journey_place(UPLINK, "move", "")?;
    Ok(())
}
