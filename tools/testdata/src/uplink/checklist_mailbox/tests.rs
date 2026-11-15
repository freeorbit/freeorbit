use std::collections::BTreeSet;

use freeorbit_plugin_api::JobRun;
use freeorbit_uplink::{self as gmail, GuideBody, TaskGuide, TaskId, FILE_KEY};

use super::*;
use crate::uplink::local;
use crate::uplink::takeout::{zip_bytes, Built};
use crate::DEFAULT_SEED;

fn mbox(built: &Built) -> String {
    String::from_utf8(built.files[0].1.clone()).unwrap()
}

/// Read and scan an archive as Prepare and Accounts do.
fn scanned(built: &Built) -> (tempfile::TempDir, freeorbit_core::Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::open(dir.path()).unwrap();
    core.install(gmail::ID, &[]).unwrap();
    let path = dir.path().join("Takeout-d23.zip");
    crate::uplink::takeout::write_zip(built, &path).unwrap();
    core.note_file(gmail::ID, FILE_KEY, &path).unwrap();
    let ctx = core.context(gmail::ID).unwrap();
    gmail::read_takeout(&ctx, &mut || false).unwrap();
    assert_eq!(
        crate::uplink::read_scan(&ctx, &mut || false).unwrap(),
        JobRun::Finished
    );
    (dir, core)
}

fn from_mail(core: &freeorbit_core::Core, org: &str) -> Option<(String, String)> {
    let ctx = core.context(gmail::ID).unwrap();
    gmail::service_guide(&ctx, org)
        .unwrap()
        .from_mail
        .map(|mail| (mail.link, mail.date))
}

#[test]
fn each_profile_has_the_specs_service_counts() {
    for (profile, services, extras) in [
        (Profile::Tiny, 12, 0),
        (Profile::Small, 40, 28),
        (Profile::Typical, 180, 168),
    ] {
        let all = super::services(profile);
        assert_eq!(all.len(), services, "{profile:?}");
        assert_eq!(all.iter().filter(|s| s.number > 100).count(), extras);
        let manifest: serde_json::Value =
            serde_json::from_str(&manifest_json(profile, DEFAULT_SEED)).unwrap();
        assert_eq!(manifest["services"], services);
        assert_eq!(manifest["rows"].as_array().unwrap().len(), services);
        assert_eq!(manifest["services_in_mail"], services - 1);
        assert_eq!(manifest["today"], "2026-11-13");
        assert_eq!(manifest["seed"], 20_261_028);
        let messages = messages(profile, DEFAULT_SEED);
        assert_eq!(manifest["messages"], messages.len());
        assert_eq!(
            build(profile, DEFAULT_SEED).manifest.messages as usize,
            messages.len()
        );
    }
}

#[test]
fn every_service_in_mail_has_3_to_30_messages_from_2009_to_2026() {
    let all = messages(Profile::Typical, DEFAULT_SEED);
    for service in super::services(Profile::Typical) {
        let mine: Vec<_> = all.iter().filter(|m| m.service == service.number).collect();
        if service.hosts.is_empty() {
            assert!(mine.is_empty(), "S12 is added by name");
            continue;
        }
        let want = if service.number == services::MANY_SENDERS {
            services::MANY_SENDER_ADDRESSES as usize..=services::MANY_SENDER_ADDRESSES as usize
        } else {
            3..=30
        };
        assert!(
            want.contains(&mine.len()),
            "{} has {}",
            service.name,
            mine.len()
        );
        if service.number == services::MANY_SENDERS {
            let senders: BTreeSet<_> = mine.iter().map(|m| (&m.local, &m.host)).collect();
            let hosts: BTreeSet<_> = mine.iter().map(|m| &m.host).collect();
            assert_eq!((senders.len(), hosts.len()), (120, 2), "R-GM-69");
        }
        for message in mine {
            let year: i64 = message.date.unwrap().day()[..4].parse().unwrap();
            assert!((2009..=2026).contains(&year), "{}", service.name);
        }
    }
    let years: BTreeSet<_> = all
        .iter()
        .map(|m| m.date.unwrap().day()[..4].to_owned())
        .collect();
    assert!(years.contains("2009") && years.contains("2026"));
}

#[test]
fn the_same_seed_writes_the_same_bytes_and_another_seed_does_not() {
    for profile in Profile::ALL {
        let one = build(profile, DEFAULT_SEED);
        let two = build(profile, DEFAULT_SEED);
        assert_eq!(
            zip_bytes(&one.files, DEFAULT_SEED).unwrap(),
            zip_bytes(&two.files, DEFAULT_SEED).unwrap(),
            "{profile:?}"
        );
        assert_eq!(
            manifest_json(profile, DEFAULT_SEED),
            manifest_json(profile, DEFAULT_SEED)
        );
    }
    assert_ne!(
        mbox(&build(Profile::Tiny, 1)),
        mbox(&build(Profile::Tiny, DEFAULT_SEED))
    );
}

