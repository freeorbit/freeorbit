use freeorbit_uplink as gmail;

use super::*;
use crate::scenarios::build;
use crate::uplink::new_provider::{MARA, TOMAS};

const UPLINK: &str = freeorbit_uplink::ID;

#[test]
fn the_fixture_lists_hold_p1_to_p4_then_p5_with_every_fact() {
    let (v1, v2) = (list(1), list(2));
    let ids = |c: &ProviderCatalog| c.providers.iter().map(|p| p.id.clone()).collect::<Vec<_>>();
    assert_eq!(
        ids(&v1),
        ["lanternmail", "quillbox", "nandu-mail", "harbor-post"]
    );
    assert_eq!(
        ids(&v2)[..4],
        ids(&v1)[..],
        "R-113: the order is the list's"
    );
    assert_eq!(ids(&v2)[4], "sparrowpost", "R-110: v2 adds one provider");
    for (n, p) in v2.providers.iter().enumerate() {
        for fact in [&p.privacy, &p.price, &p.domain, &p.encryption, &p.storage] {
            assert!(!fact.is_empty(), "{}", p.id);
        }
        assert!(p.privacy.contains(&format!("DLPH-D30-P{}", n + 1)), "R-107");
        assert!(
            !p.price.chars().any(|c| c.is_ascii_digit()),
            "R-111: no amount"
        );
        assert!(p.signup.contains(".invalid/"), "R-35");
    }
    assert_eq!(v1.providers[2].privacy.chars().count(), 400);
    let writes: Vec<bool> = v2
        .providers
        .iter()
        .map(|p| p.mail_copy == MailCopy::Imap)
        .collect();
    assert_eq!(writes, [true, false, true, false, true]);
    assert_eq!(v1.snapshot, SNAPSHOT, "R-112: the list's own date");
}

#[test]
fn the_shipped_list_has_every_provider_the_states_need() {
    assert_eq!(
        shipped_list_gaps(),
        Vec::<String>::new(),
        "R-109, R-155, D-GM-096"
    );
    let shipped = shipped();
    for p in &shipped.providers {
        assert!(!format!("{p:?}").contains("DLPH-"), "R-42");
    }
}

#[test]
fn a_pick_on_v1_stays_when_v2_arrives() {
    let (_dir, core) = build("gmail-provider-list-open");
    let ctx = core.context(UPLINK).unwrap();
    gmail::pick_provider_with(&ctx, "nandu-mail", &list(1)).unwrap();
    let choice = gmail::provider_choice_with(&ctx, &list(2)).unwrap();
    assert_eq!(choice.providers.len(), 5);
    assert_eq!(choice.picked_id.as_deref(), Some("nandu-mail"), "R-110");
    let rows: Vec<_> = choice.providers.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(rows.last(), Some(&"sparrowpost"));
}

fn setup(core: &freeorbit_core::Core) -> Option<gmail::Setup> {
    gmail::setup(&core.context(UPLINK).unwrap()).unwrap()
}

