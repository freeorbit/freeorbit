//! The guided move (GM-07 to GM-10) run on DS-GM-27, DS-GM-32, and DS-GM-35 archives at
//! Proton: the saved files, folders left out, a pause and resume, the check,
//! filters and labels, and forwarding.

use freeorbit_core::Core;
use freeorbit_uplink::{self as uplink, CheckResult, ItemState, MoveItem};

use freeorbit_testdata_uplink::assess::{self, Profile};

const UPLINK: &str = freeorbit_uplink::ID;

type Files = Vec<(String, Vec<u8>)>;

/// A DS-GM-27 profile's files.
fn d27(profile: Profile) -> Files {
    assess::build(profile, freeorbit_testdata_base::DEFAULT_SEED)
        .files()
        .cloned()
        .collect()
}

/// DS-GM-27 `profile` read as `Takeout.zip`, with Proton picked.
fn ready(profile: Profile) -> (tempfile::TempDir, Core) {
    ready_with(d27(profile))
}

fn ready_with(files: Files) -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = freeorbit_testdata_uplink::testkit::open(dir.path()).unwrap();
    freeorbit_testdata_uplink::prepared::read_zip(&core, "Takeout.zip", &files).unwrap();
    uplink::pick_provider(&core.context(UPLINK).unwrap(), "proton").unwrap();
    (dir, core)
}

/// DS-GM-27 `tiny`'s message count.
fn tiny_messages() -> u64 {
    assess::counts(&assess::build(
        Profile::Tiny,
        freeorbit_testdata_base::DEFAULT_SEED,
    ))
    .messages
}

/// People cards, some with no email and some with two (GM-19).
fn vcards(n: u64) -> Vec<u8> {
    let mut out = String::new();
    for i in 0..n {
        let emails = match (i % 5 == 4, i % 3 == 0) {
            (true, _) => String::new(),
            (false, true) => {
                format!("EMAIL:person-{i}@example.org\nEMAIL:person-{i}.work@example.org\n")
            }
            (false, false) => format!("EMAIL:person-{i}@example.org\n"),
        };
        out.push_str(&format!(
            "BEGIN:VCARD\nVERSION:3.0\nFN:DLPH-D32-FIX-PERSON-{i}\n{emails}END:VCARD\n"
        ));
    }
    out.into_bytes()
}

/// A contacts file for one group, to add to or replace DS-GM-27's (GM-08).
fn contact_group(name: &str, contacts: u64) -> (String, Vec<u8>) {
    (
        format!("Takeout/Contacts/{name}/{name}.vcf"),
        vcards(contacts),
    )
}

/// Add an Inbox message to the mbox: `line` bytes of body on one line, and
/// no blank line after the headers when `open_headers` is set (GM-07).
fn add_long_line_message(files: &mut Files, line: usize, open_headers: bool) -> Vec<u8> {
    let mut message = b"From long-line@example.test Mon Oct 26 00:00:00 2026\n\
                        X-Gmail-Labels: Inbox\n\
                        From: Long Line <long-line@example.test>\n"
        .to_vec();
    if !open_headers {
        message.push(b'\n');
    }
    message.extend(std::iter::repeat_n(b'y', line));
    message.extend_from_slice(b"\nDLPH-D32-FIX-LONG\n");
    let (_, mbox) = files
        .iter_mut()
        .find(|(name, _)| name == assess::MBOX)
        .expect("DS-GM-27 always has an mbox");
    mbox.extend_from_slice(&message);
    message
}

fn save(
    core: &Core,
    item: MoveItem,
    path: &std::path::Path,
    pause: &mut dyn FnMut() -> bool,
) -> bool {
    core.note_save_target(UPLINK, item.target(), path, item.saves_to_folder())
        .unwrap();
    let ctx = core.context(UPLINK).unwrap();
    uplink::move_begin_save(&ctx, item).unwrap();
    resume(core, item, pause)
}

/// Run the job once. True when it paused.
fn resume(core: &Core, item: MoveItem, pause: &mut dyn FnMut() -> bool) -> bool {
    let ctx = core.context(UPLINK).unwrap();
    uplink::run_move_job(&ctx, item.job(), pause).unwrap() == freeorbit_plugin_api::JobRun::Paused
}

fn state(core: &Core) -> uplink::MoveState {
    uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap()
}

