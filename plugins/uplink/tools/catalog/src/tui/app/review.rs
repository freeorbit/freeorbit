//! What the Review screen reads: the drafts, and each beside the guide it
//! would replace.

use std::fs;

use crate::draft::DraftRecord;
use crate::status::{ServiceState, StatusRow};
use crate::tui::guide::{readable, NO_GUIDE};

use super::App;

impl App<'_> {
    /// The services with a draft, for the Review screen.
    pub fn drafts(&self) -> Vec<&StatusRow> {
        self.services
            .iter()
            .filter(|row| row.state == ServiceState::Draft)
            .collect()
    }

    fn draft_id(&self) -> Option<&str> {
        self.drafts().get(self.cursor).map(|row| row.id.as_str())
    }

    /// The draft under the cursor, as a person reads it, with the model's notes.
    pub fn draft_text(&self) -> String {
        let Some(id) = self.draft_id() else {
            return "No drafts are waiting.".to_owned();
        };
        let Ok(text) = fs::read_to_string(self.repo.draft_file(id)) else {
            return "This draft could not be read.".to_owned();
        };
        let mut out = readable(id, &text);
        if let Ok(record) = DraftRecord::read(&self.repo, id) {
            if !record.notes.is_empty() {
                out.push_str(&format!("\nThe model's notes\n{}\n", record.notes));
            }
        }
        out
    }

    /// The guide the draft would replace.
    pub fn current_text(&self) -> String {
        let Some(id) = self.draft_id() else {
            return String::new();
        };
        match fs::read_to_string(self.repo.service_file(id)) {
            Ok(text) => readable(id, &text),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => NO_GUIDE.to_owned(),
            Err(_) => "This guide could not be read.".to_owned(),
        }
    }

    /// True when the draft has a guide to read beside it.
    pub fn has_guide(&self) -> bool {
        self.draft_id().is_some() && self.current_text() != NO_GUIDE
    }
}
