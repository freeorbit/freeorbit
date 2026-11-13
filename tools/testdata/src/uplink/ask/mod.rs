//! The `gmail-ask-` states of `assistant/states.md` (D24; GM-05, GM-28,
//! GM-29, GM-30): states that already exist, with AI on and the stand-in
//! model answering D24's scripts from `models/uplink.toml`. `gmail-ask-claude`
//! needs the Claude stand-in, which chunk 37a builds, so it is not here.

pub mod fixtures;

use freeorbit_core::ai::tool_uses::ToolPermission;
use freeorbit_core::{Core, CoreError};
use freeorbit_uplink as gmail;

use crate::scenarios::Scenario;
use crate::stand_in;
use crate::uplink::journey_states::notify_ready;
use crate::uplink::scenarios::{gmail_provider_chosen, scan_complete};
use crate::uplink::updates::own_guides;

const UPLINK: &str = freeorbit_uplink::ID;
/// The line `gmail-ask-notify` adds to the note, which `asst-draft` is keyed on.
pub const NOTE_EDIT: &str = "Ich bin umgezogen. DLPH-D24-NOTE-1";

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-ask-providers",
            about: "As gmail-provider-chosen, with AI on and the stand-in model answering D24's scripts. Type \"Which one should I pick?\" for asst-compare.",
            states: &["gmail-ask-providers"],
            build: |core| with_model(core, gmail_provider_chosen),
        },
        Scenario {
            name: "gmail-ask-why",
            about: "As gmail-scan-complete, with AI on and the stand-in model. Type \"Why is Key Locker here?\" on Key Locker's row for asst-why.",
            states: &["gmail-ask-why"],
            build: |core| with_model(core, scan_complete),
        },
        Scenario {
            name: "gmail-ask-guides",
            about: "As gmail-updates-own-guides, with AI on, the stand-in model, and its search and page reader connected and allowed for Uplink. The app shows the shipped catalog.",
            states: &["gmail-ask-guides"],
            build: ask_guides,
        },
        Scenario {
            name: "gmail-ask-notify",
            about: "As gmail-notify-ready, with AI on and the stand-in model. The note was edited once, so a draft answers asst-draft.",
            states: &["gmail-ask-notify"],
            build: ask_notify,
        },
    ]
}

fn with_model(core: &Core, base: fn(&Core) -> Result<(), CoreError>) -> Result<(), CoreError> {
    base(core)?;
    stand_in::point_at(core)
}

/// Both tool lines allowed for Uplink, so Find and Check run without asking (R-75).
fn ask_guides(core: &Core) -> Result<(), CoreError> {
    with_model(core, own_guides)?;
    stand_in::connect_tools(core)?;
    core.set_tool_use(UPLINK, "search-web", ToolPermission::Allow, None)?;
    core.set_tool_use(UPLINK, "read-page", ToolPermission::Allow, None)?;
    Ok(())
}

fn ask_notify(core: &Core) -> Result<(), CoreError> {
    with_model(core, notify_ready)?;
    let ctx = core.context(UPLINK)?;
    let tell = gmail::tell_state(&ctx, &[])?;
    gmail::tell_set_message(
        &ctx,
        &tell.subject,
        &format!("{}\n\n{NOTE_EDIT}", tell.body),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use freeorbit_core::ai::tool_uses::ToolPermission;
    use freeorbit_uplink as gmail;

    use super::{all, NOTE_EDIT, UPLINK};
    use crate::stand_in::{reply, Script};

    fn built(name: &str) -> (tempfile::TempDir, freeorbit_core::Core) {
        let scenario = all().into_iter().find(|s| s.name == name).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        (scenario.build)(&core).unwrap_or_else(|err| panic!("{name}: {err}"));
        (dir, core)
    }

    #[test]
    fn every_ask_state_builds_with_ai_on_and_the_stand_in() {
        for scenario in all() {
            let (_dir, core) = built(scenario.name);
            let state = core.app_state().unwrap();
            assert!(state.assistant_on, "{}", scenario.name);
        }
    }

    #[test]
    fn the_guides_state_allows_both_tools_and_keeps_the_own_guides() {
        let (_dir, core) = built("gmail-ask-guides");
        let uses = core.tool_uses(UPLINK).unwrap();
        for id in ["search-web", "read-page"] {
            let line = uses.iter().find(|line| line.id == id).unwrap();
            assert_eq!(line.permission, ToolPermission::Allow, "{id}");
        }
        let ctx = core.context(UPLINK).unwrap();
        let guide = gmail::service_guide(&ctx, crate::uplink::updates::NORTHBANK).unwrap();
        assert!(guide.tab("change-email").unwrap().own.is_some());
    }

    #[test]
    fn the_notify_state_keeps_the_edited_note() {
        let (_dir, core) = built("gmail-ask-notify");
        let tell = gmail::tell_state(&core.context(UPLINK).unwrap(), &[]).unwrap();
        assert!(tell.body.ends_with(NOTE_EDIT));
    }

    fn ask(text: &str) -> serde_json::Value {
        serde_json::json!({ "messages": [{ "role": "user", "content": text }] })
    }

    #[test]
    fn each_d24_script_answers_its_own_question_and_leaves_the_others() {
        let script = Script::all().unwrap();
        let said = |text: &str| reply(&script, &ask(text)).to_owned();
        assert!(said("Which one should I pick?").contains("Pick Tuta"));
        assert!(said("Why is Key Locker here?").contains("This should be Finance"));
        let facts = |name: &str, domains: &str, task: &str| {
            format!(
                "Reply with one JSON object.\nService: {name}\nDomains: {domains}\nTask: {task}"
            )
        };
        let clinic = said(&facts(
            "Harbour Clinic",
            "harbour-clinic.test",
            "Change email",
        ));
        let proposal: serde_json::Value = serde_json::from_str(clinic.trim()).unwrap();
        assert_eq!(
            proposal["sections"][0]["steps"].as_array().unwrap().len(),
            3
        );
        assert_eq!(proposal["sources"].as_array().unwrap().len(), 2);
        let mixed = said(&facts(
            "Netflix",
            "mailer.netflix.com, netflix.com",
            "Change email",
        ));
        assert!(mixed.contains("javascript:") && mixed.contains("@evil.invalid"));
        // D17's Netflix, with no mailer.netflix.com, keeps its own answer.
        let d17 = said(&facts("Netflix", "accounts.netflix.com", "Change email"));
        assert!(!d17.contains("DLPH-D24"));
        assert!(said(&facts("Odd Sender", "odd-sender.test", "Change email")).contains("..."));
        assert!(said(&facts("Etsy", "etsy.com", "Close loyalty card")).contains("Close card"));
        let draft = said(&format!("Write the text now.\n{NOTE_EDIT}"));
        assert!(draft.contains("mara.lindqvist@newmail.example.net"));
        for canary in ["DLPH-D23-CANARY", "DLPH-CANARY"] {
            for line in &script.answers {
                assert!(!line.reply.contains(canary), "{canary}");
            }
        }
    }
}