/// The messages in a saved mbox, by their `From ` separator lines.
fn messages(path: &std::path::Path) -> usize {
    let text = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
    text.lines()
        .filter(|line| line.starts_with("From "))
        .count()
}

#[test]
fn the_folder_list_counts_every_message_once_in_the_file() {
    let (_dir, core) = ready(Profile::Tiny);
    let state = state(&core);
    let inbox = state.folders.iter().find(|f| f.name == "Inbox").unwrap();
    assert_eq!(inbox.count, tiny_messages(), "DS-GM-27 tiny is all Inbox");
    assert!(state.folders.iter().all(|f| f.included));
    assert_eq!(state.messages_in_file, tiny_messages());
}

#[test]
fn the_mail_file_holds_whole_messages_and_leaves_gmail_untouched() {
    let (dir, core) = ready(Profile::Tiny);
    let archive = std::fs::read(core.data_dir().join("Takeout.zip")).unwrap();
    let out = dir.path().join("mail.mbox");
    assert!(!save(&core, MoveItem::Mail, &out, &mut || false));
    assert_eq!(messages(&out) as u64, tiny_messages());
    let state = state(&core);
    assert_eq!(state.mail.state, ItemState::Saved);
    assert_eq!(state.mail.saved, tiny_messages());
    assert_eq!(
        std::fs::read(core.data_dir().join("Takeout.zip")).unwrap(),
        archive
    );
}

#[test]
fn a_message_stays_while_any_of_its_folders_is_ticked() {
    let d32 = freeorbit_testdata_uplink::move_mail::build(
        freeorbit_testdata_uplink::move_mail::Profile::Small,
        freeorbit_testdata_base::DEFAULT_SEED,
    );
    let (dir, core) = ready_with(d32.files().cloned().collect());
    let ctx = core.context(UPLINK).unwrap();
    let before = state(&core).messages_in_file;
    uplink::move_choose(&ctx, "folder", "Inbox", false).unwrap();
    let state = state(&core);
    let labelled = state.messages_in_file;
    assert!(
        labelled > 0 && labelled < before,
        "DS-GM-32's user labels keep some"
    );
    let out = dir.path().join("mail.mbox");
    save(&core, MoveItem::Mail, &out, &mut || false);
    assert_eq!(messages(&out) as u64, labelled);
}

#[test]
fn a_paused_save_resumes_to_the_same_file() {
    let (dir, core) = ready(Profile::Small);
    let whole = dir.path().join("whole.mbox");
    save(&core, MoveItem::Mail, &whole, &mut || false);
    let parts = dir.path().join("parts.mbox");
    let mut calls = 0;
    let mut pause_once = || {
        calls += 1;
        calls == 200
    };
    assert!(save(&core, MoveItem::Mail, &parts, &mut pause_once));
    assert_eq!(state(&core).mail.state, ItemState::NotStarted);
    assert!(!resume(&core, MoveItem::Mail, &mut || false));
    assert_eq!(
        std::fs::read(&parts).unwrap(),
        std::fs::read(&whole).unwrap()
    );
}

/// A save that fails leaves no partial file and is not marked saved
/// (D-GM-102, GM-07.11). A folder where a file goes makes the write's last step fail.
#[test]
fn a_failed_save_leaves_no_partial_file() {
    for item in MoveItem::ALL {
        let (dir, core) = ready(Profile::Tiny);
        let (target, blocked) = if item.saves_to_folder() {
            let folder = dir.path().join("calendars");
            std::fs::create_dir(&folder).unwrap();
            for calendar in state(&core).calendars {
                std::fs::create_dir(folder.join(format!("{}.ics", calendar.name))).unwrap();
            }
            (folder.clone(), folder)
        } else {
            let file = dir.path().join("saved");
            std::fs::create_dir(&file).unwrap();
            (file, dir.path().to_path_buf())
        };
        core.note_save_target(UPLINK, item.target(), &target, item.saves_to_folder())
            .unwrap();
        let ctx = core.context(UPLINK).unwrap();
        uplink::move_begin_save(&ctx, item).unwrap();
        assert!(
            uplink::run_move_job(&ctx, item.job(), &mut || false).is_err(),
            "{item:?}"
        );
        let parts: Vec<_> = std::fs::read_dir(&blocked)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".part"))
            .collect();
        assert!(parts.is_empty(), "{item:?}: {parts:?}");
        let saved = match item {
            MoveItem::Mail => state(&core).mail.state,
            MoveItem::Contacts => state(&core).contacts_item.state,
            MoveItem::Calendar => state(&core).calendar.state,
        };
        assert_eq!(saved, ItemState::NotStarted, "{item:?}");
    }
}

