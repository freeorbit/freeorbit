//! Prepare: where the user lives (DR-02), and the companies (DR-03, DR-04).

use crate::commands::blocking;
use freeorbit_downlink::{
    CountryChoice, Date, Handover, ListSearch, MyCompany, OwnCompany, OwnProblems, OwnSaved,
    Residence,
};
use tauri::AppHandle;

use super::{CommandError, DOWNLINK};

/// Every country the user can pick, with its law and regulator (DR-02).
#[tauri::command]
#[specta::specta]
pub async fn downlink_countries(app: AppHandle) -> Result<Vec<CountryChoice>, CommandError> {
    blocking(app, move |core| {
        core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::country_choices())
    })
    .await
}

/// Where the user said they live, if they have (DR-02).
#[tauri::command]
#[specta::specta]
pub async fn downlink_residence(app: AppHandle) -> Result<Option<Residence>, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::residence(&ctx)?)
    })
    .await
}

/// Say where the user lives. A country with states needs one (DR-02).
#[tauri::command]
#[specta::specta]
pub async fn downlink_set_residence(
    app: AppHandle,
    country: String,
    state: Option<String>,
) -> Result<Residence, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::set_residence(
            &ctx,
            &country,
            state.as_deref(),
        )?)
    })
    .await
}

/// Search the shipped company list. Companies where the user lives come first (DR-03).
#[tauri::command]
#[specta::specta]
pub async fn downlink_search_companies(
    app: AppHandle,
    query: String,
) -> Result<ListSearch, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::search_companies(&ctx, &query)?)
    })
    .await
}

/// The companies on the user's list (DR-03, DR-04).
#[tauri::command]
#[specta::specta]
pub async fn downlink_my_companies(app: AppHandle) -> Result<Vec<MyCompany>, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::my_companies(&ctx)?)
    })
    .await
}

/// Add the picked companies from the shipped list (DR-03).
#[tauri::command]
#[specta::specta]
pub async fn downlink_pick_companies(
    app: AppHandle,
    slugs: Vec<String>,
    today: Date,
) -> Result<Vec<MyCompany>, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::pick_companies(&ctx, &slugs, today)?)
    })
    .await
}

/// What is wrong with a company the user is typing in, field by field (DR-04).
#[tauri::command]
#[specta::specta]
pub async fn downlink_check_own(
    app: AppHandle,
    input: OwnCompany,
) -> Result<OwnProblems, CommandError> {
    blocking(app, move |core| {
        core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::check_own(&input))
    })
    .await
}

/// Add a company of the user's own, or edit one they added (DR-04).
#[tauri::command]
#[specta::specta]
pub async fn downlink_save_own(
    app: AppHandle,
    id: Option<u32>,
    input: OwnCompany,
    today: Date,
) -> Result<OwnSaved, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::save_own(&ctx, id, &input, today)?)
    })
    .await
}

/// The last hand-over from Uplink, for the line on the companies page (DR-05).
#[tauri::command]
#[specta::specta]
pub async fn downlink_last_handover(app: AppHandle) -> Result<Option<Handover>, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::last_handover(&ctx)?)
    })
    .await
}
