//! Downlink's commands, one file per journey part. The overview's are here.

pub mod prepare;
pub mod records;
pub mod requests;

use crate::commands::blocking;
use freeorbit_downlink::{JourneyStatus, Overview};
use tauri::AppHandle;

use super::CommandError;

/// The plugin these commands serve.
pub const DOWNLINK: &str = freeorbit_downlink::ID;

/// Record the Downlink journey as in progress (APP-09).
#[tauri::command]
#[specta::specta]
pub async fn downlink_start_journey(app: AppHandle) -> Result<JourneyStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(ctx.start_journey()?)
    })
    .await
}

/// What the overview blocks show (DR-01).
#[tauri::command]
#[specta::specta]
pub async fn downlink_overview(app: AppHandle) -> Result<Overview, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::overview(&ctx)?)
    })
    .await
}
