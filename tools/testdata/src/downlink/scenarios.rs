//! Downlink's journey points, from the spec's Journey states. Each is built
//! through core and plugin calls, never raw SQL.

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;

use crate::scenarios::Scenario;

pub(super) const DOWNLINK: &str = downlink::ID;

/// The day every Downlink scenario is built around. Sent requests are dated
/// from it, so one is late, one waits, and one is answered on this day.
pub const TODAY: &str = "2026-05-14";

/// The day a scenario opens on: today, or P2's day for the state built for it.
pub fn today(name: &str) -> &'static str {
    if name == "downlink-handover-removed" {
        super::hand_over::P2_DAY
    } else {
        TODAY
    }
}

pub fn all() -> Vec<Scenario> {
    let mut list = vec![
        Scenario {
            name: "downlink-fresh",
            about: "Downlink installed, nothing set: where I live is not set and there are no companies. The overview says what the plugin does and opens on Where you live (D1, D17).",
            states: &["downlink-fresh"],
            build: fresh,
        },
        Scenario {
            name: "downlink-residence-set",
            about: "Lives in the United Kingdom, no companies yet (residence-set-no-companies).",
            states: &["residence-set-no-companies"],
            build: residence_set,
        },
        Scenario {
            name: "downlink-residence-germany",
            about: "Lives in Germany, Bavaria, no companies yet (residence-germany-state).",
            states: &["residence-germany-state"],
            build: residence_germany,
        },
        Scenario {
            name: "downlink-companies-picked",
            about: "Lives in the United Kingdom, with three companies from the list and one added by hand (companies-picked).",
            states: &["companies-picked"],
            build: companies_picked,
        },
        Scenario {
            name: "downlink-letter-drafted",
            about: "The UK, with a company added by hand and an access letter filled in, not sent (letter-drafted-unsent).",
            states: &["letter-drafted-unsent"],
            build: letter_drafted,
        },
        Scenario {
            name: "downlink-sent-waiting",
            about: "The UK, with one access request sent by email on 20 Apr 2026, due 20 May 2026 (sent-waiting).",
            states: &["sent-waiting"],
            build: sent_waiting,
        },
        Scenario {
            name: "downlink-wait-mixed",
            about: "The UK, with requests sent in spring 2026: one late, one waiting on ID with the reply sent, one answered in part, one refused, and one extended past the law (D9, D10).",
            states: &["late-no-reply", "id-reply-sent", "answered-in-part", "refused", "extended-beyond-law"],
            build: wait_mixed,
        },
        Scenario {
            name: "downlink-ai-on",
            about: "As downlink-wait-mixed, with the assistant on and Streamly's access and erasure letter filled in, not sent (D16, ai-on-answered-in-part). No model is connected, so its answers need a runner.",
            states: &["ai-on-answered-in-part"],
            build: ai_on,
        },
        Scenario {
            name: "downlink-model",
            about: "As downlink-ai-on, with the stand-in model answering.",
            states: &[],
            build: |core| {
                ai_on(core)?;
                crate::stand_in::point_at(core)
            },
        },
        Scenario {
            name: "downlink-reminder-sent",
            about: "The UK, Brightcart answered in part, with a reminder sent 17 days ago, so a complaint is suggested (reminder-sent-two-weeks).",
            states: &["reminder-sent-two-weeks"],
            build: reminder_sent,
        },
        Scenario {
            name: "downlink-complaint-sent",
            about: "As downlink-reminder-sent, with a complaint marked sent and TEST-REG-20417 noted (complaint-sent).",
            states: &["complaint-sent"],
            build: complaint_sent,
        },
        Scenario {
            name: "downlink-closed-check-due",
            about: "The UK, three closed requests: done, given up with a note, and an erasure whose check is due today (closed-erasure-check-due).",
            states: &["closed-erasure-check-due"],
            build: closed_check_due,
        },
        Scenario {
            name: "downlink-residence-uncovered",
            about:
                "Lives in Switzerland, which is not covered: records by hand (residence-uncovered).",
            states: &["residence-uncovered"],
            build: residence_uncovered,
        },
        Scenario {
            name: "downlink-letter-offered",
            about: "The UK. Brightcart was sent with Rhea's details, and Streamly's first letter is started with no details, so its letter offers Brightcart's.",
            states: &[],
            build: letter_offered,
        },
        Scenario {
            name: "downlink-by-hand",
            about: "Lives in Switzerland, which is not covered, and a request to Streamly is kept by hand: no template and no due date.",
            states: &[],
            build: by_hand,
        },
        Scenario {
            name: "downlink-handover-received",
            about: "The UK, with Bright Kettle added by hand, then D5's payload 1 from Uplink: 16 services, some matched to the list and some asking for a contact (uplink-handover-received).",
            states: &["uplink-handover-received"],
            build: handover_received,
        },
    ];
    list.extend(super::seeded::all());
    list.extend(super::shared::states::all());
    list.extend(super::overview::all());
    list.extend(super::prepare::all());
    list.extend(super::hand_over::all());
    list.extend(super::ask::all());
    list.extend(super::wait::all());
    list.extend(super::follow_up::all());
    list.extend(super::records::all());
    list.extend(super::optional_ai::all());
    list
}

