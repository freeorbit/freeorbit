//! Requests: what to ask, the letter, and sending it yourself (DR-06 to DR-08).

use crate::commands::blocking;
use tauri::AppHandle;

use freeorbit_downlink::{
    CloseOutcome, Date, DefaultCheck, Details, Due, LetterCheck, NewChoices, RequestMark,
    RequestRow, RequestView, RightId, SentBy, LETTER_FILE,
};

use super::{CommandError, DOWNLINK};

/// Every request, and every company with none yet (DR-06, DR-08).
#[tauri::command]
#[specta::specta]
pub async fn downlink_requests(
    app: AppHandle,
    today: Date,
) -> Result<Vec<RequestRow>, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::requests(&ctx, today)?)
    })
    .await
}

/// What a letter not yet taken, such as a reworded one, no longer names (DR-20).
#[tauri::command]
#[specta::specta]
pub async fn downlink_check_letter(
    app: AppHandle,
    id: u32,
    text: String,
    today: Date,
) -> Result<LetterCheck, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::letter_check(&ctx, id, &text, today)?)
    })
    .await
}

/// Start a request to a company on the list (DR-06).
#[tauri::command]
#[specta::specta]
pub async fn downlink_start_request(
    app: AppHandle,
    company: u32,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        let id = freeorbit_downlink::start_request(&ctx, company, today)?;
        Ok(freeorbit_downlink::request(&ctx, id, today)?)
    })
    .await
}

/// One request, with its letter as it is now (DR-07).
#[tauri::command]
#[specta::specta]
pub async fn downlink_request(
    app: AppHandle,
    id: u32,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::request(&ctx, id, today)?)
    })
    .await
}

/// Choose what to ask for (DR-06).
#[tauri::command]
#[specta::specta]
pub async fn downlink_set_rights(
    app: AppHandle,
    id: u32,
    rights: Vec<RightId>,
    correction: String,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::set_rights(
            &ctx,
            id,
            &rights,
            &correction,
            today,
        )?)
    })
    .await
}

/// Keep the details the company needs to find the user (DR-07).
#[tauri::command]
#[specta::specta]
pub async fn downlink_set_details(
    app: AppHandle,
    id: u32,
    details: Details,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::set_details(&ctx, id, &details, today)?)
    })
    .await
}

/// Keep the user's own wording, or go back to the template with none (DR-07).
#[tauri::command]
#[specta::specta]
pub async fn downlink_set_letter(
    app: AppHandle,
    id: u32,
    text: Option<String>,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::set_letter(
            &ctx,
            id,
            text.as_deref(),
            today,
        )?)
    })
    .await
}

/// Save the letter to a file the user picked, for a letter by post (DR-08).
#[tauri::command]
#[specta::specta]
pub async fn downlink_save_letter(
    app: AppHandle,
    id: u32,
    path: String,
    today: Date,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        let path = freeorbit_downlink::letter_path(&path)?;
        core.note_save_target(DOWNLINK, LETTER_FILE, &path, false)?;
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::save_letter_file(&ctx, id, today)?)
    })
    .await
}

/// Write a reminder or complaint, as the user edited it, to a file they picked (DR-13).
#[tauri::command]
#[specta::specta]
pub async fn downlink_save_follow_letter(
    app: AppHandle,
    path: String,
    text: String,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        let path = freeorbit_downlink::letter_path(&path)?;
        core.note_save_target(DOWNLINK, LETTER_FILE, &path, false)?;
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::save_follow_file(&ctx, &text)?)
    })
    .await
}

/// Mark the letter sent on a day. The plugin sends nothing (DR-08).
#[tauri::command]
#[specta::specta]
pub async fn downlink_mark_sent(
    app: AppHandle,
    id: u32,
    sent: Date,
    by: SentBy,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::mark_sent(&ctx, id, sent, by, today)?)
    })
    .await
}

