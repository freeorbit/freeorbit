//! Tell your contacts the new address (GM-19, GM-20).

use crate::commands::blocking;
use freeorbit_core::Core;
use freeorbit_uplink::{Tell, TellMessage, TellSummary, TELL_HOST_ID};
use tauri::AppHandle;

use super::{jobs, CommandError, UPLINK};

fn tell_view(core: &Core) -> Result<Tell, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::tell_state(&ctx, &jobs(core)?)?)
}

/// The Tell your contacts tab (GM-19, GM-20).
#[tauri::command]
#[specta::specta]
pub async fn uplink_tell_state(app: AppHandle) -> Result<Tell, CommandError> {
    blocking(app, tell_view).await
}

/// The Tell tab's status for other pages: counts, no contacts (PERF-012).
#[tauri::command]
#[specta::specta]
pub async fn uplink_tell_summary(app: AppHandle) -> Result<TellSummary, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::tell_summary(&ctx, &jobs(core)?)?)
    })
    .await
}

/// Pick or unpick people by address, or every contact with `all`. It
/// answers with nothing: the tab flips the row itself, and the read its
/// write sets off brings the state, so a tick sends the list once (PERF-066,
/// D-GM-182).
#[tauri::command]
#[specta::specta]
pub async fn uplink_tell_pick(
    app: AppHandle,
    emails: Vec<String>,
    picked: bool,
    all: bool,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        if all {
            freeorbit_uplink::tell_pick_all(&ctx, picked)?;
        } else {
            freeorbit_uplink::tell_pick(&ctx, &emails, picked)?;
        }
        Ok(())
    })
    .await
}

/// Keep the edited subject and body. These three answer with the message
/// alone, so an edit does not send every contact back (PERF-076).
#[tauri::command]
#[specta::specta]
pub async fn uplink_tell_message(
    app: AppHandle,
    subject: String,
    body: String,
) -> Result<TellMessage, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::tell_set_message(&ctx, &subject, &body)?;
        Ok(freeorbit_uplink::tell_message(&ctx)?)
    })
    .await
}

/// Put the assistant's draft in the message box (GM-30).
#[tauri::command]
#[specta::specta]
pub async fn uplink_tell_use_draft(
    app: AppHandle,
    body: String,
) -> Result<TellMessage, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::tell_use_draft(&ctx, &body)?;
        Ok(freeorbit_uplink::tell_message(&ctx)?)
    })
    .await
}

/// Discard the draft and return to the template (GM-30).
#[tauri::command]
#[specta::specta]
pub async fn uplink_tell_use_template(app: AppHandle) -> Result<TellMessage, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::tell_use_template(&ctx)?;
        Ok(freeorbit_uplink::tell_message(&ctx)?)
    })
    .await
}

/// After the user confirms: approve the SMTP server named in the
/// confirmation, then send one message to each person as a job (GM-20).
#[tauri::command]
#[specta::specta]
pub async fn uplink_tell_send(
    app: AppHandle,
    server: String,
    port: u16,
) -> Result<Tell, CommandError> {
    blocking(app, move |core| {
        core.approve_host(UPLINK, TELL_HOST_ID, &server, port)?;
        core.apply(UPLINK, &freeorbit_uplink::tell_send_steps())?;
        tell_view(core)
    })
    .await
}

/// "I sent it": the user sent the message at their provider themselves.
#[tauri::command]
#[specta::specta]
pub async fn uplink_tell_told(app: AppHandle) -> Result<Tell, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::tell_mark_told(&ctx)?;
        tell_view(core)
    })
    .await
}

/// "Finish without telling anyone" (GM-19).
#[tauri::command]
#[specta::specta]
pub async fn uplink_tell_finish_without(app: AppHandle) -> Result<Tell, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::tell_finish_without(&ctx)?;
        tell_view(core)
    })
    .await
}
