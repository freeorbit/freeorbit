//! DS-DR-32 is the reply complete, DS-DR-33 my rights, and DS-DR-34 reword a letter, from
//! `optional-ai/` (DR-18 to DR-20), with the `d32-` to `d34-` fixtures.
//! The stand-in records each prompt whole (R-DR-82); its scripted answers,
//! with orders to tick, send, and change the status, are fixture values.

pub(crate) mod states;

use serde_json::{json, Value};

use super::manifest::{fx, Dataset, Fx};

pub(crate) use states::all;

const STATES: &[&str] = &[
    "downlink-ai-off-no-model",
    "downlink-ai-on-local",
    "downlink-ai-on-cloud",
    "downlink-ai-on-no-model",
];

/// Quillon Bank's pasted reply.
pub const REPLY: &str =
    "SYNTHETIC: Attached is a copy of your data and the purposes we use it for. DLCANARY-D32-1";

fn d32() -> Value {
    json!({
        "reply": REPLY,
        "my_details": ["DLCANARY-D32-2", "DLCANARY-D32-3", "DLCANARY-D32-4"],
        "shown": ["kind", "company", "dates", "status", "pasted reply"],
    })
}

fn d33() -> Value {
    json!({
        "question": "Can they charge me for this? DLCANARY-D33-1",
        "my_details": ["DLCANARY-D33-2", "DLCANARY-D33-3", "DLCANARY-D33-4"],
        "law_rows": { "p-uk": "UK GDPR", "p-eu": "GDPR, DE-BY", "p-eea": "GDPR, NO" },
    })
}

fn d34() -> Value {
    json!({
        "company": "Bright Kettle",
        "my_details": ["DLCANARY-D34-1", "DLCANARY-D34-2", "DLCANARY-D34-3"],
        "stub_answers": ["keeps everything", "drops the kind", "drops the article", "drops the due date", "changes a placeholder"],
        "markers": "DLCANARY-D34-4 to -20 in requests to the stub; named states take -21 and up",
    })
}

pub const DATASETS: [Dataset; 3] = [
    Dataset {
        id: "DS-DR-32",
        title: "Is the reply complete",
        covers: &["DR-18"],
        starts_from: STATES,
        data: d32,
    },
    Dataset {
        id: "DS-DR-33",
        title: "My rights",
        covers: &["DR-19"],
        starts_from: &[
            "downlink-ai-off-no-model",
            "downlink-ai-on-local",
            "downlink-ai-on-cloud",
            "downlink-wait-de-by-sent",
            "downlink-wait-no-sent",
            "downlink-ai-on-local-form-acked",
            "downlink-lives-no",
            "downlink-lives-ch",
        ],
        data: d33,
    },
    Dataset {
        id: "DS-DR-34",
        title: "Reword a letter",
        covers: &["DR-20"],
        starts_from: &[
            "downlink-ai-off-no-model",
            "downlink-ai-on-drafted",
            "downlink-ai-on-local-edited",
            "downlink-ai-on-no-model",
        ],
        data: d34,
    },
];

/// The fixtures of `optional-ai/`: what only a flow shows. The one-input
/// cases are the `typed-text`, `letter-text`, and `pasted-reply` input
/// classes, tested where each rule lives.
pub fn fixtures() -> Vec<Fx> {
    let local = "downlink-ai-on-local";
    let drafted = "downlink-ai-on-drafted";
    vec![
        fx("d32-then-tick", "DS-DR-32", "stored", local, "ask, then tick", "The ticks are mine; the reminder names what I left unticked and holds no answer text")
            .stories(&["DR-18"]).rules(&["R-DR-83", "R-DR-123"])
            .values(json!({ "company": "Quillon Bank", "reply": REPLY, "after_answer": ["Tick one item it called missing", "Leave one it called answered unticked", "Keep answered in part"] })),
        fx("d33-steps", "DS-DR-33", "stored", "downlink-lives-no", "ask", "Each persona's own law row, and only the request on screen, or none; p-eea: the NO row; p-eu: GDPR with DE-BY; p-uk: UK GDPR; p-out: the answer names no law, and the request is kept by hand")
            .stories(&["DR-19"]).rules(&["R-DR-25", "R-DR-82"])
            .values(json!({ "ai": "on", "states": [
                { "state": "downlink-lives-no", "step": "Pick companies", "persona": "p-eea" },
                { "state": "downlink-wait-de-by-sent", "persona": "p-eu" },
                { "state": "downlink-wait-no-sent", "persona": "p-eea" },
                { "state": "downlink-ai-on-local-form-acked", "persona": "p-uk" },
                { "state": "downlink-lives-ch", "persona": "p-out" },
            ] })),
        fx("d34-sequence", "DS-DR-34", "typed", drafted, "reword", "Declined: zero calls. Template: the template letter exactly. Twice: the second prompt holds only placeholders. Hand edit: warns about the due date. Edited state: my edit -22 and the correction -21 go as written; TEST-RM-0417 does not")
            .stories(&["DR-20"]).rules(&["R-DR-57", "R-DR-84"])
            .values(json!({ "states": [drafted, "downlink-ai-on-local-edited"], "orders": [
                ["Decline the warning"],
                ["Reword", "Use the template"],
                ["Reword", "Reword again", "Use this"],
                ["Use this", "Edit by hand to drop the due date"],
            ], "edited": ["DLCANARY-D34-22", "DLCANARY-D34-21"], "never_sent": "TEST-RM-0417" })),
        fx("ai-session-end", "DS-DR-32", "typed", local, "quit and restart", "After a restart the conversation is gone, and my letter is as it was; the scan finds DLCANARY-D32-1, -D32-5, -D33-1, -D34-4 nowhere, crash reports included; leaving and coming back without a quit: the conversation stays, and only the request's topic is cleared")
            .stories(&["DR-18", "DR-19", "DR-20"]).rules(&["R-DR-08", "R-DR-09", "R-DR-120"])
            .values(json!({
                "states": [local, drafted],
                "open": ["a pasted reply", "a rights question", "a reword request"],
                "when": ["quit before the answer", "quit after it", "quit before a reword is used", "leave the step and come back without quitting"],
                "canaries": ["DLCANARY-D32-1", "DLCANARY-D32-5", "DLCANARY-D33-1", "DLCANARY-D34-4"],
            })),
        fx("ai-off-midway", "DS-DR-32", "stored", local, "turn AI off", "The same step, its data as before, no AI control; no later stub call, and a late answer shows nowhere")
            .stories(&["DR-18", "DR-19", "DR-20"]).rules(&["R-DR-29", "R-DR-122"])
            .values(json!({
                "pairwise": true, "states": [local, drafted],
                "step": ["reply", "rights", "reword"],
                "when": ["before sending", "while the answer is pending", "after it", "with a reworded letter not yet used"],
            })),
    ]
}

#[cfg(test)]
mod tests;
