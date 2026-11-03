//! Prepare: the journey, the Takeout archive, the provider, and the new
//! address (GM-01 to GM-06).

use std::path::Path;

use freeorbit_core::Core;
use freeorbit_uplink::{
    JourneyStatus, PrepareStatus, ProviderChoice, Setup, UseAddress, FILE_KEY, GMAIL_IMAP_HOST_ID,
    GMAIL_IMAP_JOB_KIND, JOB_KIND,
};
use serde::Serialize;
use specta::Type;
use tauri::State;

use super::{job, CommandError, UPLINK};

#[tauri::command]
#[specta::specta]
pub fn uplink_journey_status(core: State<'_, Core>) -> Result<JourneyStatus, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::journey_status(&ctx)?)
}

/// Record the Gmail journey as in progress (APP-09).
#[tauri::command]
#[specta::specta]
pub fn uplink_start_journey(core: State<'_, Core>) -> Result<JourneyStatus, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::start_journey(&ctx)?)
}

/// The providers in snapshot order, and the pick if there is one (GM-03, GM-04).
#[tauri::command]
#[specta::specta]
pub fn uplink_provider_choice(core: State<'_, Core>) -> Result<ProviderChoice, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::provider_choice(&ctx)?)
}

fn prepare_view(core: &Core) -> Result<PrepareStatus, CommandError> {
    let ctx = core.context(UPLINK)?;
    let archive = job(core, JOB_KIND)?;
    let gmail = job(core, GMAIL_IMAP_JOB_KIND)?;
    Ok(freeorbit_uplink::prepare_status(
        &ctx,
        archive.as_ref(),
        gmail.as_ref(),
    )?)
}

/// The Takeout file, the read, and the summary (GM-01, GM-02).
#[tauri::command]
#[specta::specta]
pub fn uplink_prepare_status(core: State<'_, Core>) -> Result<PrepareStatus, CommandError> {
    prepare_view(&core)
}

/// Remember an archive the user picked. This does not read it (GM-01).
#[tauri::command]
#[specta::specta]
pub fn uplink_note_archive(
    core: State<'_, Core>,
    path: String,
) -> Result<PrepareStatus, CommandError> {
    core.apply(UPLINK, &freeorbit_uplink::drop_archive_steps())?;
    core.note_file(UPLINK, FILE_KEY, Path::new(&path))?;
    prepare_view(&core)
}

/// Read the picked archive from the start (GM-01, GM-02).
#[tauri::command]
#[specta::specta]
pub fn uplink_read_archive(core: State<'_, Core>) -> Result<PrepareStatus, CommandError> {
    core.apply(UPLINK, &freeorbit_uplink::read_archive_steps())?;
    prepare_view(&core)
}

/// Forget the archive and the summary. The file on disk is left as it is (GM-01, GM-02).
#[tauri::command]
#[specta::specta]
pub fn uplink_forget_archive(core: State<'_, Core>) -> Result<PrepareStatus, CommandError> {
    core.apply(UPLINK, &freeorbit_uplink::forget_archive_steps())?;
    prepare_view(&core)
}

/// Record the provider the user picked. Nothing is picked until this (GM-04).
#[tauri::command]
#[specta::specta]
pub fn uplink_pick_provider(
    core: State<'_, Core>,
    provider_id: String,
) -> Result<ProviderChoice, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::pick_provider(&ctx, &provider_id)?)
}

/// The setup step for the picked provider, and the address if one is kept (GM-06).
#[tauri::command]
#[specta::specta]
pub fn uplink_setup(core: State<'_, Core>) -> Result<Option<Setup>, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::setup(&ctx)?)
}

/// Check the new address and keep it, or say why it was refused (GM-06, GM-24).
#[tauri::command]
#[specta::specta]
pub fn uplink_use_address(
    core: State<'_, Core>,
    address: String,
) -> Result<UseAddress, CommandError> {
    let ctx = core.context(UPLINK)?;
    Ok(freeorbit_uplink::use_address(&ctx, &address)?)
}

/// What a Gmail sign-in or count did: Prepare, and the line to show if
/// Gmail refused or could not be read (GM-26).
#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GmailImapResult {
    pub status: PrepareStatus,
    pub problem: Option<String>,
}

/// Approve the server the user typed, then sign in to Gmail read-only with
/// the app password. The password is kept in the keychain only when Gmail
/// accepts it (GM-26).
#[tauri::command]
#[specta::specta]
pub async fn uplink_imap_connect(
    core: State<'_, Core>,
    server: String,
    port: u16,
    user: String,
    password: String,
) -> Result<GmailImapResult, CommandError> {
    core.approve_host(UPLINK, GMAIL_IMAP_HOST_ID, &server, port)?;
    let ctx = core.context(UPLINK)?;
    let signed_in = tauri::async_runtime::spawn_blocking(move || {
        freeorbit_uplink::gmail_imap_connect(&ctx, &user, &password)
    })
    .await??;
    core.apply(UPLINK, &signed_in.steps)?;
    Ok(GmailImapResult {
        status: prepare_view(&core)?,
        problem: signed_in.problem,
    })
}

/// Count each Gmail folder again, live (GM-26).
#[tauri::command]
#[specta::specta]
pub async fn uplink_imap_recount(core: State<'_, Core>) -> Result<GmailImapResult, CommandError> {
    let ctx = core.context(UPLINK)?;
    let problem =
        tauri::async_runtime::spawn_blocking(move || freeorbit_uplink::gmail_imap_recount(&ctx))
            .await??;
    Ok(GmailImapResult {
        status: prepare_view(&core)?,
        problem,
    })
}

/// Forget the app password. What was read, scanned, or copied stays (GM-26).
#[tauri::command]
#[specta::specta]
pub fn uplink_imap_disconnect(core: State<'_, Core>) -> Result<PrepareStatus, CommandError> {
    core.delete_job(UPLINK, GMAIL_IMAP_JOB_KIND)?;
    let ctx = core.context(UPLINK)?;
    freeorbit_uplink::gmail_imap_disconnect(&ctx)?;
    prepare_view(&core)
}
