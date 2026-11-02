mod commands;

use std::sync::Arc;

use dealphabet_core::data_folder::location::{self, Located};
use dealphabet_core::{Core, KeyringSecrets, SecretStore, TestFolderSecrets};
use dealphabet_plugin_api::Plugin;
use tauri::Manager;

/// The only place, with `apps/desktop/src/plugins.ts`, that names plugins.
fn plugins() -> Vec<Arc<dyn Plugin>> {
    vec![Arc::new(dealphabet_degoogle_gmail::DegoogleGmail::new())]
}

const BINDINGS: &str = "../../../packages/plugin-client/src/bindings.ts";

/// How long the shell waits between asking core which plugins are due.
const TICK_CHECK: std::time::Duration = std::time::Duration::from_secs(60);

/// Every command and constant the UI can reach, for the bindings.
pub fn specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    let builder = tauri_specta::Builder::<tauri::Wry>::new()
        .constant(
            "PROVIDERS_ACTION",
            dealphabet_degoogle_gmail::PROVIDERS_ACTION,
        )
        .constant("SENDER_ACTION", dealphabet_degoogle_gmail::SENDER_ACTION)
        .constant("DRAFT_ACTION", dealphabet_degoogle_gmail::DRAFT_ACTION)
        .constant("GUIDE_ACTION", dealphabet_degoogle_gmail::GUIDE_ACTION);
    builder.commands(tauri_specta::collect_commands![
        commands::app::app_info,
        commands::app::app_state,
        commands::app::accept_privacy,
        commands::app::data_folder,
        commands::update::update_state,
        commands::update::set_update_check,
        commands::update::check_for_update,
        commands::update::install_update,
        commands::data::missing_data_folder,
        commands::data::retry_data_folder,
        commands::data::choose_data_folder,
        commands::data::back_up,
        commands::data::restore_backup,
        commands::data::take_restored_from,
        commands::data::move_data_folder,
        commands::app::assistant_settings,
        commands::app::set_assistant_on,
        commands::app::set_ollama_address,
        commands::app::set_default_model,
        commands::app::find_models,
        commands::app::cloud_service,
        commands::app::connect_cloud,
        commands::app::check_cloud,
        commands::app::confirm_cloud,
        commands::app::remove_cloud_key,
        commands::assistant::assistant_panel,
        commands::assistant::chat_state,
        commands::assistant::send_chat,
        commands::assistant::set_plugin_model,
        commands::assistant::assistant_actions,
        commands::assistant::ask_assistant_about,
        commands::assistant::clear_assistant_topic,
        commands::assistant::start_assistant_draft,
        commands::assistant::assistant_draft,
        commands::assistant::clear_assistant_draft,
        commands::assistant::start_assistant_proposal,
        commands::assistant::save_assistant_proposal,
        commands::assistant::tool_servers,
        commands::assistant::connect_tool_server,
        commands::assistant::remove_tool_server,
        commands::assistant::plugin_tool_uses,
        commands::assistant::set_plugin_tool_use,
        commands::assistant::answer_tool_ask,
        commands::assistant::dismiss_model_tip,
        commands::app::model_status,
        commands::app::start_model_download,
        commands::app::cancel_model_download,
        commands::app::remove_model,
        commands::app::set_look,
        commands::app::reset_appearance,
        commands::app::set_appearance,
        commands::app::list_plugins,
        commands::app::install_plugin,
        commands::app::set_plugin_enabled,
        commands::app::accept_plugin_lines,
        commands::app::uninstall_plugin,
        commands::app::delete_plugin_data,
        commands::app::journey_place,
        commands::app::set_journey_place,
        commands::gmail::prepare::gmail_journey_status,
        commands::gmail::prepare::gmail_start_journey,
        commands::gmail::prepare::gmail_provider_choice,
        commands::gmail::prepare::gmail_pick_provider,
        commands::gmail::prepare::gmail_setup,
        commands::gmail::prepare::gmail_use_address,
        commands::gmail::moving::gmail_move_state,
        commands::gmail::moving::gmail_move_choose,
        commands::gmail::moving::gmail_move_save,
        commands::gmail::moving::gmail_move_mark,
        commands::gmail::moving::gmail_move_count,
        commands::gmail::moving::gmail_move_accept,
        commands::gmail::moving::gmail_copy_connect,
        commands::gmail::moving::gmail_copy_disconnect,
        commands::gmail::moving::gmail_copy_start,
        commands::gmail::moving::gmail_copy_count,
        commands::gmail::moving::gmail_copy_accept,
        commands::gmail::moving::gmail_forward_step,
        commands::gmail::moving::gmail_review_mark,
        commands::gmail::tell::gmail_tell_state,
        commands::gmail::tell::gmail_tell_pick,
        commands::gmail::tell::gmail_tell_message,
        commands::gmail::tell::gmail_tell_use_draft,
        commands::gmail::tell::gmail_tell_use_template,
        commands::gmail::tell::gmail_tell_send,
        commands::gmail::tell::gmail_tell_told,
        commands::gmail::tell::gmail_tell_finish_without,
        commands::gmail::finish::gmail_finish,
        commands::gmail::finish::gmail_watch_check,
        commands::gmail::finish::gmail_watch_takeout,
        commands::gmail::finish::gmail_watch_decide,
        commands::gmail::finish::gmail_watch_stop,
        commands::gmail::finish::gmail_finish_backup,
        commands::gmail::finish::gmail_retire,
        commands::app::list_jobs,
        commands::app::resume_jobs,
        commands::app::pause_jobs,
        commands::app::hidden_help_steps,
        commands::app::set_help_hidden,
        commands::gmail::prepare::gmail_prepare_status,
        commands::gmail::prepare::gmail_note_archive,
        commands::gmail::prepare::gmail_read_archive,
        commands::gmail::prepare::gmail_forget_archive,
        commands::gmail::prepare::gmail_imap_connect,
        commands::gmail::prepare::gmail_imap_recount,
        commands::gmail::prepare::gmail_imap_disconnect,
        commands::gmail::accounts::gmail_scan_status,
        commands::gmail::accounts::gmail_start_scan,
        commands::gmail::accounts::gmail_set_service_category,
        commands::gmail::accounts::gmail_move_service,
        commands::gmail::accounts::gmail_move_category,
        commands::gmail::accounts::gmail_reset_service_order,
        commands::gmail::accounts::gmail_set_service_status,
        commands::gmail::accounts::gmail_add_service,
        commands::gmail::accounts::gmail_remove_service,
        commands::gmail::accounts::gmail_export_checklist,
        commands::gmail::accounts::gmail_service_guide,
        commands::gmail::accounts::gmail_save_guide,
        commands::gmail::accounts::gmail_clear_guide,
    ])
}

