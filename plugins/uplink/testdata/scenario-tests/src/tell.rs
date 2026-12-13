//! Telling contacts (GM-19, GM-20) on DS-GM-36 `typical`: the list from the archive, picks, the
//! message, the Proton path, and sending over SMTP into the provider stand-in.

use freeorbit_core::Core;
use freeorbit_plugin_api::JobRun;
use freeorbit_uplink::{self as uplink, TellOutcome};

use freeorbit_testdata_base::greenmail::DropProxy;
use freeorbit_testdata_uplink::new_provider::PASSWORD;
use freeorbit_testdata_uplink::prepared::provider_stand_in;

const UPLINK: &str = freeorbit_uplink::ID;

/// DS-GM-36 `typical`'s cards read, `provider` set up at `address`.
fn ready(provider: &str, address: &str) -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = freeorbit_testdata_uplink::testkit::open(dir.path()).unwrap();
    let files = freeorbit_testdata_uplink::notify::files(
        freeorbit_testdata_uplink::notify::Profile::Typical,
        freeorbit_testdata_base::DEFAULT_SEED,
    );
    freeorbit_testdata_uplink::prepared::read_zip(&core, "Takeout.zip", &files).unwrap();
    freeorbit_testdata_uplink::prepared::set_up(&core, provider, address).unwrap();
    (dir, core)
}

/// Mara's new address (DS-GM-30).
const NEW: &str = freeorbit_testdata_uplink::new_provider::MARA;

fn tell(core: &Core) -> uplink::Tell {
    let ctx = core.context(UPLINK).unwrap();
    let tell = uplink::tell_state(&ctx, &[]).unwrap();
    // PERF-024, MOD-227: the summary other pages read counts the same as the
    // whole list, wherever a test looks.
    let summary = uplink::tell_summary(&ctx, &[]).unwrap();
    let picked: Vec<_> = tell.people.iter().filter(|p| p.picked).collect();
    let is = |p: &&uplink::TellPerson, o: uplink::TellOutcome| p.outcome == Some(o);
    assert_eq!(summary.nobody, tell.nobody);
    assert_eq!(summary.picked, picked.len() as u64);
    assert_eq!(summary.pending, tell.pending);
    assert_eq!(
        summary.by_hand,
        picked.iter().any(|p| is(p, uplink::TellOutcome::Told))
            && !picked.iter().any(|p| is(p, uplink::TellOutcome::Sent))
    );
    assert_eq!(summary.old_address, tell.old_address);
    tell
}

fn first_emails(core: &Core, n: usize) -> Vec<String> {
    tell(core)
        .people
        .into_iter()
        .filter_map(|p| p.email)
        .take(n)
        .collect()
}

#[test]
fn the_list_comes_from_the_archive_and_the_template_names_both_addresses() {
    // GM-30.1, GM-20.1
    let (_dir, core) = ready("proton", NEW);
    let tell = tell(&core);
    assert_eq!(
        tell.people.len(),
        408,
        "DS-GM-36 typical, as the app lists its cards, with Mara's own card left out (GM-19.5)"
    );
    let without = tell.people.iter().filter(|p| p.email.is_none()).count();
    assert_eq!(without, 2, "C6 and C8 have no email");
    assert_eq!(
        tell.old_address.as_deref(),
        Some("mara.lindqvist@gmail.test")
    );
    assert!(tell
        .body
        .contains(&format!("from mara.lindqvist@gmail.test to {NEW}")));
    assert!(!tell.can_send && !tell.needs_sign_in);
}

#[test]
fn picks_and_the_edited_message_are_kept() {
    // GM-30.1, GM-20.1
    let (_dir, core) = ready("proton", NEW);
    let ctx = core.context(UPLINK).unwrap();
    uplink::tell_pick_all(&ctx, true).unwrap();
    let with_email = tell(&core)
        .people
        .iter()
        .filter(|p| p.email.is_some())
        .count();
    assert_eq!(
        tell(&core).people.iter().filter(|p| p.picked).count(),
        with_email
    );
    uplink::tell_pick_all(&ctx, false).unwrap();
    let three = first_emails(&core, 3);
    uplink::tell_pick(&ctx, &three, true).unwrap();
    assert_eq!(tell(&core).people.iter().filter(|p| p.picked).count(), 3);
    uplink::tell_set_message(&ctx, "Nouvelle adresse 👋", "مرحبا\nline two").unwrap();
    let kept = tell(&core);
    assert_eq!(kept.subject, "Nouvelle adresse 👋");
    assert_eq!(kept.body, "مرحبا\nline two");
    uplink::tell_finish_without(&ctx).unwrap();
    let nobody = tell(&core);
    assert!(nobody.nobody);
    assert!(nobody.people.iter().all(|p| !p.picked));
}