#[test]
fn every_message_is_marked_and_each_service_plants_each_canary() {
    let text = mbox(&build(Profile::Small, DEFAULT_SEED));
    for message in text.split("\nFrom ").filter(|m| !m.trim().is_empty()) {
        assert!(message.contains("Message-ID: <DLPH-D23-"), "{message}");
        assert!(message.contains("DLPH-D23-MSG-"), "{message}");
    }
    let stripped = text.replace("DLPH-D23-", "");
    assert!(
        !stripped.contains("DLPH-"),
        "only the DS-GM-23 range (R-GM-29)"
    );
    for n in 1..=11 {
        for kind in CANARY_KINDS {
            let canary = format!("DLPH-D23-CANARY-{kind}-{n}");
            assert!(
                text.contains(&format!("{canary}\n"))
                    || text.contains(&format!("{canary}@"))
                    || text.ends_with(&canary),
                "{canary}"
            );
        }
    }
    // The unsubscribe canary is in a body, and in a header only in S7's
    // 2026-09-14 link.
    for line in text
        .lines()
        .filter(|line| line.starts_with("List-Unsubscribe"))
    {
        let s7 =
            line.contains("weekly-digest.test/unsub/DLPH-D23-CANARY-UNSUBSCRIBE-7/2026-09-14>");
        assert!(s7 || !line.contains("CANARY"), "{line}");
    }
    for profile in Profile::ALL {
        let manifest = manifest_json(profile, DEFAULT_SEED);
        assert!(!manifest.contains("CANARY") && !manifest.contains('@'));
    }
}

#[test]
fn s7_s1_and_s8_carry_the_specs_unsubscribe_links() {
    let all = messages(Profile::Tiny, DEFAULT_SEED);
    let s7: Vec<_> = all.iter().filter(|m| m.service == 7).collect();
    let newest = s7.iter().max_by_key(|m| m.date.unwrap().epoch()).unwrap();
    assert_eq!(newest.date.unwrap().day(), "2026-10-20");
    assert!(newest
        .headers
        .iter()
        .all(|h| !h.starts_with("List-Unsubscribe")));
    let linked: BTreeSet<_> = s7
        .iter()
        .filter(|m| m.headers.iter().any(|h| h.starts_with("List-Unsubscribe")))
        .map(|m| m.date.unwrap().day())
        .collect();
    assert_eq!(
        linked.len(),
        4,
        "four dated links and the bare newest: five dates"
    );
    let s1 = all
        .iter()
        .filter(|m| m.service == 1)
        .filter(|m| m.headers.iter().any(|h| h.contains("One-Click")))
        .count();
    assert_eq!(s1, 1);
    for m in all.iter().filter(|m| m.service == 8) {
        let link = m
            .headers
            .iter()
            .find(|h| h.starts_with("List-Unsubscribe:"))
            .unwrap();
        assert!(
            link.contains("<mailto:") && !link.contains("http"),
            "{link}"
        );
    }
}

#[test]
fn the_scan_finds_twelve_rows_and_the_offered_links() {
    // GM-16.10, GM-16.8
    let (dir, core) = scanned(&build(Profile::Tiny, DEFAULT_SEED));
    let ctx = core.context(gmail::ID).unwrap();
    gmail::add_service(&ctx, SPOTIFY).unwrap();
    let status = gmail::scan_status(&ctx, None).unwrap();
    assert_eq!(status.services.len(), 12);
    let netflix = status
        .services
        .iter()
        .find(|row| row.organization == "netflix.com")
        .unwrap();
    let domains: BTreeSet<_> = netflix.domains.iter().map(String::as_str).collect();
    assert_eq!(
        domains,
        BTreeSet::from(["mailer.netflix.com", "netflix.com"])
    );
    assert_eq!(
        from_mail(&core, "netflix.com").unwrap().0,
        "https://mailer.netflix.com/DLPH-D23-LINK-1/one-click"
    );
    assert_eq!(
        from_mail(&core, "weekly-digest.test"),
        Some((
            "https://weekly-digest.test/unsub/DLPH-D23-CANARY-UNSUBSCRIBE-7/2026-09-14".to_owned(),
            "2026-09-14".to_owned()
        ))
    );
    assert!(from_mail(&core, "club-news.test")
        .unwrap()
        .0
        .starts_with("mailto:leave@club-news.test"));
    assert_eq!(from_mail(&core, "northbank.test"), None);
    let stored = std::fs::read(dir.path().join("plugins/uplink/plugin.sqlite")).unwrap();
    let stored = String::from_utf8_lossy(&stored).to_uppercase();
    for kind in ["BODY", "SUBJECT"] {
        assert!(
            !stored.contains(&format!("DLPH-D23-CANARY-{kind}")),
            "{kind}"
        );
    }
    // S7's offered link is kept for its Unsubscribe tab, canary and all;
    // no other unsubscribe canary is stored.
    assert_eq!(
        stored.matches("DLPH-D23-CANARY-UNSUBSCRIBE").count(),
        stored
            .matches("DLPH-D23-CANARY-UNSUBSCRIBE-7/2026-09-14")
            .count(),
        "UNSUBSCRIBE"
    );
}