/// Write the TypeScript bindings the UI is typed against.
pub fn export_bindings(builder: &tauri_specta::Builder<tauri::Wry>) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(BINDINGS);
    builder
        .export(
            specta_typescript::Typescript::default()
                .header("// Generated by apps/desktop/src-tauri. Do not edit.\n"),
            path,
        )
        .expect("export TypeScript bindings");
}

/// Start the app: core, the window, the ticks, and the quit handling.
pub fn run() {
    let builder = specta_builder();

    #[cfg(debug_assertions)]
    export_bindings(&builder);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);
            #[cfg(debug_assertions)]
            test_window_size(app);
            let default_dir = app.path().app_data_dir()?;
            let missing = match location::locate(&default_dir)? {
                Located::Ready(dir) => {
                    app.manage(Core::open(&dir, plugins(), secrets_for(app, &default_dir))?);
                    None
                }
                Located::Missing(dir) => Some(dir.display().to_string()),
            };
            app.manage(commands::data::Startup {
                default_dir,
                missing,
            });
            app.manage(commands::update::PendingUpdate::default());
            commands::update::check_at_launch(app.handle().clone());
            tick_while_open(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("build Dealphabet")
        .run(|app, event| {
            // A quit must not leave the model runner holding its memory.
            if let tauri::RunEvent::Exit = event {
                if let Some(core) = app.try_state::<Core>() {
                    core.stop_model_runner();
                }
            }
        });
}

/// Give plugins their periodic turn at launch and while the app is open. Core
/// decides which are due, so this wakes often and each plugin keeps its own
/// interval. It is not a background service.
fn tick_while_open(handle: tauri::AppHandle) {
    std::thread::spawn(move || loop {
        if let Some(core) = handle.try_state::<Core>() {
            core.tick(std::time::Instant::now());
        }
        std::thread::sleep(TICK_CHECK);
    });
}

/// In a debug build, `DEALPHABET_WINDOW_SIZE=800x560` opens the window at that
/// size, so the app-testing skill can check the narrow layout (APP-25).
#[cfg(debug_assertions)]
fn test_window_size(app: &tauri::App) {
    let Ok(text) = std::env::var("DEALPHABET_WINDOW_SIZE") else {
        return;
    };
    let Some((w, h)) = text.split_once('x') else {
        return;
    };
    let (Ok(w), Ok(h)) = (w.parse::<f64>(), h.parse::<f64>()) else {
        return;
    };
    for window in app.webview_windows().values() {
        let _ = window.set_size(tauri::LogicalSize::new(w, h));
    }
}

/// The keychain for this app's start folder. The real one is the platform's
/// default, with no `XDG_DATA_HOME` override. Any other, such as the one the
/// app-testing skill starts, gets its own keychain names, so a test password
/// never sits beside a real one. A folder move leaves the start folder alone,
/// so the same keychain entries stay in use (APP-18).
fn secrets_for(app: &tauri::App, default_dir: &std::path::Path) -> Arc<dyn SecretStore> {
    let real = real_data_dir(app);
    if real.as_deref() == Some(default_dir) {
        Arc::new(KeyringSecrets)
    } else {
        Arc::new(TestFolderSecrets::new(
            Arc::new(KeyringSecrets),
            default_dir,
        ))
    }
}

fn real_data_dir(app: &tauri::App) -> Option<std::path::PathBuf> {
    if cfg!(target_os = "linux") {
        let home = app.path().home_dir().ok()?;
        Some(home.join(".local/share").join(&app.config().identifier))
    } else {
        app.path().app_data_dir().ok()
    }
}

#[cfg(test)]
mod tests {
    /// `cargo test` keeps the committed bindings in step with the commands.
    #[test]
    fn export_bindings() {
        super::export_bindings(&super::specta_builder());
    }
}