fn fresh(core: &Core) -> Result<(), CoreError> {
    crate::scenarios::fresh(core)?;
    core.install(DOWNLINK, &[])
}

pub(super) fn live_in(core: &Core, country: &str, state: Option<&str>) -> Result<(), CoreError> {
    fresh(core)?;
    let ctx = core.context(DOWNLINK)?;
    ctx.start_journey()?;
    downlink::set_residence(&ctx, country, state)?;
    core.set_journey_place(DOWNLINK, "prepare", "")?;
    Ok(())
}

fn residence_set(core: &Core) -> Result<(), CoreError> {
    live_in(core, "GB", None)
}

fn residence_germany(core: &Core) -> Result<(), CoreError> {
    live_in(core, "DE", Some("DE-BY"))
}

fn residence_uncovered(core: &Core) -> Result<(), CoreError> {
    live_in(core, "CH", None)
}

/// The first three list entries relevant everywhere, so the pick does not
/// depend on which country a record names.
fn three_listed() -> Vec<String> {
    downlink::shipped_companies()
        .companies
        .iter()
        .filter(|company| company.relevant_in("GB"))
        .take(3)
        .map(|company| company.slug.clone())
        .collect()
}

fn companies_picked(core: &Core) -> Result<(), CoreError> {
    live_in(core, "GB", None)?;
    let ctx = core.context(DOWNLINK)?;
    let today: downlink::Date = "2026-05-14".parse().expect("a fixed date");
    downlink::pick_companies(&ctx, &three_listed(), today)?;
    let own = downlink::OwnCompany {
        name: "Ashgrove Dental".into(),
        email: "reception@ashgrove.test".into(),
        form: String::new(),
        postal: String::new(),
    };
    downlink::save_own(&ctx, None, &own, today)?;
    Ok(())
}

/// D5's payload 1, as Downlink receives it. One service carries U-X's extra
/// fields, which Downlink drops: core would drop them first.
pub(super) fn payload_one() -> Vec<freeorbit_plugin_api::HandoverFields> {
    let item = |name: &str, domains: &[&str]| {
        std::collections::BTreeMap::from([
            ("name".to_owned(), vec![name.to_owned()]),
            (
                "domains".to_owned(),
                domains.iter().map(|d| d.to_string()).collect(),
            ),
        ])
    };
    let mut canary = item("Pebble Post", &["pebblepost.test"]);
    for field in ["status", "count", "address", "guide"] {
        canary.insert(field.to_owned(), vec!["DLCANARY-D5-1".to_owned()]);
    }
    vec![
        item("Netflix", &["netflix.com"]),
        item("SPOTIFY AB", &["Spotify.com"]),
        item("GitHub", &["mail.github.com"]),
        item("Bücherregal", &["xn--bcher-kva.test"]),
        item("Bright Kettle", &["brightkettle.test"]),
        item("Quillpost", &["quillpost.test"]),
        item("Tallyho Tickets", &["tallyho-tickets.test"]),
        item("Fernhollow Games", &["fernhollow.test"]),
        item(
            "Orbit Cinemas",
            &["orbitcinemas.test", "tickets.orbitcinemas.test"],
        ),
        canary,
        item("Nameless Lane", &[]),
        item("Quillpost", &["quillpost.test"]),
        item("Deliveroo", &["tesco.com"]),
        item("Amazon UK", &["mail.amazon.co.uk"]),
        item("eBay UK", &["ebay.co.uk"]),
        item("Not Bright Kettle", &["notbrightkettle.test"]),
    ]
}

