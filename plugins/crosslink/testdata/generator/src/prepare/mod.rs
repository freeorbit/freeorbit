//! The Prepare states of `prepare.md` and `codes.md`, each built through core
//! and plugin calls, never raw SQL.

use freeorbit_core::{Core, CoreError};
use freeorbit_crosslink as crosslink;

use crate::personas::{Persona, OREN, TAMSIN, TODAY};
use crate::Scenario;

const ID: &str = crosslink::ID;

/// Crosslink on, nothing ticked, opening on the overview.
pub fn fresh(core: &Core) -> Result<(), CoreError> {
    crate::testkit::fresh(core)?;
    core.install(ID, &[])?;
    Ok(())
}

fn ticked(core: &Core, persona: &Persona) -> Result<(), CoreError> {
    fresh(core)?;
    let ctx = core.context(ID)?;
    ctx.start_journey()?;
    for source in persona.sources {
        crosslink::add_source(&ctx, source.product, Some(source.name), TODAY)?;
    }
    core.set_journey_place(ID, "prepare", "")?;
    Ok(())
}

fn manager_set_up(core: &Core, persona: &Persona) -> Result<(), CoreError> {
    ticked(core, persona)?;
    let ctx = core.context(ID)?;
    crosslink::pick_manager(&ctx, persona.manager, None)?;
    crosslink::mark_set_up(&ctx, Some(TODAY))?;
    core.set_journey_place(ID, "prepare", "")?;
    Ok(())
}

fn pw_ticked(core: &Core) -> Result<(), CoreError> {
    ticked(core, &TAMSIN)
}

fn pw_manager_picked(core: &Core) -> Result<(), CoreError> {
    ticked(core, &TAMSIN)?;
    let ctx = core.context(ID)?;
    crosslink::pick_manager(&ctx, TAMSIN.manager, None)?;
    core.set_journey_place(ID, "prepare", "")?;
    Ok(())
}

fn pw_manager_set_up(core: &Core) -> Result<(), CoreError> {
    manager_set_up(core, &TAMSIN)
}

fn pw_mac_manager_set_up(core: &Core) -> Result<(), CoreError> {
    manager_set_up(core, &OREN)
}

/// Prepare done: the manager set up and Ente Auth chosen for codes.
pub fn pw_prepared(core: &Core) -> Result<(), CoreError> {
    manager_set_up(core, &TAMSIN)?;
    let ctx = core.context(ID)?;
    crosslink::pick_codes(&ctx, TAMSIN.codes_to)?;
    Ok(())
}

/// Crosslink's Prepare scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "pw-fresh",
            about: "Crosslink installed and nothing ticked. The overview says what the plugin does, and Prepare is suggested on Where your sign-ins are.",
            states: &["pw-fresh"],
            build: fresh,
        },
        Scenario {
            name: "pw-ticked",
            about: "Tamsin Vale's six sources ticked and named: Chrome twice, Edge, an Android phone, Google Authenticator, and Authy. No manager picked.",
            states: &["pw-ticked"],
            build: pw_ticked,
        },
        Scenario {
            name: "pw-manager-picked",
            about: "From pw-ticked: Bitwarden picked, set-up not marked. Opens on Set it up.",
            states: &["pw-manager-picked"],
            build: pw_manager_picked,
        },
        Scenario {
            name: "pw-manager-set-up",
            about: "From pw-manager-picked: Bitwarden marked set up; where codes go not chosen. Opens on Where codes go.",
            states: &["pw-manager-set-up"],
            build: pw_manager_set_up,
        },
        Scenario {
            name: "pw-mac-manager-set-up",
            about: "Oren Lisk's six sources ticked, KeePassXC picked and set up; where codes go not chosen. Opens on Where codes go.",
            states: &["pw-mac-manager-set-up"],
            build: pw_mac_manager_set_up,
        },
        Scenario {
            name: "pw-prepared",
            about: "From pw-manager-set-up: Ente Auth chosen for codes, so Prepare is done and Move is suggested.",
            states: &["pw-prepared"],
            build: pw_prepared,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::build;
    use crosslink::{Block, PrepareStep, State};

    fn overview(core: &Core) -> crosslink::Overview {
        crosslink::overview(&core.context(ID).unwrap()).unwrap()
    }

    #[test]
    fn each_prepare_state_suggests_its_next_step() {
        let cases = [
            ("pw-fresh", State::NotStarted, Some(PrepareStep::Sources)),
            ("pw-ticked", State::InProgress, Some(PrepareStep::Manager)),
            (
                "pw-manager-picked",
                State::InProgress,
                Some(PrepareStep::Setup),
            ),
            (
                "pw-manager-set-up",
                State::InProgress,
                Some(PrepareStep::Codes),
            ),
            (
                "pw-mac-manager-set-up",
                State::InProgress,
                Some(PrepareStep::Codes),
            ),
            ("pw-prepared", State::Done, None),
        ];
        for (name, state, next) in cases {
            let (_dir, core) = build(name);
            let view = overview(&core);
            assert_eq!(
                (view.prepare.state, view.prepare.next),
                (state, next),
                "{name}"
            );
        }
        let (_dir, core) = build("pw-prepared");
        assert_eq!(overview(&core).next.block, Block::Move);
    }

    #[test]
    fn every_name_the_plugin_keeps_carries_a_marker() {
        // R-PW-03
        let (_dir, core) = build("pw-ticked");
        let sources = crosslink::sources(&core.context(ID).unwrap()).unwrap();
        assert_eq!(sources.len(), 6);
        assert!(sources.iter().all(|s| s.name.contains("PWMARK-")));
    }
}
