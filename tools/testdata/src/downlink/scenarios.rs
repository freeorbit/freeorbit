//! Downlink's journey points, from the spec's Journey states, gathered from
//! each flow area's module. Each is built through core and plugin calls,
//! never raw SQL.

use crate::scenarios::Scenario;

/// The day every Downlink scenario is built around (`shared::TODAY`).
pub const TODAY: &str = super::shared::TODAY;

/// The day a scenario opens on: today, or P2's day for the state built for it.
pub fn today(name: &str) -> &'static str {
    if name == "downlink-handover-removed" {
        super::hand_over::P2_DAY
    } else {
        TODAY
    }
}

/// Every Downlink scenario, gathered from its flow areas' state lists.
pub fn all() -> Vec<Scenario> {
    let mut list = vec![Scenario {
        name: "downlink-fresh",
        about: "Downlink installed, nothing set: where I live is not set and there are no companies. The overview says what the plugin does and opens on Where you live (DS-DR-17).",
        states: &["downlink-fresh"],
        build: super::shared::fresh,
    }];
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::downlink::shared::DOWNLINK;
    use crate::scenarios::build;
    use freeorbit_downlink as downlink;

    #[test]
    fn downlink_scenarios_open_on_the_day_they_are_built_around() {
        assert_eq!(
            crate::scenarios::today_for("downlink-gb-in-flight"),
            Some(TODAY)
        );
        assert_eq!(
            crate::scenarios::today_for("fresh"),
            None,
            "the app on its own uses the real day"
        );
    }

    #[test]
    fn every_downlink_scenario_has_uplink_installed_above_it() {
        let names: Vec<&str> = all()
            .into_iter()
            .map(|s| s.name)
            .filter(|name| *name != "downlink-large-mix")
            .collect();
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        std::thread::scope(|scope| {
            for start in 0..threads {
                let names = &names;
                scope.spawn(move || {
                    for name in names.iter().skip(start).step_by(threads) {
                        let (_dir, core) = build(name);
                        let installed: Vec<String> = core
                            .plugins()
                            .unwrap()
                            .into_iter()
                            .filter(|p| p.installed && p.enabled)
                            .map(|p| p.manifest.id)
                            .collect();
                        assert_eq!(installed, [freeorbit_uplink::ID, DOWNLINK], "{name}");
                    }
                });
            }
        });
    }

    #[test]
    fn a_fresh_downlink_has_nowhere_set() {
        let (_dir, core) = build("downlink-fresh");
        let ctx = core.context(DOWNLINK).unwrap();
        assert!(downlink::residence(&ctx).unwrap().is_none());
    }

    #[test]
    fn each_residence_point_opens_on_prepare_with_its_place() {
        // R-DR-23
        for (name, country, state, covered) in [
            ("downlink-lives-gb", "GB", None, true),
            ("downlink-lives-de-by", "DE", Some("DE-BY"), true),
            ("downlink-lives-ch", "CH", None, false),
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
