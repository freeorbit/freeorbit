use freeorbit_downlink as downlink;

use super::companies::{list, list_toml, named, ENTRIES};
use super::sizes::{event_count, manifest, plan, Profile};
use super::*;
use crate::testkit::build;

fn rows(core: &Core) -> Vec<downlink::RequestRow> {
    downlink::requests(&core.context(DOWNLINK).unwrap(), day(TODAY)).unwrap()
}

fn row<'a>(rows: &'a [downlink::RequestRow], name: &str) -> &'a downlink::RequestRow {
    rows.iter()
        .find(|row| row.company.name == name && row.request.is_some())
        .unwrap_or_else(|| panic!("no request to {name}"))
}

#[test]
fn every_shared_state_opens() {
    for scenario in states::all() {
        if scenario.name == "downlink-large-mix" {
            continue;
        }
        let (_dir, core) = build(scenario.name);
        assert!(
            downlink::residence(&core.context(DOWNLINK).unwrap())
                .unwrap()
                .is_some(),
            "{}",
            scenario.name
        );
    }
}

#[test]
fn the_large_mix_opens_with_its_counts() {
    let (_dir, core) = build("downlink-large-mix");
    let all = rows(&core);
    assert_eq!(all.iter().filter(|r| r.request.is_some()).count(), 1200);
}

#[test]
fn the_lists_parse_as_the_shipped_list_does_and_hold_each_shape() {
    // R-DR-33
    for version in [1, 2] {
        let text = list_toml(version, 30, SEED);
        let parsed = downlink::parse_company_list(&text).unwrap();
        assert_eq!(parsed.companies.len(), 30);
        assert_eq!(parsed.imported, companies::checked(version));
        let shapes = |f: fn(&downlink::ListedCompany) -> bool| parsed.companies.iter().any(f);
        assert!(shapes(|c| c.email.is_some()
            && c.form.is_none()
            && c.postal.is_none()));
        assert!(shapes(|c| c.form.is_some()
            && c.email.is_none()
            && c.postal.is_none()));
        assert!(shapes(|c| c.postal.is_some()
            && c.email.is_none()
            && c.form.is_none()));
        assert!(shapes(|c| c.email.is_some()
            && c.form.is_some()
            && c.postal.is_some()));
        assert_eq!(
            text,
            list_toml(version, 30, SEED),
            "the same seed, the same bytes"
        );
    }
    let v1 = list(1, 30, SEED);
    let v2 = list(2, 30, SEED);
    let has = |l: &downlink::CompanyList, slug: &str| l.get(slug).is_some();
    assert!(has(&v1, "c-ostrava") && !has(&v2, "c-ostrava"));
    assert!(!has(&v1, "c-wren") && has(&v2, "c-wren"));
    assert_eq!(
        v2.get("c-bright").unwrap().email.as_deref(),
        Some(companies::BRIGHT_V2_EMAIL)
    );
    assert_eq!(list(2, 300, SEED).companies.len(), 300);
    // Bücherstube is stored NFD and Bücherwurm NFC.
    assert!(named("c-stube").name.contains('\u{308}'));
    assert!(named("c-wurm").name.contains('ü'));
    for entry in &ENTRIES {
        for contact in [entry.email, entry.form].into_iter().flatten() {
            assert!(
                contact.contains(".test") || contact.contains(".invalid"),
                "R-DR-07, R-DR-17: {contact}"
            );
        }
    }
}

#[test]
fn a_profile_plan_has_its_counts_and_spread_and_the_same_seed_gives_it_again() {
    for profile in [Profile::Small, Profile::Medium, Profile::Large] {
        let (companies, requests, events, _, _) = profile.counts();
        let built = plan(profile, SEED);
        assert_eq!(built.companies.len(), companies);
        assert_eq!(built.requests.len(), requests);
        assert!(event_count(&built) >= events, "{profile:?}");
        assert_eq!(manifest(&built), manifest(&plan(profile, SEED)));
    }
    let small = plan(Profile::Small, SEED);
    let not_sent = small.requests.iter().filter(|r| r.sent.is_none()).count();
    assert_eq!(not_sent, 2, "15% of 16, by largest remainder");
    let medium = plan(Profile::Medium, SEED);
    let uplink = medium
        .companies
        .iter()
        .filter(|c| c.uplink.is_some())
        .count();
    assert_eq!(uplink, 15, "a quarter of 60 came from Uplink");
}

