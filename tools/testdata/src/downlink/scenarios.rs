//! Downlink's journey points, from the spec's Journey states. Each is built
//! through core and plugin calls, never raw SQL.

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;

use crate::scenarios::Scenario;

const DOWNLINK: &str = downlink::ID;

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
