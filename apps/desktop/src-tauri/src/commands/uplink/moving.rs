//! Move: the files to save, the IMAP copy, forwarding, and the filters and
//! labels to review (GM-07 to GM-12).

use std::path::Path;

use freeorbit_core::Core;
use freeorbit_uplink::{ItemState, MoveItem, MoveView, COPY_HOST_ID, COPY_JOB_KIND};
use serde::Serialize;
use specta::Type;
use tauri::State;

use super::{jobs, CommandError, UPLINK};

fn move_view(core: &Core) -> Result<MoveView, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::move_view(&ctx, &jobs(core)?, |key| {
        Ok(core
            .save_target(UPLINK, key)?
            .map(|path| path.to_string_lossy().into_owned()))
    })
}

/// The move page (GM-07 to GM-10).
#[tauri::command]
#[specta::specta]
pub fn uplink_move_state(core: State<'_, Core>) -> Result<MoveView, CommandError> {
    move_view(&core)
}

/// Tick or untick a folder (`folder`) or a calendar (`calendar`).
#[tauri::command]
#[specta::specta]
pub fn uplink_move_choose(
    core: State<'_, Core>,
    kind: String,
    name: String,
    included: bool,
) -> Result<MoveView, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::move_choose(&ctx, &kind, &name, included)?;
    move_view(&core)
}

/// Save an item where the user picked: a file for mail and contacts, a
/// folder for calendars. The save runs as a job.
#[tauri::command]
#[specta::specta]
pub fn uplink_move_save(
    core: State<'_, Core>,
    item: MoveItem,
    path: String,
) -> Result<MoveView, CommandError> {
    core.note_save_target(
        UPLINK,
        item.target(),
        Path::new(&path),
        item.saves_to_folder(),
    )?;
    core.apply(UPLINK, &freeorbit_uplink::move_save_steps(item))?;
    move_view(&core)
}

/// "I imported it", "Skip", or undo a skip (`not-started`).
#[tauri::command]
#[specta::specta]
pub fn uplink_move_mark(
    core: State<'_, Core>,
    item: MoveItem,
    state: ItemState,
) -> Result<MoveView, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::move_mark(&ctx, item, state)?;
    move_view(&core)
}

/// The count the user typed from the new provider, or none to clear it (GM-10).
#[tauri::command]
#[specta::specta]
pub fn uplink_move_count(
    core: State<'_, Core>,
    item: MoveItem,
    count: Option<u32>,
) -> Result<MoveView, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::move_set_count(&ctx, item, count.map(u64::from))?;
    move_view(&core)
}

/// Accept a count difference and go on (GM-10).
#[tauri::command]
#[specta::specta]
pub fn uplink_move_accept(core: State<'_, Core>, item: MoveItem) -> Result<MoveView, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::move_accept(&ctx, item)?;
    move_view(&core)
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
pub async fn uplink_copy_connect(
    core: State<'_, Core>,
    server: String,
    port: u16,
    user: String,
    password: String,
) -> Result<ConnectResult, CommandError> {
    core.approve_host(UPLINK, COPY_HOST_ID, &server, port)?;
    let ctx = core.context(UPLINK)?;
    let folders = freeorbit_uplink::copy_folders(&move_view(&core)?.state);
    let refused = tauri::async_runtime::spawn_blocking(move || {
        freeorbit_uplink::copy_connect(&ctx, &user, &password, &folders)
    })
    .await??;
    Ok(ConnectResult {
        view: move_view(&core)?,
        refused,
    })
}

/// Forget the sign-in. Mail already copied stays (GM-07).
#[tauri::command]
#[specta::specta]
pub fn uplink_copy_disconnect(core: State<'_, Core>) -> Result<MoveView, CommandError> {
    core.delete_job(UPLINK, COPY_JOB_KIND)?;
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::copy_disconnect(&ctx)?;
    move_view(&core)
}

/// Start the copy, or retry the folders that are not copied yet (GM-07).
#[tauri::command]
#[specta::specta]
pub fn uplink_copy_start(core: State<'_, Core>) -> Result<MoveView, CommandError> {
    core.apply(UPLINK, &freeorbit_uplink::copy_start_steps())?;
    move_view(&core)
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
pub async fn uplink_copy_count(core: State<'_, Core>) -> Result<CountResult, CommandError> {
    let ctx = core.context(UPLINK)?;
    let problem =
        tauri::async_runtime::spawn_blocking(move || freeorbit_uplink::copy_count(&ctx)).await??;
    Ok(CountResult {
        view: move_view(&core)?,
        problem,
    })
}

/// Accept a folder's count difference and go on (GM-10).
#[tauri::command]
#[specta::specta]
pub fn uplink_copy_accept(core: State<'_, Core>, folder: String) -> Result<MoveView, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::copy_accept(&ctx, &folder)?;
    move_view(&core)
}

/// Record a forwarding step the user did in Gmail (GM-11). This app never
/// changes Gmail.
#[tauri::command]
#[specta::specta]
pub fn uplink_forward_step(
    core: State<'_, Core>,
    step: freeorbit_uplink::ForwardStep,
) -> Result<MoveView, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::forward_step(&ctx, step)?;
    move_view(&core)
}

/// Mark a filter or label "recreate myself" or "ignore", or clear it (GM-12).
#[tauri::command]
#[specta::specta]
pub fn uplink_review_mark(
    core: State<'_, Core>,
    kind: String,
    key: String,
    mark: Option<freeorbit_uplink::Mark>,
) -> Result<MoveView, CommandError> {
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::review_mark(&ctx, &kind, &key, mark)?;
    move_view(&core)
}
