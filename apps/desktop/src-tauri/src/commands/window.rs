//! The app's own title bar (D-DS-173). With the system's frame off, a
//! right-click on the drag area still opens the system's window menu, as a
//! frame's title bar would (docs/research/title-bar.md).

use freeorbit_core::{Core, TitleBar};
use tauri::{AppHandle, Manager, WebviewWindowBuilder};

use super::restart;

/// Make the main window from its config, with the system's frame or without
/// it, as the saved Title bar says (APP-39.14). On Wayland a window cannot
/// switch frames once open, so a change waits for the next launch (D-DS-176).
/// With no data folder yet the app draws its own, the default. macOS keeps its
/// own frame until a Mac can test the app's (Q-154). `still` holds motion
/// still, for a debug build the test tools start.
pub fn open_main(app: &AppHandle, still: bool) -> tauri::Result<()> {
    let Some(config) = app.config().app.windows.first().cloned() else {
        return Ok(());
    };
    let own = app
        .try_state::<Core>()
        .and_then(|core| core.app_state().ok())
        .is_none_or(|state| state.look.title_bar == TitleBar::Own);
    let framed = TITLE_BAR_FIXED || !own;
    let builder = WebviewWindowBuilder::from_config(app, &config)?.decorations(framed);
    // A debug build the test tools start holds still, so a screen is shot at
    // rest, as its frame is drawn: no transition is caught halfway.
    let builder = if still {
        builder.initialization_script("document.documentElement.dataset.still = '';")
    } else {
        builder
    };
    let window = builder.build()?;
    keep_clicks(&window);
    Ok(())
}

/// Whether the system always draws the window's frame here, so the Title bar
/// choice is not offered: macOS, until a Mac can test the app's own (Q-154,
/// D-DS-220).
const TITLE_BAR_FIXED: bool = cfg!(target_os = "macos");

/// Whether the Title bar choice is hidden, as the system's frame is fixed.
#[tauri::command]
#[specta::specta]
pub fn title_bar_fixed() -> bool {
    TITLE_BAR_FIXED
}

/// Restart the app, so a changed Title bar takes effect (D-DS-176).
#[tauri::command]
#[specta::specta]
pub fn restart_app(app: AppHandle) {
    restart(&app);
}

/// Open the system's window menu where the drag area was right-clicked. On
/// Linux, GTK needs the click's own event, which `keep_clicks` holds. Elsewhere
/// it does nothing yet.
#[tauri::command]
#[specta::specta]
pub fn window_menu(window: tauri::WebviewWindow) {
    #[cfg(target_os = "linux")]
    let _ = window
        .clone()
        .run_on_main_thread(move || linux::show_menu(&window));
    #[cfg(not(target_os = "linux"))]
    let _ = window;
}

/// Hold each right-click the webview takes, so `window_menu` can hand GTK the
/// event it asks for. Wayland opens the menu only for a real click's serial.
fn keep_clicks(window: &tauri::WebviewWindow) {
    #[cfg(target_os = "linux")]
    let _ = window.with_webview(|webview| linux::keep_clicks(&webview.inner()));
    #[cfg(not(target_os = "linux"))]
    let _ = window;
}

#[cfg(target_os = "linux")]
mod linux {
    use std::cell::RefCell;

    use gtk::prelude::*;

    thread_local! {
        /// The last right-click, on GTK's main thread, where every event is.
        static LAST_RIGHT_CLICK: RefCell<Option<gtk::gdk::Event>> = const { RefCell::new(None) };
    }

    pub fn keep_clicks(webview: &webkit2gtk::WebView) {
        webview.connect_button_press_event(|_, event| {
            if event.button() == 3 {
                let kept: &gtk::gdk::Event = event;
                LAST_RIGHT_CLICK.with(|last| *last.borrow_mut() = Some(kept.clone()));
            }
            gtk::glib::Propagation::Proceed
        });
    }

    pub fn show_menu(window: &tauri::WebviewWindow) {
        let Ok(toplevel) = window.gtk_window() else {
            return;
        };
        let Some(gdk_window) = toplevel.window() else {
            return;
        };
        LAST_RIGHT_CLICK.with(|last| {
            if let Some(event) = last.borrow_mut().as_mut() {
                gdk_window.show_window_menu(event);
            }
        });
    }
}
