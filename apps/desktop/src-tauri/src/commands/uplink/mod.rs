//! Uplink's commands, one file per journey part.

pub mod accounts;
pub mod finish;
pub mod guides;
pub mod moving;
pub mod prepare;
#[cfg(feature = "dev-catalog")]
pub mod ship;
pub mod tell;

use freeorbit_core::Core;
use freeorbit_plugin_api::JobSnapshot;

use super::CommandError;

/// The plugin these commands serve.
pub const UPLINK: &str = freeorbit_uplink::ID;

/// This plugin's jobs, for the views that show them.
fn jobs(core: &Core) -> Result<Vec<JobSnapshot>, CommandError> {
    Ok(core
        .jobs()?
        .into_iter()
        .filter(|job| job.plugin_id == UPLINK)
        .collect())
}

/// This plugin's job of one kind, if there is one.
fn job(core: &Core, kind: &str) -> Result<Option<JobSnapshot>, CommandError> {
    Ok(jobs(core)?.into_iter().find(|job| job.kind == kind))
}
