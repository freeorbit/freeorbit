mod commands;

use std::sync::Arc;

use freeorbit_core::data_folder::location::{self, Located};
use freeorbit_core::{Core, FileSecrets, KeyringSecrets, SecretStore, TestFolderSecrets};
use freeorbit_plugin_api::Plugin;
use tauri::{Emitter, Manager};

/// The only place, with `apps/desktop/src/plugins.ts`, that lists the
/// built-in plugins. Each plugin crate exports its own id.
fn plugins() -> Vec<Arc<dyn Plugin>> {
    vec![
        Arc::new(freeorbit_uplink::Uplink::new()),
        Arc::new(freeorbit_downlink::Downlink::new()),
    ]
}

const BINDINGS: &str = "../../../packages/plugin-client/src/bindings.ts";

/// The developer build's own commands, typed apart so an everyday build's
/// bindings never name them (D-GM-136).
#[cfg(feature = "dev-catalog")]
const DEV_BINDINGS: &str = "../../../packages/plugin-client/src/dev-bindings.ts";

/// How long the shell waits between asking core which plugins are due.
const TICK_CHECK: std::time::Duration = std::time::Duration::from_secs(60);

/// Every command and constant the UI can reach, for the bindings.
pub fn specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    let builder = tauri_specta::Builder::<tauri::Wry>::new()
        .constant("PROVIDERS_ACTION", freeorbit_uplink::PROVIDERS_ACTION)
        .constant("SENDER_ACTION", freeorbit_uplink::SENDER_ACTION)
        .constant("DRAFT_ACTION", freeorbit_uplink::DRAFT_ACTION)
        .constant("GUIDE_ACTION", freeorbit_uplink::GUIDE_ACTION)
        .constant("UPLINK_ID", freeorbit_uplink::ID)
        .constant("DOWNLINK_ID", freeorbit_downlink::ID)
        .constant("REPLY_ACTION", freeorbit_downlink::REPLY_ACTION)
        .constant("RIGHTS_ACTION", freeorbit_downlink::RIGHTS_ACTION)
        .constant("REWORD_ACTION", freeorbit_downlink::REWORD_ACTION);
    builder.commands(tauri_specta::collect_commands![
        commands::app::app_info,
        commands::app_menu::app_menu,
        commands::app_menu::add_app_menu,
        commands::app_menu::remove_app_menu,
        commands::window::window_menu,
        commands::window::restart_app,
        commands::app::app_state,
        commands::app::accept_privacy,
        commands::app::set_setup_step,
        commands::app::support_state,
        commands::app::support_not_now,
        commands::app::set_support_given,
        commands::app::set_support_ask_yearly,
        commands::app::handover_targets,
        commands::app::handover_offer,
        commands::app::handover_send,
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
        commands::data::take_restored,
        commands::data::check_move_target,
        commands::data::check_passphrase,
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
        commands::claude::claude_state,
        commands::claude::connect_claude,
        commands::claude::remove_claude_key,
        commands::assistant::assistant_panel,
        commands::assistant::chat_state,
        commands::assistant::send_chat,
        commands::assistant::set_plugin_model,
        commands::assistant::assistant_actions,
        commands::assistant::ask_assistant_about,
        commands::assistant::clear_assistant_topic,
        commands::assistant::start_assistant_draft,
        commands::assistant::rewrite_assistant_topic,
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
        commands::app::set_launch_when_paused,
        commands::app::list_plugins,
        commands::app::install_plugin,
        commands::app::set_plugin_enabled,
        commands::app::accept_plugin_lines,
        commands::app::uninstall_plugin,
        commands::app::delete_plugin_data,
        commands::app::journey_place,
        commands::app::paused_journeys,
        commands::app::set_journey_place,
        commands::downlink::downlink_start_journey,
        commands::downlink::downlink_overview,
        commands::downlink::prepare::downlink_countries,
        commands::downlink::prepare::downlink_residence,
        commands::downlink::prepare::downlink_set_residence,
        commands::downlink::prepare::downlink_search_companies,
        commands::downlink::prepare::downlink_my_companies,
        commands::downlink::prepare::downlink_pick_companies,
        commands::downlink::prepare::downlink_check_own,
        commands::downlink::prepare::downlink_save_own,
        commands::downlink::prepare::downlink_last_handover,
        commands::downlink::records::downlink_export,
        commands::downlink::records::downlink_removal,
        commands::downlink::records::downlink_remove,
        commands::downlink::requests::downlink_requests,
        commands::downlink::requests::downlink_start_request,
        commands::downlink::requests::downlink_request,
        commands::downlink::requests::downlink_check_letter,
        commands::downlink::requests::downlink_set_rights,
        commands::downlink::requests::downlink_set_details,
        commands::downlink::requests::downlink_set_letter,
        commands::downlink::requests::downlink_save_letter,
        commands::downlink::requests::downlink_save_follow_letter,
        commands::downlink::requests::downlink_mark_sent,
        commands::downlink::requests::downlink_due_preview,
        commands::downlink::requests::downlink_new_choices,
        commands::downlink::requests::downlink_mark,
        commands::downlink::requests::downlink_close,
        commands::downlink::requests::downlink_reopen,
        commands::downlink::requests::downlink_undo,
        commands::downlink::requests::downlink_set_draft,
        commands::downlink::requests::downlink_set_check,
        commands::downlink::requests::downlink_check_again,
        commands::downlink::requests::downlink_default_check,
        commands::downlink::requests::downlink_set_dates,
        commands::uplink::prepare::uplink_journey_status,
        commands::uplink::prepare::uplink_start_journey,
        commands::uplink::prepare::uplink_provider_choice,
        commands::uplink::prepare::uplink_pick_provider,
        commands::uplink::prepare::uplink_setup,
        commands::uplink::prepare::uplink_use_address,
        commands::uplink::moving::uplink_move_state,
        commands::uplink::moving::uplink_move_choose,
        commands::uplink::moving::uplink_move_choose_all,
        commands::uplink::moving::uplink_move_save,
        commands::uplink::moving::uplink_move_mark,
        commands::uplink::moving::uplink_move_count,
        commands::uplink::moving::uplink_move_accept,
        commands::uplink::moving::uplink_copy_connect,
        commands::uplink::moving::uplink_copy_disconnect,
        commands::uplink::moving::uplink_copy_start,
        commands::uplink::moving::uplink_copy_count,
        commands::uplink::moving::uplink_copy_accept,
        commands::uplink::moving::uplink_forward_step,
        commands::uplink::moving::uplink_review_mark,
        commands::uplink::tell::uplink_tell_state,
        commands::uplink::tell::uplink_tell_summary,
        commands::uplink::tell::uplink_tell_pick,
        commands::uplink::tell::uplink_tell_message,
        commands::uplink::tell::uplink_tell_use_draft,
        commands::uplink::tell::uplink_tell_use_template,
        commands::uplink::tell::uplink_tell_send,
        commands::uplink::tell::uplink_tell_told,
        commands::uplink::tell::uplink_tell_finish_without,
        commands::uplink::finish::uplink_finish,
        commands::uplink::finish::uplink_watch_check,
        commands::uplink::finish::uplink_watch_takeout,
        commands::uplink::finish::uplink_watch_decide,
        commands::uplink::finish::uplink_watch_stop,
        commands::uplink::finish::uplink_finish_backup,
        commands::uplink::finish::uplink_retire,
        commands::app::list_jobs,
        commands::app::resume_jobs,
        commands::app::pause_jobs,
        commands::app::hidden_help_steps,
        commands::app::set_help_hidden,
        commands::uplink::prepare::uplink_prepare_status,
        commands::uplink::prepare::uplink_note_archive,
        commands::uplink::prepare::uplink_add_archive_files,
        commands::uplink::prepare::uplink_add_offered_files,
        commands::uplink::prepare::uplink_remove_archive_file,
        commands::uplink::prepare::uplink_keep_mail,
        commands::uplink::prepare::uplink_replace_mail,
        commands::uplink::prepare::uplink_read_archive,
        commands::uplink::prepare::uplink_forget_archive,
        commands::uplink::prepare::uplink_imap_connect,
        commands::uplink::prepare::uplink_imap_recount,
        commands::uplink::prepare::uplink_imap_disconnect,
        commands::uplink::accounts::uplink_scan_status,
        commands::uplink::accounts::uplink_service_seen,
        commands::uplink::accounts::uplink_start_scan,
        commands::uplink::accounts::uplink_set_service_category,
        commands::uplink::accounts::uplink_move_service,
        commands::uplink::accounts::uplink_move_category,
        commands::uplink::accounts::uplink_reset_service_order,
        commands::uplink::accounts::uplink_set_service_status,
        commands::uplink::accounts::uplink_split_service,
        commands::uplink::accounts::uplink_suggest_preview,
        commands::uplink::accounts::uplink_suggest_categories,
        commands::uplink::accounts::uplink_confirm_suggestions,
        commands::uplink::accounts::uplink_add_service,
        commands::uplink::accounts::uplink_remove_service,
        commands::uplink::accounts::uplink_export_checklist,
        commands::uplink::accounts::uplink_service_guide,
        commands::uplink::accounts::uplink_save_guide,
        commands::uplink::accounts::uplink_clear_guide,
        commands::uplink::accounts::uplink_add_task,
        commands::uplink::accounts::uplink_rename_task,
        commands::uplink::accounts::uplink_remove_task,
        commands::uplink::accounts::uplink_guide_subject,
        commands::uplink::guides::uplink_guides,
        commands::uplink::guides::uplink_set_guide_ticks,
        commands::uplink::guides::uplink_fetch_guides,
        commands::uplink::guides::uplink_stop_guides,
        commands::uplink::guides::uplink_mark_guides_checked,
        commands::uplink::guides::uplink_discard_found_guides,
        commands::uplink::guides::uplink_save_found_guide,
        commands::uplink::guides::uplink_set_guide_check_ticks,
        commands::uplink::guides::uplink_check_guides,
        commands::uplink::guides::uplink_flag_guide,
        commands::uplink::guides::uplink_unflag_guide,
        commands::uplink::guides::uplink_guides_run_seen,
        commands::uplink::guides::uplink_ask_guide_delete_account,
        commands::uplink::guides::uplink_pick_guide_task,
    ])
}