/// D5: the hand-over from Uplink arrived, on top of residence-set-no-companies
/// with Bright Kettle on the list. It goes straight to Downlink, as only the
/// payload is under test here (APP-37 and GM-33 are tested in Uplink's D21).
fn handover_received(core: &Core) -> Result<(), CoreError> {
    use freeorbit_plugin_api::Plugin;

    live_in(core, "GB", None)?;
    own_company(core, "Bright Kettle", "privacy@brightkettle.test")?;
    downlink::Downlink::new().handover_receive(
        &core.context(DOWNLINK)?,
        "services",
        "uplink",
        TODAY,
        &payload_one(),
    )?;
    Ok(())
}

pub(super) fn own_company(core: &Core, name: &str, email: &str) -> Result<u32, CoreError> {
    let ctx = core.context(DOWNLINK)?;
    let own = downlink::OwnCompany {
        name: name.into(),
        email: email.into(),
        form: String::new(),
        postal: String::new(),
    };
    match downlink::save_own(&ctx, None, &own, fixed("2026-05-14"))? {
        downlink::OwnSaved::Saved { company } | downlink::OwnSaved::Existing { company } => {
            Ok(company.id)
        }
        downlink::OwnSaved::Problems { .. } => unreachable!("a fixed company is valid"),
    }
}

pub(super) fn fixed(text: &str) -> downlink::Date {
    text.parse().expect("a fixed date")
}

/// An access letter to Bright Kettle, filled in and not sent.
fn draft(core: &Core, today: downlink::Date) -> Result<u32, CoreError> {
    live_in(core, "GB", None)?;
    let company = own_company(core, "Bright Kettle", "privacy@brightkettle.test")?;
    let ctx = core.context(DOWNLINK)?;
    let id = downlink::start_request(&ctx, company, today)?;
    downlink::set_rights(&ctx, id, &[downlink::RightId::Access], "", today)?;
    let details = downlink::Details {
        name: "Rhea Marlow".into(),
        account: "rhea.marlow+shop@example.com".into(),
        reference: "TEST-CUST-000417".into(),
    };
    downlink::set_details(&ctx, id, &details, today)?;
    Ok(id)
}

