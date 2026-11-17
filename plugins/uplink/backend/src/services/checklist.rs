//! The status the user records for a service (GM-17, GM-18), and the
//! services the user adds by name (GM-32).
//! Marking one writes a row here. It does not log in or send mail.
//! The row stays across a rescan, a restart, and a plugin update.

use std::collections::BTreeMap;

use freeorbit_plugin_api::rusqlite::params;
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

/// The five statuses in GM-17. A service with no row is to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ServiceStatus {
    #[default]
    Todo,
    Done,
    Skipped,
    /// "Delete account instead".
    DeleteAccount,
    Unsubscribe,
}

impl ServiceStatus {
    /// The status's name, as the checklist rows and the export show it
    /// (MOD-093). The one place it is written.
    pub fn label(self) -> &'static str {
        match self {
            Self::Todo => "To do",
            Self::Done => "Done",
            Self::Unsubscribe => "Unsubscribe",
            Self::DeleteAccount => "Delete account",
            Self::Skipped => "Skipped",
        }
    }

    /// The status with this id.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "todo" => Some(Self::Todo),
            "done" => Some(Self::Done),
            "skipped" => Some(Self::Skipped),
            "delete-account" => Some(Self::DeleteAccount),
            "unsubscribe" => Some(Self::Unsubscribe),
            _ => None,
        }
    }

    /// The status as stored and as the UI names it, the reverse of `parse`.
    pub fn id(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Done => "done",
            Self::Skipped => "skipped",
            Self::DeleteAccount => "delete-account",
            Self::Unsubscribe => "unsubscribe",
        }
    }
}

/// Every status the user has set, by row.
pub fn statuses(ctx: &PluginContext) -> Result<BTreeMap<String, ServiceStatus>, PluginError> {
    ctx.with_db(|conn| {
        let mut stmt = conn.prepare("SELECT organization, status FROM service_status")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut map = BTreeMap::new();
        for row in rows {
            let (organization, status) = row?;
            if let Some(status) = ServiceStatus::parse(&status) {
                map.insert(organization, status);
            }
        }
        Ok(map)
    })
}

/// Record a status. The organization has to be on the checklist.
pub fn set_status(
    ctx: &PluginContext,
    organization: &str,
    status_id: &str,
) -> Result<(), PluginError> {
    let status = ServiceStatus::parse(status_id)
        .ok_or_else(|| PluginError::Other(format!("no status `{status_id}`")))?;
    require_visible(ctx, organization)?;
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO service_status (organization, status) VALUES (?1, ?2)
             ON CONFLICT(organization) DO UPDATE SET status = excluded.status",
            params![organization, status.id()],
        )?;
        Ok(())
    })
}

/// The key of a service the user added. A scanned key is a domain, which
/// has no colon, so the two never meet.
pub const ADDED_PREFIX: &str = "added:";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AddedService {
    /// The row to open: the new one, or the one already on the list.
    pub organization: String,
    pub already_listed: bool,
}

/// Added services by key, with the name as the user typed it.
pub fn added(ctx: &PluginContext) -> Result<BTreeMap<String, String>, PluginError> {
    ctx.with_db(|conn| {
        let mut stmt = conn.prepare("SELECT organization, name FROM added_service")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut map = BTreeMap::new();
        for row in rows {
            let (organization, name) = row?;
            map.insert(organization, name);
        }
        Ok(map)
    })
}

/// Each added service's place in the order the user added them, first
/// added lowest (GM-15).
pub(crate) fn added_order(ctx: &PluginContext) -> Result<BTreeMap<String, i64>, PluginError> {
    ctx.with_db(|conn| {
        let mut stmt = conn.prepare("SELECT organization, rowid FROM added_service")?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    })
}

/// Add a service by name. A name already on the checklist, ignoring case
/// and spaces at either end, adds nothing and returns that row.
pub fn add_service(ctx: &PluginContext, name: &str) -> Result<AddedService, PluginError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(PluginError::Other("Type the name of the service.".into()));
    }
    let wanted = name.to_lowercase();
    let (shown, _) = crate::services::scan::load_visible(ctx)?;
    if let Some(row) = shown
        .iter()
        .find(|row| row.name.trim().to_lowercase() == wanted)
    {
        return Ok(AddedService {
            organization: row.organization.clone(),
            already_listed: true,
        });
    }
    let organization = format!("{ADDED_PREFIX}{wanted}");
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO added_service (organization, name) VALUES (?1, ?2)",
            params![organization, name],
        )?;
        Ok(())
    })?;
    Ok(AddedService {
        organization,
        already_listed: false,
    })
}

