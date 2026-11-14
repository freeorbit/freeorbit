//! Prepare's states of `prepare/states.md`, on today 2026-05-14.
//! `downlink-list-v2-arrived` is not built: the plugin has no call that
//! loads a company list in place of the shipped one (R-DR-33), so v2 cannot
//! arrive. Its list files are fixtures instead.

use freeorbit_core::{Core, CoreError};

use downlink::SentBy;
use freeorbit_downlink as downlink;

use crate::downlink::shared::companies::{named, MOSS};
use crate::downlink::shared::states::{four_not_sent, lives_de_by, one_sent_gb};
use crate::downlink::shared::{add, ask, company_id, drafted, on_requests, sent, P_EU, P_UK};
use crate::scenarios::Scenario;

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "downlink-de-by-sent",
            about: "From downlink-lives-de-by: an access request to Bücherwurm sent by email on 20 Apr 2026 under GDPR, and a Not sent access request to Bright Kettle.",
            states: &["downlink-de-by-sent"],
            build: de_by_sent,
        },
        Scenario {
            name: "downlink-hand-sent",
            about: "From downlink-four-not-sent: an access request to Moss & Pike, typed by hand, sent by email on 20 Apr 2026, its letter as sent carrying DLCANARY-D21-1.",
            states: &["downlink-hand-sent"],
            build: hand_sent,
        },
        Scenario {
            name: "downlink-where-mixed-letters",
            about: "From downlink-one-sent-gb: Larkspur Rail's access letter drafted and unedited, and Hollin & Daughters' letter edited, holding DLCANARY-D19-2.",
            states: &["downlink-where-mixed-letters"],
            build: where_mixed_letters,
        },
    ]
}

pub(crate) fn wurm_sent(core: &Core) -> Result<(), CoreError> {
    lives_de_by(core)?;
    let wurm = add(core, named("c-wurm"))?;
    ask(core, wurm, sent(&P_EU, "2026-04-20", SentBy::Email))?;
    on_requests(core)
}

fn de_by_sent(core: &Core) -> Result<(), CoreError> {
    wurm_sent(core)?;
    let bright = add(core, named("c-bright"))?;
    ask(core, bright, drafted(&P_EU))?;
    on_requests(core)
}

pub(crate) fn hand_sent(core: &Core) -> Result<(), CoreError> {
    four_not_sent(core)?;
    let request = sent(&P_UK, "2026-04-20", SentBy::Email).added("DLCANARY-D21-1");
    ask(core, company_id(core, MOSS.name)?, request)?;
    on_requests(core)
}

fn where_mixed_letters(core: &Core) -> Result<(), CoreError> {
    one_sent_gb(core)?;
    ask(core, company_id(core, "Larkspur Rail")?, drafted(&P_UK))?;
    let edited = drafted(&P_UK).added("Please answer by email. DLCANARY-D19-2");
    ask(core, company_id(core, "Hollin & Daughters")?, edited)?;
    on_requests(core)
}
