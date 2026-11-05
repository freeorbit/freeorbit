//! Downlink's journey points, from the spec's Journey states. Each is built
//! through core and plugin calls, never raw SQL.

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;

use crate::scenarios::Scenario;

const DOWNLINK: &str = downlink::ID;

/// The day every Downlink scenario is built around. Sent requests are dated
/// from it, so one is late, one waits, and one is answered on this day.
pub const TODAY: &str = "2026-05-14";

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "downlink-fresh",
            about: "Downlink installed, nothing set. The overview opens on Where you live (D1).",
            build: fresh,
        },
        Scenario {
            name: "downlink-residence-set",
            about: "Lives in the United Kingdom, no companies yet (residence-set-no-companies).",
            build: residence_set,
        },
        Scenario {
            name: "downlink-residence-germany",
            about: "Lives in Germany, Bavaria, no companies yet (residence-germany-state).",
            build: residence_germany,
        },
        Scenario {
            name: "downlink-companies-picked",
            about: "Lives in the United Kingdom, with three companies from the list and one added by hand (companies-picked).",
            build: companies_picked,
        },
        Scenario {
            name: "downlink-letter-drafted",
            about: "The UK, with a company added by hand and an access letter filled in, not sent (letter-drafted-unsent).",
            build: letter_drafted,
        },
        Scenario {
            name: "downlink-sent-waiting",
            about: "The UK, with one access request sent by email on 20 Apr 2026, due 20 May 2026 (sent-waiting).",
            build: sent_waiting,
        },
        Scenario {
            name: "downlink-wait-mixed",
            about: "The UK, with requests sent in spring 2026: one late, one waiting on ID with the reply sent, one answered in part, one refused, and one extended past the law (D9, D10).",
            build: wait_mixed,
        },
        Scenario {
            name: "downlink-residence-uncovered",
            about:
                "Lives in Switzerland, which is not covered: records by hand (residence-uncovered).",
            build: residence_uncovered,
        },
    ]
}

fn fresh(core: &Core) -> Result<(), CoreError> {
    crate::scenarios::fresh(core)?;
    core.install(DOWNLINK, &[])
}

fn live_in(core: &Core, country: &str, state: Option<&str>) -> Result<(), CoreError> {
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

fn own_company(core: &Core, name: &str, email: &str) -> Result<u32, CoreError> {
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

fn fixed(text: &str) -> downlink::Date {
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
    let company = own_company(
        core,
        name,
        &format!("privacy@{}.test", name.to_lowercase().replace(' ', "")),
    )?;
    let ctx = core.context(DOWNLINK)?;
    let today = fixed("2026-05-14");
    let id = downlink::start_request(&ctx, company, fixed(sent))?;
    downlink::set_rights(&ctx, id, &[downlink::RightId::Access], "", fixed(sent))?;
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
        };
        downlink::mark(&ctx, id, &mark, today)?;
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn build(name: &str) -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        let scenario = all().into_iter().find(|s| s.name == name).unwrap();
        (scenario.build)(&core).unwrap();
        (dir, core)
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
