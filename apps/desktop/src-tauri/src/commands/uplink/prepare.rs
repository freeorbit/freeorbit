//! Prepare: the journey, the Takeout archive, the provider, and the new
//! address (GM-01 to GM-06).

use crate::commands::blocking;
use std::path::Path;
use tauri::AppHandle;

use freeorbit_core::Core;
use freeorbit_uplink::{
    JourneyStatus, PrepareStatus, ProviderChoice, Setup, UseAddress, FILE_KEY, GMAIL_IMAP_HOST_ID,
    GMAIL_IMAP_JOB_KIND, JOB_KIND,
};
use serde::Serialize;
use specta::Type;

use super::{job, CommandError, UPLINK};

/// Where the Uplink journey stands, step by step, for the overview (APP-09).
#[tauri::command]
#[specta::specta]
pub async fn uplink_journey_status(app: AppHandle) -> Result<JourneyStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(ctx.journey_status()?)
    })
    .await
}

/// Record the Gmail journey as in progress (APP-09).
#[tauri::command]
#[specta::specta]
pub async fn uplink_start_journey(app: AppHandle) -> Result<JourneyStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(ctx.start_journey()?)
    })
    .await
}

/// The providers in snapshot order, and the pick if there is one (GM-03, GM-04).
#[tauri::command]
#[specta::specta]
pub async fn uplink_provider_choice(app: AppHandle) -> Result<ProviderChoice, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::provider_choice(&ctx)?)
    })
    .await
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
pub async fn uplink_prepare_status(app: AppHandle) -> Result<PrepareStatus, CommandError> {
    blocking(app, prepare_view).await
}

/// Remember an archive the user picked. This does not read it (GM-01).
#[tauri::command]
#[specta::specta]
pub async fn uplink_note_archive(
    app: AppHandle,
    path: String,
) -> Result<PrepareStatus, CommandError> {
    blocking(app, move |core| {
        core.apply(UPLINK, &freeorbit_uplink::drop_archive_steps())?;
        core.note_file(UPLINK, FILE_KEY, Path::new(&path))?;
        prepare_view(core)
    })
    .await
}

/// Read the picked archive from the start (GM-01, GM-02).
#[tauri::command]
#[specta::specta]
pub async fn uplink_read_archive(app: AppHandle) -> Result<PrepareStatus, CommandError> {
    blocking(app, move |core| {
        core.apply(UPLINK, &freeorbit_uplink::read_archive_steps())?;
        prepare_view(core)
    })
    .await
}

/// Forget the archive and the summary. The file on disk is left as it is (GM-01, GM-02).
#[tauri::command]
#[specta::specta]
pub async fn uplink_forget_archive(app: AppHandle) -> Result<PrepareStatus, CommandError> {
    blocking(app, move |core| {
        core.apply(UPLINK, &freeorbit_uplink::forget_archive_steps())?;
        prepare_view(core)
    })
    .await
}

/// Record the provider the user picked. Nothing is picked until this (GM-04).
#[tauri::command]
#[specta::specta]
pub async fn uplink_pick_provider(
    app: AppHandle,
    provider_id: String,
) -> Result<ProviderChoice, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::pick_provider(&ctx, &provider_id)?)
    })
    .await
}

/// The setup step for the picked provider, and the address if one is kept (GM-06).
#[tauri::command]
#[specta::specta]
pub async fn uplink_setup(app: AppHandle) -> Result<Option<Setup>, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::setup(&ctx)?)
    })
    .await
}

/// Check the new address and keep it, or say why it was refused (GM-06, GM-24).
#[tauri::command]
#[specta::specta]
pub async fn uplink_use_address(
    app: AppHandle,
    address: String,
) -> Result<UseAddress, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::use_address(&ctx, &address)?)
    })
    .await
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
    app: AppHandle,
    server: String,
    port: u16,
    user: String,
    password: String,
) -> Result<GmailImapResult, CommandError> {
    // The sign-in and every read beside it run on the blocking pool (PERF-001).
    blocking(app, move |core| {
        core.approve_host(UPLINK, GMAIL_IMAP_HOST_ID, &server, port)?;
        let ctx = core.context(UPLINK)?;
        let signed_in = freeorbit_uplink::gmail_imap_connect(&ctx, &user, &password)?;
        core.apply(UPLINK, &signed_in.steps)?;
        Ok(GmailImapResult {
            status: prepare_view(core)?,
            problem: signed_in.problem,
        })
    })
    .await
}

/// Count each Gmail folder again, live (GM-26).
#[tauri::command]
#[specta::specta]
pub async fn uplink_imap_recount(app: AppHandle) -> Result<GmailImapResult, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        let problem = freeorbit_uplink::gmail_imap_recount(&ctx)?;
        Ok(GmailImapResult {
            status: prepare_view(core)?,
            problem,
        })
    })
    .await
}

/// Forget the app password. What was read, scanned, or copied stays (GM-26).
#[tauri::command]
#[specta::specta]
pub async fn uplink_imap_disconnect(app: AppHandle) -> Result<PrepareStatus, CommandError> {
    blocking(app, move |core| {
        core.delete_job(UPLINK, GMAIL_IMAP_JOB_KIND)?;
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::gmail_imap_disconnect(&ctx)?;
        prepare_view(core)
    })
    .await
}