#[test]
fn the_provider_and_setup_states_hold_what_they_say() {
    let (_dir, core) = build("gmail-provider-list-open");
    let choice = gmail::provider_choice(&core.context(UPLINK).unwrap()).unwrap();
    assert_eq!(choice.picked_id, None, "nothing picked");
    assert!(choice.providers.iter().any(|p| p.id == "fastmail"));
    let place = core.journey_place().unwrap().unwrap();
    assert_eq!(
        (place.part.as_str(), place.item.as_str()),
        ("prepare", "provider")
    );
    assert!(gmail::takeout_summary(&core.context(UPLINK).unwrap())
        .unwrap()
        .is_some());

    for (state, provider, address) in [
        ("gmail-provider-writable-picked", "fastmail", None),
        ("gmail-setup-signup-paused", "fastmail", None),
        ("gmail-provider-file-picked", "proton", None),
        ("gmail-setup-address-set", "fastmail", Some(MARA)),
        ("gmail-setup-file-address-set", "proton", Some(MARA)),
        ("gmail-setup-ines-set", "fastmail", Some(states::INES)),
    ] {
        let (_dir, core) = build(state);
        let held = setup(&core).unwrap();
        assert_eq!(held.provider_id, provider, "{state}");
        assert_eq!(
            held.address.map(|a| a.address).as_deref(),
            address,
            "{state}"
        );
        let shown = gmail::move_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
        assert_eq!(shown.address.as_deref(), address, "{state}: Move shows it");
    }
    let (_dir, core) = build("gmail-setup-ines-set");
    let summary = gmail::takeout_summary(&core.context(UPLINK).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(summary.messages, 7, "Ines's D27");
}

/// Tomás needs D28's GreenMail: `cargo test -p freeorbit-testdata own_domain -- --ignored`
#[test]
#[ignore = "GreenMail for D28"]
fn the_own_domain_state_keeps_tomas_address() {
    if !crate::greenmail::podman_available() {
        eprintln!("skipped: Podman is not installed, so there is no GreenMail");
        return;
    }
    let (_dir, core) = build("gmail-setup-own-domain-set");
    let held = setup(&core).unwrap();
    assert_eq!(held.provider_id, "fastmail");
    let kept = held.address.unwrap();
    assert_eq!(kept.address, TOMAS, "GM-24: off the provider's domain");
}

/// Where the app today differs from `provider/setup-faults.md`'s typed rows.
/// The test fails when one is fixed, so the list only shrinks.
const ADDRESS_GAPS: &[&str] = &[];

#[test]
fn d31_and_the_typed_address_rows_are_checked_as_the_spec_says() {
    let (_dir, core) = build("gmail-provider-writable-picked");
    let ctx = core.context(UPLINK).unwrap();
    let ok = |typed: &str| gmail::use_address(&ctx, typed).unwrap().refused.is_none();
    for (typed, accepted) in D31 {
        assert_eq!(ok(typed), accepted, "D31: {typed:?}");
    }
    let labels63 = |n: usize| {
        (0..n)
            .map(|i| format!("{}", char::from(b'a' + i as u8)).repeat(63))
            .collect::<Vec<_>>()
            .join(".")
    };
    // A whole address of `total` octets: a local part, then 63-octet labels under example.net.
    let of_length = |total: usize| {
        let domain = format!("{}.example.net", labels63(3));
        let local = "m".repeat(total - domain.len() - 1);
        format!("{local}@{domain}")
    };
    let rows: Vec<(&str, String, bool)> = vec![
        ("newaddr-edge-blanks", format!("  {MARA}\t\n"), true),
        (
            "newaddr-unicode-blanks",
            format!("\u{a0}{MARA}\u{3000}"),
            true,
        ),
        (
            "newaddr-inner-space",
            "mara lindqvist@newmail.example.net".into(),
            false,
        ),
        (
            "newaddr-inner-space",
            "mara.lindqvist@newmail .example.net".into(),
            false,
        ),
        (
            "newaddr-inner-space",
            "\"mara lindqvist\"@newmail.example.net".into(),
            false,
        ),
        (
            "newaddr-idn-ulabel",
            "mara.lindqvist@bücher.example.net".into(),
            false,
        ),
        (
            "newaddr-idn-alabel",
            "mara.lindqvist@xn--bcher-kva.example.net".into(),
            true,
        ),
        (
            "newaddr-local-length",
            format!("{}@newmail.example.net", "m".repeat(64)),
            true,
        ),
        (
            "newaddr-local-length",
            format!("{}@newmail.example.net", "m".repeat(65)),
            false,
        ),
        ("newaddr-total-length", of_length(254), true),
        ("newaddr-total-length", of_length(255), false),
        (
            "newaddr-old-address",
            "mara.lindqvist@gmail.test".into(),
            false,
        ),
        (
            "newaddr-old-address",
            "mara.lindqvist@GMAIL.test".into(),
            false,
        ),
        ("newaddr-gmail", "mara.new@gmail.com".into(), false),
        ("newaddr-gmail", "mara.new@Gmail.COM".into(), false),
        ("newaddr-gmail", "mara.new@googlemail.com".into(), false),
        ("newaddr-ip-domain", "mara@192.0.2.10".into(), false),
        ("newaddr-ip-domain", "mara@[192.0.2.10]".into(), false),
        ("newaddr-ip-domain", "mara@[IPv6:2001:db8::1]".into(), false),
        ("newaddr-local-domain", "mara@localhost".into(), false),
        ("newaddr-local-domain", "mara@box.local".into(), false),
        ("newaddr-local-domain", "mara@box.localhost".into(), false),
        ("newaddr-local-domain", "mara@new.invalid".into(), false),
        (
            "newaddr-malformed",
            "mara@@newmail.example.net".into(),
            false,
        ),
        ("newaddr-malformed", "@newmail.example.net".into(), false),
        (
            "newaddr-malformed",
            format!("{MARA},ines.varga@newmail.example.net"),
            false,
        ),
        (
            "newaddr-utf8-local",
            "märta@newmail.example.net".into(),
            false,
        ),
        (
            "newaddr-utf8-local",
            "mara\u{200b}@newmail.example.net".into(),
            false,
        ),
        ("newaddr-huge-paste", "a".repeat(1024 * 1024), false),
    ];
    assert_eq!(of_length(254).len(), 254);
    let mut gaps = Vec::new();
    for (fixture, typed, accepted) in &rows {
        if ok(typed) != *accepted {
            gaps.push(format!(
                "{fixture}: {} is {}",
                typed.chars().take(60).collect::<String>(),
                if *accepted { "refused" } else { "accepted" }
            ));
        }
    }
    assert_eq!(gaps, ADDRESS_GAPS);
    // Edge blanks are not stored (GM-06, R-158).
    assert!(ok(&format!("\u{a0}{MARA}\u{3000}")));
    assert_eq!(setup(&core).unwrap().address.unwrap().address, MARA);
}

#[test]
fn newaddr_replace_keeps_only_the_second_address() {
    let (_dir, core) = build("gmail-setup-address-set");
    let ctx = core.context(UPLINK).unwrap();
    assert!(gmail::use_address(&ctx, REPLACEMENT)
        .unwrap()
        .refused
        .is_none());
    assert_eq!(setup(&core).unwrap().address.unwrap().address, REPLACEMENT);
    let shown = gmail::move_state(&ctx, &[]).unwrap();
    assert_eq!(shown.address.as_deref(), Some(REPLACEMENT));
}

#[test]
fn the_manifest_names_no_person_or_canary() {
    let manifest = manifest_json();
    assert!(!manifest.contains("CANARY"));
    assert_eq!(manifest, manifest_json(), "R-38");
    assert_eq!(list_toml(2), list_toml(2));
}

/// Where `gmail-provider-repicked` differs from GM-04 today (D-GM-096).
const REPICK_GAPS: &[&str] = &["Move does not note mail copied to Fastmail before the re-pick"];

#[test]
fn repicked_keeps_the_copied_mail_and_notes_where_it_went() {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    let server = crate::uplink::move_mail::states::mail_copied_kept(&core).unwrap();
    let before = server.folder_counts();
    let ctx = core.context(UPLINK).unwrap();
    gmail::pick_provider(&ctx, "proton").unwrap();
    assert_eq!(
        server.folder_counts(),
        before,
        "R-116: every copied message stays"
    );
    assert!(
        server
            .log()
            .iter()
            .all(|l| !matches!(l.command.as_str(), "EXPUNGE" | "STORE" | "DELETE")),
        "R-121: no delete or EXPUNGE"
    );
    assert_eq!(setup(&core).unwrap().provider_id, "proton");
    let state = gmail::move_state(&ctx, &[]).unwrap();
    let mut gaps = Vec::new();
    if state.mail.imported_into.as_deref() != Some("Fastmail") {
        gaps.push("Move does not note mail copied to Fastmail before the re-pick");
    }
    assert_eq!(gaps, REPICK_GAPS);
    let (_dir, core) = build("gmail-provider-repicked");
    assert_eq!(setup(&core).unwrap().provider_id, "proton");
}

/// One fixture list's core, with Uplink installed and nothing picked.
fn fresh_core() -> (tempfile::TempDir, freeorbit_core::Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    crate::scenarios::fresh(&core).unwrap();
    core.install(UPLINK, &[]).unwrap();
    (dir, core)
}

#[test]
fn the_guide_follows_the_pick_and_a_repick_and_a_restart_keeps_it() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = list(1);
    {
        let (_d, core) = fresh_core();
        let ctx = core.context(UPLINK).unwrap();
        gmail::pick_provider_with(&ctx, "quillbox", &catalog).unwrap();
        let setup = gmail::setup_with(&ctx, &catalog).unwrap().unwrap();
        assert!(setup.signup_note.starts_with("Quillbox "));
        gmail::pick_provider_with(&ctx, "harbor-post", &catalog).unwrap();
        let setup = gmail::setup_with(&ctx, &catalog).unwrap().unwrap();
        assert!(
            setup.signup_note.starts_with("Harbor Post "),
            "GM-04, GM-06"
        );
    }
    {
        let core = crate::open(dir.path()).unwrap();
        crate::scenarios::fresh(&core).unwrap();
        core.install(UPLINK, &[]).unwrap();
        let ctx = core.context(UPLINK).unwrap();
        gmail::pick_provider_with(&ctx, "nandu-mail", &catalog).unwrap();
    }
    let core = crate::open(dir.path()).unwrap();
    let setup = gmail::setup_with(&core.context(UPLINK).unwrap(), &catalog)
        .unwrap()
        .unwrap();
    assert!(setup.signup_note.starts_with("Ñandú Mail "), "a restart");
    assert_eq!(setup.address, None);
}

#[test]
fn an_own_domain_address_is_kept_at_a_fixture_provider() {
    let (_dir, core) = fresh_core();
    let ctx = core.context(UPLINK).unwrap();
    let catalog = list(1);
    gmail::pick_provider_with(&ctx, "quillbox", &catalog).unwrap();
    let used = gmail::use_address_with(&ctx, TOMAS, &catalog).unwrap();
    assert_eq!(used.refused, None, "GM-24");
    assert_eq!(used.setup.unwrap().address.unwrap().address, TOMAS);
}

#[test]
fn a_provider_with_no_setup_guide_is_refused_by_the_parser() {
    let v1 = list_toml(1);
    let without: String = v1
        .lines()
        .filter(|line| !line.starts_with("signup_note = \"Lanternmail"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_ne!(without, v1, "P1 had a guide to take out");
    assert!(
        freeorbit_uplink::parse_providers(&without).is_err(),
        "GM-06"
    );
}
