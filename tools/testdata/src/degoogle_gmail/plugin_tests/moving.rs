//! The guided move (GM-07 to GM-10) run on generated archives: the saved
//! files, folders left out, a pause and resume, and the check.

use dealphabet_core::Core;
use dealphabet_degoogle_gmail::{self as gmail, CheckResult, ItemState, MoveItem};

const GMAIL: &str = "degoogle-gmail";

fn ready(profile: crate::degoogle_gmail::takeout::Profile) -> (tempfile::TempDir, Core) {
    ready_with(crate::degoogle_gmail::takeout::build(
        profile,
        crate::DEFAULT_SEED,
    ))
}

fn ready_with(built: crate::degoogle_gmail::takeout::Built) -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::scenarios::fresh(&core).unwrap();
    core.install(GMAIL, &[]).unwrap();
    let ctx = core.context(GMAIL).unwrap();
    gmail::start_journey(&ctx).unwrap();
    let path = core.data_dir().join("Takeout.zip");
    crate::degoogle_gmail::takeout::write_zip(&built, &path).unwrap();
    core.note_file(GMAIL, gmail::FILE_KEY, &path).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();
    gmail::pick_provider(&ctx, "proton").unwrap();
    (dir, core)
}

fn save(
    core: &Core,
    item: MoveItem,
    path: &std::path::Path,
    pause: &mut dyn FnMut() -> bool,
) -> bool {
    core.note_save_target(GMAIL, item.target(), path, item.saves_to_folder())
        .unwrap();
    let ctx = core.context(GMAIL).unwrap();
    gmail::move_begin_save(&ctx, item).unwrap();
    resume(core, item, pause)
}

/// Run the job once. True when it paused.
fn resume(core: &Core, item: MoveItem, pause: &mut dyn FnMut() -> bool) -> bool {
    let ctx = core.context(GMAIL).unwrap();
    gmail::run_move_job(&ctx, item.job(), pause).unwrap() == dealphabet_plugin_api::JobRun::Paused
}

fn state(core: &Core) -> gmail::MoveState {
    gmail::move_state(&core.context(GMAIL).unwrap(), &[]).unwrap()
}

fn messages(path: &std::path::Path) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .filter_map(|line| line.strip_prefix("DLPH-CANARY-BODY-").map(str::to_owned))
        .collect()
}