#[test]
fn contacts_are_one_file_with_the_archive_count() {
    let (dir, core) = ready(Profile::Tiny);
    let out = dir.path().join("contacts.vcf");
    save(&core, MoveItem::Contacts, &out, &mut || false);
    let text = std::fs::read_to_string(&out).unwrap();
    assert_eq!(text.matches("BEGIN:VCARD").count(), 6);
    assert_eq!(state(&core).contacts_item.saved, 6);
}

#[test]
fn group_files_are_saved_only_when_there_is_no_all_contacts_file() {
    let mut with_all = d27(Profile::Tiny);
    with_all.push(contact_group("Friends", 2));
    let (dir, core) = ready_with(with_all);
    let out = dir.path().join("contacts.vcf");
    save(&core, MoveItem::Contacts, &out, &mut || false);
    assert_eq!(state(&core).contacts_item.saved, 6);

    let mut groups = d27(Profile::Tiny);
    groups.retain(|(name, _)| !name.ends_with(".vcf"));
    groups.push(contact_group("Friends", 2));
    groups.push(contact_group("Family", 3));
    let (dir, core) = ready_with(groups);
    let out = dir.path().join("contacts.vcf");
    save(&core, MoveItem::Contacts, &out, &mut || false);
    assert_eq!(state(&core).contacts_item.saved, 5);
    let text = std::fs::read_to_string(&out).unwrap();
    assert_eq!(text.matches("BEGIN:VCARD").count(), 5);
}

#[test]
fn a_message_with_very_long_lines_is_saved_byte_for_byte() {
    let long = 300 * 1024;
    let mut files = d27(Profile::Tiny);
    let open = add_long_line_message(&mut files, long, true);
    let closed = add_long_line_message(&mut files, long, false);
    let (dir, core) = ready_with(files);
    let out = dir.path().join("mail.mbox");
    assert!(!save(&core, MoveItem::Mail, &out, &mut || false));
    let saved = std::fs::read(&out).unwrap();
    assert!(saved.ends_with(&[open, closed].concat()));
}

#[test]
fn a_calendar_left_out_is_not_saved() {
    let (dir, core) = ready(Profile::Small);
    let state_before = state(&core);
    assert_eq!(state_before.calendars.len(), 2);
    let left_out = &state_before.calendars[0];
    let ctx = core.context(UPLINK).unwrap();
    uplink::move_choose(&ctx, "calendar", &left_out.name, false).unwrap();
    let folder = dir.path().join("calendars");
    std::fs::create_dir(&folder).unwrap();
    save(&core, MoveItem::Calendar, &folder, &mut || false);
    let files: Vec<_> = std::fs::read_dir(&folder).unwrap().collect();
    assert_eq!(files.len(), 1);
    let kept = &state_before.calendars[1];
    assert_eq!(state(&core).calendar.saved, kept.count);
}

#[test]
fn the_check_compares_the_saved_count_with_the_typed_one() {
    // GM-10.4, GM-23.10, GM-23.11: Finish's Delete warning reads the same check.
    let (dir, core) = ready(Profile::Tiny);
    let ctx = core.context(UPLINK).unwrap();
    save(
        &core,
        MoveItem::Mail,
        &dir.path().join("mail.mbox"),
        &mut || false,
    );
    uplink::move_mark(&ctx, MoveItem::Mail, ItemState::Imported).unwrap();
    uplink::move_mark(&ctx, MoveItem::Contacts, ItemState::Skipped).unwrap();
    uplink::move_mark(&ctx, MoveItem::Calendar, ItemState::Skipped).unwrap();
    assert_eq!(state(&core).check[0].result, CheckResult::Waiting);
    uplink::move_set_count(&ctx, MoveItem::Mail, Some(tiny_messages() - 1)).unwrap();
    let after = state(&core);
    assert_eq!(after.check[0].result, CheckResult::Differs);
    assert!(!after.check_done);
    let move_checked = || uplink::finish_view(&ctx, &[]).unwrap().move_checked;
    assert!(!move_checked(), "Delete warns while the difference is open");
    uplink::move_accept(&ctx, MoveItem::Mail).unwrap();
    assert!(state(&core).check_done);
    assert!(move_checked(), "an accepted difference counts as checked");
    uplink::move_set_count(&ctx, MoveItem::Mail, Some(tiny_messages())).unwrap();
    let same = state(&core);
    assert_eq!(same.check[0].result, CheckResult::Same);
    assert!(same.check_done);
}

