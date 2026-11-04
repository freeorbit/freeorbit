//! The file picker on Scan mail: a folder's entries and the keys that move
//! through them.

use std::fs;
use std::path::PathBuf;

use crossterm::event::KeyCode;

use super::{App, PAGE};

/// What a file picker can read.
const MAIL_FILES: [&str; 4] = [".zip", ".tgz", ".tar.gz", ".mbox"];

/// A folder being browsed for a file to scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picker {
    pub folder: PathBuf,
    /// Folders first, each ending in `/`, and then the files that can be read.
    pub entries: Vec<String>,
    pub cursor: usize,
}

impl Picker {
    /// The folder's subfolders and the mail files it can scan, each sorted.
    /// Hidden entries are left out.
    pub fn open(folder: PathBuf) -> Self {
        let mut folders = Vec::new();
        let mut files = Vec::new();
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            if entry.path().is_dir() {
                folders.push(format!("{name}/"));
            } else if MAIL_FILES
                .iter()
                .any(|ending| name.to_lowercase().ends_with(ending))
            {
                files.push(name);
            }
        }
        folders.sort();
        files.sort();
        folders.append(&mut files);
        Self {
            folder,
            entries: folders,
            cursor: 0,
        }
    }

    fn up(&self) -> Option<Self> {
        self.folder
            .parent()
            .map(|parent| Self::open(parent.to_path_buf()))
    }
}

/// Where the picker starts: Downloads if there is one, else the home folder.
pub(super) fn start_folder() -> PathBuf {
    let home = std::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from);
    let downloads = home.join("Downloads");
    if downloads.is_dir() {
        downloads
    } else {
        home
    }
}

impl App<'_> {
    /// Move through the picker, open a folder, or scan the file chosen.
    pub(super) fn picker_key(&mut self, key: KeyCode) {
        let Some(picker) = self.picker.as_mut() else {
            return;
        };
        match key {
            KeyCode::Esc => self.picker = None,
            KeyCode::Down | KeyCode::Char('j') => {
                picker.cursor = (picker.cursor + 1).min(picker.entries.len().saturating_sub(1));
            }
            KeyCode::Up | KeyCode::Char('k') => picker.cursor = picker.cursor.saturating_sub(1),
            KeyCode::PageDown => {
                picker.cursor = (picker.cursor + PAGE).min(picker.entries.len().saturating_sub(1));
            }
            KeyCode::PageUp => picker.cursor = picker.cursor.saturating_sub(PAGE),
            KeyCode::Home => picker.cursor = 0,
            KeyCode::End => picker.cursor = picker.entries.len().saturating_sub(1),
            KeyCode::Backspace | KeyCode::Left => {
                if let Some(parent) = picker.up() {
                    *picker = parent;
                }
            }
            KeyCode::Enter | KeyCode::Right => {
                let Some(name) = picker.entries.get(picker.cursor) else {
                    return;
                };
                let path = picker.folder.join(name.trim_end_matches('/'));
                if name.ends_with('/') {
                    *picker = Picker::open(path);
                } else {
                    self.picker = None;
                    self.scan(&path);
                }
            }
            _ => {}
        }
    }
}
