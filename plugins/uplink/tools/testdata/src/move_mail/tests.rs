use std::collections::{BTreeMap, BTreeSet};

use freeorbit_core::Core;
use freeorbit_uplink as uplink;
use uplink::{CheckResult, FolderState, ItemState, MoveItem};

use super::states::{self, file_name, read_d32};
use super::*;
use crate::new_provider::{MARA, PASSWORD};
use crate::prepared::{copy, folders, provider_stand_in, save, sign_in};
use crate::stand_in::mailbox::{self, Config, Fault, Imap, MailboxStandIn};
use crate::testkit::build as build_state;
use crate::DEFAULT_SEED;

const UPLINK: &str = freeorbit_uplink::ID;

/// Where a Gmail folder lands at the provider stand-in (RFC 6154 names).
fn destination(folder: &str) -> &str {
    match folder {
        "Inbox" => "INBOX",
        "Spam" => "Junk",
        "Archived" => "Archive",
        other => other,
    }
}

fn copy_folders(core: &Core) -> BTreeMap<String, uplink::CopyFolder> {
    uplink::move_state(&core.context(UPLINK).unwrap(), &[])
        .unwrap()
        .copy
        .unwrap()
        .folders
        .into_iter()
        .map(|f| (f.name.clone(), f))
        .collect()
}

/// R-GM-121 and R-GM-153: each folder the stand-in holds has each expected
/// message once, matched by Message-ID and body marker.
fn assert_kept_once(server: &MailboxStandIn, profile: Profile, unticked: &[&str]) {
    let mail = messages(profile, DEFAULT_SEED);
    let mut expected: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for message in &mail {
        for folder in folders_of(message) {
            if !unticked.contains(&folder.as_str()) {
                expected
                    .entry(destination(&folder).to_owned())
                    .or_default()
                    .insert(message_id(message));
            }
        }
    }
    for (folder, ids) in &expected {
        let kept = server.folder(folder);
        let got: Vec<String> = kept.iter().filter_map(|m| mailbox::message_id(m)).collect();
        let unique: BTreeSet<String> = got.iter().cloned().collect();
        assert_eq!(
            got.len(),
            unique.len(),
            "R-GM-153: nothing doubled in {folder}"
        );
        assert_eq!(&unique, ids, "R-GM-121: {folder}");
        for raw in &kept {
            let marker = mailbox::body_marker(raw).unwrap();
            assert!(marker.starts_with("DLPH-D23-MSG-"), "{marker}");
        }
    }
}

#[test]
fn each_profile_carries_core_mds_labels_and_the_fault_label_is_the_largest_nested() {
    assert_eq!(Profile::Small.labels().len(), 12);
    assert_eq!(Profile::Typical.labels().len(), 30);
    assert_eq!(
        Profile::Typical
            .labels()
            .iter()
            .filter(|l| l.contains('/'))
            .count(),
        5
    );
    let folders = folder_counts(Profile::Small, DEFAULT_SEED);
    for label in Profile::Small.labels() {
        assert!(folders.contains_key(&label), "{label} carries mail");
    }
    let nested_max = folders
        .iter()
        .filter(|(name, _)| name.contains('/'))
        .max_by_key(|(_, n)| **n)
        .map(|(name, _)| name.as_str());
    assert_eq!(nested_max, Some(FAULT_LABEL));
    for name in ["Inbox", "Archived", "Spam", "Trash", "Drafts"] {
        assert!(folders.contains_key(name), "{name} in {folders:?}");
    }
    let (messages_in, copies) = selected(Profile::Small, DEFAULT_SEED, &UNTICKED);
    assert!(copies > messages_in, "some mail is in two ticked folders");
    assert_eq!(folder_counts(Profile::Empty, DEFAULT_SEED).len(), 0);
}

