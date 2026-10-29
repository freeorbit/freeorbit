//! Commands the UI calls. Each one that touches a plugin goes through
//! `Core::context` or `Core::check`, so the permission check cannot be skipped.

use std::path::Path;

use dealphabet_core::{
    Accent, AppState, Appearance, Core, DataFolder, JourneyPlace, PluginSummary,
};
use dealphabet_degoogle_gmail::{
    ItemState, JourneyStatus, MoveItem, MoveState, OwnGuide, PrepareStatus, ProviderChoice,
    ScanStatus, ServiceGuide, Setup, UseAddress, COPY_HOST_ID, COPY_JOB_KIND, COPY_JOB_TITLE,
    FILE_KEY, JOB_KIND, JOB_PART, JOB_TITLE, SCAN_JOB_KIND, SCAN_JOB_PART, SCAN_JOB_TITLE,
};
use dealphabet_plugin_api::JobSnapshot;
use serde::Serialize;
use specta::Type;
use tauri::State;

#[derive(Debug, Serialize, Type)]
pub struct CommandError {
    pub message: String,
}

impl<E: std::fmt::Display> From<E> for CommandError {
    fn from(err: E) -> Self {
        Self {
            message: err.to_string(),
        }
    }
}

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
}

#[tauri::command]
#[specta::specta]
pub fn app_info(core: State<'_, Core>) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        data_dir: core.data_dir().display().to_string(),
    }
}

#[tauri::command]
#[specta::specta]
pub fn app_state(core: State<'_, Core>) -> Result<AppState, CommandError> {
    Ok(core.app_state()?)
}

#[tauri::command]
#[specta::specta]
pub fn accept_privacy(core: State<'_, Core>) -> Result<AppState, CommandError> {
    core.accept_privacy()?;
    Ok(core.app_state()?)
}

/// The data folder and how much of it is used (APP-18). This does not move it.
#[tauri::command]
#[specta::specta]
pub fn data_folder(core: State<'_, Core>) -> Result<DataFolder, CommandError> {
    Ok(core.data_folder()?)
}

/// Turn advanced mode on or off (APP-19). Plugin data and the assistant stay as they are.
#[tauri::command]
#[specta::specta]
pub fn set_advanced_mode(core: State<'_, Core>, on: bool) -> Result<AppState, CommandError> {
    Ok(core.set_advanced_mode(on)?)
}

/// Store Light or Dark, and one accent (APP-22). Plugin data and the assistant stay as they are.
#[tauri::command]
#[specta::specta]
pub fn set_appearance(
    core: State<'_, Core>,
    appearance: Appearance,
    accent: Accent,
) -> Result<AppState, CommandError> {
    Ok(core.set_appearance(appearance, accent)?)
}

#[tauri::command]
#[specta::specta]
pub fn list_plugins(core: State<'_, Core>) -> Result<Vec<PluginSummary>, CommandError> {
    Ok(core.plugins()?)
}

/// Approve a plugin's manifest (APP-04). `declinedLines` are catalog line ids.
/// A required line cancels the install. Declined optional AI tools are kept.
#[tauri::command]
#[specta::specta]
pub fn install_plugin(
    core: State<'_, Core>,
    plugin_id: String,
    declined_lines: Vec<String>,
) -> Result<(), CommandError> {
    let lines: Vec<&str> = declined_lines.iter().map(String::as_str).collect();
    core.install(&plugin_id, &lines)?;
    Ok(())
}

/// Turn a plugin off or on (APP-06). Its data stays either way.
#[tauri::command]
#[specta::specta]
pub fn set_plugin_enabled(
    core: State<'_, Core>,
    plugin_id: String,
    enabled: bool,
) -> Result<(), CommandError> {
    core.set_enabled(&plugin_id, enabled)?;
    Ok(())
}

/// Hide the plugin and remove its keychain entries (APP-07).
/// `deleteData` also removes the plugin folder.
#[tauri::command]
#[specta::specta]
pub fn uninstall_plugin(
    core: State<'_, Core>,
    plugin_id: String,
    delete_data: bool,
) -> Result<(), CommandError> {
    core.uninstall(&plugin_id, delete_data)?;
    Ok(())
}

/// Delete the plugin folder and its keychain entries (APP-08).
/// The plugin can be installed, or already uninstalled with data kept.
#[tauri::command]
#[specta::specta]
pub fn delete_plugin_data(core: State<'_, Core>, plugin_id: String) -> Result<(), CommandError> {
    core.delete_data(&plugin_id)?;
    Ok(())
}

