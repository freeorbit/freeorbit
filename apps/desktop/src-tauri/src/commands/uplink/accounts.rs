//! Accounts: the services the scan found, their order and status, the
//! export, and the guides (GM-13 to GM-17, GM-27, GM-31, GM-32).

use crate::commands::blocking;
use std::path::Path;
use std::sync::Mutex;
use tauri::AppHandle;

use freeorbit_core::Core;
use freeorbit_uplink::{
    OwnGuide, ScanStatus, ServiceGuide, SuggestPreview, SuggestService, EXPORT_TARGET,
    SCAN_JOB_KIND, SUGGEST_JOB_KIND, SUGGEST_JOB_TITLE, SUGGEST_TOOL_LINE,
};
use serde::Serialize;
use specta::Type;

use super::{job, CommandError, UPLINK};

fn scan_view(core: &Core) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(UPLINK)?;
    let job = job(core, SCAN_JOB_KIND)?;
    // Rows go without their hosts and addresses; the open row asks for its
    // own with uplink_service_seen (PERF-005).
    Ok(freeorbit_uplink::scan_for_list(
        freeorbit_uplink::scan_status(&ctx, job.as_ref())?,
    ))
}

/// The hosts and addresses one service's mail came from, for its open row (GM-13).
#[tauri::command]
#[specta::specta]
pub async fn uplink_service_seen(
    app: AppHandle,
    organization: String,
) -> Result<Vec<String>, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::service_seen(&ctx, &organization)?)
    })
    .await
}

/// Organizations found so far, and whether the scan is running (GM-13).
#[tauri::command]
#[specta::specta]
pub async fn uplink_scan_status(app: AppHandle) -> Result<ScanStatus, CommandError> {
    blocking(app, scan_view).await
}

/// Scan the Takeout mailbox that was already read. Headers only (GM-13).
#[tauri::command]
#[specta::specta]
pub async fn uplink_start_scan(app: AppHandle) -> Result<ScanStatus, CommandError> {
    blocking(app, move |core| {
        core.apply(UPLINK, &freeorbit_uplink::start_scan_steps())?;
        scan_view(core)
    })
    .await
}

/// Move a service into a category. The move sticks across a plugin update (GM-14).
#[tauri::command]
#[specta::specta]
pub async fn uplink_set_service_category(
    app: AppHandle,
    organization: String,
    category_id: String,
) -> Result<ScanStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::set_category(&ctx, &organization, &category_id)?;
        scan_view(core)
    })
    .await
}

/// Move a service earlier or later inside its category (GM-15).
#[tauri::command]
#[specta::specta]
pub async fn uplink_move_service(
    app: AppHandle,
    organization: String,
    direction: String,
) -> Result<ScanStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::move_service(&ctx, &organization, &direction)?;
        scan_view(core)
    })
    .await
}

/// Move a category earlier or later. This leaves the suggestion (GM-15).
#[tauri::command]
#[specta::specta]
pub async fn uplink_move_category(
    app: AppHandle,
    category_id: String,
    direction: String,
) -> Result<ScanStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::move_category(&ctx, &category_id, &direction)?;
        scan_view(core)
    })
    .await
}

/// Put the groups and the rows back on the suggested order (GM-15).
#[tauri::command]
#[specta::specta]
pub async fn uplink_reset_service_order(app: AppHandle) -> Result<ScanStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::reset_order(&ctx)?;
        scan_view(core)
    })
    .await
}

/// Record what the user did with one service. This does not log in or send mail (GM-17).
#[tauri::command]
#[specta::specta]
pub async fn uplink_set_service_status(
    app: AppHandle,
    organization: String,
    status: String,
) -> Result<ScanStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::set_status(&ctx, &organization, &status)?;
        scan_view(core)
    })
    .await
}

/// Split a row of one company back into its parts, each with what was set
/// on it. The split sticks across a rescan and a plugin update (GM-43).
#[tauri::command]
#[specta::specta]
pub async fn uplink_split_service(
    app: AppHandle,
    organization: String,
) -> Result<ScanStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::split_service(&ctx, &organization)?;
        scan_view(core)
    })
    .await
}

/// What Suggest categories would send, and its estimate. Nothing is sent (GM-42.3).
#[tauri::command]
#[specta::specta]
pub async fn uplink_suggest_preview(app: AppHandle) -> Result<SuggestPreview, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::suggest_preview(&ctx)?)
    })
    .await
}

/// Held while Suggest categories starts, so two starts cannot both pass the
/// running check, and the second cannot reset the first's allowance (ERR-094).
static SUGGEST_STARTING: Mutex<()> = Mutex::new(());