fn letter_drafted(core: &Core) -> Result<(), CoreError> {
    draft(core, fixed("2026-05-14"))?;
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

fn sent_waiting(core: &Core) -> Result<(), CoreError> {
    let sent = fixed("2026-04-20");
    let id = draft(core, sent)?;
    let ctx = core.context(DOWNLINK)?;
    downlink::mark_sent(&ctx, id, sent, downlink::SentBy::Email, sent)?;
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

/// One sent access request to a company added by hand, and what the company did after.
fn sent_with(
    core: &Core,
    name: &str,
    sent: &str,
    marks: &[(downlink::EventKind, &str, Option<&str>, &[u32])],
) -> Result<(), CoreError> {
    sent_asking(core, name, sent, downlink::RightId::Access, marks)?;
    Ok(())
}

/// One sent request for one right, with what happened after. Returns its id.
fn sent_asking(
    core: &Core,
    name: &str,
    sent: &str,
    right: downlink::RightId,
    marks: &[(downlink::EventKind, &str, Option<&str>, &[u32])],
) -> Result<u32, CoreError> {
    let company = own_company(
        core,
        name,
        &format!("privacy@{}.test", name.to_lowercase().replace(' ', "")),
    )?;
    let ctx = core.context(DOWNLINK)?;
    let today = fixed("2026-05-14");
    let id = downlink::start_request(&ctx, company, fixed(sent))?;
    downlink::set_rights(&ctx, id, &[right], "", fixed(sent))?;
    let details = downlink::Details {
        name: "Rhea Marlow".into(),
        account: "rhea.marlow@example.com".into(),
        reference: String::new(),
    };
    downlink::set_details(&ctx, id, &details, fixed(sent))?;
    downlink::mark_sent(&ctx, id, fixed(sent), downlink::SentBy::Email, fixed(sent))?;
    for (kind, on, value, ticks) in marks {
        let mark = downlink::RequestMark {
            kind: *kind,
            on: fixed(on),
            note: String::new(),
            value: value.map(str::to_owned),
            ticks: ticks.to_vec(),
            letter: matches!(
                kind,
                downlink::EventKind::ReminderSent | downlink::EventKind::ComplaintSent
            )
            .then(|| format!("SYNTHETIC: the letter as sent on {on}")),
        };
        downlink::mark(&ctx, id, &mark, today)?;
    }
    Ok(id)
}

/// F2 (D10): answered in part, a reminder sent 17 days ago, so a complaint is suggested.
fn reminder_sent(core: &Core) -> Result<(), CoreError> {
    use downlink::EventKind::*;
    live_in(core, "GB", None)?;
    sent_with(
        core,
        "Brightcart",
        "2026-03-30",
        &[
            (Answered, "2026-04-20", None, &[0, 1]),
            (ReminderSent, "2026-04-27", None, &[]),
        ],
    )?;
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

/// F2 with a complaint marked sent and the regulator's reference noted (D10).
fn complaint_sent(core: &Core) -> Result<(), CoreError> {
    use downlink::EventKind::*;
    live_in(core, "GB", None)?;
    sent_with(
        core,
        "Brightcart",
        "2026-03-30",
        &[
            (Answered, "2026-04-20", None, &[0, 1]),
            (ReminderSent, "2026-04-27", None, &[]),
            (ComplaintSent, "2026-05-12", Some("TEST-REG-20417"), &[]),
        ],
    )?;
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

/// K1, K2, and K3 (D11): closed as done, given up with a note, and an erasure whose check is due today.
fn closed_check_due(core: &Core) -> Result<(), CoreError> {
    use downlink::{CloseOutcome, RightId};
    live_in(core, "GB", None)?;
    let ctx = core.context(DOWNLINK)?;
    let k1 = sent_asking(core, "Halcyon Gym", "2026-04-01", RightId::Access, &[])?;
    downlink::close(&ctx, k1, CloseOutcome::Done, "", None, fixed("2026-05-01"))?;
    let k2 = sent_asking(core, "Quillfeed", "2026-03-02", RightId::Access, &[])?;
    downlink::close(
        &ctx,
        k2,
        CloseOutcome::GivenUp,
        "DLCANARY-D11-1",
        None,
        fixed("2026-05-10"),
    )?;
    // Answered in full, as dr-requests-closed shows, so a reopen lands on "Close as done" (dr-close).
    let k3 = sent_asking(
        core,
        "Orbit Mobile",
        "2025-10-01",
        RightId::Erasure,
        &[(
            downlink::EventKind::Answered,
            "2025-11-12",
            None,
            &[0, 1, 2],
        )],
    )?;
    let closed_on = fixed("2025-11-12");
    downlink::close(
        &ctx,
        k3,
        CloseOutcome::Done,
        "",
        Some(downlink::default_check(closed_on)),
        closed_on,
    )?;
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

fn wait_mixed(core: &Core) -> Result<(), CoreError> {
    use downlink::EventKind::*;
    live_in(core, "GB", None)?;
    sent_with(core, "Brightcart", "2026-03-30", &[])?;
    sent_with(
        core,
        "Lumen Ferry",
        "2026-03-02",
        &[
            (IdAsked, "2026-03-09", None, &[]),
            (IdReplySent, "2026-03-12", None, &[]),
        ],
    )?;
    sent_with(
        core,
        "Kestrel Bank",
        "2026-04-01",
        &[
            (Acknowledged, "2026-04-02", Some("TEST-REF-88123"), &[]),
            (Answered, "2026-04-30", None, &[0, 1]),
        ],
    )?;
    sent_with(
        core,
        "Quillfeed",
        "2026-04-01",
        &[(
            Refused,
            "2026-04-22",
            Some("SYNTHETIC: cannot identify you"),
            &[],
        )],
    )?;
    sent_with(
        core,
        "Parcelwise",
        "2026-03-16",
        &[(Extended, "2026-04-01", Some("2026-07-31"), &[])],
    )?;
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

/// D16: R6 from D9 with the assistant on, and an unsent letter that names two rights.
pub(super) fn ai_on(core: &Core) -> Result<(), CoreError> {
    wait_mixed(core)?;
    streamly_letter(core)?;
    core.set_assistant_on(true)?;
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

/// Streamly's first letter, with rights and no details, after Brightcart was sent with some (DR-07).
fn letter_offered(core: &Core) -> Result<(), CoreError> {
    live_in(core, "GB", None)?;
    sent_with(core, "Brightcart", "2026-03-30", &[])?;
    let company = own_company(core, "Streamly", "privacy@streamly.test")?;
    let ctx = core.context(DOWNLINK)?;
    let today = fixed(TODAY);
    let id = downlink::start_request(&ctx, company, today)?;
    downlink::set_rights(
        &ctx,
        id,
        &[downlink::RightId::Access, downlink::RightId::Erasure],
        "",
        today,
    )?;
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

/// A request in a country no law here covers, so it is kept by hand (DR-02).
fn by_hand(core: &Core) -> Result<(), CoreError> {
    residence_uncovered(core)?;
    let company = own_company(core, "Streamly", "privacy@streamly.test")?;
    let ctx = core.context(DOWNLINK)?;
    let id = downlink::start_request(&ctx, company, fixed(TODAY))?;
    downlink::set_rights(&ctx, id, &[downlink::RightId::Access], "", fixed(TODAY))?;
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

/// Streamly's letter for a copy and erasure, filled in and not sent (D16 A5 to A7).
pub(super) fn streamly_letter(core: &Core) -> Result<u32, CoreError> {
    let company = own_company(core, "Streamly", "privacy@streamly.test")?;
    let ctx = core.context(DOWNLINK)?;
    let today = fixed(TODAY);
    let id = downlink::start_request(&ctx, company, today)?;
    let rights = [downlink::RightId::Access, downlink::RightId::Erasure];
    downlink::set_rights(&ctx, id, &rights, "", today)?;
    let details = downlink::Details {
        name: "Rhea Marlow".into(),
        account: "rhea.marlow@example.com".into(),
        reference: String::new(),
    };
    downlink::set_details(&ctx, id, &details, today)?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenarios::build;

    #[test]
    fn the_hand_over_adds_each_new_service_once_and_keeps_no_canary() {
        let (_dir, core) = build("downlink-handover-received");
        let ctx = core.context(DOWNLINK).unwrap();
        let mine = downlink::my_companies(&ctx).unwrap();
        // Bright Kettle and the second Quillpost were already there.
        assert_eq!(mine.len(), 15);
        let from_uplink = mine
            .iter()
            .filter(|company| company.origin == downlink::Origin::Uplink)
            .count();
        assert_eq!(from_uplink, 14);
        let last = downlink::last_handover(&ctx).unwrap().unwrap();
        assert_eq!((last.sent, last.added, last.already), (16, 14, 2));
        let has = |name: &str| mine.iter().find(|company| company.name == name).unwrap();
        assert!(has("Netflix").contact.email.is_some() || has("Netflix").contact.form.is_some());
        assert!(has("GitHub").checked.is_some());
        assert!(has("Nameless Lane").domains.is_empty());
        assert!(has("eBay UK").checked.is_none());
        assert!(has("Not Bright Kettle").checked.is_none());
        assert!(!format!("{mine:?}").contains("DLCANARY"));
    }

    #[test]
    fn companies_picked_has_three_from_the_list_and_one_added_by_hand() {
        let (_dir, core) = build("downlink-companies-picked");
        let ctx = core.context(DOWNLINK).unwrap();
        let mine = downlink::my_companies(&ctx).unwrap();
        assert_eq!(mine.len(), 4);
        let own: Vec<_> = mine
            .iter()
            .filter(|company| company.origin == downlink::Origin::Own)
            .collect();
        assert_eq!(own.len(), 1);
        assert_eq!(own[0].name, "Ashgrove Dental");
    }

    #[test]
    fn the_drafted_letter_is_ready_and_the_sent_one_is_due_a_month_on() {
        let (_dir, core) = build("downlink-letter-drafted");
        let ctx = core.context(DOWNLINK).unwrap();
        let rows = downlink::requests(&ctx, fixed("2026-05-14")).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].letter_ready && rows[0].sent_on.is_none());
        let (_dir, core) = build("downlink-sent-waiting");
        let ctx = core.context(DOWNLINK).unwrap();
        let rows = downlink::requests(&ctx, fixed("2026-05-14")).unwrap();
        assert_eq!(rows[0].due, Some(fixed("2026-05-20")));
    }

    #[test]
    fn the_mixed_wait_has_each_status_the_spec_names() {
        let (_dir, core) = build("downlink-wait-mixed");
        let ctx = core.context(DOWNLINK).unwrap();
        let rows = downlink::requests(&ctx, fixed("2026-05-14")).unwrap();
        let status = |name: &str| rows.iter().find(|row| row.company.name == name).unwrap();
        assert_eq!(status("Brightcart").late_days, Some(14));
        assert_eq!(status("Lumen Ferry").status, downlink::Status::WaitingOnId);
        assert_eq!(
            status("Kestrel Bank").status,
            downlink::Status::AnsweredInPart
        );
        assert_eq!(status("Quillfeed").status, downlink::Status::Refused);
        assert_eq!(status("Parcelwise").due, Some(fixed("2026-06-16")));
    }

    #[test]
    fn downlink_scenarios_open_on_the_day_they_are_built_around() {
        assert_eq!(
            crate::scenarios::today_for("downlink-wait-mixed"),
            Some(TODAY)
        );
        assert_eq!(
            crate::scenarios::today_for("fresh"),
            None,
            "the app on its own uses the real day"
        );
    }

    #[test]
    fn the_follow_up_states_hold_what_d10_and_d11_say() {
        let (_dir, core) = build("downlink-reminder-sent");
        let ctx = core.context(DOWNLINK).unwrap();
        let row = &downlink::requests(&ctx, fixed(TODAY)).unwrap()[0];
        let view = downlink::request(&ctx, row.request.unwrap(), fixed(TODAY)).unwrap();
        assert!(view.follow.can_complain && view.follow.complain_from.unwrap() <= fixed(TODAY));
        let (_dir, core) = build("downlink-complaint-sent");
        let ctx = core.context(DOWNLINK).unwrap();
        let row = &downlink::requests(&ctx, fixed(TODAY)).unwrap()[0];
        let view = downlink::request(&ctx, row.request.unwrap(), fixed(TODAY)).unwrap();
        assert_eq!(
            view.follow.complaint_reference.as_deref(),
            Some("TEST-REG-20417")
        );
        let (_dir, core) = build("downlink-closed-check-due");
        let ctx = core.context(DOWNLINK).unwrap();
        let rows = downlink::requests(&ctx, fixed(TODAY)).unwrap();
        assert!(rows
            .iter()
            .all(|row| row.status == downlink::Status::Closed));
        assert!(rows
            .iter()
            .any(|row| row.check_on == Some(fixed(TODAY).add_days(-2))));
    }

    #[test]
    fn a_fresh_downlink_has_nowhere_set() {
        let (_dir, core) = build("downlink-fresh");
        let ctx = core.context(DOWNLINK).unwrap();
        assert!(downlink::residence(&ctx).unwrap().is_none());
    }

    #[test]
    fn each_residence_point_opens_on_prepare_with_its_place() {
        for (name, country, state, covered) in [
            ("downlink-residence-set", "GB", None, true),
            ("downlink-residence-germany", "DE", Some("DE-BY"), true),
            ("downlink-residence-uncovered", "CH", None, false),
        ] {
            let (_dir, core) = build(name);
            let ctx = core.context(DOWNLINK).unwrap();
            let kept = downlink::residence(&ctx).unwrap().unwrap();
            assert_eq!(
                (kept.country.as_str(), kept.state.as_deref()),
                (country, state),
                "{name}"
            );
            assert_eq!(kept.law.is_some(), covered, "{name}");
            let place = core.journey_place().unwrap().unwrap();
            assert_eq!(place.plugin_id, DOWNLINK, "{name}");
        }
    }
}
