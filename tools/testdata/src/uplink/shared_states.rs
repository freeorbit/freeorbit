//! The shared journey states of `shared/states.md` that rest on a later
//! dataset: `gmail-assessed` and `gmail-scan-complete` are DS-GM-27's and DS-GM-29's
//! states under their shared names, and the three overview states are built
//! from DS-GM-27 and DS-GM-32 (38e2, 38e3). `gmail-fresh` and `gmail-prepare-started`
//! hold no data and are in `scenarios.rs`. `gmail-update-asks-more` is the
//! app's APP-05 state, which rests on no dataset.

use freeorbit_core::{Core, CoreError};
use freeorbit_uplink as gmail;
use gmail::{ItemState, MoveItem};

use crate::scenarios::Scenario;
use crate::uplink::assess::states as d27;
use crate::uplink::move_mail::{self, SCRATCH_D32, SCRATCH_FILE};
use crate::uplink::new_provider::MARA;
use crate::uplink::prepared::{other, save, set_up};

const UPLINK: &str = freeorbit_uplink::ID;

/// Uplink's shared states: assessed, scan complete, the overview's three, and the update that asks for more.
pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "gmail-assessed",
            about: "The same as gmail-assess-summary: DS-GM-27 small read and the summary shown, not yet continued.",
            states: &["gmail-assessed"],
            build: d27::summary,
        },
        Scenario {
            name: "gmail-scan-complete",
            about: "The same as gmail-discover-scanned: DS-GM-29 tiny scanned, 22 rows, the explanation shown, the archive unchanged.",
            states: &["gmail-scan-complete"],
            build: crate::uplink::discover::scanned,
        },
        Scenario {
            name: "gmail-overview-import-waiting",
            about: "DS-GM-27 small read and scanned; Proton set up at mara.lindqvist@newmail.example.net; mail saved as a file, not marked imported; contacts saved and marked imported, no count typed; calendar not started; 6 services handled.",
            states: &["gmail-overview-import-waiting"],
            build: overview_import_waiting,
        },
        Scenario {
            name: "gmail-overview-folder-failed",
            about: "DS-GM-32 small read and scanned; Fastmail set up at mara.lindqvist@newmail.example.net; every folder copied but Receipts/2026, which failed under DS-GM-32 drop; contacts and calendars marked imported; forwarding waits on its confirmation; 3 services handled.",
            states: &["gmail-overview-folder-failed"],
            build: overview_folder_failed,
        },
        Scenario {
            name: "gmail-overview-copying",
            about: "gmail-move-copy-frozen on the plugin overview: DS-GM-32 small read, not scanned; Fastmail set up; Inbox copied and the rest held at 62% of the copies, paused there as the app shows it at start.",
            states: &["gmail-overview-copying"],
            build: overview_copying,
        },
        Scenario {
            name: "gmail-update-asks-more",
            about: "Uplink was installed when it asked for one network line less. After this update it asks for that line, so it starts off until the user decides.",
            states: &[],
            build: update_asks_more,
        },
    ]
}

/// Mark the first rows of the checklist with `marks`, in order.
fn mark_first(core: &Core, marks: &[&str]) -> Result<(), CoreError> {
    let ctx = core.context(UPLINK)?;
    let rows = gmail::scan_status(&ctx, None)?.services;
    if rows.len() < marks.len() {
        return Err(other("the checklist has a row for each mark"));
    }
    for (row, mark) in rows.iter().zip(marks) {
        gmail::set_status(&ctx, &row.organization, mark)?;
    }
    Ok(())
}

fn overview_import_waiting(core: &Core) -> Result<(), CoreError> {
    d27::summary(core)?;
    crate::uplink::read_scan(&core.context(UPLINK)?, &mut || false)?;
    set_up(core, "proton", MARA)?;
    save(core, MoveItem::Mail, SCRATCH_FILE)?;
    save(core, MoveItem::Contacts, SCRATCH_FILE)?;
    gmail::move_mark(
        &core.context(UPLINK)?,
        MoveItem::Contacts,
        ItemState::Imported,
    )?;
    mark_first(
        core,
        &[
            "done",
            "done",
            "done",
            "skipped",
            "unsubscribe",
            "delete-account",
        ],
    )?;
    core.set_journey_place(UPLINK, "", "")?;
    Ok(())
}

fn overview_folder_failed(core: &Core) -> Result<(), CoreError> {
    drop(move_mail::states::label_dropped_kept(core)?);
    let ctx = core.context(UPLINK)?;
    crate::uplink::read_scan(&ctx, &mut || false)?;
    for item in [MoveItem::Contacts, MoveItem::Calendar] {
        save(core, item, SCRATCH_D32)?;
        gmail::move_mark(&ctx, item, ItemState::Imported)?;
    }
    gmail::forward_step(&ctx, gmail::ForwardStep::Added)?;
    mark_first(core, &["done", "done", "unsubscribe"])?;
    core.set_journey_place(UPLINK, "", "")?;
    Ok(())
}

fn overview_copying(core: &Core) -> Result<(), CoreError> {
    drop(move_mail::frozen::copy_frozen(core)?);
    core.set_journey_place(UPLINK, "", "")?;
    Ok(())
}