#[test]
fn at_proton_the_user_sends_it_and_only_the_addresses_are_recorded() {
    let (_dir, core) = ready("proton", NEW);
    let ctx = core.context(UPLINK).unwrap();
    let four = first_emails(&core, 4);
    uplink::tell_pick(&ctx, &four, true).unwrap();
    assert_eq!(uplink::tell_to_send(&tell(&core)).len(), 4);
    assert_eq!(uplink::tell_mark_told(&ctx).unwrap(), 4);
    let after = tell(&core);
    let told = after
        .people
        .iter()
        .filter(|p| p.outcome == Some(TellOutcome::Told))
        .count();
    assert_eq!(told, 4);
    assert!(uplink::tell_to_send(&after).is_empty());
}

#[test]
fn smtp_sends_one_each_and_a_retry_sends_only_the_failed() {
    let server = provider_stand_in(NEW).unwrap();
    let (_dir, core) = ready("fastmail", NEW);
    let ctx = core.context(UPLINK).unwrap();
    core.approve_host(UPLINK, uplink::COPY_HOST_ID, "127.0.0.1", server.imap_port)
        .unwrap();
    uplink::copy_connect(&ctx, NEW, PASSWORD).unwrap();
    assert!(tell(&core).can_send);
    let eight = first_emails(&core, 8);
    uplink::tell_pick(&ctx, &eight, true).unwrap();

    // Each message is its own connection. The proxy drops it partway, so the
    // first send fails, the rest are not tried, and none is sent twice.
    let proxy = DropProxy::start(server.smtp_port, 400).unwrap();
    core.approve_host(UPLINK, uplink::TELL_HOST_ID, "127.0.0.1", proxy.port)
        .unwrap();
    assert_eq!(
        uplink::run_tell_job(&ctx, &mut || false).unwrap(),
        JobRun::Finished
    );
    let first = tell(&core);
    let sent = first
        .people
        .iter()
        .filter(|p| p.outcome == Some(TellOutcome::Sent))
        .count();
    let failed: Vec<_> = first
        .people
        .iter()
        .filter(|p| p.outcome == Some(TellOutcome::Failed))
        .collect();
    assert!(!failed.is_empty(), "the drop should fail someone");
    assert_eq!(sent + failed.len(), 8);
    assert!(failed.iter().all(|p| !p.message.is_empty()));

    proxy.stop_dropping();
    assert_eq!(uplink::tell_to_send(&first).len(), failed.len());
    assert_eq!(
        uplink::run_tell_job(&ctx, &mut || false).unwrap(),
        JobRun::Finished
    );
    let second = tell(&core);
    let sent_now = second
        .people
        .iter()
        .filter(|p| p.outcome == Some(TellOutcome::Sent))
        .count();
    assert_eq!(sent_now, 8);
    assert!(uplink::tell_to_send(&second).is_empty());
}

#[test]
fn a_blank_or_blanks_only_subject_or_message_is_refused_with_the_reason() {
    // GM-20.8, GM-20.9
    let (_dir, core) = ready("fastmail", NEW);
    let ctx = core.context(UPLINK).unwrap();
    let two = first_emails(&core, 2);
    uplink::tell_pick(&ctx, &two, true).unwrap();
    for (subject, body, why) in [
        ("", "Hi", "Write a subject before sending."),
        ("New address", " \n\t ", "Write a message before sending."),
        ("  ", "", "Write a subject and a message before sending."),
    ] {
        uplink::tell_set_message(&ctx, subject, body).unwrap();
        assert_eq!(
            uplink::tell_message_refused(subject, body).as_deref(),
            Some(why)
        );
        let err = uplink::run_tell_job(&ctx, &mut || false).unwrap_err();
        assert!(err.to_string().contains(why), "{err}");
        assert!(tell(&core).people.iter().all(|p| p.outcome.is_none()));
    }
    uplink::tell_set_message(&ctx, "New address", "Hi").unwrap();
    assert_eq!(uplink::tell_message_refused("New address", "Hi"), None);
}