#[test]
fn the_fixture_catalog_places_every_row_in_its_specs_category() {
    let (_dir, core) = scanned(&build(Profile::Small, DEFAULT_SEED));
    let status = gmail::scan_status(&core.context(gmail::ID).unwrap(), None).unwrap();
    let catalog = local::d23_catalog(Profile::Small);
    let services = super::services(Profile::Small);
    assert_eq!(status.services.len(), services.len() - 1);
    for row in &status.services {
        let placed = gmail::place(
            &row.organization,
            &row.name,
            &row.kinds,
            &row.domains,
            &row.addresses,
            &catalog,
        );
        let service = services
            .iter()
            .find(|s| s.hosts.iter().any(|h| row.domains.contains(h)))
            .unwrap_or_else(|| panic!("no DS-GM-23 service for {}", row.organization));
        assert_eq!(placed.category.id(), service.category, "{}", service.name);
        assert_eq!(placed.name, service.name);
    }
    let spotify = catalog.named(SPOTIFY).unwrap();
    assert!(!spotify.sections.is_empty(), "S12 is matched by name");
}

#[test]
fn each_catalog_service_lists_two_things_the_archive_never_uses() {
    let text = mbox(&build(Profile::Typical, DEFAULT_SEED)).to_lowercase();
    for v2 in [false, true] {
        let catalog = if v2 {
            local::d23_catalog_v2(Profile::Typical)
        } else {
            local::d23_catalog(Profile::Typical)
        };
        for service in catalog.services() {
            let unused = service
                .domains
                .iter()
                .filter(|domain| !text.contains(&format!("@{domain}")))
                .chain(
                    service
                        .addresses
                        .iter()
                        .filter(|a| !text.contains(a.as_str())),
                )
                .count();
            assert!(unused >= 2, "{} (R-GM-69)", service.id);
        }
    }
}

#[test]
fn each_v1_guide_has_its_shape_and_v2_changes_three_things() {
    // R-GM-70
    let v1 = local::d23_catalog(Profile::Typical);
    let v2 = local::d23_catalog_v2(Profile::Typical);
    for service in v1.services() {
        let mut tabs = vec![(&service.sections, &service.sources, &service.checked)];
        for (_, task) in &service.tasks {
            if let TaskGuide::Covered {
                sections,
                sources,
                checked,
            } = task
            {
                tabs.push((sections, sources, checked));
            }
        }
        for (sections, sources, checked) in tabs {
            if sections.is_empty() {
                continue;
            }
            assert!((1..=3).contains(&sections.len()), "{}", service.id);
            for section in sections {
                assert!(section.links.len() <= 2, "{}", service.id);
                for link in &section.links {
                    let host = link.address.split('/').nth(2).unwrap();
                    assert!(host.ends_with(".invalid"), "{} (R-GM-35)", link.address);
                }
            }
            let any_source = !sources.is_empty() || !service.sources.is_empty();
            assert!(
                any_source && (checked.is_some() || service.checked.is_some()),
                "{}",
                service.id
            );
        }
    }
    let changed: Vec<_> = v1
        .services()
        .iter()
        .filter(|service| v2.get(&service.id) != Some(service))
        .map(|service| service.id.as_str())
        .collect();
    assert_eq!(changed, ["northbank", "harbour-clinic", "facebook"]);
    assert_ne!(
        v1.get("northbank").unwrap().sections,
        v2.get("northbank").unwrap().sections
    );
    assert!(v1.get("harbour-clinic").unwrap().sections.is_empty());
    assert!(!v2.get("harbour-clinic").unwrap().sections.is_empty());
    assert_eq!(v1.get("facebook").unwrap().suggested, None);
    assert_eq!(
        v2.get("facebook").unwrap().suggested,
        Some(TaskId::Unsubscribe)
    );
    assert!(matches!(
        v1.get("netflix").unwrap().task(TaskId::DeleteAccount),
        Some(TaskGuide::NotCovered)
    ));
    assert!(v1.get("netflix").unwrap().help.is_some());
    assert!(matches!(
        v1.get("weekly-digest").unwrap().task(TaskId::OtherEmails),
        Some(TaskGuide::NotCovered)
    ));
    assert!(v1
        .services()
        .iter()
        .all(|s| s.category != gmail::Category::Unsorted));
    assert!(matches!(
        v1.get("netflix").unwrap().sections[1].body,
        GuideBody::Steps { .. }
    ));
}