/// Uplink as an older version: the same plugin, asking for its last network line less.
struct OlderUplink {
    inner: gmail::Uplink,
    manifest: freeorbit_plugin_api::Manifest,
}

impl freeorbit_plugin_api::Plugin for OlderUplink {
    fn manifest(&self) -> &freeorbit_plugin_api::Manifest {
        &self.manifest
    }

    fn migrations(&self) -> &'static [freeorbit_plugin_api::Migration] {
        self.inner.migrations()
    }
}

/// Installed through the older version, so this one shows its new line in the catalog (APP-05).
fn update_asks_more(core: &Core) -> Result<(), CoreError> {
    core.accept_privacy()?;
    let then = Core::open(
        core.data_dir(),
        vec![older_uplink()?],
        std::sync::Arc::new(freeorbit_core::MemorySecrets::default()),
    )?;
    then.install(UPLINK, &[])?;
    Ok(())
}

/// Uplink as the version before its last network line, so a core opened
/// later on the same folder shows that line as new and keeps Uplink off
/// until it is accepted (APP-05).
pub(crate) fn older_uplink() -> Result<std::sync::Arc<dyn freeorbit_plugin_api::Plugin>, CoreError>
{
    let inner = gmail::Uplink::new();
    let mut manifest = freeorbit_plugin_api::Plugin::manifest(&inner).clone();
    manifest
        .hosts
        .pop()
        .ok_or_else(|| other("Uplink asks for a network line"))?;
    Ok(std::sync::Arc::new(OlderUplink { inner, manifest }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenarios::build;

    fn handled(core: &Core) -> Vec<gmail::ServiceStatus> {
        gmail::scan_status(&core.context(UPLINK).unwrap(), None)
            .unwrap()
            .services
            .into_iter()
            .map(|row| row.status)
            .filter(|status| *status != gmail::ServiceStatus::Todo)
            .collect()
    }

    #[test]
    fn the_shared_states_are_their_flow_states_under_the_shared_name() {
        for (shared, flow) in [
            ("gmail-assessed", "gmail-assess-summary"),
            ("gmail-scan-complete", "gmail-discover-scanned"),
        ] {
            let (_a, one) = build(shared);
            let (_b, two) = build(flow);
            let (one, two) = (one.context(UPLINK).unwrap(), two.context(UPLINK).unwrap());
            assert_eq!(
                gmail::takeout_summary(&one).unwrap(),
                gmail::takeout_summary(&two).unwrap(),
                "{shared}"
            );
            let rows = |ctx| gmail::scan_status(ctx, None).unwrap().services.len();
            assert_eq!(rows(&one), rows(&two), "{shared}");
            assert_eq!(crate::scenarios::today_for(shared), Some("2026-11-13"));
        }
    }

    #[test]
    fn the_import_waiting_overview_has_the_file_saved_and_six_handled() {
        let (_dir, core) = build("gmail-overview-import-waiting");
        let ctx = core.context(UPLINK).unwrap();
        let state = gmail::move_state(&ctx, &[]).unwrap();
        assert_eq!(state.mail.state, ItemState::Saved);
        assert_eq!(state.contacts_item.state, ItemState::Imported);
        let contacts = state
            .check
            .iter()
            .find(|r| r.item == MoveItem::Contacts)
            .unwrap();
        assert_eq!(contacts.typed, None, "no count typed");
        assert_eq!(state.calendar.state, ItemState::NotStarted);
        assert!(state.copy.is_none(), "Proton gets a file");
        assert!(!gmail::scan_status(&ctx, None).unwrap().services.is_empty());
        assert_eq!(handled(&core).len(), 6);
    }

    #[test]
    fn the_folder_failed_overview_fails_only_the_fault_label() {
        let (_dir, core) = build("gmail-overview-folder-failed");
        let ctx = core.context(UPLINK).unwrap();
        let state = gmail::move_state(&ctx, &[]).unwrap();
        let (label, _) = move_mail::fault_point(crate::DEFAULT_SEED);
        let copy = state.copy.expect("Fastmail is copied over IMAP");
        for folder in copy.folders.iter().filter(|f| f.included) {
            let want = if folder.name == label {
                gmail::FolderState::Failed
            } else {
                gmail::FolderState::Copied
            };
            assert_eq!(folder.state, want, "{}", folder.name);
        }
        assert_eq!(state.contacts_item.state, ItemState::Imported);
        assert_eq!(state.calendar.state, ItemState::Imported);
        assert!(!state.check_done, "no check yet");
        assert!(state.forward.added && !state.forward.confirmed);
        assert_eq!(handled(&core).len(), 3);
    }

    #[test]
    fn the_update_holds_uplink_off_until_its_new_line_is_accepted() {
        let (dir, core) = build("gmail-update-asks-more");
        drop(core);
        let core = crate::open(dir.path()).unwrap();
        let plugins = core.plugins().unwrap();
        let uplink = plugins.iter().find(|p| p.manifest.id == UPLINK).unwrap();
        assert!(uplink.installed && !uplink.enabled);
        assert_eq!(uplink.new_lines.len(), 1);
    }
}