/// The developer build's commands: Add to shipped catalog (GM-41).
#[cfg(feature = "dev-catalog")]
pub fn dev_specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new().commands(tauri_specta::collect_commands![
        commands::uplink::ship::uplink_ship_preview,
        commands::uplink::ship::uplink_ship_choose_repo,
        commands::uplink::ship::uplink_ship_write,
        commands::uplink::ship::uplink_ship_list,
        commands::uplink::ship::uplink_ship_list_choose_repo,
        commands::uplink::ship::uplink_ship_panel_tasks,
    ])
}

/// The names `dev_specta_builder` answers, so one handler can send each call
/// to the builder that has it.
#[cfg(feature = "dev-catalog")]
const DEV_COMMANDS: [&str; 6] = [
    "uplink_ship_preview",
    "uplink_ship_choose_repo",
    "uplink_ship_write",
    "uplink_ship_list",
    "uplink_ship_list_choose_repo",
    "uplink_ship_panel_tasks",
];

/// Write the TypeScript bindings the UI is typed against. The file is replaced
/// only when it changes, since each write makes Vite reload every open window,
/// and a screen review runs several apps on one Vite.
pub fn export_bindings(builder: &tauri_specta::Builder<tauri::Wry>) {
    export_to(builder, BINDINGS);
}

