//! Add the running AppImage to the desktop's app menu, only when asked
//! (APP-48, D-APP-155). Its rules live here, not in core, as they read the
//! AppImage's own environment and touch only the desktop (ARCH-016); the
//! commands run off the UI thread, as they write files (PERF-098). The entry and its icons go in the home folder's
//! standard places, named after the window's class, so the desktop shows
//! Freeorbit's icon for the open window. A marker line names the AppImage it
//! starts, so the row can tell an entry it wrote, and only removes its own.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use specta::Type;

use tauri::AppHandle;

use super::{blocking_app, CommandError};

/// The window's class, the icon's name, and the entry's file name.
const NAME: &str = "freeorbit-desktop";
/// The line that marks an entry as the app's own, naming its AppImage.
const MARK: &str = "X-Freeorbit-AppImage=";
/// The icon sizes the AppImage carries, as hicolor folder names.
const ICON_SIZES: &[&str] = &[
    "16x16",
    "24x24",
    "32x32",
    "64x64",
    "128x128",
    "256x256@2",
    "512x512",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum AppMenuState {
    /// Not an AppImage on Linux: the row is not shown.
    Unavailable,
    /// No entry of the app's own.
    Absent,
    /// The entry starts this AppImage.
    Added,
    /// The entry starts an AppImage somewhere else.
    Moved,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppMenu {
    pub state: AppMenuState,
    /// The AppImage the entry starts, when there is one, with `~` for home.
    pub starts: Option<String>,
}

/// Where the entry goes, and what it points at.
struct Places {
    appimage: PathBuf,
    appdir: PathBuf,
    data_home: PathBuf,
    home: Option<PathBuf>,
}

impl Places {
    /// The running AppImage's places, or `None` outside an AppImage on Linux.
    fn current() -> Option<Self> {
        if !cfg!(target_os = "linux") {
            return None;
        }
        let absolute = |name: &str| {
            std::env::var_os(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
        };
        let data_home = absolute("XDG_DATA_HOME")
            .or_else(|| absolute("HOME").map(|home| home.join(".local/share")))?;
        Some(Self {
            appimage: absolute("APPIMAGE")?,
            appdir: absolute("APPDIR")?,
            data_home,
            home: absolute("HOME"),
        })
    }

    /// A path as the row shows it: `~` for the home folder.
    fn shown(&self, path: &Path) -> String {
        match self
            .home
            .as_deref()
            .and_then(|home| path.strip_prefix(home).ok())
        {
            Some(rest) => format!("~/{}", rest.display()),
            None => path.display().to_string(),
        }
    }

    fn entry(&self) -> PathBuf {
        self.data_home
            .join("applications")
            .join(format!("{NAME}.desktop"))
    }

    fn icon(root: &Path, size: &str) -> PathBuf {
        root.join("icons/hicolor")
            .join(size)
            .join("apps")
            .join(format!("{NAME}.png"))
    }
}

/// The AppImage an entry of the app's own starts, from its marker line.
fn marked(entry: &str) -> Option<&str> {
    entry.lines().find_map(|line| line.strip_prefix(MARK))
}

/// The path as an Exec argument: quoted, with `%` doubled. A path the
/// desktop's quoting cannot carry safely is refused.
fn exec_arg(path: &Path) -> Result<String, CommandError> {
    let text = path.to_str().ok_or_else(rename)?;
    if text
        .chars()
        .any(|c| matches!(c, '"' | '`' | '$' | '\\' | '\n' | '\r'))
    {
        return Err(rename());
    }
    Ok(format!("\"{}\"", text.replace('%', "%%")))
}

fn rename() -> CommandError {
    CommandError {
        message: "The AppImage's name or folder has a character the app menu cannot hold. \
                  Rename it, then try again."
            .into(),
    }
}

fn entry_text(appimage: &Path) -> Result<String, CommandError> {
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName=Freeorbit\n\
         Comment=Leave a service, one plugin at a time.\nCategories=Utility;\n\
         Exec={exec}\nIcon={NAME}\nStartupWMClass={NAME}\nTerminal=false\n{MARK}{path}\n",
        exec = exec_arg(appimage)?,
        path = appimage.display(),
    ))
}

fn status(places: &Places) -> AppMenu {
    let text = fs::read_to_string(places.entry()).unwrap_or_default();
    match marked(&text) {
        None => AppMenu {
            state: AppMenuState::Absent,
            starts: None,
        },
        Some(starts) => AppMenu {
            state: if Path::new(starts) == places.appimage {
                AppMenuState::Added
            } else {
                AppMenuState::Moved
            },
            starts: Some(places.shown(Path::new(starts))),
        },
    }
}

/// Write the entry and the icons, pointing at this AppImage. Adding again
/// is how a moved entry is updated.
fn add(places: &Places) -> Result<AppMenu, CommandError> {
    let text = entry_text(&places.appimage)?;
    for size in ICON_SIZES {
        let from = Places::icon(&places.appdir.join("usr/share"), size);
        if from.is_file() {
            let to = Places::icon(&places.data_home, size);
            fs::create_dir_all(to.parent().unwrap_or(&places.data_home))?;
            fs::copy(&from, &to)?;
        }
    }
    let entry = places.entry();
    fs::create_dir_all(entry.parent().unwrap_or(&places.data_home))?;
    let part = entry.with_extension("part");
    fs::write(&part, text)?;
    fs::rename(&part, &entry)?;
    Ok(status(places))
}

/// Remove the entry and its icons, if the entry is the app's own.
fn remove(places: &Places) -> Result<AppMenu, CommandError> {
    let entry = places.entry();
    let text = fs::read_to_string(&entry).unwrap_or_default();
    if marked(&text).is_some() {
        fs::remove_file(&entry)?;
        for size in ICON_SIZES {
            let _ = fs::remove_file(Places::icon(&places.data_home, size));
        }
    }
    Ok(status(places))
}

const UNAVAILABLE: AppMenu = AppMenu {
    state: AppMenuState::Unavailable,
    starts: None,
};

// Each command reads and writes files, so its body runs on the blocking pool,
// as every other command's does (D-APP-078, MOD-398).

/// Whether the app is in the app menu, for Settings, General (APP-48).
#[tauri::command]
#[specta::specta]
pub async fn app_menu(app: AppHandle) -> Result<AppMenu, CommandError> {
    blocking_app(app, |_| {
        Ok(Places::current().map_or(UNAVAILABLE, |places| status(&places)))
    })
    .await
}

/// Add the app to the app menu, or point a moved entry at this AppImage.
#[tauri::command]
#[specta::specta]
pub async fn add_app_menu(app: AppHandle) -> Result<AppMenu, CommandError> {
    blocking_app(app, |_| {
        Places::current().map_or(Ok(UNAVAILABLE), |places| add(&places))
    })
    .await
}

/// Take the app's own entry and icons out of the app menu.
#[tauri::command]
#[specta::specta]
pub async fn remove_app_menu(app: AppHandle) -> Result<AppMenu, CommandError> {
    blocking_app(app, |_| {
        Places::current().map_or(Ok(UNAVAILABLE), |places| remove(&places))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(root: &Path) -> Places {
        let appdir = root.join("mount");
        let icon = Places::icon(&appdir.join("usr/share"), "128x128");
        fs::create_dir_all(icon.parent().unwrap()).unwrap();
        fs::write(&icon, b"png").unwrap();
        Places {
            appimage: root.join("Apps/Freeorbit.AppImage"),
            appdir,
            data_home: root.join("share"),
            home: Some(root.to_path_buf()),
        }
    }

    // APP-48.2: nothing is written before Add.
    #[test]
    fn nothing_is_written_until_added() {
        let root = tempfile::tempdir().unwrap();
        let places = places(root.path());
        assert_eq!(status(&places).state, AppMenuState::Absent);
        assert!(!places.data_home.exists());
    }

    // APP-48.2, APP-48.3: one entry and the icon, in the home folder's places, and Remove takes both.
    #[test]
    fn add_writes_the_entry_and_icon_then_remove_takes_both_away() {
        let root = tempfile::tempdir().unwrap();
        let places = places(root.path());
        let added = add(&places).unwrap();
        assert_eq!(added.state, AppMenuState::Added);
        let text = fs::read_to_string(places.entry()).unwrap();
        assert!(text.contains(&format!("Exec=\"{}\"", places.appimage.display())));
        assert!(text.contains("StartupWMClass=freeorbit-desktop"));
        let icon = Places::icon(&places.data_home, "128x128");
        assert!(icon.is_file());

        assert_eq!(remove(&places).unwrap().state, AppMenuState::Absent);
        assert!(!places.entry().exists());
        assert!(!icon.exists());
    }

    // APP-48.4
    #[test]
    fn a_moved_appimage_shows_the_old_place_and_add_updates_it() {
        let root = tempfile::tempdir().unwrap();
        let mut places = places(root.path());
        add(&places).unwrap();
        let old = "~/Apps/Freeorbit.AppImage".to_owned();
        places.appimage = root.path().join("Downloads/Freeorbit.AppImage");
        assert_eq!(
            status(&places),
            AppMenu {
                state: AppMenuState::Moved,
                starts: Some(old)
            }
        );
        assert_eq!(add(&places).unwrap().state, AppMenuState::Added);
    }

    #[test]
    fn an_entry_that_is_not_the_apps_own_is_left_alone() {
        let root = tempfile::tempdir().unwrap();
        let places = places(root.path());
        fs::create_dir_all(places.entry().parent().unwrap()).unwrap();
        fs::write(places.entry(), "[Desktop Entry]\nName=Someone else's\n").unwrap();
        assert_eq!(status(&places).state, AppMenuState::Absent);
        remove(&places).unwrap();
        assert!(places.entry().exists());
    }

    #[test]
    fn a_path_the_menu_cannot_quote_is_refused_and_percent_is_doubled() {
        assert!(exec_arg(Path::new("/home/sam/a$b.AppImage")).is_err());
        assert!(exec_arg(Path::new("/home/sam/a\"b.AppImage")).is_err());
        assert_eq!(
            exec_arg(Path::new("/home/sam/100%.AppImage")).unwrap(),
            "\"/home/sam/100%%.AppImage\""
        );
    }
}
