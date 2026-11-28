//! Suggest categories (GM-42): Claude places the services our list and the
//! user have not, from each one's name and domains only. Nothing is sent
//! until the user confirms; each answer is marked as the assistant's until
//! they confirm it or move the service.

use std::collections::BTreeMap;
use std::num::NonZeroU64;
use std::sync::atomic::AtomicBool;

use freeorbit_plugin_api::{JobRun, PluginContext, PluginError, WebTaskError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::services::placement::CategorySource;
use crate::services::scan::FoundService;
use crate::services::store::Shown;

pub mod reply;
pub mod request;

use request::{Sent, PER_REQUEST};

pub const JOB_KIND: &str = "suggest-categories";
pub const JOB_TITLE: &str = "Suggesting categories";
/// One request's estimate, and the most it may cost (D-GM-214). Measured
/// 2026-11-27 against Claude: 23 synthetic services cost 1.2 cents with one
/// answer back. A full 50 adds about 1,250 tokens out and 650 in, about 2.3
/// cents more, so 3 cents is the estimate and 6 the worst case.
pub const ESTIMATE_CENTS_PER_REQUEST: u32 = 3;
pub const MOST_CENTS_PER_REQUEST: u32 = 6;
const CAP_MICROS_PER_REQUEST: u64 = MOST_CENTS_PER_REQUEST as u64 * 10_000;

/// One service as the confirmation lists it: what is sent, and nothing else.
/// The start gets the list back, so a run sends only what was shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SuggestService {
    /// The row's key, so a row found after the list was read is not sent
    /// (SEC-117). Not shown itself.
    pub organization: String,
    pub name: String,
    pub domains: Vec<String>,
}

/// What the confirmation shows before anything is sent (GM-42.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SuggestPreview {
    pub services: Vec<SuggestService>,
    #[specta(type = specta_typescript::Number)]
    pub requests: u32,
    #[specta(type = specta_typescript::Number)]
    pub estimate_cents: u32,
    /// The most the run can cost: core stops each request at its share, so
    /// no run passes it (SEC-098). There is no cap to set (D-GM-219).
    #[specta(type = specta_typescript::Number)]
    pub most_cents: u32,
}

/// Whether a row goes: not placed by our list or the user, with no
/// suggestion yet (D-GM-191, D-GM-209), and not added by name (D-GM-210).
fn goes(row: &FoundService) -> bool {
    !row.added
        && matches!(
            row.category_source,
            CategorySource::Mail | CategorySource::None
        )
}

/// The services a run sends, in the checklist's order.
fn pending(ctx: &PluginContext) -> Result<Vec<Sent>, PluginError> {
    let (rows, _) = crate::services::scan::load_visible(ctx)?;
    Ok(rows
        .iter()
        .filter(|row| goes(row))
        .map(|row| {
            // A merged row's domains are its parts' (GM-43).
            let domains = if row.parts.is_empty() {
                vec![row.organization.clone()]
            } else {
                row.parts.clone()
            };
            Sent::new(&row.organization, &row.name, domains)
        })
        .collect())
}

fn requests(services: usize) -> u32 {
    services.div_ceil(PER_REQUEST) as u32
}

/// What a run would send, and its estimate. Nothing is sent.
pub fn preview(ctx: &PluginContext) -> Result<SuggestPreview, PluginError> {
    let sent = pending(ctx)?;
    let requests = requests(sent.len());
    Ok(SuggestPreview {
        services: sent
            .into_iter()
            .map(|sent| SuggestService {
                organization: sent.key,
                name: sent.name,
                domains: sent.domains,
            })
            .collect(),
        requests,
        estimate_cents: requests * ESTIMATE_CENTS_PER_REQUEST,
        most_cents: requests * MOST_CENTS_PER_REQUEST,
    })
}

/// What the confirmation listed of a service, as the run keeps it (SEC-119).
impl From<&SuggestService> for Shown {
    fn from(service: &SuggestService) -> Self {
        Self {
            name: service.name.clone(),
            domains: service.domains.clone(),
        }
    }
}

/// What a row still waiting would send, to keep as shown once it matches.
impl From<Sent> for Shown {
    fn from(sent: Sent) -> Self {
        Self {
            name: sent.name,
            domains: sent.domains,
        }
    }
}

/// Whether a row still waiting is sent as the confirmation showed it: the
/// same name and domains, so a part merged in since is never sent unseen
/// (SEC-119).
fn as_shown(sent: &Sent, shown: &BTreeMap<String, Shown>) -> bool {
    shown
        .get(&sent.key)
        .is_some_and(|shown| shown.name == sent.name && shown.domains == sent.domains)
}