fn export_to(builder: &tauri_specta::Builder<tauri::Wry>, file: &str) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    // Outside the watched folder, so the draft itself does not wake Vite, and
    // in a new folder only this user can open, so nothing planted in the shared
    // temp folder is followed (SEC-059).
    let dir = private_dir().expect("make a folder for the TypeScript bindings draft");
    let fresh = dir.join("bindings.ts");
    builder
        .export(
            specta_typescript::Typescript::default()
                .header("// Generated by apps/desktop/src-tauri. Do not edit.\n"),
            &fresh,
        )
        .expect("export TypeScript bindings");
    let text = std::fs::read(&fresh).expect("read the exported TypeScript bindings");
    let _ = std::fs::remove_dir_all(&dir);
    if std::fs::read(&path).ok().as_deref() != Some(text.as_slice()) {
        std::fs::write(&path, text).expect("write the TypeScript bindings");
    }
}

/// A new folder in the temp folder that only this user can open. Creating it
/// fails on a name that already exists, so the next name is tried instead.
fn private_dir() -> std::io::Result<std::path::PathBuf> {
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    for n in 0..100 {
        let dir =
            std::env::temp_dir().join(format!("freeorbit-bindings-{}-{n}", std::process::id()));
        match builder.create(&dir) {
            Ok(()) => return Ok(dir),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
    Err(std::io::ErrorKind::AlreadyExists.into())
}

/// The event a batch of changed data arrives as in the window. The UI's
/// `useLive` listens for it (D-APP-081).
pub const DATA_CHANGED: &str = "data-changed";

/// Where the app should start instead of `cwd`, when `cwd` is inside the
/// AppImage's read-only mount (`appdir`): home, so a save dialog given only a
/// file name opens somewhere writable (D-APP-154). `None` leaves `cwd` as it is.
fn start_folder(
    cwd: &std::path::Path,
    appdir: Option<&std::path::Path>,
    home: Option<&std::path::Path>,
) -> Option<std::path::PathBuf> {
    let appdir = appdir.filter(|dir| !dir.as_os_str().is_empty())?;
    let home = home.filter(|dir| dir.is_absolute())?;
    cwd.starts_with(appdir).then(|| home.to_path_buf())
}

/// Move out of the AppImage's mount before any dialog can open (D-APP-154).
fn leave_appimage_mount() {
    let Ok(cwd) = std::env::current_dir() else {
        return;
    };
    let appdir = std::env::var_os("APPDIR").map(std::path::PathBuf::from);
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    if let Some(home) = start_folder(&cwd, appdir.as_deref(), home.as_deref()) {
        let _ = std::env::set_current_dir(home);
    }
}

/// Start the app: core, the window, the ticks, and the quit handling.
pub fn run() {
    leave_appimage_mount();
    let builder = specta_builder();

    #[cfg(debug_assertions)]
    export_bindings(&builder);
    #[cfg(feature = "dev-catalog")]
    let dev = dev_specta_builder();
    #[cfg(feature = "dev-catalog")]
    export_to(&dev, DEV_BINDINGS);
    #[cfg(feature = "dev-catalog")]
    let handler = {
        let (main, dev) = (builder.invoke_handler(), dev.invoke_handler());
        move |invoke: tauri::ipc::Invoke<tauri::Wry>| {
            if DEV_COMMANDS.contains(&invoke.message.command()) {
                dev(invoke)
            } else {
                main(invoke)
            }
        }
    };
    #[cfg(not(feature = "dev-catalog"))]
    let handler = builder.invoke_handler();

    let app = tauri::Builder::default();
    #[cfg(debug_assertions)]
    let app = match test_today() {
        Some(script) => app.plugin(script),
        None => app,
    };
    app.plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(handler)
        .setup(move |app| {
            builder.mount_events(app);
            let default_dir = app.path().app_data_dir()?;
            // A debug build in a start folder other than the real one is the
            // test tools', as for its keychain (secrets_for): it holds still.
            let under_test = cfg!(debug_assertions)
                && real_data_dir(app).as_deref() != Some(default_dir.as_path());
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
            // The media capture records motion, so it asks to move (FREEORBIT_AGENT_MOTION).
            let still = under_test && std::env::var_os("FREEORBIT_AGENT_MOTION").is_none();
            commands::window::open_main(app.handle(), still)?;
            #[cfg(debug_assertions)]
            test_window_size(app);
            app.manage(commands::update::PendingUpdate::default());
            commands::update::check_at_launch(app.handle().clone());
            // Each batch of changed data goes to the window, where pages
            // refetch: nothing polls (D-APP-080, D-APP-081).
            if let Some(core) = app.try_state::<Core>() {
                let handle = app.handle().clone();
                core.on_changes(std::sync::Arc::new(move |batch| {
                    let _ = handle.emit(DATA_CHANGED, batch);
                }));
            }
            tick_while_open(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("build Freeorbit")
        .run(|app, event| {
            // A quit must not leave the model runner holding its memory, or
            // the databases open: the process ends without dropping Core, so
            // close stops both and lets SQLite remove its -wal (D-APP-157).
            if let tauri::RunEvent::Exit = event {
                if let Some(core) = app.try_state::<Core>() {
                    core.close();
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

/// In a debug build, `FREEORBIT_TODAY=2026-05-14` makes that the page's today,
/// so a test scenario's due dates read as its spec means them. The page reads
/// it through `today()`; the backend never reads the clock.
#[cfg(debug_assertions)]
fn test_today() -> Option<tauri::plugin::TauriPlugin<tauri::Wry>> {
    let day = std::env::var("FREEORBIT_TODAY").ok()?;
    let valid = day.len() == 10
        && day.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        });
    if !valid {
        return None;
    }
    Some(
        tauri::plugin::Builder::new("test-today")
            .js_init_script(format!("window.__FREEORBIT_TODAY__ = \"{day}\";"))
            .build(),
    )
}

/// In a debug build, `FREEORBIT_WINDOW_SIZE=800x560` opens the window at that
/// size, so the app-testing skill can check the narrow layout (APP-25).
#[cfg(debug_assertions)]
fn test_window_size(app: &tauri::App) {
    let Ok(text) = std::env::var("FREEORBIT_WINDOW_SIZE") else {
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
    } else if let Some(file) = test_secrets_file(default_dir) {
        Arc::new(FileSecrets::new(file))
    } else {
        Arc::new(TestFolderSecrets::new(
            Arc::new(KeyringSecrets),
            default_dir,
        ))
    }
}

/// In a debug build, `FREEORBIT_TEST_SECRETS=test-secrets.json` keeps a test
/// folder's secrets in that file in the folder instead of the keychain, as a
/// scenario wrote them. Only a plain file name is taken, so it stays inside.
#[cfg(debug_assertions)]
fn test_secrets_file(default_dir: &std::path::Path) -> Option<std::path::PathBuf> {
    let name = std::env::var("FREEORBIT_TEST_SECRETS").ok()?;
    freeorbit_core::storage::paths::plain_file_name(&name).then(|| default_dir.join(name))
}

#[cfg(not(debug_assertions))]
fn test_secrets_file(_default_dir: &std::path::Path) -> Option<std::path::PathBuf> {
    None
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
    use std::path::Path;

    use super::start_folder;

    #[test]
    fn inside_the_appimage_mount_starts_in_home() {
        let mount = Path::new("/tmp/.mount_FreeorAB12");
        let home = Path::new("/home/sam");
        assert_eq!(
            start_folder(&mount.join("usr"), Some(mount), Some(home)),
            Some(home.to_path_buf())
        );
    }

    #[test]
    fn outside_an_appimage_the_start_folder_stays() {
        let home = Path::new("/home/sam");
        assert_eq!(
            start_folder(Path::new("/home/sam/work"), None, Some(home)),
            None
        );
        let mount = Path::new("/tmp/.mount_FreeorAB12");
        assert_eq!(
            start_folder(Path::new("/home/sam/work"), Some(mount), Some(home)),
            None
        );
    }

    #[test]
    fn no_usable_home_or_appdir_changes_nothing() {
        let mount = Path::new("/tmp/.mount_FreeorAB12");
        assert_eq!(start_folder(&mount.join("usr"), Some(mount), None), None);
        assert_eq!(
            start_folder(&mount.join("usr"), Some(mount), Some(Path::new("relative"))),
            None
        );
        assert_eq!(
            start_folder(
                Path::new("/anywhere"),
                Some(Path::new("")),
                Some(Path::new("/home/sam"))
            ),
            None
        );
    }

    /// `cargo test` keeps the committed bindings in step with the commands.
    #[test]
    fn export_bindings() {
        super::export_bindings(&super::specta_builder());
    }

    /// `cargo test -p freeorbit-desktop --features dev-catalog` keeps the
    /// developer build's bindings in step (D-GM-136).
    #[cfg(feature = "dev-catalog")]
    #[test]
    fn export_dev_bindings() {
        super::export_to(&super::dev_specta_builder(), super::DEV_BINDINGS);
    }
}
