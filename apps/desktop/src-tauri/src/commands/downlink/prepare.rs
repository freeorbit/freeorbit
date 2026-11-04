//! Prepare: where the user lives (DR-02), and the companies (DR-03, DR-04).

use freeorbit_core::Core;
use freeorbit_downlink::{
    CountryChoice, Date, ListSearch, MyCompany, OwnCompany, OwnProblems, OwnSaved, Residence,
};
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

/// Search the shipped company list. Companies where the user lives come first (DR-03).
#[tauri::command]
#[specta::specta]
pub fn downlink_search_companies(
    core: State<'_, Core>,
    query: String,
) -> Result<ListSearch, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::search_companies(&ctx, &query)?)
}

/// The companies on the user's list (DR-03, DR-04).
#[tauri::command]
#[specta::specta]
pub fn downlink_my_companies(core: State<'_, Core>) -> Result<Vec<MyCompany>, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::my_companies(&ctx)?)
}

/// Add the picked companies from the shipped list (DR-03).
#[tauri::command]
#[specta::specta]
pub fn downlink_pick_companies(
    core: State<'_, Core>,
    slugs: Vec<String>,
    today: Date,
) -> Result<Vec<MyCompany>, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::pick_companies(&ctx, &slugs, today)?)
}

/// What is wrong with a company the user is typing in, field by field (DR-04).
#[tauri::command]
#[specta::specta]
pub fn downlink_check_own(
    core: State<'_, Core>,
    input: OwnCompany,
) -> Result<OwnProblems, CommandError> {
    core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::check_own(&input))
}

/// Add a company of the user's own, or edit one they added (DR-04).
#[tauri::command]
#[specta::specta]
pub fn downlink_save_own(
    core: State<'_, Core>,
    id: Option<u32>,
    input: OwnCompany,
    today: Date,
) -> Result<OwnSaved, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::save_own(&ctx, id, &input, today)?)
}

/// How many requests go with a company if it is removed (DR-04).
#[tauri::command]
#[specta::specta]
pub fn downlink_company_requests(core: State<'_, Core>, id: u32) -> Result<u32, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::requests_for(&ctx, id)?)
}

/// Remove a company and its requests from this computer (DR-04).
#[tauri::command]
#[specta::specta]
pub fn downlink_remove_company(
    core: State<'_, Core>,
    id: u32,
) -> Result<Vec<MyCompany>, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::remove_company(&ctx, id)?)
}
