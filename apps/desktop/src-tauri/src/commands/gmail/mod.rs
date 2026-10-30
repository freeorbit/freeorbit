//! De-Google Gmail's commands, one file per journey part.

pub mod accounts;
pub mod finish;
pub mod moving;
pub mod prepare;
pub mod tell;

use dealphabet_core::Core;
use dealphabet_plugin_api::JobSnapshot;

use super::CommandError;

pub const GMAIL: &str = "degoogle-gmail";

/// This plugin's jobs, for the views that show them.
fn jobs(core: &Core) -> Result<Vec<JobSnapshot>, CommandError> {
    Ok(core
        .jobs()?
        .into_iter()
        .filter(|job| job.plugin_id == GMAIL)
        .collect())
}

/// This plugin's job of one kind, if there is one.
fn job(core: &Core, kind: &str) -> Result<Option<JobSnapshot>, CommandError> {
    Ok(jobs(core)?.into_iter().find(|job| job.kind == kind))
}
