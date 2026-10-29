//! Prepare: the journey, the Takeout archive, the provider, and the new
//! address (GM-01 to GM-06).

use std::path::Path;

use dealphabet_core::Core;
use dealphabet_degoogle_gmail::{
    JourneyStatus, PrepareStatus, ProviderChoice, Setup, UseAddress, FILE_KEY, JOB_KIND, JOB_PART,
    JOB_TITLE,
};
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
    let job = job(core, JOB_KIND)?;
    Ok(dealphabet_degoogle_gmail::prepare_status(
        &ctx,
        job.as_ref(),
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
