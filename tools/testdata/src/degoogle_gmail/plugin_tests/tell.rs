//! Telling contacts (GM-19, GM-20): the list from the archive, picks, the
//! message, the Proton path, and sending over SMTP into GreenMail.

use dealphabet_core::Core;
use dealphabet_degoogle_gmail::{self as gmail, TellOutcome};
use dealphabet_plugin_api::JobRun;

use crate::greenmail::{self, DropProxy, PASSWORD};

const GMAIL: &str = "degoogle-gmail";

fn ready(provider: &str, address: &str) -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::scenarios::fresh(&core).unwrap();
    core.install(GMAIL, &[]).unwrap();
    let ctx = core.context(GMAIL).unwrap();
    gmail::start_journey(&ctx).unwrap();
    let path = core.data_dir().join("Takeout.zip");
    let built = crate::degoogle_gmail::takeout::build(
        crate::degoogle_gmail::takeout::Profile::Small,
        crate::DEFAULT_SEED,
    );
    crate::degoogle_gmail::takeout::write_zip(&built, &path).unwrap();
    core.note_file(GMAIL, gmail::FILE_KEY, &path).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();
    gmail::pick_provider(&ctx, provider).unwrap();
    gmail::use_address(&ctx, address).unwrap();
    (dir, core)
}

fn tell(core: &Core) -> gmail::Tell {
    gmail::tell_state(&core.context(GMAIL).unwrap(), &[]).unwrap()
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
    let (_dir, core) = ready("proton", "you@proton.example.net");
    let tell = tell(&core);
    assert_eq!(tell.people.len(), 60);
    let without = tell.people.iter().filter(|p| p.email.is_none()).count();
    assert_eq!(without, 12);
    assert_eq!(
        tell.old_address.as_deref(),
        Some("mara.lindqvist@gmail.test")
    );
    assert!(tell
        .body
        .contains("from mara.lindqvist@gmail.test to you@proton.example.net"));
    assert!(!tell.can_send && !tell.needs_sign_in);
}

#[test]
fn picks_and_the_edited_message_are_kept() {
    let (_dir, core) = ready("proton", "you@proton.example.net");
    let ctx = core.context(GMAIL).unwrap();
    gmail::tell_pick_all(&ctx, true).unwrap();
    assert_eq!(tell(&core).people.iter().filter(|p| p.picked).count(), 48);
    gmail::tell_pick_all(&ctx, false).unwrap();
    let three = first_emails(&core, 3);
    gmail::tell_pick(&ctx, &three, true).unwrap();
    assert_eq!(tell(&core).people.iter().filter(|p| p.picked).count(), 3);
    gmail::tell_set_message(&ctx, "Nouvelle adresse 👋", "مرحبا\nline two").unwrap();
    let kept = tell(&core);
    assert_eq!(kept.subject, "Nouvelle adresse 👋");
    assert_eq!(kept.body, "مرحبا\nline two");
    gmail::tell_finish_without(&ctx).unwrap();
    let nobody = tell(&core);
    assert!(nobody.nobody);
    assert!(nobody.people.iter().all(|p| !p.picked));
}

#[test]
fn at_proton_the_user_sends_it_and_only_the_addresses_are_recorded() {
    let (_dir, core) = ready("proton", "you@proton.example.net");
    let ctx = core.context(GMAIL).unwrap();
    let four = first_emails(&core, 4);
    gmail::tell_pick(&ctx, &four, true).unwrap();
    assert_eq!(gmail::tell_to_send(&tell(&core)).len(), 4);
    assert_eq!(gmail::tell_mark_told(&ctx).unwrap(), 4);
    let after = tell(&core);
    let told = after
        .people
        .iter()
        .filter(|p| p.outcome == Some(TellOutcome::Told))
        .count();
    assert_eq!(told, 4);
    assert!(gmail::tell_to_send(&after).is_empty());
}

#[test]
fn smtp_sends_one_each_and_a_retry_sends_only_the_failed() {
    let Some(server) = greenmail::shared() else {
        eprintln!("skipped: Podman is not installed, so there is no GreenMail");
        return;
    };
    let user = greenmail::next_user();
    let (_dir, core) = ready("fastmail", &user);
    let ctx = core.context(GMAIL).unwrap();
    core.approve_host(GMAIL, gmail::COPY_HOST_ID, "127.0.0.1", server.port)
        .unwrap();
    gmail::copy_connect(&ctx, &user, PASSWORD, &[]).unwrap();
    assert!(tell(&core).can_send);
    let eight = first_emails(&core, 8);
    gmail::tell_pick(&ctx, &eight, true).unwrap();

    // Each message is its own connection. The proxy drops it partway, so the
    // first send fails, the rest are not tried, and none is sent twice.
    let proxy = DropProxy::start(server.smtp_port, 400).unwrap();
    core.approve_host(GMAIL, gmail::TELL_HOST_ID, "127.0.0.1", proxy.port)
        .unwrap();
    assert_eq!(
        gmail::run_tell_job(&ctx, &mut || false).unwrap(),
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
    assert_eq!(gmail::tell_to_send(&first).len(), failed.len());
    assert_eq!(
        gmail::run_tell_job(&ctx, &mut || false).unwrap(),
        JobRun::Finished
    );
    let second = tell(&core);
    let sent_now = second
        .people
        .iter()
        .filter(|p| p.outcome == Some(TellOutcome::Sent))
        .count();
    assert_eq!(sent_now, 8);
    assert!(gmail::tell_to_send(&second).is_empty());
}
