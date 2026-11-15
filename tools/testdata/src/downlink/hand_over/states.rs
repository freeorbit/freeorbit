//! The hand-over's states of `hand-over/states.md`, for `p-uk`. The app
//! stand-in is the plugin's own receive call, given the payload as Uplink
//! would hand it over. `downlink-handover-removed` is on today 2026-05-21.

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;
use freeorbit_plugin_api::Plugin;

use crate::downlink::shared::states::{four_not_sent, lives_gb};
use crate::downlink::shared::{company_id, on_requests, DOWNLINK};
use crate::scenarios::Scenario;

use super::{items, p1, P1_DAY};

/// Downlink's hand over scenarios, each a state its test-data spec names.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "downlink-handover-once",
            about: "From downlink-four-not-sent: P1's eight services from Uplink delivered on 14 May 2026 and received; Fennimore Games asks for a contact.",
            states: &["downlink-handover-once"],
            build: once,
        },
        Scenario {
            name: "downlink-handover-removed",
            about: "From downlink-handover-once: Fennimore Games removed. Today is 21 May 2026, the day P2 arrives.",
            states: &["downlink-handover-removed"],
            build: removed,
        },
        Scenario {
            name: "downlink-handover-no-uplink",
            about: "From downlink-lives-gb, with Uplink not installed: nothing about Uplink is offered.",
            states: &["downlink-handover-no-uplink"],
            build: lives_gb,
        },
    ]
}

/// Deliver a payload's services as of `day`.
pub(crate) fn deliver(
    core: &Core,
    payload: &serde_json::Value,
    day: &str,
) -> Result<(), CoreError> {
    downlink::Downlink::new().handover_receive(
        &core.context(DOWNLINK)?,
        "services",
        "uplink",
        day,
        &items(payload),
    )?;
    Ok(())
}

pub(crate) fn once(core: &Core) -> Result<(), CoreError> {
    four_not_sent(core)?;
    deliver(core, &p1(), P1_DAY)?;
    on_requests(core)
}

fn removed(core: &Core) -> Result<(), CoreError> {
    once(core)?;
    let fennimore = company_id(core, "Fennimore Games")?;
    downlink::remove(
        &core.context(DOWNLINK)?,
        downlink::Target::Company { id: fennimore },
    )?;
    on_requests(core)
}
