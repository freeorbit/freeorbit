//! Remove a request, or a company with all its requests (DR-17). The rows
//! go in one transaction, and their events, letters, details, and checks go
//! with them by cascade. Secure delete is on for every database, and the
//! write-ahead log is emptied after, so the removed text is not left in the
//! file. A letter already sent is not unsent, and nobody is contacted.

use freeorbit_plugin_api::rusqlite::{Connection, OptionalExtension};
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use crate::companies::{contact_domains, Skipped};
use crate::dates::Date;
use crate::export::Target;

/// What a removal takes, for the dialog to say before it asks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DownlinkRemoval")]
pub struct Removal {
    pub company: String,
    /// The company comes off the list: only when the company itself is removed.
    pub company_goes: bool,
    /// How many requests go.
    pub requests: u32,
    /// How many of them were sent.
    pub sent: u32,
    /// The check after an erasure on one that goes, when one is set (DR-15).
    pub check_on: Option<Date>,
}

/// The company a target belongs to, and whether removing the target takes it.
fn scope(conn: &Connection, target: Target) -> Result<(u32, bool), PluginError> {
    let missing = || PluginError::Other("That is no longer on your list.".into());
    match target {
        Target::Company { id } => {
            let found: Option<u32> = conn
                .query_row("SELECT id FROM company WHERE id = ?1", [id], |row| {
                    row.get(0)
                })
                .optional()?;
            Ok((found.ok_or_else(missing)?, true))
        }
        // Removing a request keeps the company and its details for its next
        // letter, even when it was the only one (DR-17, D-DR-059).
        Target::Request { id } => {
            let company: u32 = conn
                .query_row(
                    "SELECT company_id FROM request WHERE id = ?1",
                    [id],
                    |row| row.get(0),
                )
                .optional()?
                .ok_or_else(missing)?;
            Ok((company, false))
        }
    }
}

/// What removing `target` takes (DR-04, DR-17).
pub fn removal(ctx: &PluginContext, target: Target) -> Result<Removal, PluginError> {
    ctx.with_db(|conn| {
        let (company_id, company_goes) = scope(conn, target)?;
        let company: String = conn.query_row(
            "SELECT name FROM company WHERE id = ?1",
            [company_id],
            |row| row.get(0),
        )?;
        let (filter, id) = match target {
            Target::Request { id } => ("id = ?1", id),
            Target::Company { id } => ("company_id = ?1", id),
        };
        let (requests, sent, check_on): (u32, u32, Option<String>) = conn.query_row(
            &format!("SELECT COUNT(*), COUNT(sent_on), MIN(check_on) FROM request WHERE {filter}"),
            [id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
        Ok(Removal {
            company,
            company_goes,
            requests,
            sent,
            check_on: check_on.and_then(|day| day.parse().ok()),
        })
    })
}

/// Remove `target`. A removed company's registered domains, or its folded
/// name when it had none, go on the skip list, so a later hand-over does not
/// add it back (DR-05, DR-17).
pub fn remove(ctx: &PluginContext, target: Target) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        let (company, company_goes) = scope(conn, target)?;
        let tx = conn.unchecked_transaction()?;
        if let Target::Request { id } = target {
            tx.execute("DELETE FROM request WHERE id = ?1", [id])?;
        }
        if company_goes {
            let (name, email, form, domains): (String, Option<String>, Option<String>, String) = tx
                .query_row(
                    "SELECT name, email, form, domains FROM company WHERE id = ?1",
                    [company],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )?;
            let mut all: Vec<String> = domains.lines().map(str::to_owned).collect();
            all.extend(contact_domains(email.as_deref(), form.as_deref()));
            Skipped::add(&tx, &name, &all)?;
            tx.execute("DELETE FROM request WHERE company_id = ?1", [company])?;
            tx.execute("DELETE FROM company WHERE id = ?1", [company])?;
        }
        tx.commit()?;
        empty_log(conn)
    })
}