#[test]
fn the_same_seed_writes_the_same_bytes_and_markers_sit_where_allowed() {
    let one = assess::pack(&build(Profile::Small, DEFAULT_SEED), assess::Form::Zip).unwrap();
    let two = assess::pack(&build(Profile::Small, DEFAULT_SEED), assess::Form::Zip).unwrap();
    assert_eq!(one, two);
    assert_eq!(
        manifest_json(Profile::Small, DEFAULT_SEED),
        manifest_json(Profile::Small, DEFAULT_SEED)
    );
    let archive = build(Profile::Small, DEFAULT_SEED);
    for (name, bytes) in archive.files() {
        let text = String::from_utf8_lossy(bytes);
        for line in text.lines().filter(|l| l.contains("DLPH-D32-")) {
            assert!(
                line.starts_with("X-Gmail-Labels:"),
                "R-GM-107: DS-GM-32 marks only its label: {line}"
            );
        }
        if name != assess::MBOX {
            assert!(!text.contains("DLPH-D23-"), "{name}");
        }
    }
    let manifest = manifest_json(Profile::Small, DEFAULT_SEED);
    assert!(!manifest.contains("CANARY") && !manifest.contains("gmail.test"));
}

#[test]
fn choosing_lists_the_manifests_folders_with_spam_and_trash_unticked() {
    // GM-07.1
    let (dir, core) = build_state("gmail-move-choosing");
    let state = uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
    let shown: BTreeMap<String, (u64, bool)> = state
        .folders
        .iter()
        .map(|f| (f.name.clone(), (f.count, f.included)))
        .collect();
    let expected: BTreeMap<String, (u64, bool)> = folder_counts(Profile::Small, DEFAULT_SEED)
        .into_iter()
        .map(|(name, n)| {
            let ticked = !UNTICKED.contains(&name.as_str());
            (name, (n, ticked))
        })
        .collect();
    assert_eq!(shown, expected, "R-GM-117, R-GM-118");
    assert_eq!(state.contacts, 60);
    assert_eq!(state.calendars.len(), 2);
    assert_eq!(state.address.as_deref(), Some(MARA));
    assert!(state.copy.is_some(), "Fastmail takes the IMAP copy");
    let archive = std::fs::read(dir.path().join(file_name(Profile::Small))).unwrap();
    let files: Vec<_> = build(Profile::Small, DEFAULT_SEED)
        .files()
        .cloned()
        .collect();
    assert_eq!(
        archive,
        crate::takeout::zip_bytes(&files, DEFAULT_SEED).unwrap(),
        "R-GM-119"
    );
}

