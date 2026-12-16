//! Crosslink's commands, one file per journey part. The overview's are here.
//! The plugin is registered in debug builds only until CH-103 (D-PW-037), so
//! in a release build each of these says the plugin is not installed.

pub mod prepare;

use crate::commands::blocking;
use freeorbit_crosslink::{JourneyStatus, Overview};
use tauri::AppHandle;

use super::CommandError;

/// The plugin these commands serve.
pub const CROSSLINK: &str = freeorbit_crosslink::ID;

/// Record the Crosslink journey as in progress (APP-09).
#[tauri::command]
#[specta::specta]
pub async fn crosslink_start_journey(app: AppHandle) -> Result<JourneyStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(CROSSLINK)?;
        Ok(ctx.start_journey()?)
    })
    .await
}

/// What the overview shows (PW-01).
#[tauri::command]
#[specta::specta]
pub async fn crosslink_overview(app: AppHandle) -> Result<Overview, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(CROSSLINK)?;
        Ok(freeorbit_crosslink::overview(&ctx)?)
    })
    .await
}
