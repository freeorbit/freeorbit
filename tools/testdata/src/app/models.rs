//! The App's model states, DS-APP-5 in docs/app/test-data/ai-setup.md, and
//! `app-medium` with the hand-over preview that starts from it (DS-APP-3).
//! Each builds on `app-small` and points the assistant at the stand-in model,
//! as Uplink's model states do.

use freeorbit_core::{Core, CoreError};
use freeorbit_plugin_api::PluginError;

use crate::scenarios::Scenario;
use crate::stand_in;

use super::states::small;

const UPLINK: &str = freeorbit_uplink::ID;
const DOWNLINK: &str = freeorbit_downlink::ID;

/// `app-medium`'s size: services and companies beyond `app-small`'s.
pub const MEDIUM_SERVICES: u32 = 300;
pub const MEDIUM_COMPANIES: u32 = 60;

/// The App's model and medium states, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "app-ai-on-no-model",
            about: "app-small with the assistant on and the app's model list from the stand-in; nothing downloaded and no Ollama answering.",
            states: &["app-ai-on-no-model"],
            build: ai_on_no_model,
        },
        Scenario {
            name: "app-model-partial",
            about: "app-ai-on-no-model with the recommended model's download paused partway; the part is kept for the next launch.",
            states: &["app-model-partial"],
            build: model_partial,
        },
        Scenario {
            name: "app-ai-local",
            about: "app-ai-on-no-model with the stand-in's model downloaded, checked, and in use.",
            states: &["app-ai-local"],
            build: ai_local,
        },
        Scenario {
            name: "app-ai-cloud",
            about: "app-ai-local with the stand-in connected as a cloud service, its key in the keychain, not yet confirmed.",
            states: &["app-ai-cloud"],
            build: ai_cloud,
        },
        Scenario {
            name: "app-claude",
            about: "app-ai-local with Claude connected to the stand-in after both confirmations, and nine replies spent over September to November 2026.",
            states: &["app-claude"],
            build: claude,
        },
        Scenario {
            name: "app-ollama-remote",
            about: "app-small with the assistant on and Ollama at models.lan, another computer on my network the stand-in answers for.",
            states: &["app-ollama-remote"],
            build: ollama_remote,
        },
        Scenario {
            name: "app-medium",
            about: "app-small with 300 more services and 60 more companies, three models (the local stand-in, Ollama on models.lan, a cloud service), and two tool servers.",
            states: &["app-medium"],
            build: medium,
        },
        Scenario {
            name: "app-handover-preview",
            about: "app-medium with Uplink used last on Accounts, where Send to Downlink opens the hand-over preview.",
            states: &["app-handover-preview"],
            build: handover_preview,
        },
    ]
}

/// True for the states above, which all turn the assistant on.
pub fn ai_on(name: &str) -> bool {
    all().iter().any(|scenario| scenario.name == name)
}

fn other(text: &str) -> CoreError {
    PluginError::Other(text.into()).into()
}

fn ai_on_no_model(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    core.set_assistant_on(true)?;
    stand_in::use_test_catalog(core, false)
}

/// Pause the held model's download once it is under way, as a quit would.
fn model_partial(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    core.set_assistant_on(true)?;
    stand_in::use_test_catalog(core, true)?;
    core.start_model_download(stand_in::HELD_MODEL)?;
    wait(core, |status| {
        status.download.as_ref().is_some_and(|d| d.percent > 0)
    })?;
    core.pause_all_jobs()
}

fn ai_local(core: &Core) -> Result<(), CoreError> {
    ai_on_no_model(core)?;
    download_local(core)
}

fn ai_cloud(core: &Core) -> Result<(), CoreError> {
    ai_local(core)?;
    stand_in::start().map_err(|err| other(&err))?;
    core.connect_cloud(
        &stand_in::address(),
        stand_in::CLOUD_MODEL,
        stand_in::CLOUD_KEY,
    )?;
    Ok(())
}

/// The Claude test key (DS-APP-5). Test data only.
pub const CLAUDE_KEY: &str = "APPCANARY-key-0003";
/// The spend record's fixed today, 2026-11-14 UTC (R-APP-13).
const TODAY: u64 = 1_794_614_400;
const DAY: u64 = 86_400;