#[test]
fn mail_copied_keeps_each_selected_message_once_per_folder() {
    // GM-07.1, GM-07.9, R-GM-21
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let server = states::mail_copied_kept(&core).unwrap();
    let unticked = ["Spam", "Trash", LEFT_OUT];
    assert_kept_once(&server, Profile::Small, &unticked);
    assert!(
        server.folder(LEFT_OUT).is_empty(),
        "an excluded label sends nothing"
    );
    let log = server.log();
    assert!(log.iter().all(|l| !l.refused), "no write turned down");
    for line in &log {
        assert!(
            !line.detail.contains("CANARY-SUBJECT") && !line.detail.contains("CANARY-ADDRESS"),
            "R-GM-21"
        );
    }
    // D-GM-233: a Starred message lands flagged and an Unread one unseen.
    let mail = messages(Profile::Small, DEFAULT_SEED);
    let has = |m: &Message, flag: &str| m.labels.split(',').any(|l| l == flag);
    for flag in ["Starred", "Important", "Unread"] {
        assert!(mail.iter().any(|m| has(m, flag)), "small carries {flag}");
    }
    let mut checked = 0;
    for message in &mail {
        let id = format!("id={} ", message_id(message));
        for line in log
            .iter()
            .filter(|l| l.command == "APPEND" && l.detail.contains(&id))
        {
            let flags = line.detail.split("flags=").nth(1).unwrap_or_default();
            assert_eq!(
                flags.contains("\\Flagged"),
                has(message, "Starred"),
                "{}",
                line.detail
            );
            assert_eq!(
                !flags.contains("\\Seen"),
                has(message, "Unread"),
                "{}",
                line.detail
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "each APPEND's flags were read");
    let held = copy_folders(&core);
    for (name, folder) in &held {
        let want = if unticked.contains(&name.as_str()) {
            FolderState::LeftOut
        } else {
            FolderState::Copied
        };
        assert_eq!(folder.state, want, "{name}");
    }
    let state = uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
    assert_eq!(state.contacts_item.state, ItemState::NotStarted);
    assert_eq!(state.calendar.state, ItemState::NotStarted);
}

#[test]
fn label_dropped_fails_the_fault_label_and_a_retry_sends_only_what_is_missing() {
    // GM-07.3
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let server = states::label_dropped_kept(&core).unwrap();
    let held = copy_folders(&core);
    for (name, folder) in &held {
        let want = match name.as_str() {
            FAULT_LABEL => FolderState::Failed,
            "Spam" | "Trash" => FolderState::LeftOut,
            _ => FolderState::Copied,
        };
        assert_eq!(folder.state, want, "R-GM-116: {name}");
    }
    let (_, drop_at) = fault_point(DEFAULT_SEED);
    assert_eq!(server.folder(FAULT_LABEL).len(), drop_at, "cut at 40%");
    let before = server.log().len();
    // mailcopy-retry, after drop: sign in again and retry the failed folder.
    sign_in(&core, server.imap_port, MARA).unwrap();
    copy(&core, &BTreeSet::from([FAULT_LABEL.to_owned()])).unwrap();
    assert_eq!(copy_folders(&core)[FAULT_LABEL].state, FolderState::Copied);
    assert_kept_once(&server, Profile::Small, &UNTICKED);
    let resent = server.log()[before..]
        .iter()
        .filter(|l| l.command == "APPEND")
        .count();
    let expected = folder_counts(Profile::Small, DEFAULT_SEED)[FAULT_LABEL] as usize - drop_at;
    assert_eq!(
        resent, expected,
        "R-GM-152: the retry APPENDs only what the stand-in lacks"
    );
}

#[test]
fn counts_off_shows_mail_one_short_in_the_check() {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let server = states::counts_off_kept(&core).unwrap();
    let inbox = &copy_folders(&core)["Inbox"];
    assert_eq!(
        inbox.counted,
        Some(inbox.copied - 1),
        "R-GM-116: lose keeps one less"
    );
    assert_eq!(server.folder("INBOX").len() as u64, inbox.copied - 1);
    let place = core.journey_place().unwrap().unwrap();
    assert_eq!(place.item, "check");
}

#[test]
fn all_copied_writes_contacts_and_one_calendar_that_parse_back() {
    let (dir, core) = build_state("gmail-move-all-copied");
    let state = uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
    assert_eq!(state.contacts_item.state, ItemState::Saved);
    assert_eq!(state.contacts_item.saved, 60, "R-GM-118");
    let vcf = std::fs::read_to_string(dir.path().join(SCRATCH_D32).join("contacts.vcf")).unwrap();
    assert_eq!(vcf.matches("BEGIN:VCARD").count(), 60, "R-GM-120");
    for name in [
        "Ada Brennan",
        "Zoë Ñúñez-Gómez",
        "Анна Петрова",
        "山田 花子",
        "ليلى حداد",
        "Moonbeam",
        "Maximiliana Theodora von Achternbusch-Pfeilschifter",
    ] {
        assert!(vcf.contains(name), "R-GM-120: {name}");
    }
    let calendars: Vec<_> = std::fs::read_dir(dir.path().join(SCRATCH_D32).join("calendars"))
        .unwrap()
        .collect();
    assert_eq!(calendars.len(), 1, "one of the 2 calendars");
    let first = &state.calendars[0];
    assert_eq!(
        state.calendar.saved, first.count,
        "R-GM-120: only the ticked calendar's events"
    );
    let ics = std::fs::read_to_string(calendars[0].as_ref().unwrap().path()).unwrap();
    assert!(
        ics.contains("TZID:Australia/Sydney") && ics.contains("VALUE=DATE"),
        "R-GM-120"
    );

    let (_dir, core) = build_state("gmail-move-skipped-both");
    let state = uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
    assert!(state.check[1].skipped && state.check[2].skipped);
}

#[test]
fn the_file_states_save_one_mbox_and_compare_typed_counts() {
    // GM-07.8
    let (dir, core) = build_state("gmail-move-file-saved");
    let ctx = core.context(UPLINK).unwrap();
    let state = uplink::move_state(&ctx, &[]).unwrap();
    assert!(
        state.copy.is_none(),
        "R-GM-122: no provider stand-in for Proton"
    );
    assert_eq!(state.mail.state, ItemState::Saved);
    let n = selected(Profile::Small, DEFAULT_SEED, &UNTICKED).0;
    assert_eq!(state.mail.saved, n, "R-GM-118");
    let file = std::fs::read(states::saved_file(dir.path())).unwrap();
    let text = String::from_utf8_lossy(&file);
    let separators = text.lines().filter(|l| l.starts_with("From ")).count() as u64;
    assert_eq!(
        separators, n,
        "R-GM-60: the file parses to the selected count"
    );

    let (_dir, core) = build_state("gmail-move-file-imported");
    let ctx = core.context(UPLINK).unwrap();
    assert_eq!(
        uplink::move_state(&ctx, &[]).unwrap().mail.state,
        ItemState::Imported
    );
    for (typed, result) in [
        (n, CheckResult::Same),
        (n - 3, CheckResult::Differs),
        (n + 3, CheckResult::Differs),
    ] {
        uplink::move_set_count(&ctx, MoveItem::Mail, Some(typed)).unwrap();
        assert_eq!(
            uplink::move_state(&ctx, &[]).unwrap().check[0].result,
            result,
            "{typed}"
        );
    }
    uplink::move_accept(&ctx, MoveItem::Mail).unwrap();
    assert!(uplink::move_state(&ctx, &[]).unwrap().check[0].accepted);
}

#[test]
fn empty_and_ines_hold_what_they_say() {
    // R-GM-118
    let (_dir, core) = build_state("gmail-move-empty");
    let state = uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
    assert!(state.folders.is_empty(), "nothing to copy");
    assert_eq!((state.contacts, state.calendars.len()), (0, 0));

    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    (crate::testkit::find("gmail-move-ines").unwrap().build)(&core).unwrap();
    let state = uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
    assert_eq!((state.contacts, state.calendars.len()), (0, 0));
    let server = provider_stand_in(crate::provider::states::INES).unwrap();
    sign_in(&core, server.imap_port, crate::provider::states::INES).unwrap();
    copy(&core, &folders(&core).unwrap().1).unwrap();
    assert_eq!(server.folder("INBOX").len(), 7, "R-GM-118: all 7 kept");
}

/// `mailcopy-retry`, after refuse-one, and `append-size`'s turned-away
/// count (R-GM-152).
#[test]
fn a_refused_message_is_turned_away_and_tried_again_on_retry() {
    // GM-07.9, GM-07.10
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    states::choosing(&core).unwrap();
    let (_, refused) = struck(Profile::Small, DEFAULT_SEED);
    let fault = Fault::RefuseOne {
        message_id: refused.clone(),
    };
    let server =
        MailboxStandIn::start(Config::new(MARA, PASSWORD, Imap::Writable(Some(fault)))).unwrap();
    sign_in(&core, server.imap_port, MARA).unwrap();
    copy(&core, &folders(&core).unwrap().1).unwrap();
    let inbox = &copy_folders(&core)["Inbox"];
    assert_eq!(inbox.turned_away, 1, "R-GM-152");
    assert_eq!(inbox.state, FolderState::Copied, "the rest of Inbox copied");
    let before = server.log().len();
    copy(&core, &folders(&core).unwrap().1).unwrap();
    let retried: Vec<_> = server.log()[before..]
        .iter()
        .filter(|l| l.command == "APPEND")
        .map(|l| l.detail.clone())
        .collect();
    assert!(
        retried.iter().any(|d| d.contains(&refused)),
        "the turned-away message is tried again: {retried:?}"
    );
    assert!(
        retried.iter().all(|d| d.contains(&refused)),
        "R-GM-153: nothing kept is sent again: {retried:?}"
    );
}

/// The `move-folders` and message cases
/// and `formats.md` that the copy shows (R-GM-121, R-GM-153): each row's
/// messages, added to DS-GM-27 `tiny` and copied, are kept once in each ticked
/// folder with their Date unchanged. The copy needs an IMAP stand-in, so
/// the rows run here, not in the plugin. Two messages sharing a Message-ID
/// are both kept (GM-07).
#[test]
fn each_move_message_class_is_copied_as_its_expect() {
    // GM-07.9
    type Row = (
        &'static str,
        &'static [(
            Option<&'static str>,
            &'static str,
            &'static [&'static str],
            &'static [&'static str],
        )],
        &'static [(&'static str, usize)],
    );
    const ROWS: &[Row] = &[
        (
            "move-folders / Several folder labels, all ticked",
            &[(Some("folders-1"), "All Mail,Inbox,Travel", &[], &[])],
            &[("INBOX", 1), ("Travel", 1)],
        ),
        (
            "message / Message-ID missing or shared",
            &[
                (None, "All Mail,Inbox", &[], &[]),
                (
                    Some("shared"),
                    "All Mail,Inbox",
                    &[],
                    &["The first of two."],
                ),
                (
                    Some("shared"),
                    "All Mail,Inbox",
                    &[],
                    &["The second of two."],
                ),
            ],
            &[("INBOX", 3)],
        ),
        (
            "message / Wrong or mixed charsets",
            &[
                (
                    Some("cs-1"),
                    "All Mail,Inbox",
                    &[
                        "Content-Type: text/plain; charset=ISO-8859-1",
                        "Content-Transfer-Encoding: quoted-printable",
                    ],
                    &["Gr=FC=DFe aus K=F6ln"],
                ),
                (
                    Some("cs-2"),
                    "All Mail,Inbox",
                    &[
                        "Content-Type: text/plain; charset=windows-1252",
                        "Content-Transfer-Encoding: 8bit",
                    ],
                    &["Caf\u{e9} au lait"],
                ),
                (
                    Some("cs-3"),
                    "All Mail,Inbox",
                    &[
                        "Content-Type: text/plain; charset=KOI8-R",
                        "Content-Transfer-Encoding: 8bit",
                    ],
                    &["Privet"],
                ),
                (
                    Some("cs-4"),
                    "All Mail,Inbox",
                    &[
                        "Content-Type: text/plain; charset=UTF-8",
                        "Content-Transfer-Encoding: quoted-printable",
                    ],
                    &["Mislabeled: Gr\u{fc}\u{df}e"],
                ),
            ],
            &[("INBOX", 4)],
        ),
        (
            "message / Earliest real date, Date after today, and Zones and the local-year edge",
            &[
                (
                    Some("date-1"),
                    "All Mail,Inbox",
                    &["Date: Thu, 01 Jan 1970 00:00:00 +0000"],
                    &[],
                ),
                (
                    Some("date-2"),
                    "All Mail,Inbox",
                    &["Date: Wed, 01 Jan 2031 12:00:00 +1100"],
                    &[],
                ),
                (
                    Some("date-3"),
                    "All Mail,Inbox",
                    &["Date: Sat, 31 Oct 2026 12:00:00 -0000"],
                    &[],
                ),
                (
                    Some("date-4"),
                    "All Mail,Inbox",
                    &["Date: Sun, 04 Oct 2026 02:30:00 +1000"],
                    &[],
                ),
            ],
            &[("INBOX", 4)],
        ),
    ];
    for (class, rows, want) in ROWS {
        let added: Vec<String> = rows
            .iter()
            .enumerate()
            .map(|(n, (id, labels, headers, body))| {
                let id = id.map(|id| format!("DLPH-D32-FIX-{id}@fixture-mail.test"));
                let headers: Vec<String> = headers.iter().map(|h| (*h).to_owned()).collect();
                fixtures::message("class", n as u32 + 1, id.as_deref(), labels, &headers, body)
            })
            .collect();
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        crate::prepared::read_zip(&core, "class.zip", &fixtures::tiny_with(&added)).unwrap();
        crate::prepared::set_up(&core, "fastmail", MARA).unwrap();
        let server = provider_stand_in(MARA).unwrap();
        sign_in(&core, server.imap_port, MARA).unwrap();
        copy(&core, &folders(&core).unwrap().1).unwrap();
        for (folder, count) in *want {
            let kept: Vec<Vec<u8>> = server
                .folder(folder)
                .into_iter()
                .filter(|m| mailbox::body_marker(m).is_some_and(|k| k.contains("FIX")))
                .collect();
            assert_eq!(kept.len(), *count, "{class}: {folder}");
            for (raw, text) in kept.iter().zip(&added) {
                if let Some(date) = text.lines().find(|l| l.starts_with("Date:")) {
                    assert!(
                        String::from_utf8_lossy(raw).contains(date),
                        "{class}: {date}"
                    );
                }
            }
        }
    }
}

