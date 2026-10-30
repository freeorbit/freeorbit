//! Journey rules the shell's commands call. The shell only passes core's
//! answers in and maps the result to a Tauri command.

use std::collections::BTreeSet;

use dealphabet_plugin_api::{JobSnapshot, PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use crate::moving::{MoveItem, MoveState};

/// A new or forgotten archive stops every job that reads it: the Takeout
/// read, the scan, the move's saves, and the copy.
pub fn archive_jobs() -> Vec<&'static str> {
    let mut kinds = vec![crate::takeout::JOB_KIND, crate::services::scan::JOB_KIND];
    kinds.extend(MoveItem::ALL.map(MoveItem::job));
    kinds.push(crate::moving::copy::JOB_KIND);
    kinds
}

/// The move page, with where each file was saved. The plugin never sees
/// these paths and never opens them: the shell looks each save target up in
/// core and this only puts the answer on the page, so the user can find the
/// file (GM-07 to GM-10).
#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MoveView {
    pub state: MoveState,
    pub mail_to: Option<String>,
    pub contacts_to: Option<String>,
    pub calendar_to: Option<String>,
}

/// `saved_to` gives the path behind a save target key, if the user picked one.
pub fn move_view<E: From<PluginError>>(
    ctx: &PluginContext,
    jobs: &[JobSnapshot],
    saved_to: impl Fn(&'static str) -> Result<Option<String>, E>,
) -> Result<MoveView, E> {
    Ok(MoveView {
        state: crate::moving::view::state(ctx, jobs)?,
        mail_to: saved_to(MoveItem::Mail.target())?,
        contacts_to: saved_to(MoveItem::Contacts.target())?,
        calendar_to: saved_to(MoveItem::Calendar.target())?,
    })
}

/// Every mail folder on the move page, for the copy to sign in against.
pub fn copy_folders(state: &MoveState) -> Vec<String> {
    state
        .folders
        .iter()
        .map(|folder| folder.name.clone())
        .collect()
}

/// The folders the user ticked, which the copy takes (GM-07).
pub fn ticked_folders(state: &MoveState) -> BTreeSet<String> {
    state
        .folders
        .iter()
        .filter(|folder| folder.included)
        .map(|folder| folder.name.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_jobs_cover_every_reader_once() {
        let kinds = archive_jobs();
        for kind in [
            crate::takeout::JOB_KIND,
            crate::services::scan::JOB_KIND,
            crate::moving::copy::JOB_KIND,
        ] {
            assert!(kinds.contains(&kind), "{kind}");
        }
        for item in MoveItem::ALL {
            assert!(kinds.contains(&item.job()));
        }
        let mut unique = kinds.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), kinds.len());
        assert!(!kinds.contains(&crate::tell::JOB_KIND));
    }
}
