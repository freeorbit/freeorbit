//! Prepare: where the user lives (DR-02).

use freeorbit_core::Core;
use freeorbit_downlink::{CountryChoice, Residence};
use tauri::State;

use super::{CommandError, DOWNLINK};

/// Every country the user can pick, with its law and regulator (DR-02).
#[tauri::command]
#[specta::specta]
pub fn downlink_countries(core: State<'_, Core>) -> Result<Vec<CountryChoice>, CommandError> {
    core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::country_choices())
}

/// Where the user said they live, if they have (DR-02).
#[tauri::command]
#[specta::specta]
pub fn downlink_residence(core: State<'_, Core>) -> Result<Option<Residence>, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::residence(&ctx)?)
}

/// Say where the user lives. A country with states needs one (DR-02).
#[tauri::command]
#[specta::specta]
pub fn downlink_set_residence(
    core: State<'_, Core>,
    country: String,
    state: Option<String>,
) -> Result<Residence, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::set_residence(
        &ctx,
        &country,
        state.as_deref(),
    )?)
}