/// Where the user left a journey, if one is on and installed (APP-11).
#[tauri::command]
#[specta::specta]
pub fn journey_place(core: State<'_, Core>) -> Result<Option<JourneyPlace>, CommandError> {
    Ok(core.journey_place()?)
}

/// Save where the user is, as they move (APP-09, APP-10). Quitting leaves it.
#[tauri::command]
#[specta::specta]
pub fn set_journey_place(
    core: State<'_, Core>,
    plugin_id: String,
    part: String,
    item: String,
) -> Result<JourneyPlace, CommandError> {
    Ok(core.set_journey_place(&plugin_id, &part, &item)?)
}

#[tauri::command]
#[specta::specta]
pub fn gmail_journey_status(core: State<'_, Core>) -> Result<JourneyStatus, CommandError> {
    let ctx = core.context("degoogle-gmail")?;
    Ok(dealphabet_degoogle_gmail::journey_status(&ctx)?)
}

/// Record the Gmail journey as in progress (APP-09).
#[tauri::command]
#[specta::specta]
pub fn gmail_start_journey(core: State<'_, Core>) -> Result<JourneyStatus, CommandError> {
    let ctx = core.context("degoogle-gmail")?;
    Ok(dealphabet_degoogle_gmail::start_journey(&ctx)?)
}

/// The providers in snapshot order, and the pick if there is one (GM-03, GM-04).
#[tauri::command]
#[specta::specta]
pub fn gmail_provider_choice(core: State<'_, Core>) -> Result<ProviderChoice, CommandError> {
    let ctx = core.context("degoogle-gmail")?;
    Ok(dealphabet_degoogle_gmail::provider_choice(&ctx)?)
}

const GMAIL: &str = "degoogle-gmail";

/// Jobs the shell's Activity box shows (GM-01, and later long jobs).
#[tauri::command]
#[specta::specta]
pub fn list_jobs(core: State<'_, Core>) -> Result<Vec<JobSnapshot>, CommandError> {
    Ok(core.jobs()?)
}

/// Continue paused jobs for one plugin (APP-11).
#[tauri::command]
#[specta::specta]
pub fn resume_jobs(core: State<'_, Core>, plugin_id: String) -> Result<(), CommandError> {
    core.resume_jobs(&plugin_id)?;
    Ok(())
}

/// Pause this plugin's running jobs at their next checkpoint (APP-10, GM-13).
#[tauri::command]
#[specta::specta]
pub fn pause_jobs(core: State<'_, Core>, plugin_id: String) -> Result<(), CommandError> {
    core.pause_plugin_jobs(&plugin_id)?;
    Ok(())
}

/// Steps whose explanation is hidden (APP-23).
#[tauri::command]
#[specta::specta]
pub fn hidden_help_steps(
    core: State<'_, Core>,
    plugin_id: String,
) -> Result<Vec<String>, CommandError> {
    Ok(core.hidden_help(&plugin_id)?)
}

/// Hide or show one step's explanation. It stays hidden across a restart (APP-23).
#[tauri::command]
#[specta::specta]
pub fn set_help_hidden(
    core: State<'_, Core>,
    plugin_id: String,
    step_id: String,
    hidden: bool,
) -> Result<Vec<String>, CommandError> {
    core.set_help_hidden(&plugin_id, &step_id, hidden)?;
    Ok(core.hidden_help(&plugin_id)?)
}

fn gmail_status(core: &Core) -> Result<PrepareStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    let job = core
        .jobs()?
        .into_iter()
        .find(|job| job.plugin_id == GMAIL && job.kind == JOB_KIND);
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

/// A new or forgotten archive stops every job that reads it: the Takeout
/// read, the scan, and the move's saves.
fn drop_archive_jobs(core: &Core) -> Result<(), CommandError> {
    core.delete_job(GMAIL, JOB_KIND)?;
    core.delete_job(GMAIL, SCAN_JOB_KIND)?;
    for item in MoveItem::ALL {
        core.delete_job(GMAIL, item.job())?;
    }
    core.delete_job(GMAIL, COPY_JOB_KIND)?;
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
    let ctx = core.context("degoogle-gmail")?;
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

/// The move page, with where each file was saved. Plugins never see these
/// paths. The app shows them so the user can find the file (GM-07 to GM-10).
#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MoveView {
    pub state: MoveState,
    pub mail_to: Option<String>,
    pub contacts_to: Option<String>,
    pub calendar_to: Option<String>,
}

