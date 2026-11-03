//! Tell your contacts the new address (GM-19, GM-20).

use freeorbit_core::Core;
use freeorbit_uplink::{Tell, TELL_HOST_ID};
use tauri::State;

use super::{jobs, CommandError, UPLINK};

fn tell_view(core: &Core) -> Result<Tell, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::tell_state(&ctx, &jobs(core)?)?)
}

/// The Tell your contacts tab (GM-19, GM-20).
#[tauri::command]
#[specta::specta]
pub fn uplink_tell_state(core: State<'_, Core>) -> Result<Tell, CommandError> {
    tell_view(&core)
}

/// Pick or unpick people by address, or every contact with `all`.
#[tauri::command]
#[specta::specta]
pub fn uplink_tell_pick(
    core: State<'_, Core>,
    emails: Vec<String>,
    picked: bool,
    all: bool,
) -> Result<Tell, CommandError> {
    let ctx = core.context(UPLINK)?;
    if all {
        freeorbit_uplink::tell_pick_all(&ctx, picked)?;
    } else {
        freeorbit_uplink::tell_pick(&ctx, &emails, picked)?;
    }
    tell_view(&core)
}

/// Keep the edited subject and body.
#[tauri::command]
#[specta::specta]
pub fn uplink_tell_message(
    core: State<'_, Core>,
    subject: String,
    body: String,
) -> Result<Tell, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::tell_set_message(&ctx, &subject, &body)?;
    tell_view(&core)
}

/// Put the assistant's draft in the message box (GM-30).
#[tauri::command]
#[specta::specta]
pub fn uplink_tell_use_draft(core: State<'_, Core>, body: String) -> Result<Tell, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::tell_use_draft(&ctx, &body)?;
    tell_view(&core)
}

/// Discard the draft and return to the template (GM-30).
#[tauri::command]
#[specta::specta]
pub fn uplink_tell_use_template(core: State<'_, Core>) -> Result<Tell, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::tell_use_template(&ctx)?;
    tell_view(&core)
}

/// After the user confirms: approve the SMTP server named in the
/// confirmation, then send one message to each person as a job (GM-20).
#[tauri::command]
#[specta::specta]
pub fn uplink_tell_send(
    core: State<'_, Core>,
    server: String,
    port: u16,
) -> Result<Tell, CommandError> {
    core.approve_host(UPLINK, TELL_HOST_ID, &server, port)?;
    core.apply(UPLINK, &freeorbit_uplink::tell_send_steps())?;
    tell_view(&core)
}

/// "I sent it": the user sent the message at their provider themselves.
#[tauri::command]
#[specta::specta]
pub fn uplink_tell_told(core: State<'_, Core>) -> Result<Tell, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::tell_mark_told(&ctx)?;
    tell_view(&core)
}

/// "Finish without telling anyone" (GM-19).
#[tauri::command]
#[specta::specta]
pub fn uplink_tell_finish_without(core: State<'_, Core>) -> Result<Tell, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::tell_finish_without(&ctx)?;
    tell_view(&core)
}