/// When the answer would be due if proof went on a day, by the law's ID rule (DR-11).
#[tauri::command]
#[specta::specta]
pub async fn downlink_proof_preview(
    app: AppHandle,
    id: u32,
    on: Date,
) -> Result<Option<Date>, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::proof_preview(&ctx, id, on)?)
    })
    .await
}

/// When the letter would be due if sent on a day by one way (DR-08).
#[tauri::command]
#[specta::specta]
pub async fn downlink_due_preview(
    app: AppHandle,
    id: u32,
    sent: Date,
    by: SentBy,
) -> Result<Option<Due>, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::due_preview(&ctx, id, sent, by)?)
    })
    .await
}

/// What a request not started yet can ask for, under the user's law (DR-06).
#[tauri::command]
#[specta::specta]
pub async fn downlink_new_choices(app: AppHandle) -> Result<NewChoices, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::new_choices(&ctx)?)
    })
    .await
}

/// Record what the company did, or the reply about proof (DR-10, DR-11).
#[tauri::command]
#[specta::specta]
pub async fn downlink_mark(
    app: AppHandle,
    id: u32,
    mark: RequestMark,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::mark(&ctx, id, &mark, today)?)
    })
    .await
}

/// Change the day the letter went and the day the company got it (DR-08, DR-09).
#[tauri::command]
#[specta::specta]
pub async fn downlink_set_dates(
    app: AppHandle,
    id: u32,
    sent: Date,
    received: Option<Date>,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::set_dates(
            &ctx, id, sent, received, today,
        )?)
    })
    .await
}

/// Close a sent request as done or given up, with a note and, for an erasure, a check (DR-14, DR-15).
#[tauri::command]
#[specta::specta]
pub async fn downlink_close(
    app: AppHandle,
    id: u32,
    outcome: CloseOutcome,
    note: String,
    check_on: Option<Date>,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::close(
            &ctx, id, outcome, &note, check_on, today,
        )?)
    })
    .await
}

/// Take back the last change recorded on a request (DR-10).
#[tauri::command]
#[specta::specta]
pub async fn downlink_undo(
    app: AppHandle,
    id: u32,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::undo(&ctx, id, today)?)
    })
    .await
}

/// Keep the user's edit of the ID reply or the complaint, or drop it with
/// null to go back to the filled-in text (DR-11, DR-13).
#[tauri::command]
#[specta::specta]
pub async fn downlink_set_draft(
    app: AppHandle,
    id: u32,
    which: freeorbit_downlink::Draft,
    text: Option<String>,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::set_draft(
            &ctx,
            id,
            which,
            text.as_deref(),
            today,
        )?)
    })
    .await
}

/// Open a closed request again (DR-14).
#[tauri::command]
#[specta::specta]
pub async fn downlink_reopen(
    app: AppHandle,
    id: u32,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::reopen(&ctx, id, today)?)
    })
    .await
}

/// Move the check after a closed erasure, or drop it (DR-15).
#[tauri::command]
#[specta::specta]
pub async fn downlink_set_check(
    app: AppHandle,
    id: u32,
    check_on: Option<Date>,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::set_check(&ctx, id, check_on, today)?)
    })
    .await
}

/// The check's new access request to the same company (DR-15).
#[tauri::command]
#[specta::specta]
pub async fn downlink_check_again(
    app: AppHandle,
    id: u32,
    today: Date,
) -> Result<RequestView, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(DOWNLINK)?;
        Ok(freeorbit_downlink::check_again(&ctx, id, today)?)
    })
    .await
}

/// The default check day after a close, and its months (DR-15).
#[tauri::command]
#[specta::specta]
pub async fn downlink_default_check(
    app: AppHandle,
    closed_on: Date,
) -> Result<DefaultCheck, CommandError> {
    blocking(app, move |core| {
        core.context(DOWNLINK)?;
        Ok(DefaultCheck::after(closed_on))
    })
    .await
}