fn gmail_move(core: &Core) -> Result<MoveView, CommandError> {
    let ctx = core.context(GMAIL)?;
    let jobs: Vec<JobSnapshot> = core
        .jobs()?
        .into_iter()
        .filter(|job| job.plugin_id == GMAIL)
        .collect();
    let place = |item: MoveItem| -> Result<Option<String>, CommandError> {
        Ok(core
            .save_target(GMAIL, item.target())?
            .map(|path| path.to_string_lossy().into_owned()))
    };
    Ok(MoveView {
        state: dealphabet_degoogle_gmail::move_state(&ctx, &jobs)?,
        mail_to: place(MoveItem::Mail)?,
        contacts_to: place(MoveItem::Contacts)?,
        calendar_to: place(MoveItem::Calendar)?,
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
    core.start_job(
        GMAIL,
        item.job(),
        item.job_title(),
        dealphabet_degoogle_gmail::MOVE_JOB_PART,
    )?;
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
    let folders: Vec<String> = gmail_move(&core)?
        .state
        .folders
        .into_iter()
        .map(|folder| folder.name)
        .collect();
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
    let included = gmail_move(&core)?
        .state
        .folders
        .into_iter()
        .filter(|folder| folder.included)
        .map(|folder| folder.name)
        .collect();
    dealphabet_degoogle_gmail::copy_begin(&ctx, &included)?;
    core.start_job(
        GMAIL,
        COPY_JOB_KIND,
        COPY_JOB_TITLE,
        dealphabet_degoogle_gmail::MOVE_JOB_PART,
    )?;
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

fn gmail_tell(core: &Core) -> Result<dealphabet_degoogle_gmail::Tell, CommandError> {
    let ctx = core.context(GMAIL)?;
    let jobs: Vec<JobSnapshot> = core
        .jobs()?
        .into_iter()
        .filter(|job| job.plugin_id == GMAIL)
        .collect();
    Ok(dealphabet_degoogle_gmail::tell_state(&ctx, &jobs)?)
}

/// The Tell your contacts tab (GM-19, GM-20).
#[tauri::command]
#[specta::specta]
pub fn gmail_tell_state(
    core: State<'_, Core>,
) -> Result<dealphabet_degoogle_gmail::Tell, CommandError> {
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
) -> Result<dealphabet_degoogle_gmail::Tell, CommandError> {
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
) -> Result<dealphabet_degoogle_gmail::Tell, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::tell_set_message(&ctx, &subject, &body)?;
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
) -> Result<dealphabet_degoogle_gmail::Tell, CommandError> {
    core.approve_host(
        GMAIL,
        dealphabet_degoogle_gmail::TELL_HOST_ID,
        &server,
        port,
    )?;
    core.delete_job(GMAIL, dealphabet_degoogle_gmail::TELL_JOB_KIND)?;
    core.start_job(
        GMAIL,
        dealphabet_degoogle_gmail::TELL_JOB_KIND,
        dealphabet_degoogle_gmail::TELL_JOB_TITLE,
        "accounts",
    )?;
    gmail_tell(&core)
}

/// "I sent it": the user sent the message at their provider themselves.
#[tauri::command]
#[specta::specta]
pub fn gmail_tell_told(
    core: State<'_, Core>,
) -> Result<dealphabet_degoogle_gmail::Tell, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::tell_mark_told(&ctx)?;
    gmail_tell(&core)
}

/// "Finish without telling anyone" (GM-19).
#[tauri::command]
#[specta::specta]
pub fn gmail_tell_finish_without(
    core: State<'_, Core>,
) -> Result<dealphabet_degoogle_gmail::Tell, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::tell_finish_without(&ctx)?;
    gmail_tell(&core)
}

fn gmail_scan(core: &Core) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    let job = core
        .jobs()?
        .into_iter()
        .find(|job| job.plugin_id == GMAIL && job.kind == SCAN_JOB_KIND);
    Ok(dealphabet_degoogle_gmail::scan_status(&ctx, job.as_ref())?)
}

/// Organizations found so far, and whether the scan is running (GM-13).
#[tauri::command]
#[specta::specta]
pub fn gmail_scan_status(core: State<'_, Core>) -> Result<ScanStatus, CommandError> {
    gmail_scan(&core)
}