#[test]
fn the_folder_list_counts_every_message_once_in_the_file() {
    let (_dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let state = state(&core);
    let inbox = state.folders.iter().find(|f| f.name == "Inbox").unwrap();
    assert_eq!(inbox.count, 25);
    assert!(state.folders.iter().all(|f| f.included));
    assert_eq!(state.messages_in_file, 25);
}

#[test]
fn the_mail_file_holds_whole_messages_and_leaves_gmail_untouched() {
    let (dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let archive = std::fs::read(core.data_dir().join("Takeout.zip")).unwrap();
    let out = dir.path().join("mail.mbox");
    assert!(!save(&core, MoveItem::Mail, &out, &mut || false));
    assert_eq!(messages(&out).len(), 25);
    let state = state(&core);
    assert_eq!(state.mail.state, ItemState::Saved);
    assert_eq!(state.mail.saved, 25);
    assert_eq!(
        std::fs::read(core.data_dir().join("Takeout.zip")).unwrap(),
        archive
    );
}

#[test]
fn a_message_stays_while_any_of_its_folders_is_ticked() {
    let (dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let ctx = core.context(GMAIL).unwrap();
    gmail::move_choose(&ctx, "folder", "Inbox", false).unwrap();
    let state = state(&core);
    let labelled = state.messages_in_file;
    assert!(labelled > 0 && labelled < 25);
    let out = dir.path().join("mail.mbox");
    save(&core, MoveItem::Mail, &out, &mut || false);
    assert_eq!(messages(&out).len() as u64, labelled);
}

#[test]
fn a_paused_save_resumes_to_the_same_file() {
    let (dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Small);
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

#[test]
fn contacts_are_one_file_with_the_archive_count() {
    let (dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let out = dir.path().join("contacts.vcf");
    save(&core, MoveItem::Contacts, &out, &mut || false);
    let text = std::fs::read_to_string(&out).unwrap();
    assert_eq!(text.matches("BEGIN:VCARD").count(), 6);
    assert_eq!(state(&core).contacts_item.saved, 6);
}

#[test]
fn group_files_are_saved_only_when_there_is_no_all_contacts_file() {
    use crate::degoogle_gmail::takeout::{build, contact_group, Profile};
    let mut with_all = build(Profile::Tiny, crate::DEFAULT_SEED);
    with_all.files.push(contact_group("Friends", 2));
    let (dir, core) = ready_with(with_all);
    let out = dir.path().join("contacts.vcf");
    save(&core, MoveItem::Contacts, &out, &mut || false);
    assert_eq!(state(&core).contacts_item.saved, 6);

    let mut groups = build(Profile::Tiny, crate::DEFAULT_SEED);
    groups.files.retain(|(name, _)| !name.ends_with(".vcf"));
    groups.files.push(contact_group("Friends", 2));
    groups.files.push(contact_group("Family", 3));
    let (dir, core) = ready_with(groups);
    let out = dir.path().join("contacts.vcf");
    save(&core, MoveItem::Contacts, &out, &mut || false);
    assert_eq!(state(&core).contacts_item.saved, 5);
    let text = std::fs::read_to_string(&out).unwrap();
    assert_eq!(text.matches("BEGIN:VCARD").count(), 5);
}

#[test]
fn a_message_with_very_long_lines_is_saved_byte_for_byte() {
    use crate::degoogle_gmail::takeout::{add_long_line_message, build, Profile};
    let long = 300 * 1024;
    let mut built = build(Profile::Tiny, crate::DEFAULT_SEED);
    let open = add_long_line_message(&mut built, long, true);
    let closed = add_long_line_message(&mut built, long, false);
    let (dir, core) = ready_with(built);
    let out = dir.path().join("mail.mbox");
    assert!(!save(&core, MoveItem::Mail, &out, &mut || false));
    let saved = std::fs::read(&out).unwrap();
    assert!(saved.ends_with(&[open, closed].concat()));
}

#[test]
fn a_calendar_left_out_is_not_saved() {
    let (dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Small);
    let state_before = state(&core);
    assert_eq!(state_before.calendars.len(), 2);
    let left_out = &state_before.calendars[0];
    let ctx = core.context(GMAIL).unwrap();
    gmail::move_choose(&ctx, "calendar", &left_out.name, false).unwrap();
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
    let (dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let ctx = core.context(GMAIL).unwrap();
    save(
        &core,
        MoveItem::Mail,
        &dir.path().join("mail.mbox"),
        &mut || false,
    );
    gmail::move_mark(&ctx, MoveItem::Mail, ItemState::Imported).unwrap();
    gmail::move_mark(&ctx, MoveItem::Contacts, ItemState::Skipped).unwrap();
    gmail::move_mark(&ctx, MoveItem::Calendar, ItemState::Skipped).unwrap();
    assert_eq!(state(&core).check[0].result, CheckResult::Waiting);
    gmail::move_set_count(&ctx, MoveItem::Mail, Some(24)).unwrap();
    let after = state(&core);
    assert_eq!(after.check[0].result, CheckResult::Differs);
    assert!(!after.check_done);
    gmail::move_accept(&ctx, MoveItem::Mail).unwrap();
    assert!(state(&core).check_done);
    gmail::move_set_count(&ctx, MoveItem::Mail, Some(25)).unwrap();
    let same = state(&core);
    assert_eq!(same.check[0].result, CheckResult::Same);
    assert!(same.check_done);
}

#[test]
fn import_needs_a_saved_file_and_skip_can_be_undone() {
    let (_dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let ctx = core.context(GMAIL).unwrap();
    assert!(gmail::move_mark(&ctx, MoveItem::Contacts, ItemState::Imported).is_err());
    gmail::move_mark(&ctx, MoveItem::Contacts, ItemState::Skipped).unwrap();
    assert_eq!(state(&core).contacts_item.state, ItemState::Skipped);
    gmail::move_mark(&ctx, MoveItem::Contacts, ItemState::NotStarted).unwrap();
    assert_eq!(state(&core).contacts_item.state, ItemState::NotStarted);
}

#[test]
fn gmail_move_ready_has_an_address_and_nothing_saved() {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::degoogle_gmail::scenarios::gmail_move_ready(&core).unwrap();
    let state = state(&core);
    assert!(state.ready);
    assert_eq!(state.address.as_deref(), Some("you@proton.example.net"));
    assert_eq!(state.mail.state, ItemState::NotStarted);
}

#[test]
fn the_check_is_not_done_until_mail_is_imported() {
    let (dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let ctx = core.context(GMAIL).unwrap();
    save(
        &core,
        MoveItem::Contacts,
        &dir.path().join("c.vcf"),
        &mut || false,
    );
    gmail::move_mark(&ctx, MoveItem::Contacts, ItemState::Imported).unwrap();
    gmail::move_set_count(&ctx, MoveItem::Contacts, Some(6)).unwrap();
    gmail::move_mark(&ctx, MoveItem::Calendar, ItemState::Skipped).unwrap();
    assert!(!state(&core).check_done);
}

#[test]
fn a_new_archive_starts_the_move_again() {
    let (dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let ctx = core.context(GMAIL).unwrap();
    save(
        &core,
        MoveItem::Mail,
        &dir.path().join("mail.mbox"),
        &mut || false,
    );
    gmail::move_mark(&ctx, MoveItem::Mail, ItemState::Imported).unwrap();
    gmail::move_set_count(&ctx, MoveItem::Mail, Some(25)).unwrap();
    gmail::move_choose(&ctx, "folder", "Inbox", false).unwrap();
    gmail::move_mark(&ctx, MoveItem::Calendar, ItemState::Skipped).unwrap();

    gmail::clear_takeout(&ctx).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();
    let after = state(&core);
    assert_eq!(after.mail.state, ItemState::NotStarted);
    assert_eq!(after.calendar.state, ItemState::NotStarted);
    assert!(after.check.iter().all(|row| row.typed.is_none()));
    assert!(after.folders.iter().all(|f| f.included));
    assert!(!after.check_done);
}

#[test]
fn an_import_keeps_its_provider_after_a_repick() {
    let (dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let ctx = core.context(GMAIL).unwrap();
    save(
        &core,
        MoveItem::Mail,
        &dir.path().join("mail.mbox"),
        &mut || false,
    );
    gmail::move_mark(&ctx, MoveItem::Mail, ItemState::Imported).unwrap();
    gmail::pick_provider(&ctx, "tuta").unwrap();
    save(
        &core,
        MoveItem::Contacts,
        &dir.path().join("c.vcf"),
        &mut || false,
    );
    gmail::move_mark(&ctx, MoveItem::Contacts, ItemState::Imported).unwrap();
    let after = state(&core);
    assert_eq!(after.mail.imported_into.as_deref(), Some("Proton"));
    assert_eq!(after.contacts_item.imported_into.as_deref(), Some("Tuta"));
    assert_eq!(after.check[0].provider_name.as_deref(), Some("Proton"));
    assert_eq!(after.provider.unwrap().site_name, "Tuta");
}

#[test]
fn filters_come_from_the_archive_and_labels_from_the_mail() {
    let (_dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let review = state(&core).review;
    assert!(review.filter_file);
    assert_eq!(review.filters.len(), 7);
    assert!(review.filters.iter().any(|f| f.forwards));
    assert!(review
        .filters
        .iter()
        .any(|f| f.title.contains("Rechnung für Oktober")));
    let labels: Vec<&str> = review.labels.iter().map(|l| l.title.as_str()).collect();
    assert!(!labels.contains(&"Inbox"));
    assert!(labels.contains(&"Receipts"));
}

#[test]
fn marks_are_kept_and_a_new_archive_clears_them() {
    let (_dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let ctx = core.context(GMAIL).unwrap();
    let before = state(&core).review;
    let filter = before.filters[0].key.clone();
    gmail::review_mark(&ctx, "filter", &filter, Some(gmail::Mark::Recreate)).unwrap();
    gmail::review_mark(&ctx, "label", "Receipts", Some(gmail::Mark::Ignore)).unwrap();
    let after = state(&core).review;
    assert_eq!(after.filters[0].mark, Some(gmail::Mark::Recreate));
    let receipts = after.labels.iter().find(|l| l.title == "Receipts").unwrap();
    assert_eq!(receipts.mark, Some(gmail::Mark::Ignore));
    gmail::review_mark(&ctx, "label", "Receipts", None).unwrap();
    assert!(state(&core).review.labels.iter().all(|l| l.mark.is_none()));
    assert!(gmail::review_mark(&ctx, "folder", "x", None).is_err());

    gmail::clear_takeout(&ctx).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();
    assert!(state(&core).review.filters.iter().all(|f| f.mark.is_none()));
}

#[test]
fn an_archive_without_a_filter_file_says_so() {
    let (_dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Empty);
    let review = state(&core).review;
    assert!(!review.filter_file);
    assert!(review.filters.is_empty());
}

#[test]
fn forwarding_records_each_step_and_off_starts_again() {
    let (_dir, core) = ready(crate::degoogle_gmail::takeout::Profile::Tiny);
    let ctx = core.context(GMAIL).unwrap();
    let start = state(&core).forward;
    assert!(!start.added && !start.turned_on && start.keep_copy);
    gmail::forward_step(&ctx, gmail::ForwardStep::Confirmed).unwrap();
    let confirmed = state(&core).forward;
    assert!(confirmed.added && confirmed.confirmed && !confirmed.turned_on);
    gmail::forward_step(&ctx, gmail::ForwardStep::OnNotKeeping).unwrap();
    let on = state(&core).forward;
    assert!(on.turned_on && !on.keep_copy);
    gmail::forward_step(&ctx, gmail::ForwardStep::Off).unwrap();
    let off = state(&core).forward;
    assert!(!off.added && !off.turned_on && off.keep_copy);
}

#[test]
fn saving_an_item_is_one_list_of_steps_in_the_plugin() {
    let steps = gmail::move_save_steps(gmail::MoveItem::Mail);
    assert!(matches!(
        steps[0],
        dealphabet_plugin_api::CoreStep::DeleteJob { .. }
    ));
    assert!(matches!(
        steps[1],
        dealphabet_plugin_api::CoreStep::Plugin { .. }
    ));
    assert!(matches!(
        steps[2],
        dealphabet_plugin_api::CoreStep::StartJob { .. }
    ));
}