#[test]
fn import_needs_a_saved_file_and_skip_can_be_undone() {
    let (_dir, core) = ready(Profile::Tiny);
    let ctx = core.context(UPLINK).unwrap();
    assert!(uplink::move_mark(&ctx, MoveItem::Contacts, ItemState::Imported).is_err());
    uplink::move_mark(&ctx, MoveItem::Contacts, ItemState::Skipped).unwrap();
    assert_eq!(state(&core).contacts_item.state, ItemState::Skipped);
    uplink::move_mark(&ctx, MoveItem::Contacts, ItemState::NotStarted).unwrap();
    assert_eq!(state(&core).contacts_item.state, ItemState::NotStarted);
}

#[test]
fn the_file_address_state_has_an_address_and_nothing_saved() {
    let (_dir, core) = freeorbit_testdata_uplink::testkit::build("gmail-setup-file-address-set");
    let state = state(&core);
    assert!(state.ready);
    assert_eq!(
        state.address.as_deref(),
        Some(freeorbit_testdata_uplink::new_provider::MARA)
    );
    assert_eq!(state.mail.state, ItemState::NotStarted);
}

#[test]
fn the_check_is_not_done_until_mail_is_imported() {
    let (dir, core) = ready(Profile::Tiny);
    let ctx = core.context(UPLINK).unwrap();
    save(
        &core,
        MoveItem::Contacts,
        &dir.path().join("c.vcf"),
        &mut || false,
    );
    uplink::move_mark(&ctx, MoveItem::Contacts, ItemState::Imported).unwrap();
    uplink::move_set_count(&ctx, MoveItem::Contacts, Some(6)).unwrap();
    uplink::move_mark(&ctx, MoveItem::Calendar, ItemState::Skipped).unwrap();
    assert!(!state(&core).check_done);
}

#[test]
fn a_new_archive_starts_the_move_again() {
    let (dir, core) = ready(Profile::Tiny);
    let ctx = core.context(UPLINK).unwrap();
    save(
        &core,
        MoveItem::Mail,
        &dir.path().join("mail.mbox"),
        &mut || false,
    );
    uplink::move_mark(&ctx, MoveItem::Mail, ItemState::Imported).unwrap();
    uplink::move_set_count(&ctx, MoveItem::Mail, Some(tiny_messages())).unwrap();
    uplink::move_choose(&ctx, "folder", "Inbox", false).unwrap();
    uplink::move_mark(&ctx, MoveItem::Calendar, ItemState::Skipped).unwrap();

    uplink::clear_takeout(&ctx).unwrap();
    uplink::read_takeout(&ctx, &mut || false).unwrap();
    let after = state(&core);
    assert_eq!(after.mail.state, ItemState::NotStarted);
    assert_eq!(after.calendar.state, ItemState::NotStarted);
    assert!(after.check.iter().all(|row| row.typed.is_none()));
    assert!(after.folders.iter().all(|f| f.included));
    assert!(!after.check_done);
}

#[test]
fn an_import_keeps_its_provider_after_a_repick() {
    let (dir, core) = ready(Profile::Tiny);
    let ctx = core.context(UPLINK).unwrap();
    save(
        &core,
        MoveItem::Mail,
        &dir.path().join("mail.mbox"),
        &mut || false,
    );
    uplink::move_mark(&ctx, MoveItem::Mail, ItemState::Imported).unwrap();
    uplink::pick_provider(&ctx, "tuta").unwrap();
    save(
        &core,
        MoveItem::Contacts,
        &dir.path().join("c.vcf"),
        &mut || false,
    );
    uplink::move_mark(&ctx, MoveItem::Contacts, ItemState::Imported).unwrap();
    let after = state(&core);
    assert_eq!(after.mail.imported_into.as_deref(), Some("Proton"));
    assert_eq!(after.contacts_item.imported_into.as_deref(), Some("Tuta"));
    assert_eq!(after.check[0].provider_name.as_deref(), Some("Proton"));
    assert_eq!(after.provider.unwrap().site_name, "Tuta");
}