#[test]
fn the_extras_spread_over_nine_categories_and_a_third_have_a_guide() {
    let extras = services::extras(Profile::Typical.extras());
    let categories: BTreeSet<_> = extras.iter().map(|s| s.category).collect();
    assert_eq!(categories.len(), 9);
    let guides = extras.iter().filter(|s| s.guide).count();
    assert!(
        (extras.len() / 4..=extras.len() / 2).contains(&guides),
        "{guides}"
    );
    let names: BTreeSet<_> = extras.iter().map(|s| s.name.clone()).collect();
    assert_eq!(names.len(), extras.len());
    let only = services::change_email_only(&extras).unwrap();
    let catalog = local::d23_catalog(Profile::Typical);
    let finance = extras.iter().find(|s| s.number == only).unwrap();
    let entry = catalog.get(finance.catalog_id.as_deref().unwrap()).unwrap();
    assert!(!entry.sections.is_empty() && entry.tasks.is_empty());
    let tasks: Vec<_> = extras
        .iter()
        .filter_map(|s| s.added_task.map(|t| (s.category, t)))
        .collect();
    assert_eq!(tasks, [("newsletters", EXTRA_TASK)]);
    for small in services::extras(Profile::Small.extras()) {
        assert!(small.hosts.iter().all(|host| host.ends_with(".test")));
    }
}

/// `optout-newest-pick` (R-GM-49, R-GM-67, R-GM-68): the newest link mail by instant
/// gives the link, its https first, else its `mailto:`, dated in Sydney. The
/// scan's `list-unsubscribe` classes are the plugin's header tests.
#[test]
fn optout_newest_pick_offers_the_newest_mails_link() {
    // GM-16.8
    let built = optout::newest_pick(DEFAULT_SEED);
    let (_dir, core) = scanned(&built);
    let link = |org: &str| from_mail(&core, org);
    let (mailto, day) = link(optout::MAILTO_HOST).unwrap();
    assert!(
        mailto.starts_with("mailto:") && day == "2026-10-01",
        "mailto only: {mailto} {day}"
    );
    let (both, _) = link(optout::BOTH_HOST).unwrap();
    assert_eq!(
        both,
        format!("https://{}/unsub/2026-10-01", optout::BOTH_HOST),
        "https and mailto"
    );
    // The newest by instant is dst-b. The scan keeps a day, not an instant,
    // so today it keeps dst-a: the fixture asserts its data, not the app.
    let text = mbox(&built);
    let newest = text
        .split("\nFrom ")
        .filter(|m| m.contains("dst-"))
        .max_by_key(|m| {
            let date = m.lines().find_map(|l| l.strip_prefix("Date: ")).unwrap();
            stamp_epoch(date)
        })
        .unwrap();
    assert!(newest.contains("/dst-b>"), "{newest}");
    assert!(link(optout::DST_HOST).is_some());
}

/// DS-GM-23's S7 carries its unsubscribe canary in the 2026-09-14 link's path,
/// which only its Unsubscribe tab shows (R-GM-21).
#[test]
fn s7s_offered_link_carries_its_unsubscribe_canary() {
    let (_dir, core) = scanned(&takeout(
        &messages(Profile::Tiny, DEFAULT_SEED),
        "d23-tiny",
        Profile::Tiny.services(),
        DEFAULT_SEED,
    ));
    let (link, day) = from_mail(&core, "weekly-digest.test").unwrap();
    assert!(link.contains("DLPH-D23-CANARY-UNSUBSCRIBE-7"), "{link}");
    assert_eq!(day, "2026-09-14");
}

/// Seconds since the epoch of a `Date` header this module wrote.
fn stamp_epoch(date: &str) -> i64 {
    let parts: Vec<&str> = date.split_whitespace().collect();
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .position(|m| *m == parts[2])
    .unwrap() as u32
        + 1;
    let time: Vec<u32> = parts[4].split(':').map(|p| p.parse().unwrap()).collect();
    let zone = parts[5];
    let minutes = zone[1..3].parse::<i32>().unwrap() * 60 + zone[3..5].parse::<i32>().unwrap();
    let offset = if zone.starts_with('-') {
        -minutes
    } else {
        minutes
    };
    Stamp::new(
        parts[3].parse().unwrap(),
        month,
        parts[1].parse().unwrap(),
        time[0],
        time[1],
        offset,
    )
    .epoch()
}
