//! Journey points with the assistant answering, added for chunk 35f. Each is
//! a state that already exists, pointed at the stand-in model, so a screen's
//! Reach can ask and the model's answer is on screen.

use freeorbit_core::{Core, CoreError};

use super::frame_states::{guide_own_updated, provider_picked};
use super::journey_states::{ai_on_checklist, notify_ready};
use super::proposals::guide_assistant_ready;
use crate::scenarios::Scenario;
use crate::stand_in;

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-model-providers",
            about: "As gmail-provider-picked, with the stand-in model answering.",
            states: &[],
            build: |core| with_model(core, provider_picked),
        },
        Scenario {
            name: "gmail-model-checklist",
            about: "As gmail-ai-on-checklist, with the stand-in model answering.",
            states: &[],
            build: |core| with_model(core, ai_on_checklist),
        },
        Scenario {
            name: "gmail-model-guides",
            about: "As gmail-guide-assistant-ready, with the stand-in model answering and its search and page reader on Ask each time.",
            states: &[],
            build: model_guides,
        },
        Scenario {
            name: "gmail-model-own-guide",
            about: "As gmail-guide-own-updated, with the stand-in model answering and its search and page reader on Ask each time.",
            states: &[],
            build: |core| {
                with_model(core, guide_own_updated)?;
                stand_in::connect_tools(core)
            },
        },
        Scenario {
            name: "gmail-model-notify",
            about: "As gmail-notify-ready, with the stand-in model answering.",
            states: &[],
            build: |core| with_model(core, notify_ready),
        },
    ]
}

fn with_model(core: &Core, base: fn(&Core) -> Result<(), CoreError>) -> Result<(), CoreError> {
    base(core)?;
    stand_in::point_at(core)
}

fn model_guides(core: &Core) -> Result<(), CoreError> {
    with_model(core, guide_assistant_ready)?;
    stand_in::connect_tools(core)
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_model_state_builds() {
        for scenario in super::all() {
            let dir = tempfile::tempdir().unwrap();
            let core = crate::open(dir.path()).unwrap();
            (scenario.build)(&core).unwrap_or_else(|err| panic!("{}: {err}", scenario.name));
        }
    }
}
