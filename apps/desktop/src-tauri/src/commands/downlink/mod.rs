//! Downlink's commands, one file per journey part. The overview's are here.

pub mod prepare;
pub mod records;
pub mod requests;

use freeorbit_core::Core;
use freeorbit_downlink::{JourneyStatus, Overview};
use tauri::State;

use super::CommandError;

/// The plugin these commands serve.
pub const DOWNLINK: &str = freeorbit_downlink::ID;

/// Record the Downlink journey as in progress (APP-09).
#[tauri::command]
#[specta::specta]
pub fn downlink_start_journey(core: State<'_, Core>) -> Result<JourneyStatus, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(ctx.start_journey()?)
}

/// What the overview blocks show (DR-01).
#[tauri::command]
#[specta::specta]
pub fn downlink_overview(core: State<'_, Core>) -> Result<Overview, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::overview(&ctx)?)
}