/// Suggest categories, after its confirmation: the user's one yes covers
/// this run's requests (D-GM-119), and the run is a plugin job (GM-42). It
/// sends only `services`, the ones the confirmation listed, that are still
/// waiting (SEC-117) and still as it showed them (SEC-119).
#[tauri::command]
#[specta::specta]
pub async fn uplink_suggest_categories(
    app: AppHandle,
    services: Vec<SuggestService>,
) -> Result<ScanStatus, CommandError> {
    blocking(app, move |core| {
        {
            let _starting = SUGGEST_STARTING
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let ctx = core.context(UPLINK)?;
            if job(core, SUGGEST_JOB_KIND)?
                .is_some_and(|job| job.state == freeorbit_plugin_api::JobState::Running)
            {
                return Err(CommandError {
                    message: "Suggest categories is already running.".into(),
                });
            }
            let requests = freeorbit_uplink::start_suggest(&ctx, &services)?;
            core.allow_claude_tasks(UPLINK, SUGGEST_TOOL_LINE, requests)?;
            core.start_job(UPLINK, SUGGEST_JOB_KIND, SUGGEST_JOB_TITLE, "accounts")?;
        }
        scan_view(core)
    })
    .await
}

/// Make the assistant's suggestions the user's own: these services', or
/// with none named, every one still marked (GM-42.11, GM-42.12).
#[tauri::command]
#[specta::specta]
pub async fn uplink_confirm_suggestions(
    app: AppHandle,
    organizations: Option<Vec<String>>,
) -> Result<ScanStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::confirm_suggestions(&ctx, organizations)?;
        scan_view(core)
    })
    .await
}

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ServiceAdded {
    /// The row to open: the new one, or the one already on the list.
    pub organization: String,
    pub already_listed: bool,
    pub scan: ScanStatus,
}

/// Add a service the scan missed, by name (GM-32).
#[tauri::command]
#[specta::specta]
pub async fn uplink_add_service(
    app: AppHandle,
    name: String,
) -> Result<ServiceAdded, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        let added = freeorbit_uplink::add_service(&ctx, &name)?;
        Ok(ServiceAdded {
            organization: added.organization,
            already_listed: added.already_listed,
            scan: scan_view(core)?,
        })
    })
    .await
}

/// Remove a service the user added, with its status (GM-32).
#[tauri::command]
#[specta::specta]
pub async fn uplink_remove_service(
    app: AppHandle,
    organization: String,
) -> Result<ScanStatus, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::remove_service(&ctx, &organization)?;
        scan_view(core)
    })
    .await
}

/// Write the whole checklist to a file the user chose (GM-27), through a save
/// target like the move's files. `format` is `markdown` or `csv`.
#[tauri::command]
#[specta::specta]
pub async fn uplink_export_checklist(
    app: AppHandle,
    format: String,
    path: String,
) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.note_save_target(UPLINK, EXPORT_TARGET, Path::new(&path), false)?;
        let ctx = core.context(UPLINK)?;
        freeorbit_uplink::write_checklist(&ctx, &format)?;
        Ok(())
    })
    .await
}

/// The guide on an open service: ours, the user's, and whether ours was
/// updated since they saved theirs (GM-16, GM-31).
#[tauri::command]
#[specta::specta]
pub async fn uplink_service_guide(
    app: AppHandle,
    organization: String,
) -> Result<ServiceGuide, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::service_guide(&ctx, &organization)?)
    })
    .await
}

/// Save the user's own guide on one tab. With nothing in it, it works like
/// Clear (GM-31).
#[tauri::command]
#[specta::specta]
pub async fn uplink_save_guide(
    app: AppHandle,
    organization: String,
    tab: String,
    guide: OwnGuide,
) -> Result<ServiceGuide, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::save_guide(
            &ctx,
            &organization,
            &tab,
            guide,
        )?)
    })
    .await
}

/// Clear, or "Use our guide": remove the user's own guide on one tab (GM-31).
#[tauri::command]
#[specta::specta]
pub async fn uplink_clear_guide(
    app: AppHandle,
    organization: String,
    tab: String,
) -> Result<ServiceGuide, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::clear_guide(&ctx, &organization, &tab)?)
    })
    .await
}

/// Add a task of the user's own to a service (GM-31).
#[tauri::command]
#[specta::specta]
pub async fn uplink_add_task(
    app: AppHandle,
    organization: String,
    name: String,
) -> Result<ServiceGuide, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::add_task(&ctx, &organization, &name)?)
    })
    .await
}

/// Rename a task the user added (GM-31).
#[tauri::command]
#[specta::specta]
pub async fn uplink_rename_task(
    app: AppHandle,
    organization: String,
    tab: String,
    name: String,
) -> Result<ServiceGuide, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::rename_task(
            &ctx,
            &organization,
            &tab,
            &name,
        )?)
    })
    .await
}

/// Remove a task the user added, and its guide (GM-31).
#[tauri::command]
#[specta::specta]
pub async fn uplink_remove_task(
    app: AppHandle,
    organization: String,
    tab: String,
) -> Result<ServiceGuide, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(UPLINK)?;
        Ok(freeorbit_uplink::remove_task(&ctx, &organization, &tab)?)
    })
    .await
}

/// The subject the assistant gets for a tab of a row (GM-29).
#[tauri::command]
#[specta::specta]
pub fn uplink_guide_subject(organization: String, tab: String) -> String {
    freeorbit_uplink::guide_subject(&organization, &tab)
}
