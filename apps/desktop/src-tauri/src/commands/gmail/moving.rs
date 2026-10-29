//! Move: the files to save, the IMAP copy, forwarding, and the filters and
//! labels to review (GM-07 to GM-12).

use std::path::Path;

use dealphabet_core::Core;
use dealphabet_degoogle_gmail::{
    ItemState, MoveItem, MoveView, COPY_HOST_ID, COPY_JOB_KIND, COPY_JOB_TITLE, MOVE_JOB_PART,
};
use serde::Serialize;
use specta::Type;
use tauri::State;

use super::{jobs, CommandError, GMAIL};

fn gmail_move(core: &Core) -> Result<MoveView, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::move_view(&ctx, &jobs(core)?, |key| {
        Ok(core
            .save_target(GMAIL, key)?
            .map(|path| path.to_string_lossy().into_owned()))
    })
}

/// The move page (GM-07 to GM-10).
#[tauri::command]
#[specta::specta]
pub fn gmail_move_state(core: State<'_, Core>) -> Result<MoveView, CommandError> {
    gmail_move(&core)
}

/// Tick or untick a folder (`folder`) or a calendar (`calendar`).
#[tauri::command]
#[specta::specta]
pub fn gmail_move_choose(
    core: State<'_, Core>,
    kind: String,
    name: String,
    included: bool,
) -> Result<MoveView, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::move_choose(&ctx, &kind, &name, included)?;
    gmail_move(&core)
}

/// Save an item where the user picked: a file for mail and contacts, a
/// folder for calendars. The save runs as a job.
#[tauri::command]
#[specta::specta]
pub fn gmail_move_save(
    core: State<'_, Core>,
    item: MoveItem,
    path: String,
) -> Result<MoveView, CommandError> {
    core.delete_job(GMAIL, item.job())?;
    core.note_save_target(
        GMAIL,
        item.target(),
        Path::new(&path),
        item.saves_to_folder(),
    )?;
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::move_begin_save(&ctx, item)?;
    core.start_job(GMAIL, item.job(), item.job_title(), MOVE_JOB_PART)?;
    gmail_move(&core)
}

/// "I imported it", "Skip", or undo a skip (`not-started`).
#[tauri::command]
#[specta::specta]
pub fn gmail_move_mark(
    core: State<'_, Core>,
    item: MoveItem,
    state: ItemState,
) -> Result<MoveView, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::move_mark(&ctx, item, state)?;
    gmail_move(&core)
}

/// The count the user typed from the new provider, or none to clear it (GM-10).
#[tauri::command]
#[specta::specta]
pub fn gmail_move_count(
    core: State<'_, Core>,
    item: MoveItem,
    count: Option<u32>,
) -> Result<MoveView, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::move_set_count(&ctx, item, count.map(u64::from))?;
    gmail_move(&core)
}

/// Accept a count difference and go on (GM-10).
#[tauri::command]
#[specta::specta]
pub fn gmail_move_accept(core: State<'_, Core>, item: MoveItem) -> Result<MoveView, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::move_accept(&ctx, item)?;
    gmail_move(&core)
}

/// What connecting did: the move page, and the line to show if the server
/// refused (GM-07).
#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ConnectResult {
    pub view: MoveView,
    pub refused: Option<String>,
}

/// Approve the server the user typed, then sign in to it. The password is
/// kept in the keychain only when the server accepts it.
#[tauri::command]
#[specta::specta]
pub async fn gmail_copy_connect(
    core: State<'_, Core>,
    server: String,
    port: u16,
    user: String,
    password: String,
) -> Result<ConnectResult, CommandError> {
    core.approve_host(GMAIL, COPY_HOST_ID, &server, port)?;
    let ctx = core.context(GMAIL)?;
    let folders = dealphabet_degoogle_gmail::copy_folders(&gmail_move(&core)?.state);
    let refused = tauri::async_runtime::spawn_blocking(move || {
        dealphabet_degoogle_gmail::copy_connect(&ctx, &user, &password, &folders)
    })
    .await??;
    Ok(ConnectResult {
        view: gmail_move(&core)?,
        refused,
    })
}

/// Forget the sign-in. Mail already copied stays (GM-07).
#[tauri::command]
#[specta::specta]
pub fn gmail_copy_disconnect(core: State<'_, Core>) -> Result<MoveView, CommandError> {
    core.delete_job(GMAIL, COPY_JOB_KIND)?;
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::copy_disconnect(&ctx)?;
    gmail_move(&core)
}

/// Start the copy, or retry the folders that are not copied yet (GM-07).
#[tauri::command]
#[specta::specta]
pub fn gmail_copy_start(core: State<'_, Core>) -> Result<MoveView, CommandError> {
    core.delete_job(GMAIL, COPY_JOB_KIND)?;
    let ctx = core.context(GMAIL)?;
    let included = dealphabet_degoogle_gmail::ticked_folders(&gmail_move(&core)?.state);
    dealphabet_degoogle_gmail::copy_begin(&ctx, &included)?;
    core.start_job(GMAIL, COPY_JOB_KIND, COPY_JOB_TITLE, MOVE_JOB_PART)?;
    gmail_move(&core)
}

/// What counting did: the move page, and a line if the server could not be read.
#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CountResult {
    pub view: MoveView,
    pub problem: Option<String>,
}

/// Count each copied folder in the new mailbox (GM-10).
#[tauri::command]
#[specta::specta]
pub async fn gmail_copy_count(core: State<'_, Core>) -> Result<CountResult, CommandError> {
    let ctx = core.context(GMAIL)?;
    let problem =
        tauri::async_runtime::spawn_blocking(move || dealphabet_degoogle_gmail::copy_count(&ctx))
            .await??;
    Ok(CountResult {
        view: gmail_move(&core)?,
        problem,
    })
}

/// Accept a folder's count difference and go on (GM-10).
#[tauri::command]
#[specta::specta]
pub fn gmail_copy_accept(core: State<'_, Core>, folder: String) -> Result<MoveView, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::copy_accept(&ctx, &folder)?;
    gmail_move(&core)
}

/// Record a forwarding step the user did in Gmail (GM-11). This app never
/// changes Gmail.
#[tauri::command]
#[specta::specta]
pub fn gmail_forward_step(
    core: State<'_, Core>,
    step: dealphabet_degoogle_gmail::ForwardStep,
) -> Result<MoveView, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::forward_step(&ctx, step)?;
    gmail_move(&core)
}

/// Mark a filter or label "recreate myself" or "ignore", or clear it (GM-12).
#[tauri::command]
#[specta::specta]
pub fn gmail_review_mark(
    core: State<'_, Core>,
    kind: String,
    key: String,
    mark: Option<dealphabet_degoogle_gmail::Mark>,
) -> Result<MoveView, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::review_mark(&ctx, &kind, &key, mark)?;
    gmail_move(&core)
}