/// Keep the services the confirmation listed that are still waiting and
/// unchanged, with what it showed of each, as the run's, and say how many
/// requests it sends, for the shell's one yes (D-GM-119). A row that came
/// after the confirmation (SEC-117), or whose name or domains changed since
/// (SEC-119), is never sent. Refused when there is nothing to send.
pub fn start(ctx: &PluginContext, listed: &[SuggestService]) -> Result<u32, PluginError> {
    let listed: BTreeMap<String, Shown> = listed
        .iter()
        .map(|service| (service.organization.clone(), Shown::from(service)))
        .collect();
    let kept: BTreeMap<String, Shown> = pending(ctx)?
        .into_iter()
        .filter(|sent| as_shown(sent, &listed))
        .map(|sent| (sent.key.clone(), Shown::from(sent)))
        .collect();
    if kept.is_empty() {
        return Err(PluginError::Other(
            "Every service is placed already: nothing to suggest.".into(),
        ));
    }
    ctx.with_tx(|conn| Ok(crate::services::store::keep_run_services(conn, &kept)?))?;
    Ok(requests(kept.len()))
}

/// The run's services still waiting, in the checklist's order: the ones its
/// confirmation listed, less those answered before a pause (SEC-117) and
/// those a scan changed since (SEC-119).
fn run_pending(ctx: &PluginContext) -> Result<Vec<Sent>, PluginError> {
    let kept = ctx.with_db(|conn| Ok(crate::services::store::run_services(conn)?))?;
    Ok(pending(ctx)?
        .into_iter()
        .filter(|sent| as_shown(sent, &kept))
        .collect())
}

/// Send the run's waiting services, 50 a request, one request at a time, keeping
/// each valid answer as it comes (GM-42). A request that fails leaves its
/// services as they were and is not retried (GM-42.7). Claude off, the
/// assistant off, or the account refused ends the run, so nothing more is
/// sent (GM-42.14). A pause stops between requests.
pub fn run(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let sent = run_pending(ctx)?;
    let total = sent.len() as u64;
    let stop = AtomicBool::new(false);
    let cap = NonZeroU64::new(CAP_MICROS_PER_REQUEST).unwrap_or(NonZeroU64::MIN);
    let mut done = 0u64;
    for batch in sent.chunks(PER_REQUEST) {
        if pause() {
            return Ok(JobRun::Paused);
        }
        ctx.report(done, total, JOB_TITLE);
        match ctx.web_task(&request::web_task(batch, cap), &stop) {
            Ok(answered) => {
                let answers: Vec<(String, String, String)> = reply::read(&answered.reply, batch)
                    .into_iter()
                    .map(|a| (a.key, a.category.id().to_owned(), a.account.to_owned()))
                    .collect();
                let today = crate::mail::day::Clock::today_text(ctx);
                ctx.with_tx(|conn| {
                    Ok(crate::services::store::save_suggestions(
                        conn, &answers, &today,
                    )?)
                })?;
            }
            Err(failed) => match failed.error {
                WebTaskError::Service(_) => {}
                WebTaskError::Unavailable(text)
                | WebTaskError::Account(text)
                | WebTaskError::OverShare(text) => return Err(PluginError::Other(text)),
            },
        }
        done += batch.len() as u64;
    }
    ctx.with_tx(|conn| Ok(crate::services::store::clear_run_services(conn)?))?;
    ctx.report(total, total, JOB_TITLE);
    Ok(JobRun::Finished)
}

/// Make suggestions the user's own: these services', or with none named,
/// every one still marked on the checklist (GM-42.11, GM-42.12). How many
/// were confirmed.
pub fn confirm(
    ctx: &PluginContext,
    organizations: Option<Vec<String>>,
) -> Result<u32, PluginError> {
    // A set, so each named service is one lookup (PERF-085).
    let marked: std::collections::BTreeSet<String> = crate::services::scan::load_visible(ctx)?
        .0
        .into_iter()
        .filter(|row| row.category_source == CategorySource::Assistant)
        .map(|row| row.organization)
        .collect();
    let wanted: Vec<String> = match organizations {
        None => marked.into_iter().collect(),
        Some(named) => named.into_iter().filter(|o| marked.contains(o)).collect(),
    };
    ctx.with_tx(|conn| {
        let mut confirmed = 0;
        for organization in &wanted {
            confirmed += crate::services::store::confirm(conn, organization)? as u32;
        }
        Ok(confirmed)
    })
}

#[cfg(test)]
mod tests;