/// `move-provider` Writable and Not writable: the shipped write flag routes
/// each provider, and Zoho copies over IMAP with no file saved.
#[test]
fn the_shipped_write_flag_sends_each_provider_to_its_path() {
    let (_dir, core) = build_state("gmail-setup-address-set");
    let ctx = core.context(UPLINK).unwrap();
    for (provider, copies) in [
        ("fastmail", true),
        ("zoho", true),
        ("mailfence", true),
        ("proton", false),
        ("tuta", false),
    ] {
        uplink::pick_provider(&ctx, provider).unwrap();
        let state = uplink::move_state(&ctx, &[]).unwrap();
        assert_eq!(state.copy.is_some(), copies, "{provider}");
    }
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    read_d32(&core, Profile::Small).unwrap();
    let ctx = core.context(UPLINK).unwrap();
    uplink::pick_provider(&ctx, "zoho").unwrap();
    let server = provider_stand_in(MARA).unwrap();
    sign_in(&core, server.imap_port, MARA).unwrap();
    copy(&core, &folders(&core).unwrap().1).unwrap();
    assert!(
        !server.folder("INBOX").is_empty(),
        "move-provider Writable: Zoho copied over IMAP"
    );
    assert!(!dir.path().join(SCRATCH_D32).exists(), "no file saved");
}