/// Copy the log into the file and empty it, so removed text does not wait in it.
fn empty_log(conn: &Connection) -> Result<(), PluginError> {
    conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::export::tests::{add, day, marked, sent};
    use crate::laws::RightId;
    use crate::requests::{
        close, mark, requests, set_rights, start_request, CloseOutcome, EventKind,
    };
    use crate::{installed, set_residence, ID};

    /// Whether any file under the data folder holds this text.
    fn on_disk(dir: &Path, text: &str) -> bool {
        let needle = text.as_bytes();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(path) = stack.pop() {
            if path.is_dir() {
                stack.extend(
                    std::fs::read_dir(&path)
                        .unwrap()
                        .map(|entry| entry.unwrap().path()),
                );
            } else if std::fs::read(&path)
                .unwrap()
                .windows(needle.len())
                .any(|window| window == needle)
            {
                return true;
            }
        }
        false
    }

    #[test]
    fn removing_deletes_the_text_from_the_files_and_leaves_the_rest() {
        // DR-04.4, DR-17.1, DR-17.2, R-DR-81, R-DR-08, R-DR-35
        // DS-DR-14: Bright Kettle has three requests, Lumen Grocer one.
        let (dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "GB", None).unwrap();
        let kettle = add(&ctx, "Bright Kettle");
        let today = day("2026-03-01");
        let draft = start_request(&ctx, kettle, today).unwrap();
        set_rights(&ctx, draft, &[RightId::Correction], "DLCANARY-D14-1", today).unwrap();
        let open = sent(&ctx, kettle, "Letter DLCANARY-D14-2", "DLCANARY-D14-3");
        mark(
            &ctx,
            open,
            &marked(
                EventKind::Acknowledged,
                "2026-01-10",
                "DLCANARY-D14-4",
                None,
            ),
            today,
        )
        .unwrap();
        let done = sent(&ctx, kettle, "Letter DLCANARY-D14-5", "DLCANARY-D14-3");
        close(
            &ctx,
            done,
            CloseOutcome::Done,
            "DLCANARY-D14-6",
            None,
            today,
        )
        .unwrap();
        let grocer = add(&ctx, "Lumen Grocer");
        sent(&ctx, grocer, "Letter DLCANARY-D14-7", "");
        ctx.with_db(empty_log).unwrap();
        for n in 1..=7 {
            assert!(
                on_disk(dir.path(), &format!("DLCANARY-D14-{n}")),
                "canary {n} is written first"
            );
        }

        let one = Target::Request { id: open };
        let said = removal(&ctx, one).unwrap();
        assert_eq!((said.company_goes, said.requests, said.sent), (false, 1, 1));
        remove(&ctx, one).unwrap();
        assert!(!on_disk(dir.path(), "DLCANARY-D14-2") && !on_disk(dir.path(), "DLCANARY-D14-4"));
        assert!(
            on_disk(dir.path(), "DLCANARY-D14-5"),
            "the other requests stay"
        );

        let all = Target::Company { id: kettle };
        let said = removal(&ctx, all).unwrap();
        assert_eq!(
            (
                said.company.as_str(),
                said.company_goes,
                said.requests,
                said.sent
            ),
            ("Bright Kettle", true, 2, 1)
        );
        remove(&ctx, all).unwrap();
        for n in 1..=6 {
            assert!(
                !on_disk(dir.path(), &format!("DLCANARY-D14-{n}")),
                "canary {n} is gone"
            );
        }
        assert!(
            on_disk(dir.path(), "DLCANARY-D14-7"),
            "Lumen Grocer is untouched"
        );
        let left = requests(&ctx, today).unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].company.name, "Lumen Grocer");

        // A company's only request goes, and the company stays (D-DR-059).
        let only = Target::Request {
            id: left[0].request.unwrap(),
        };
        assert!(!removal(&ctx, only).unwrap().company_goes);
        remove(&ctx, only).unwrap();
        assert!(removal(&ctx, only).is_err());
        assert_eq!(
            crate::my_companies(&ctx)
                .unwrap()
                .iter()
                .map(|company| company.name.as_str())
                .collect::<Vec<_>>(),
            ["Lumen Grocer"]
        );
    }

    #[test]
    fn a_removal_stopped_partway_removes_nothing() {
        // DR-17, d30-interrupt: never half. The company's row fails to go
        // after its requests have been deleted in the same transaction.
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "GB", None).unwrap();
        let quillon = add(&ctx, "Quillon Bank");
        sent(&ctx, quillon, "Letter DLCANARY-D30-101", "DLCANARY-D30-102");
        sent(&ctx, quillon, "Letter DLCANARY-D30-103", "");
        ctx.with_db(|conn| {
            conn.execute_batch(
                "CREATE TEMP TRIGGER stop_removal BEFORE DELETE ON company \
                 BEGIN SELECT RAISE(ABORT, 'stopped'); END;",
            )?;
            Ok(())
        })
        .unwrap();

        assert!(remove(&ctx, Target::Company { id: quillon }).is_err());

        ctx.with_db(|conn| {
            conn.execute_batch("DROP TRIGGER stop_removal;")?;
            Ok(())
        })
        .unwrap();
        let still = removal(&ctx, Target::Company { id: quillon }).unwrap();
        assert_eq!(
            (still.company.as_str(), still.requests),
            ("Quillon Bank", 2),
            "the company and both requests are still there"
        );
    }
}
