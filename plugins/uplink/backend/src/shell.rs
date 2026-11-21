//! Journey rules the shell's commands call. The shell only passes core's
//! answers in and maps the result to a Tauri command.

use std::collections::BTreeSet;

use freeorbit_plugin_api::{CoreStep, JobSnapshot, PluginContext, PluginError};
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

const CLEAR_TAKEOUT: &str = "clear-takeout";
const CLEAR_SCAN: &str = "clear-scan";
const BEGIN_COPY: &str = "begin-copy";
const BEGIN_SAVE: &str = "begin-save:";

fn delete_job(kind: &str) -> CoreStep {
    CoreStep::DeleteJob {
        kind: kind.to_owned(),
    }
}

fn start_job(kind: &str, title: &str, part: &str) -> CoreStep {
    CoreStep::StartJob {
        kind: kind.to_owned(),
        title: title.to_owned(),
        part: part.to_owned(),
    }
}

fn plugin_step(step: String) -> CoreStep {
    CoreStep::Plugin { step }
}

/// Stop what reads the archive, then forget what was read from it.
pub fn drop_archive_steps() -> Vec<CoreStep> {
    let mut steps: Vec<CoreStep> = archive_jobs().into_iter().map(delete_job).collect();
    steps.push(plugin_step(CLEAR_TAKEOUT.to_owned()));
    steps
}

/// Read the picked archive from the start (GM-01, GM-02).
pub fn read_archive_steps() -> Vec<CoreStep> {
    let mut steps = drop_archive_steps();
    steps.push(start_job(
        crate::takeout::JOB_KIND,
        crate::takeout::JOB_TITLE,
        crate::takeout::JOB_PART,
    ));
    steps
}

/// Read the files chosen since the read, alone, adding what they hold to
/// what was read (D-GM-152).
pub fn read_new_files_steps() -> Vec<CoreStep> {
    vec![
        delete_job(crate::takeout::JOB_KIND),
        start_job(
            crate::takeout::JOB_KIND,
            crate::takeout::JOB_TITLE,
            crate::takeout::JOB_PART,
        ),
    ]
}

/// Forget the archive and all that was read from it (GM-01, GM-02).
pub fn forget_archive_steps() -> Vec<CoreStep> {
    let mut steps = drop_archive_steps();
    steps.push(CoreStep::ForgetFile {
        key: crate::takeout::FILE_KEY.to_owned(),
    });
    steps
}

/// Scan the mail again from the start (GM-13).
pub fn start_scan_steps() -> Vec<CoreStep> {
    use crate::services::scan::{JOB_KIND, JOB_PART, JOB_TITLE};
    vec![
        delete_job(JOB_KIND),
        plugin_step(CLEAR_SCAN.to_owned()),
        start_job(JOB_KIND, JOB_TITLE, JOB_PART),
    ]
}

/// Save one item to its picked target (GM-07 to GM-10).
pub fn move_save_steps(item: MoveItem) -> Vec<CoreStep> {
    vec![
        delete_job(item.job()),
        plugin_step(format!("{BEGIN_SAVE}{}", item.id())),
        start_job(item.job(), item.job_title(), crate::moving::JOB_PART),
    ]
}

/// Start the copy, or retry the folders that are not copied yet (GM-07).
pub fn copy_start_steps() -> Vec<CoreStep> {
    use crate::moving::copy::{JOB_KIND, JOB_TITLE};
    vec![
        delete_job(JOB_KIND),
        plugin_step(BEGIN_COPY.to_owned()),
        start_job(JOB_KIND, JOB_TITLE, crate::moving::JOB_PART),
    ]
}

/// Send to each person (GM-20).
pub fn tell_send_steps() -> Vec<CoreStep> {
    use crate::tell::{JOB_KIND, JOB_PART, JOB_TITLE};
    vec![
        delete_job(JOB_KIND),
        start_job(JOB_KIND, JOB_TITLE, JOB_PART),
    ]
}

/// One `CoreStep::Plugin` from the lists above.
pub fn run_step(ctx: &PluginContext, step: &str) -> Result<(), PluginError> {
    if let Some(item) = step.strip_prefix(BEGIN_SAVE) {
        let item = MoveItem::ALL
            .into_iter()
            .find(|candidate| candidate.id() == item)
            .ok_or_else(|| PluginError::Other(format!("no item `{item}`")))?;
        return crate::moving::begin_save(ctx, item);
    }
    match step {
        CLEAR_TAKEOUT => crate::takeout::clear(ctx),
        CLEAR_SCAN => crate::services::scan::clear(ctx),
        BEGIN_COPY => {
            let included = ticked_folders(&crate::moving::view::state(ctx, &[])?);
            crate::moving::copy::begin(ctx, &included)
        }
        _ => Err(PluginError::Other(format!("no step `{step}`"))),
    }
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
