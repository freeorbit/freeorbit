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
    downlink::start_journey(&ctx)?;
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