/// The save's classes: `move-provider` Not writable (Tuta), `takeout-parts`
/// All parts present (DS-GM-27 small in 3 parts standing in for `large`),
/// `mbox` `From ` at a body line start, and `save-path` Read-only folder.
#[test]
fn the_saved_file_holds_every_selected_message_from_every_part() {
    // GM-07.8
    let (_dir, core) = build_state("gmail-setup-file-address-set");
    let ctx = core.context(UPLINK).unwrap();
    uplink::pick_provider(&ctx, "tuta").unwrap();
    let target = save(&core, MoveItem::Mail, SCRATCH_FILE).unwrap();
    let n = selected(Profile::Small, DEFAULT_SEED, &UNTICKED).0;
    assert_eq!(
        uplink::move_state(&ctx, &[]).unwrap().mail.saved,
        n,
        "move-provider Not writable: Tuta saves one file"
    );
    assert!(target.exists());

    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::scenarios::gmail_prepare_started(&core).unwrap();
    let parts = assess::write_parts(
        &assess::build_split(assess::Profile::Small, DEFAULT_SEED, 3),
        assess::Form::Zip,
        &dir.path().join("split"),
    )
    .unwrap();
    assess::files::choose(&core, &parts).unwrap();
    let ctx = core.context(UPLINK).unwrap();
    uplink::read_takeout(&ctx, &mut || false).unwrap();
    crate::prepared::set_up(&core, "proton", MARA).unwrap();
    let target = save(&core, MoveItem::Mail, SCRATCH_FILE).unwrap();
    let text = std::fs::read_to_string(target).unwrap();
    assert_eq!(
        text.lines().filter(|l| l.starts_with("From ")).count() as u64,
        n,
        "takeout-parts All parts present: once each"
    );

    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let quoted: Vec<String> = (1..=3)
        .map(|n| {
            let id = format!("DLPH-D32-FIX-from-{n}@fixture-mail.test");
            fixtures::message(
                "from-lines",
                n,
                Some(&id),
                "All Mail,Inbox",
                &[],
                &[
                    "From the start of a line",
                    ">From an escaped one",
                    ">>From twice",
                ],
            )
        })
        .collect();
    crate::prepared::read_zip(&core, "from-lines.zip", &fixtures::tiny_with(&quoted)).unwrap();
    crate::prepared::set_up(&core, "proton", MARA).unwrap();
    let ctx = core.context(UPLINK).unwrap();
    let target = save(&core, MoveItem::Mail, SCRATCH_FILE).unwrap();
    let saved = uplink::move_state(&ctx, &[]).unwrap().mail.saved;
    let text = std::fs::read_to_string(target).unwrap();
    assert_eq!(
        text.lines().filter(|l| l.starts_with("From ")).count() as u64,
        saved,
        "mbox From at a body line start: escaped (R-GM-45)"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let locked = dir.path().join("locked");
        std::fs::create_dir_all(&locked).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
        let item = MoveItem::Mail;
        core.note_save_target(UPLINK, item.target(), &locked.join("mail.mbox"), false)
            .unwrap();
        uplink::move_begin_save(&ctx, item).unwrap();
        let _ = uplink::run_move_job(&ctx, item.job(), &mut || false);
        let state = uplink::move_state(&ctx, &[]).unwrap();
        assert_ne!(
            state.mail.state,
            ItemState::Saved,
            "save-path Read-only folder: not marked saved"
        );
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// DS-GM-32 `oversize`, made here and never stored (R-GM-154): about 130 MiB of
/// mail, so it is left out of a normal run:
/// `cargo test -p freeorbit-testdata oversize -- --ignored`
#[test]
#[ignore = "two 64 MiB messages"]
fn the_oversize_messages_are_copied_or_turned_away_at_64_mib() {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let big = fixtures::oversize_messages();
    crate::prepared::read_zip(&core, "oversize.zip", &fixtures::tiny_with(&big)).unwrap();
    crate::prepared::set_up(&core, "fastmail", MARA).unwrap();
    let server = provider_stand_in(MARA).unwrap();
    sign_in(&core, server.imap_port, MARA).unwrap();
    copy(&core, &folders(&core).unwrap().1).unwrap();
    let appends: Vec<_> = server
        .log()
        .into_iter()
        .filter(|l| l.command == "APPEND" && l.detail.contains("64mib"))
        .collect();
    assert_eq!(
        appends.len(),
        1,
        "append-size Past the limit: no APPEND logged for it"
    );
    assert!(
        appends[0]
            .detail
            .contains(&format!("bytes={}", fixtures::MIB_64)),
        "append-size At the limit: {}",
        appends[0].detail
    );
    assert_eq!(copy_folders(&core)["Inbox"].turned_away, 1);
}

/// DS-GM-32, Tomás over DS-GM-28's stand-in.
#[test]
fn imap_copied_matches_d28s_folders() {
    // GM-10.1, GM-26.4
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let gmail_side = states::tomas_read(&core).unwrap();
    let server = provider_stand_in(crate::new_provider::TOMAS).unwrap();
    sign_in(&core, server.imap_port, crate::new_provider::TOMAS).unwrap();
    copy(&core, &folders(&core).unwrap().1).unwrap();
    let inbox = assess::imap::folder_counts(assess::Profile::Small, DEFAULT_SEED)
        .into_iter()
        .find(|(f, _)| *f == "INBOX")
        .unwrap()
        .1;
    assert_eq!(server.folder("INBOX").len() as u64, inbox);
    let state = uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
    assert!(state.mail_from_gmail);
    assert!(
        gmail_side.log().iter().all(|l| !l.refused),
        "R-GM-33: the Gmail stand-in logs no write"
    );
}

#[test]
fn copy_frozen_holds_at_62_percent_and_resumes_to_each_message_once() {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let server = super::frozen::copy_frozen(&core).unwrap();
    // The rows as the paused copy shows them.
    for (name, folder) in copy_folders(&core) {
        let want = match name.as_str() {
            "Inbox" => FolderState::Copied,
            "Spam" | "Trash" => FolderState::LeftOut,
            _ => FolderState::Copying,
        };
        assert_eq!(folder.state, want, "{name}");
    }
    assert_eq!(super::frozen::frozen_share(&core).unwrap(), HOLD_PERCENT);
    let held = server.log();
    assert_eq!(
        held.iter()
            .filter(|l| l.detail.ends_with("-> held"))
            .count(),
        1,
        "one APPEND held, no sleep"
    );
    let kept: usize = server.folder_counts().values().sum();
    assert!(kept >= hold_at(DEFAULT_SEED), "held at the share");
    let jobs = core.jobs().unwrap();
    let job = jobs
        .iter()
        .find(|j| j.kind == uplink::COPY_JOB_KIND)
        .unwrap();
    assert_eq!(job.state, freeorbit_plugin_api::JobState::Paused);
    let state = uplink::move_state(&core.context(UPLINK).unwrap(), &jobs).unwrap();
    assert_eq!(format!("{:?}", state.copy.unwrap().phase), "Paused");
    assert_eq!(
        state.contacts_item.state,
        ItemState::Saved,
        "contacts written"
    );
    // Resumed, it ends with nothing doubled (R-GM-121, R-GM-153).
    uplink::run_copy_job(&core.context(UPLINK).unwrap(), &mut || false).unwrap();
    assert!(copy_folders(&core)
        .values()
        .filter(|f| f.included)
        .all(|f| f.state == FolderState::Copied));
    assert_kept_once(&server, Profile::Small, &UNTICKED);
}

#[test]
fn the_file_contacts_and_counts_states_save_the_vcf_and_type_the_counts() {
    let (dir, core) = build_state("gmail-move-file-contacts-saved");
    let state = uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
    assert!(state.copy.is_none(), "R-GM-122: no stand-in");
    assert_eq!(state.contacts_item.state, ItemState::Saved);
    assert_eq!(state.contacts_item.saved, 60, "R-GM-118");
    let vcf = std::fs::read_to_string(states::saved_contacts(dir.path())).unwrap();
    assert_eq!(vcf.matches("BEGIN:VCARD").count(), 60, "R-GM-120");
    assert_eq!(core.journey_place().unwrap().unwrap().item, "contacts");

    let (_dir, core) = build_state("gmail-move-file-counts-typed");
    let state = uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
    let n = selected(Profile::Small, DEFAULT_SEED, &UNTICKED).0;
    let row = |item| state.check.iter().find(|r| r.item == item).unwrap();
    assert_eq!(row(MoveItem::Mail).typed, Some(n - TYPED_FEWER));
    assert_eq!(row(MoveItem::Mail).result, CheckResult::Differs);
    assert!(!row(MoveItem::Mail).accepted, "the check stays open");
    assert_eq!(row(MoveItem::Contacts).typed, Some(60));
    assert_eq!(row(MoveItem::Contacts).result, CheckResult::Same);
    assert!(row(MoveItem::Calendar).skipped, "R-GM-118");
    assert_eq!(core.journey_place().unwrap().unwrap().item, "check");
}

#[test]
fn imap_ready_lists_d28s_folders_with_nothing_copied() {
    // GM-26.4
    let (_dir, core) = build_state("gmail-move-imap-ready");
    let state = uplink::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
    assert!(state.mail_from_gmail);
    let counts: BTreeMap<String, u64> = state
        .folders
        .iter()
        .map(|f| (f.name.clone(), f.count))
        .collect();
    // Move lists Gmail's labels under the names the app shows: All Mail is
    // not a label, and an empty folder is not listed.
    let want: BTreeMap<String, u64> =
        assess::imap::folder_counts(assess::Profile::Small, DEFAULT_SEED)
            .into_iter()
            .filter(|(folder, n)| *folder != "[Gmail]/All Mail" && *n > 0)
            .map(|(folder, n)| {
                let name = match folder {
                    "INBOX" => "Inbox",
                    other => other.trim_start_matches("[Gmail]/"),
                };
                (name.to_owned(), n)
            })
            .collect();
    assert_eq!(counts, want);
    assert!(state
        .copy
        .is_none_or(|c| c.folders.iter().all(|f| f.copied == 0)));
    assert_eq!(core.journey_place().unwrap().unwrap().item, "contacts");
}