/// Scan the Takeout mailbox that was already read. Headers only (GM-13).
#[tauri::command]
#[specta::specta]
pub fn gmail_start_scan(core: State<'_, Core>) -> Result<ScanStatus, CommandError> {
    core.delete_job(GMAIL, SCAN_JOB_KIND)?;
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::clear_scan(&ctx)?;
    core.start_job(GMAIL, SCAN_JOB_KIND, SCAN_JOB_TITLE, SCAN_JOB_PART)?;
    gmail_scan(&core)
}

/// Move a service into a category. The move sticks across a plugin update (GM-14).
#[tauri::command]
#[specta::specta]
pub fn gmail_set_service_category(
    core: State<'_, Core>,
    organization: String,
    category_id: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::set_category(&ctx, &organization, &category_id)?;
    gmail_scan(&core)
}

/// Move a service earlier or later inside its category (GM-15).
#[tauri::command]
#[specta::specta]
pub fn gmail_move_service(
    core: State<'_, Core>,
    organization: String,
    direction: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::move_service(&ctx, &organization, &direction)?;
    gmail_scan(&core)
}

/// Move a category earlier or later. This leaves the suggestion (GM-15).
#[tauri::command]
#[specta::specta]
pub fn gmail_move_category(
    core: State<'_, Core>,
    category_id: String,
    direction: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::move_category(&ctx, &category_id, &direction)?;
    gmail_scan(&core)
}

/// Put the groups and the rows back on the suggested order (GM-15).
#[tauri::command]
#[specta::specta]
pub fn gmail_reset_service_order(core: State<'_, Core>) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::reset_order(&ctx)?;
    gmail_scan(&core)
}

/// Record what the user did with one service. This does not log in or send mail (GM-17).
#[tauri::command]
#[specta::specta]
pub fn gmail_set_service_status(
    core: State<'_, Core>,
    organization: String,
    status: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::set_status(&ctx, &organization, &status)?;
    gmail_scan(&core)
}

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GmailServiceAdded {
    /// The row to open: the new one, or the one already on the list.
    pub organization: String,
    pub already_listed: bool,
    pub scan: ScanStatus,
}

/// Add a service the scan missed, by name (GM-32).
#[tauri::command]
#[specta::specta]
pub fn gmail_add_service(
    core: State<'_, Core>,
    name: String,
) -> Result<GmailServiceAdded, CommandError> {
    let ctx = core.context(GMAIL)?;
    let added = dealphabet_degoogle_gmail::add_service(&ctx, &name)?;
    Ok(GmailServiceAdded {
        organization: added.organization,
        already_listed: added.already_listed,
        scan: gmail_scan(&core)?,
    })
}

/// Remove a service the user added, with its status (GM-32).
#[tauri::command]
#[specta::specta]
pub fn gmail_remove_service(
    core: State<'_, Core>,
    organization: String,
) -> Result<ScanStatus, CommandError> {
    let ctx = core.context(GMAIL)?;
    dealphabet_degoogle_gmail::remove_service(&ctx, &organization)?;
    gmail_scan(&core)
}

/// Write the whole checklist to a file the user chose (GM-27).
/// `format` is `markdown` or `csv`.
#[tauri::command]
#[specta::specta]
pub fn gmail_export_checklist(
    core: State<'_, Core>,
    format: String,
    path: String,
) -> Result<(), CommandError> {
    let ctx = core.context(GMAIL)?;
    let text = dealphabet_degoogle_gmail::export_checklist(&ctx, &format)?;
    std::fs::write(Path::new(&path), text)?;
    Ok(())
}

/// The guide on an open service: ours, the user's, and whether ours was
/// updated since they saved theirs (GM-16, GM-31).
#[tauri::command]
#[specta::specta]
pub fn gmail_service_guide(
    core: State<'_, Core>,
    organization: String,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::service_guide(
        &ctx,
        &organization,
    )?)
}

/// Save the user's own guide. With nothing in it, it works like Clear (GM-31).
#[tauri::command]
#[specta::specta]
pub fn gmail_save_guide(
    core: State<'_, Core>,
    organization: String,
    guide: OwnGuide,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::save_guide(
        &ctx,
        &organization,
        guide,
    )?)
}

/// Clear, or "Use our guide": remove the user's own guide (GM-31).
#[tauri::command]
#[specta::specta]
pub fn gmail_clear_guide(
    core: State<'_, Core>,
    organization: String,
) -> Result<ServiceGuide, CommandError> {
    let ctx = core.context(GMAIL)?;
    Ok(dealphabet_degoogle_gmail::clear_guide(&ctx, &organization)?)
}
