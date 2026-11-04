//! Requests: what to ask, the letter, and sending it yourself (DR-06 to DR-08).

use std::path::Path;

use freeorbit_core::Core;
use freeorbit_downlink::{
    Date, Details, Due, NewChoices, RequestRow, RequestView, RightId, SentBy, LETTER_FILE,
};
use tauri::State;

use super::{CommandError, DOWNLINK};

/// Every request, and every company with none yet (DR-06, DR-08).
#[tauri::command]
#[specta::specta]
pub fn downlink_requests(core: State<'_, Core>) -> Result<Vec<RequestRow>, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::requests(&ctx)?)
}

/// Start a request to a company on the list (DR-06).
#[tauri::command]
#[specta::specta]
pub fn downlink_start_request(
    core: State<'_, Core>,
    company: u32,
    today: Date,
) -> Result<RequestView, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    let id = freeorbit_downlink::start_request(&ctx, company, today)?;
    Ok(freeorbit_downlink::request(&ctx, id, today)?)
}

/// One request, with its letter as it is now (DR-07).
#[tauri::command]
#[specta::specta]
pub fn downlink_request(
    core: State<'_, Core>,
    id: u32,
    today: Date,
) -> Result<RequestView, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::request(&ctx, id, today)?)
}

/// Choose what to ask for (DR-06).
#[tauri::command]
#[specta::specta]
pub fn downlink_set_rights(
    core: State<'_, Core>,
    id: u32,
    rights: Vec<RightId>,
    correction: String,
    today: Date,
) -> Result<RequestView, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::set_rights(
        &ctx,
        id,
        &rights,
        &correction,
        today,
    )?)
}

/// Keep the details the company needs to find the user (DR-07).
#[tauri::command]
#[specta::specta]
pub fn downlink_set_details(
    core: State<'_, Core>,
    id: u32,
    details: Details,
    today: Date,
) -> Result<RequestView, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::set_details(&ctx, id, &details, today)?)
}

/// Keep the user's own wording, or go back to the template with none (DR-07).
#[tauri::command]
#[specta::specta]
pub fn downlink_set_letter(
    core: State<'_, Core>,
    id: u32,
    text: Option<String>,
    today: Date,
) -> Result<RequestView, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::set_letter(
        &ctx,
        id,
        text.as_deref(),
        today,
    )?)
}

/// Save the letter to a file the user picked, for a letter by post (DR-08).
#[tauri::command]
#[specta::specta]
pub fn downlink_save_letter(
    core: State<'_, Core>,
    id: u32,
    path: String,
    today: Date,
) -> Result<(), CommandError> {
    core.note_save_target(DOWNLINK, LETTER_FILE, Path::new(&path), false)?;
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::save_letter_file(&ctx, id, today)?)
}

/// Mark the letter sent on a day. The plugin sends nothing (DR-08).
#[tauri::command]
#[specta::specta]
pub fn downlink_mark_sent(
    core: State<'_, Core>,
    id: u32,
    sent: Date,
    by: SentBy,
    today: Date,
) -> Result<RequestView, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::mark_sent(&ctx, id, sent, by, today)?)
}

/// When the letter would be due if sent on a day by one way (DR-08).
#[tauri::command]
#[specta::specta]
pub fn downlink_due_preview(
    core: State<'_, Core>,
    id: u32,
    sent: Date,
    by: SentBy,
) -> Result<Option<Due>, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::due_preview(&ctx, id, sent, by)?)
}

/// What a request not started yet can ask for, under the user's law (DR-06).
#[tauri::command]
#[specta::specta]
pub fn downlink_new_choices(core: State<'_, Core>) -> Result<NewChoices, CommandError> {
    let ctx = core.context(DOWNLINK)?;
    Ok(freeorbit_downlink::new_choices(&ctx)?)
}
