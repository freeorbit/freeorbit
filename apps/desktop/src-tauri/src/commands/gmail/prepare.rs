//! Prepare: the journey, the Takeout archive, the provider, and the new
//! address (GM-01 to GM-06).

use std::path::Path;

use dealphabet_core::Core;
use dealphabet_degoogle_gmail::{
    JourneyStatus, PrepareStatus, ProviderChoice, Setup, UseAddress, FILE_KEY, GMAIL_IMAP_HOST_ID,
    GMAIL_IMAP_JOB_KIND, GMAIL_IMAP_JOB_TITLE, JOB_KIND, JOB_PART, JOB_TITLE,
};
use serde::Serialize;
use specta::Type;
use tauri::State;

use super::{job, CommandError, GMAIL};

#[tauri::command]
#[specta::specta]
pub fn gmail_journey_status(core: State<'_, Core>) -> Result<JourneyStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::journey_status(&ctx)?)
}

/// Record the Gmail journey as in progress (APP-09).
#[tauri::command]
#[specta::specta]
pub fn gmail_start_journey(core: State<'_, Core>) -> Result<JourneyStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::start_journey(&ctx)?)
}

/// The providers in snapshot order, and the pick if there is one (GM-03, GM-04).
#[tauri::command]
#[specta::specta]
pub fn gmail_provider_choice(core: State<'_, Core>) -> Result<ProviderChoice, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::provider_choice(&ctx)?)
}

fn gmail_status(core: &Core) -> Result<PrepareStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    let archive = job(core, JOB_KIND)?;
    let gmail = job(core, GMAIL_IMAP_JOB_KIND)?;
    Ok(dealphabet_degoogle_gmail::prepare_status(
        &ctx,
        archive.as_ref(),
        gmail.as_ref(),
    )?)
}

/// The Takeout file, the read, and the summary (GM-01, GM-02).
#[tauri::command]
#[specta::specta]
pub fn gmail_prepare_status(core: State<'_, Core>) -> Result<PrepareStatus, CommandError> {
    gmail_status(&core)
}

fn drop_archive_jobs(core: &Core) -> Result<(), CommandError> {
    for kind in dealphabet_degoogle_gmail::archive_jobs() {
        core.delete_job(GMAIL, kind)?;
    }
    Ok(())
}

/// Remember an archive the user picked. This does not read it (GM-01).
#[tauri::command]
#[specta::specta]
pub fn gmail_note_archive(
    core: State<'_, Core>,
    path: String,
) -> Result<PrepareStatus, CommandError> {
    drop_archive_jobs(&core)?;
    core.note_file(GMAIL, FILE_KEY, Path::new(&path))?;
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::clear_takeout(&ctx)?;
    gmail_status(&core)
}

/// Read the picked archive from the start (GM-01, GM-02).
#[tauri::command]
#[specta::specta]
pub fn gmail_read_archive(core: State<'_, Core>) -> Result<PrepareStatus, CommandError> {
    drop_archive_jobs(&core)?;
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::clear_takeout(&ctx)?;
    core.start_job(GMAIL, JOB_KIND, JOB_TITLE, JOB_PART)?;
    gmail_status(&core)
}

/// Forget the archive and the summary. The file on disk is left as it is (GM-01, GM-02).
#[tauri::command]
#[specta::specta]
pub fn gmail_forget_archive(core: State<'_, Core>) -> Result<PrepareStatus, CommandError> {
    drop_archive_jobs(&core)?;
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::clear_takeout(&ctx)?;
    core.forget_file(GMAIL, FILE_KEY)?;
    gmail_status(&core)
}

/// Record the provider the user picked. Nothing is picked until this (GM-04).
#[tauri::command]
#[specta::specta]
pub fn gmail_pick_provider(
    core: State<'_, Core>,
    provider_id: String,
) -> Result<ProviderChoice, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::pick_provider(
        &ctx,
        &provider_id,
    )?)
}

/// The setup step for the picked provider, and the address if one is kept (GM-06).
#[tauri::command]
#[specta::specta]
pub fn gmail_setup(core: State<'_, Core>) -> Result<Option<Setup>, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::setup(&ctx)?)
}

/// Check the new address and keep it, or say why it was refused (GM-06, GM-24).
#[tauri::command]
#[specta::specta]
pub fn gmail_use_address(
    core: State<'_, Core>,
    address: String,
) -> Result<UseAddress, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::use_address(&ctx, &address)?)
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
/// the app password and start reading the folders. The password is kept in
/// the keychain only when Gmail accepts it. An archive that was the mail
/// source is forgotten, since Gmail is now (GM-26).
#[tauri::command]
#[specta::specta]
pub async fn gmail_imap_connect(
    core: State<'_, Core>,
    server: String,
    port: u16,
    user: String,
    password: String,
) -> Result<GmailImapResult, CommandError> {
    core.approve_host(GMAIL, GMAIL_IMAP_HOST_ID, &server, port)?;
    let was_source = gmail_status(&core)?.mail_from_gmail;
    let ctx = core.context(GMAIL)?;
    let problem = tauri::async_runtime::spawn_blocking(move || {
        dealphabet_degoogle_gmail::gmail_imap_connect(&ctx, &user, &password)
    })
    .await??;
    if problem.is_none() {
        if !was_source {
            drop_archive_jobs(&core)?;
            core.forget_file(GMAIL, FILE_KEY)?;
        }
        core.delete_job(GMAIL, GMAIL_IMAP_JOB_KIND)?;
        core.start_job(GMAIL, GMAIL_IMAP_JOB_KIND, GMAIL_IMAP_JOB_TITLE, JOB_PART)?;
    }
    Ok(GmailImapResult {
        status: gmail_status(&core)?,
        problem,
    })
}

/// Count each Gmail folder again, live (GM-26).
#[tauri::command]
#[specta::specta]
pub async fn gmail_imap_recount(core: State<'_, Core>) -> Result<GmailImapResult, CommandError> {
    let ctx = core.context(GMAIL)?;
    let problem = tauri::async_runtime::spawn_blocking(move || {
        dealphabet_degoogle_gmail::gmail_imap_recount(&ctx)
    })
    .await??;
    Ok(GmailImapResult {
        status: gmail_status(&core)?,
        problem,
    })
}

/// Forget the app password. What was read, scanned, or copied stays (GM-26).
#[tauri::command]
#[specta::specta]
pub fn gmail_imap_disconnect(core: State<'_, Core>) -> Result<PrepareStatus, CommandError> {
    core.delete_job(GMAIL, GMAIL_IMAP_JOB_KIND)?;
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::gmail_imap_disconnect(&ctx)?;
    gmail_status(&core)
}