/// Remove a service the user added, with its status, category, and place.
/// A service the scan found cannot be removed.
pub fn remove_service(ctx: &PluginContext, organization: &str) -> Result<(), PluginError> {
    if !added(ctx)?.contains_key(organization) {
        return Err(PluginError::Other(
            "Only a service you added can be removed.".into(),
        ));
    }
    ctx.with_tx(|conn| {
        for table in [
            "added_service",
            "service_status",
            "service_placement",
            "service_rank",
            "own_guide",
            "own_task",
            // The Guides tab's rows for it leave nothing behind (SEC-100).
            "found_guide",
            "guide_delete_ask",
            "guide_flag",
            "checked_guide",
            "guide_tick",
            "guide_check_tick",
            "guide_run_service",
        ] {
            conn.execute(
                &format!("DELETE FROM {table} WHERE organization = ?1"),
                [organization],
            )?;
        }
        Ok(())
    })
}

/// Refuse a row that is not on the checklist.
pub(crate) fn require_visible(ctx: &PluginContext, organization: &str) -> Result<(), PluginError> {
    // One row by its key, not the whole checklist (PERF-005).
    if crate::services::scan::visible_row(ctx, organization)?.is_some() {
        Ok(())
    } else {
        Err(PluginError::Other(
            crate::services::scan::NOT_LISTED.to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use freeorbit_core::Core;

    use super::*;
    use crate::installed;

    fn seed(core: &Core, organization: &str, kinds: &str, count: i64) {
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            conn.execute(
                "INSERT INTO found_service
                    (organization, name, name_rank, count, earliest, latest, kinds, domains, addresses)
                 VALUES (?1, ?1, 0, ?2, NULL, NULL, ?3, '', '')",
                params![organization, count, kinds],
            )?;
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn a_new_row_is_to_do_and_each_status_sticks() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        for (organization, status) in [
            ("harbor.test", ServiceStatus::Todo),
            ("done.test", ServiceStatus::Done),
            ("skip.test", ServiceStatus::Skipped),
            ("delete.test", ServiceStatus::DeleteAccount),
            ("list.test", ServiceStatus::Unsubscribe),
        ] {
            seed(&core, organization, "invoice", 1);
            if status != ServiceStatus::Todo {
                set_status(&ctx, organization, status.id()).unwrap();
            }
        }
        let shown = crate::scan_status(&ctx, None).unwrap();
        let got = |org: &str| {
            shown
                .services
                .iter()
                .find(|row| row.organization == org)
                .unwrap()
                .status
        };
        assert_eq!(got("harbor.test"), ServiceStatus::Todo);
        assert_eq!(got("done.test"), ServiceStatus::Done);
        assert_eq!(got("skip.test"), ServiceStatus::Skipped);
        assert_eq!(got("delete.test"), ServiceStatus::DeleteAccount);
        assert_eq!(got("list.test"), ServiceStatus::Unsubscribe);
    }

    #[test]
    fn marking_does_not_need_an_archive_and_survives_a_rescan() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        seed(&core, "harbor.test", "invoice", 1);
        set_status(&ctx, "harbor.test", "done").unwrap();
        assert!(core.jobs().unwrap().is_empty());
        crate::clear_scan(&ctx).unwrap();
        seed(&core, "harbor.test", "invoice", 1);
        let shown = crate::scan_status(&ctx, None).unwrap();
        assert_eq!(shown.services[0].status, ServiceStatus::Done);
    }

    #[test]
    fn an_unknown_status_or_a_hidden_row_is_refused() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        seed(&core, "once.test", "", 1);
        seed(&core, "harbor.test", "invoice", 1);
        assert!(set_status(&ctx, "harbor.test", "finished").is_err());
        assert!(set_status(&ctx, "missing.test", "done").is_err());
        assert!(set_status(&ctx, "once.test", "done").is_err());
        seed(&core, "twice.test", "", 2);
        set_status(&ctx, "twice.test", "skipped").unwrap();
    }

    fn row<'a>(shown: &'a crate::ScanStatus, organization: &str) -> &'a crate::FoundService {
        shown
            .services
            .iter()
            .find(|row| row.organization == organization)
            .unwrap()
    }

    #[test]
    fn an_added_service_is_unsorted_to_do_and_has_no_mail() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let added = add_service(&ctx, "  Lumen Ferry ").unwrap();
        assert!(!added.already_listed);
        let shown = crate::scan_status(&ctx, None).unwrap();
        let lumen = row(&shown, &added.organization);
        assert_eq!(lumen.name, "Lumen Ferry");
        assert_eq!(lumen.category_id, "unsorted");
        assert_eq!(lumen.status, ServiceStatus::Todo);
        assert_eq!(lumen.count, 0);
        assert!(lumen.domains.is_empty() && lumen.addresses.is_empty());
        assert!(lumen.added);

        set_status(&ctx, &added.organization, "done").unwrap();
        crate::set_category(&ctx, &added.organization, "health").unwrap();
        crate::clear_scan(&ctx).unwrap();
        let shown = crate::scan_status(&ctx, None).unwrap();
        let lumen = row(&shown, &added.organization);
        assert_eq!(lumen.status, ServiceStatus::Done);
        assert_eq!(lumen.category_id, "health");
    }

    #[test]
    fn an_empty_or_listed_name_adds_nothing() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        seed(&core, "harbor.test", "invoice", 1);
        assert!(add_service(&ctx, "").is_err());
        assert!(add_service(&ctx, "   ").is_err());
        let again = add_service(&ctx, " HARBOR.TEST ").unwrap();
        assert!(again.already_listed);
        assert_eq!(again.organization, "harbor.test");
        let first = add_service(&ctx, "Lumen Ferry").unwrap();
        let second = add_service(&ctx, "lumen ferry").unwrap();
        assert!(second.already_listed);
        assert_eq!(second.organization, first.organization);
        assert_eq!(crate::scan_status(&ctx, None).unwrap().services.len(), 2);
    }

    #[test]
    fn only_an_added_service_can_be_removed_and_its_status_goes_with_it() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        seed(&core, "harbor.test", "invoice", 1);
        assert!(remove_service(&ctx, "harbor.test").is_err());
        let added = add_service(&ctx, "Lumen Ferry").unwrap();
        set_status(&ctx, &added.organization, "skipped").unwrap();
        remove_service(&ctx, &added.organization).unwrap();
        let shown = crate::scan_status(&ctx, None).unwrap();
        assert_eq!(shown.services.len(), 1);
        assert!(statuses(&ctx).unwrap().is_empty());
        let back = add_service(&ctx, "Lumen Ferry").unwrap();
        let shown = crate::scan_status(&ctx, None).unwrap();
        assert_eq!(row(&shown, &back.organization).status, ServiceStatus::Todo);
    }

    // SEC-100: the Guides tab's ticks and run rows for a removed service go
    // with it, so its name does not linger and a re-added one starts fresh.
    #[test]
    fn a_removed_service_leaves_no_guides_rows() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let added = add_service(&ctx, "Lumen Ferry").unwrap();
        let org = added.organization.clone();
        ctx.with_tx(|conn| {
            conn.execute("INSERT INTO guide_tick (organization, ticked) VALUES (?1, 1)", [&org])?;
            conn.execute("INSERT INTO guide_check_tick (organization, ticked) VALUES (?1, 1)", [&org])?;
            conn.execute(
                "INSERT INTO guide_run (id, started, cap_cents, state) VALUES (1, '2026-11-18', 100, 'done')",
                [],
            )?;
            conn.execute(
                "INSERT INTO guide_run_service (run, organization, position, state, estimate_cents) VALUES (1, ?1, 0, 'done', 1)",
                [&org],
            )?;
            Ok(())
        })
        .unwrap();
        remove_service(&ctx, &org).unwrap();
        for table in ["guide_tick", "guide_check_tick", "guide_run_service"] {
            let left: i64 = ctx
                .with_db(|conn| {
                    Ok(conn.query_row(
                        &format!("SELECT count(*) FROM {table} WHERE organization = ?1"),
                        [&org],
                        |r| r.get(0),
                    )?)
                })
                .unwrap();
            assert_eq!(left, 0, "{table}");
        }
    }
}
