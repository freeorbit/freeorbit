//! The assistant's states of `optional-ai/states.md`, on today 2026-05-14.
//! The local and cloud models are both played by the stand-in on this
//! computer, which reaches no network (R-DR-85). Quillon Bank's details carry
//! `DLCANARY-D32-2` to `-4`, which no prompt may hold (R-DR-28).

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;
use freeorbit_plugin_api::PluginError;

use downlink::Details;

use crate::downlink::ask::states::{four_drafted_with, hand_edited_letter};
use crate::downlink::shared::companies::named;
use crate::downlink::shared::states::{gb_in_flight, in_flight_with, InFlight};
use crate::downlink::shared::{add, ask, drafted, on_requests, Ask, P_UK};
use crate::downlink::wait::states::form_acked_with;
use crate::scenarios::Scenario;
use crate::stand_in;

/// Downlink's optional ai scenarios, each a state its test-data spec names.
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
            about: "From downlink-ask-four-drafted with the assistant on: Bright Kettle's details read Rhea Marlow DLCANARY-D32-201, rhea.marlow+DLCANARY-D32-202@example.com, and TEST-REF-DLCANARY-D32-203.",
            states: &["downlink-ai-on-drafted"],
            build: ai_on_drafted,
        },
        Scenario {
            name: "downlink-ai-on-local-edited",
            about: "From downlink-ask-four-drafted with the assistant on: Bright Kettle's letter, with Rhea Marlow's plain details, asks for a copy and a correction of SYNTHETIC: DLCANARY-D32-221, with a hand edit carrying DLCANARY-D32-222. Not sent.",
            states: &["downlink-ai-on-local-edited"],
            build: ai_on_local_edited,
        },
        Scenario {
            name: "downlink-ai-on-local-form-acked",
            about: "From downlink-wait-form-acked with the assistant on and the local model played by the stand-in: Larkspur Rail's details are Rhea Marlow's plain ones, with reference TEST-RM-0417.",
            states: &["downlink-ai-on-local-form-acked"],
            build: ai_on_local_form_acked,
        },
        Scenario {
            name: "downlink-ai-on-no-model",
            about: "From downlink-gb-in-flight: the assistant on in app settings, no model downloaded. Quillon Bank answered in part, and Netflix picked with an access letter drafted, not sent.",
            states: &["downlink-ai-on-no-model"],
            build: ai_on_no_model,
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

/// `downlink-ai-on-local`: downlink-gb-in-flight with the assistant on and the local model stand-in.
pub(crate) fn ai_on_local(core: &Core) -> Result<(), CoreError> {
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

/// Rhea Marlow's plain details, with her reference and no canary, which the
/// states frames open on hold.
fn plain_details() -> Details {
    Details {
        name: P_UK.name.into(),
        account: P_UK.email.into(),
        reference: P_UK.reference.into(),
    }
}

/// Bright Kettle's details in `downlink-ai-on-drafted`, carrying DLCANARY-D32-201 to -203.
fn d32_details(mut ask: Ask) -> Ask {
    ask.details = Some(Details {
        name: format!("{} DLCANARY-D32-201", P_UK.name),
        account: "rhea.marlow+DLCANARY-D32-202@example.com".into(),
        reference: "TEST-REF-DLCANARY-D32-203".into(),
    });
    ask
}

/// `downlink-ai-on-drafted`: the assistant on, Bright Kettle's details carrying DLCANARY-D32-201 to -203.
pub(crate) fn ai_on_drafted(core: &Core) -> Result<(), CoreError> {
    four_drafted_with(core, |name, ask| {
        if name == "Bright Kettle" {
            d32_details(ask)
        } else {
            ask
        }
    })?;
    stand_in::point_at(core)
}

/// `downlink-ai-on-local-edited`: Bright Kettle's letter hand-edited, plain details, not sent.
pub(crate) fn ai_on_local_edited(core: &Core) -> Result<(), CoreError> {
    four_drafted_with(core, |name, ask| {
        if name == "Bright Kettle" {
            let ask = Ask {
                details: Some(plain_details()),
                ..ask
            };
            hand_edited_letter(ask, "DLCANARY-D32-221", "DLCANARY-D32-222")
        } else {
            ask
        }
    })?;
    stand_in::point_at(core)
}

fn ai_on_local_form_acked(core: &Core) -> Result<(), CoreError> {
    form_acked_with(core, plain_details())?;
    stand_in::point_at(core)
}

/// The assistant on with no model, so its panel asks for one.
pub(crate) fn ai_on_no_model(core: &Core) -> Result<(), CoreError> {
    gb_in_flight(core)?;
    let netflix = add(core, named("c-netflix"))?;
    ask(core, netflix, drafted(&P_UK))?;
    core.set_assistant_on(true)?;
    on_requests(core)
}