#[test]
fn the_small_mix_matches_its_manifest() {
    let (_dir, core) = build("downlink-small-mix");
    let expected = manifest(&plan(Profile::Small, SEED));
    let all = rows(&core);
    let sent = all.iter().filter(|r| r.sent_on.is_some()).count();
    let planned = expected["requests"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| !r["sent"].is_null())
        .count();
    assert_eq!(sent, planned);
    let late = all.iter().filter(|r| r.late_days.is_some()).count();
    let planned_late = expected["requests"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["late"] == true)
        .count();
    assert_eq!(late, planned_late);
}

#[test]
fn the_in_flight_and_closed_sets_hold_their_rows() {
    // DR-09.4
    let (_dir, core) = build("downlink-gb-closed-set");
    let all = rows(&core);
    assert!(row(&all, "Bright Kettle").late_days.is_some());
    assert_eq!(row(&all, "Larkspur Rail").due, Some(day("2026-06-02")));
    assert_eq!(
        row(&all, "Hollin & Daughters").status,
        downlink::Status::Refused
    );
    let quillon = row(&all, "Quillon Bank");
    assert_eq!(quillon.status, downlink::Status::AnsweredInPart);
    assert!(quillon.late_days.is_some());
    assert_eq!(row(&all, "Moss & Pike").due, Some(day("2026-05-20")));
    assert_eq!(row(&all, "Netflix").check_on, Some(day(TODAY)));
    assert_eq!(
        row(&all, "Tamarind Outfitters").check_on,
        Some(day("2026-08-03"))
    );
    assert_eq!(
        row(&all, "Ostrava Lamps").closed,
        Some(downlink::CloseOutcome::GivenUp)
    );
}

#[test]
fn the_hand_kept_request_has_no_due_date_and_one_sent_keeps_its_canary() {
    let (_dir, core) = build("downlink-ch-hand-kept");
    let all = rows(&core);
    let moss = row(&all, "Moss & Pike");
    assert!(moss.by_hand && moss.due.is_none() && moss.sent_on.is_some());
    let (_dir, core) = build("downlink-one-sent-gb");
    let all = rows(&core);
    let bright = row(&all, "Bright Kettle");
    assert_eq!(bright.due, Some(day("2026-05-20")));
    let view = downlink::request(
        &core.context(DOWNLINK).unwrap(),
        bright.request.unwrap(),
        day(TODAY),
    )
    .unwrap();
    assert!(view.letter.contains("DLCANARY-SH-1"));
    assert_eq!(all.len(), 4, "the other three still Not sent");
}

#[test]
fn the_empty_hand_kept_request_is_not_sent_and_has_no_details() {
    let (_dir, core) = build("downlink-ch-hand-kept-empty");
    let all = rows(&core);
    let moss = row(&all, "Moss & Pike");
    assert!(moss.by_hand && moss.due.is_none() && moss.sent_on.is_none());
    let view = downlink::request(
        &core.context(DOWNLINK).unwrap(),
        moss.request.unwrap(),
        day(TODAY),
    )
    .unwrap();
    assert!(view.details.name.is_empty() && view.details.account.is_empty());
}

#[test]
fn every_persona_is_invented_with_an_address_on_a_reserved_domain() {
    // R-DR-01, R-DR-02
    for persona in [P_UK, P_EU, P_EEA, P_OUT] {
        for email in [Some(persona.email), persona.shop_email]
            .into_iter()
            .flatten()
        {
            let host = email.rsplit('@').next().unwrap();
            assert!(
                ["example.com", "example.org", "example.net"].contains(&host),
                "{}: {email}",
                persona.id
            );
        }
        // A reference is a marked test value, or none.
        assert!(
            persona.reference.is_empty() || persona.reference.starts_with("TEST-"),
            "{}",
            persona.id
        );
    }
}

/// PERF-020: how long Export takes on the large mix (1,200 requests), all of
/// them and one company's. Run by hand:
/// `cargo test -p freeorbit-testdata-downlink time_the_export -- --ignored --nocapture`.
#[test]
#[ignore = "timing"]
fn time_the_export() {
    let (_dir, core) = build("downlink-large-mix");
    let ctx = core.context(DOWNLINK).unwrap();
    let company = rows(&core)
        .into_iter()
        .find(|r| r.request.is_some())
        .unwrap()
        .company
        .id;
    let at = std::time::Instant::now();
    let all = downlink::export(&ctx, None, day(TODAY)).unwrap();
    let every = at.elapsed();
    let at = std::time::Instant::now();
    let one = downlink::export(
        &ctx,
        Some(downlink::Target::Company { id: company }),
        day(TODAY),
    )
    .unwrap();
    println!(
        "export of every request: {every:?}, {} bytes; one company's: {:?}, {} bytes",
        all.len(),
        at.elapsed(),
        one.len()
    );
}
