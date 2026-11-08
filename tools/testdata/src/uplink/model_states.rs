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
            name: "gmail-model-cloud",
            about: "As gmail-model-providers, with the stand-in also connected as a cloud service, not yet confirmed. The local model is still the one in use.",
            states: &[],
            build: model_cloud,
        },
        Scenario {
            name: "gmail-model-cloud-default",
            about: "As gmail-model-cloud, with the cloud address confirmed and its model the default.",
            states: &[],
            build: model_cloud_default,
        },
        Scenario {
            name: "gmail-model-remote",
            about: "As gmail-provider-picked, with the assistant on and Ollama at models.lan, another computer the stand-in answers for. Two tool servers: the stand-in here and at tools.lan.",
            states: &[],
            build: model_remote,
        },
        Scenario {
            name: "gmail-model-download-ready",
            about: "As gmail-provider-picked, with the assistant on and the app's model list from the stand-in, whose recommended model download stops at 42%.",
            states: &[],
            build: model_download_ready,
        },
        Scenario {
            name: "gmail-model-local",
            about: "As gmail-provider-picked, with the assistant on and the stand-in's one model downloaded, checked, and in use through its runner.",
            states: &[],
            build: model_local,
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

fn model_cloud(core: &Core) -> Result<(), CoreError> {
    with_model(core, provider_picked)?;
    core.connect_cloud(
        stand_in::ADDRESS,
        stand_in::CLOUD_MODEL,
        stand_in::CLOUD_KEY,
    )?;
    Ok(())
}

fn model_cloud_default(core: &Core) -> Result<(), CoreError> {
    model_cloud(core)?;
    core.confirm_cloud()?;
    let cloud = core
        .find_models()?
        .choices
        .into_iter()
        .find(|choice| choice.cloud)
        .ok_or_else(|| {
            freeorbit_plugin_api::PluginError::Other("the cloud model is listed".into())
        })?;
    core.set_default_model(&cloud.id)?;
    Ok(())
}

fn model_remote(core: &Core) -> Result<(), CoreError> {
    provider_picked(core)?;
    stand_in::start().map_err(freeorbit_plugin_api::PluginError::Other)?;
    core.set_assistant_on(true)?;
    core.set_ollama_address(stand_in::REMOTE_ADDRESS)?;
    core.set_default_model(stand_in::MODEL)?;
    core.connect_tool_server(stand_in::TOOLS)?;
    core.connect_tool_server(stand_in::REMOTE_TOOLS)?;
    stand_in::use_test_hosts(core)
}

fn model_download_ready(core: &Core) -> Result<(), CoreError> {
    provider_picked(core)?;
    core.set_assistant_on(true)?;
    stand_in::use_test_catalog(core, true)
}

/// Download the small model through the app's own download, check, and runner start.
fn model_local(core: &Core) -> Result<(), CoreError> {
    provider_picked(core)?;
    core.set_assistant_on(true)?;
    stand_in::use_test_catalog(core, false)?;
    core.start_model_download(stand_in::LOCAL_MODEL)?;
    let started = std::time::Instant::now();
    loop {
        let status = core.model_status()?;
        if status
            .options
            .iter()
            .any(|model| model.id == stand_in::LOCAL_MODEL && model.downloaded)
        {
            break;
        }
        if let Some(problem) = status.download.as_ref().filter(|download| download.failed) {
            return Err(freeorbit_plugin_api::PluginError::Other(problem.message.clone()).into());
        }
        if started.elapsed() > std::time::Duration::from_secs(60) {
            return Err(freeorbit_plugin_api::PluginError::Other(
                "the stand-in model did not download".into(),
            )
            .into());
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    core.stop_model_runner();
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_model_state_builds() {
        // As the scenario command sets for itself, so the remote names reach the stand-in.
        std::env::set_var("FREEORBIT_TEST_HOSTS", crate::stand_in::TEST_HOSTS);
        for scenario in super::all() {
            // Its runner script starts this tool's CLI, which a test binary is not.
            // The screen run builds it through the CLI.
            if scenario.name == "gmail-model-local" {
                continue;
            }
            let dir = tempfile::tempdir().unwrap();
            let core = crate::open(dir.path()).unwrap();
            (scenario.build)(&core).unwrap_or_else(|err| panic!("{}: {err}", scenario.name));
        }
    }
}