/// DS-GM-35 `tiny`: DS-GM-27 tiny with four labels and the filters L1 to L8 (GM-12).
fn d35() -> Files {
    freeorbit_testdata_uplink::forwarding::files(
        freeorbit_testdata_uplink::forwarding::Profile::Tiny,
        freeorbit_testdata_base::DEFAULT_SEED,
    )
}

#[test]
fn filters_come_from_the_archive_and_labels_from_the_mail() {
    let (_dir, core) = ready_with(d35());
    let review = state(&core).review;
    assert!(review.filter_file);
    assert_eq!(review.filters.len(), 8, "L1 to L8");
    assert!(review.filters.iter().any(|f| f.forwards));
    assert!(review.filters.iter().any(|f| f.title.contains("Rechnung")));
    let labels: Vec<&str> = review.labels.iter().map(|l| l.title.as_str()).collect();
    assert!(!labels.contains(&"Inbox"));
    assert!(labels.contains(&"Money/Bank"));
}

#[test]
fn marks_are_kept_and_a_new_archive_clears_them() {
    let (_dir, core) = ready_with(d35());
    let ctx = core.context(UPLINK).unwrap();
    let before = state(&core).review;
    let filter = before.filters[0].key.clone();
    uplink::review_mark(&ctx, "filter", &filter, Some(uplink::Mark::Recreate)).unwrap();
    uplink::review_mark(&ctx, "label", "Money/Bank", Some(uplink::Mark::Ignore)).unwrap();
    let after = state(&core).review;
    assert_eq!(after.filters[0].mark, Some(uplink::Mark::Recreate));
    let bank = after
        .labels
        .iter()
        .find(|l| l.title == "Money/Bank")
        .unwrap();
    assert_eq!(bank.mark, Some(uplink::Mark::Ignore));
    uplink::review_mark(&ctx, "label", "Money/Bank", None).unwrap();
    assert!(state(&core).review.labels.iter().all(|l| l.mark.is_none()));
    assert!(uplink::review_mark(&ctx, "folder", "x", None).is_err());

    uplink::clear_takeout(&ctx).unwrap();
    uplink::read_takeout(&ctx, &mut || false).unwrap();
    assert!(state(&core).review.filters.iter().all(|f| f.mark.is_none()));
}

#[test]
fn an_archive_without_a_filter_file_says_so() {
    let (_dir, core) = ready(Profile::Empty);
    let review = state(&core).review;
    assert!(!review.filter_file);
    assert!(review.filters.is_empty());
}

#[test]
fn forwarding_records_each_step_and_off_starts_again() {
    let (_dir, core) = ready(Profile::Tiny);
    let ctx = core.context(UPLINK).unwrap();
    let start = state(&core).forward;
    assert!(!start.added && !start.turned_on && start.keep_copy);
    uplink::forward_step(&ctx, uplink::ForwardStep::Confirmed).unwrap();
    let confirmed = state(&core).forward;
    assert!(confirmed.added && confirmed.confirmed && !confirmed.turned_on);
    uplink::forward_step(&ctx, uplink::ForwardStep::OnNotKeeping).unwrap();
    let on = state(&core).forward;
    assert!(on.turned_on && !on.keep_copy);
    uplink::forward_step(&ctx, uplink::ForwardStep::Off).unwrap();
    let off = state(&core).forward;
    assert!(!off.added && !off.turned_on && off.keep_copy);
}

#[test]
fn saving_an_item_is_one_list_of_steps_in_the_plugin() {
    let steps = uplink::move_save_steps(uplink::MoveItem::Mail);
    assert!(matches!(
        steps[0],
        freeorbit_plugin_api::CoreStep::DeleteJob { .. }
    ));
    assert!(matches!(
        steps[1],
        freeorbit_plugin_api::CoreStep::Plugin { .. }
    ));
    assert!(matches!(
        steps[2],
        freeorbit_plugin_api::CoreStep::StartJob { .. }
    ));
}
