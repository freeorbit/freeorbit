//! Tell your contacts the new address (GM-19, GM-20).

use dealphabet_core::Core;
use dealphabet_degoogle_gmail::{Tell, TELL_HOST_ID, TELL_JOB_KIND, TELL_JOB_PART, TELL_JOB_TITLE};
use tauri::State;

use super::{jobs, CommandError, GMAIL};

fn gmail_tell(core: &Core) -> Result<Tell, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::tell_state(&ctx, &jobs(core)?)?)
}

/// The Tell your contacts tab (GM-19, GM-20).
#[tauri::command]
#[specta::specta]
pub fn gmail_tell_state(core: State<'_, Core>) -> Result<Tell, CommandError> {
    gmail_tell(&core)
}

/// Pick or unpick people by address, or every contact with `all`.
#[tauri::command]
#[specta::specta]
pub fn gmail_tell_pick(
    core: State<'_, Core>,
    emails: Vec<String>,
    picked: bool,
    all: bool,
) -> Result<Tell, CommandError> {
    let ctx = core.context(GMAIL)?;
    if all {
        dealphabet_degoogle_gmail::tell_pick_all(&ctx, picked)?;
    } else {
        dealphabet_degoogle_gmail::tell_pick(&ctx, &emails, picked)?;
    }
    gmail_tell(&core)
}

/// Keep the edited subject and body.
#[tauri::command]
#[specta::specta]
pub fn gmail_tell_message(
    core: State<'_, Core>,
    subject: String,
    body: String,
) -> Result<Tell, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::tell_set_message(&ctx, &subject, &body)?;
    gmail_tell(&core)
}

/// Put the assistant's draft in the message box (GM-30).
#[tauri::command]
#[specta::specta]
pub fn gmail_tell_use_draft(core: State<'_, Core>, body: String) -> Result<Tell, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::tell_use_draft(&ctx, &body)?;
    gmail_tell(&core)
}

/// Discard the draft and return to the template (GM-30).
#[tauri::command]
#[specta::specta]
pub fn gmail_tell_use_template(core: State<'_, Core>) -> Result<Tell, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::tell_use_template(&ctx)?;
    gmail_tell(&core)
}

/// After the user confirms: approve the SMTP server named in the
/// confirmation, then send one message to each person as a job (GM-20).
#[tauri::command]
#[specta::specta]
pub fn gmail_tell_send(
    core: State<'_, Core>,
    server: String,
    port: u16,
) -> Result<Tell, CommandError> {
    core.approve_host(GMAIL, TELL_HOST_ID, &server, port)?;
    core.delete_job(GMAIL, TELL_JOB_KIND)?;
    core.start_job(GMAIL, TELL_JOB_KIND, TELL_JOB_TITLE, TELL_JOB_PART)?;
    gmail_tell(&core)
}

/// "I sent it": the user sent the message at their provider themselves.
#[tauri::command]
#[specta::specta]
pub fn gmail_tell_told(core: State<'_, Core>) -> Result<Tell, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::tell_mark_told(&ctx)?;
    gmail_tell(&core)
}

/// "Finish without telling anyone" (GM-19).
#[tauri::command]
#[specta::specta]
pub fn gmail_tell_finish_without(core: State<'_, Core>) -> Result<Tell, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::tell_finish_without(&ctx)?;
    gmail_tell(&core)
}