/// `app-claude`: Claude connected through the stand-in, and the spend record:
/// nine replies, three a month, one of November's an estimate.
fn claude(core: &Core) -> Result<(), CoreError> {
    ai_local(core)?;
    stand_in::use_claude(core)?;
    core.connect_claude(CLAUDE_KEY)?;
    let db = freeorbit_core::storage::open_app_db(core.data_dir())?;
    for (days_ago, micros, estimated) in [
        (60, 12_400, false),
        (55, 8_100, false),
        (50, 45_700, false),
        (30, 41_000, false),
        (25, 9_300, false),
        (20, 50_200, false),
        (9, 45_724, false),
        (5, 30_000, true),
        (1, 47_100, false),
    ] {
        freeorbit_core::ai::claude::spend::add(&db, TODAY - days_ago * DAY, micros, estimated)?;
    }
    Ok(())
}

fn ollama_remote(core: &Core) -> Result<(), CoreError> {
    small(core)?;
    stand_in::start().map_err(|err| other(&err))?;
    core.set_assistant_on(true)?;
    core.set_ollama_address(&stand_in::remote_address())?;
    core.set_default_model(stand_in::MODEL)?;
    stand_in::use_test_hosts(core)
}

/// `app-medium`: `app-ai-cloud` with 300 more services and 60 more companies,
/// Ollama on models.lan, two tool servers, and Downlink used last.
pub(crate) fn medium(core: &Core) -> Result<(), CoreError> {
    ai_cloud(core)?;
    let uplink = core.context(UPLINK)?;
    for n in 1..=MEDIUM_SERVICES {
        freeorbit_uplink::add_service(&uplink, &format!("APPMARK-uplink-m{n:04}"))?;
    }
    for n in 1..=MEDIUM_COMPANIES {
        let name = format!("APPMARK-downlink-m{n:04}");
        let email = format!("privacy@appmark-downlink-m{n:04}.test");
        crate::downlink::shared::add_own(core, &name, &email, "", "")?;
    }
    core.set_ollama_address(&stand_in::remote_address())?;
    core.connect_tool_server(&stand_in::tools())?;
    core.connect_tool_server(&stand_in::remote_tools())?;
    stand_in::use_test_hosts(core)?;
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

fn handover_preview(core: &Core) -> Result<(), CoreError> {
    medium(core)?;
    core.set_journey_place(UPLINK, "accounts", "")?;
    Ok(())
}

/// The app's own download of the stand-in's small model, checked, then the runner stopped.
fn download_local(core: &Core) -> Result<(), CoreError> {
    core.start_model_download(stand_in::LOCAL_MODEL)?;
    wait(core, |status| {
        status
            .options
            .iter()
            .any(|model| model.id == stand_in::LOCAL_MODEL && model.downloaded)
    })?;
    core.stop_model_runner();
    Ok(())
}

/// Wait up to a minute for the model status to hold, failing on a failed download.
fn wait(
    core: &Core,
    done: impl Fn(&freeorbit_core::ai::local::models::ModelStatus) -> bool,
) -> Result<(), CoreError> {
    let started = std::time::Instant::now();
    loop {
        let status = core.model_status()?;
        if done(&status) {
            return Ok(());
        }
        if let Some(problem) = status.download.as_ref().filter(|download| download.failed) {
            return Err(other(&problem.message));
        }
        if started.elapsed() > std::time::Duration::from_secs(60) {
            return Err(other("the stand-in model download did not reach its state"));
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenarios::build;

    #[test]
    fn each_model_state_is_as_its_row_says() {
        // As the scenario command sets for itself, so the remote names reach the stand-in.
        std::env::set_var("FREEORBIT_TEST_HOSTS", stand_in::TEST_HOSTS);
        let (_dir, core) = build("app-ai-on-no-model");
        assert!(core.app_state().unwrap().assistant_on);
        assert!(core
            .model_status()
            .unwrap()
            .options
            .iter()
            .all(|m| !m.downloaded));

        let (_dir, core) = build("app-model-partial");
        let status = core.model_status().unwrap();
        assert!(
            status.options.iter().all(|m| !m.downloaded),
            "stopped partway"
        );

        // app-ai-local, app-ai-cloud, and app-medium download through the
        // stand-in's runner, which this tool's CLI starts and a test binary
        // cannot; the screen run builds them through the CLI.

        let (_dir, core) = build("app-ollama-remote");
        assert_eq!(
            core.assistant_settings().unwrap().default_model.as_deref(),
            Some(stand_in::MODEL)
        );
    }
}
