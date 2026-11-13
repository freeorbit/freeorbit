//! The assistant's states of `optional-ai/states.md`, on today 2026-05-14.
//! The local and cloud models are both played by the stand-in on this
//! computer, which reaches no network (R-85). Quillon Bank's details carry
//! `DLCANARY-D32-2` to `-4`, which no prompt may hold (R-28).

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;
use freeorbit_plugin_api::PluginError;

use downlink::Details;

use crate::downlink::ask::states::four_drafted_with;
use crate::downlink::shared::states::{in_flight_with, InFlight};
use crate::downlink::shared::P_UK;
use crate::scenarios::Scenario;
use crate::stand_in;

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "downlink-ai-off-no-model",
            about: "From downlink-gb-in-flight: the assistant off in app settings and no model downloaded. Quillon Bank's details carry DLCANARY-D32-2 to -4.",
            states: &["downlink-ai-off-no-model"],
            build: ai_off,
        },
        Scenario {
            name: "downlink-ai-on-local",
            about: "From downlink-gb-in-flight: the assistant on, with a local model played by the stand-in.",
            states: &["downlink-ai-on-local"],
            build: ai_on_local,
        },
        Scenario {
            name: "downlink-ai-on-cloud",
            about: "From downlink-gb-in-flight: the assistant on, with a cloud model chosen in settings, played by the stand-in on this computer.",
            states: &["downlink-ai-on-cloud"],
            build: ai_on_cloud,
        },
        Scenario {
            name: "downlink-ai-on-drafted",
            about: "From downlink-ask-four-drafted with the assistant on: Bright Kettle's details read Rhea Marlow DLCANARY-D34-1, rhea.marlow+DLCANARY-D34-2@example.com, and TEST-REF-DLCANARY-D34-3.",
            states: &["downlink-ai-on-drafted"],
            build: ai_on_drafted,
        },
    ]
}

fn in_flight(core: &Core) -> Result<(), CoreError> {
    in_flight_with(
        core,
        InFlight {
            quillon_details: Some(Details {
                name: "Rhea Marlow DLCANARY-D32-2".into(),
                account: "rhea.marlow+DLCANARY-D32-3@example.com".into(),
                reference: "TEST-REF-DLCANARY-D32-4".into(),
            }),
            ..InFlight::default()
        },
    )
}

fn ai_off(core: &Core) -> Result<(), CoreError> {
    in_flight(core)?;
    core.set_assistant_on(false)?;
    Ok(())
}

fn ai_on_local(core: &Core) -> Result<(), CoreError> {
    in_flight(core)?;
    stand_in::point_at(core)
}

fn ai_on_cloud(core: &Core) -> Result<(), CoreError> {
    ai_on_local(core)?;
    core.connect_cloud(
        stand_in::ADDRESS,
        stand_in::CLOUD_MODEL,
        stand_in::CLOUD_KEY,
    )?;
    core.confirm_cloud()?;
    let cloud = core
        .find_models()?
        .choices
        .into_iter()
        .find(|choice| choice.cloud)
        .ok_or_else(|| PluginError::Other("the cloud model is listed".into()))?;
    core.set_default_model(&cloud.id)?;
    Ok(())
}

fn ai_on_drafted(core: &Core) -> Result<(), CoreError> {
    four_drafted_with(core, |name, mut ask| {
        if name == "Bright Kettle" {
            ask.details = Some(Details {
                name: format!("{} DLCANARY-D34-1", P_UK.name),
                account: "rhea.marlow+DLCANARY-D34-2@example.com".into(),
                reference: "TEST-REF-DLCANARY-D34-3".into(),
            });
        }
        ask
    })?;
    stand_in::point_at(core)
}
