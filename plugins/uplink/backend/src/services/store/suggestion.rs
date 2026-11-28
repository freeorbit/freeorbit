//! The assistant's category answers (GM-42, D-GM-203): one row a service,
//! deleted with it. Confirm writes the user's category too, so the
//! suggestion's mark goes and the account answer stays for the score.

use std::collections::BTreeMap;

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result};

/// One service's answer, as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Suggestion {
    pub category: String,
    pub account: String,
    pub is_confirmed: bool,
}

/// Every service's answer, by organization.
pub(crate) fn suggestions(conn: &Connection) -> Result<BTreeMap<String, Suggestion>> {
    conn.prepare_cached(
        "SELECT service.organization, category_suggestion.category,
                category_suggestion.account, category_suggestion.is_confirmed
         FROM category_suggestion JOIN service ON service.id = category_suggestion.service_id",
    )?
    .query_map([], |row| {
        Ok((
            row.get(0)?,
            Suggestion {
                category: row.get(1)?,
                account: row.get(2)?,
                is_confirmed: row.get(3)?,
            },
        ))
    })?
    .collect()
}

/// Keep one answer for each service, on `day`, replacing any it had.
pub(crate) fn save_suggestions(
    conn: &Connection,
    answers: &[(String, String, String)],
    day: &str,
) -> Result<()> {
    let mut save = conn.prepare_cached(
        "INSERT INTO category_suggestion (service_id, category, account, suggested_on)
         SELECT id, ?2, ?3, ?4 FROM service WHERE organization = ?1
         ON CONFLICT (service_id) DO UPDATE SET
            category = excluded.category, account = excluded.account,
            suggested_on = excluded.suggested_on, is_confirmed = 0",
    )?;
    for (organization, category, account) in answers {
        save.execute(params![organization, category, account, day])?;
    }
    Ok(())
}

/// Make this service's suggestion the user's category, on its parts too,
/// and mark it confirmed (GM-42.12). How many were confirmed: none when it
/// has no suggestion still waiting.
pub(crate) fn confirm(conn: &Connection, organization: &str) -> Result<usize> {
    let category: Option<String> = conn
        .prepare_cached(
            "SELECT category_suggestion.category FROM category_suggestion
             JOIN service ON service.id = category_suggestion.service_id
             WHERE service.organization = ?1 AND category_suggestion.is_confirmed = 0",
        )?
        .query_row([organization], |row| row.get(0))
        .optional()?;
    let Some(category) = category else {
        return Ok(0);
    };
    super::set_category(conn, organization, &category)?;
    conn.prepare_cached(
        "UPDATE category_suggestion SET is_confirmed = 1
         WHERE service_id = (SELECT id FROM service WHERE organization = ?1)",
    )?
    .execute([organization])
}

/// What the confirmation showed for one service a run may send: its name
/// and domains (SEC-119).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Shown {
    pub name: String,
    pub domains: Vec<String>,
}

/// Keep the services one Suggest categories run may send, the ones its
/// confirmation listed, with what it showed of each, in place of the last
/// run's (SEC-117, SEC-119).
pub(crate) fn keep_run_services(conn: &Connection, shown: &BTreeMap<String, Shown>) -> Result<()> {
    conn.execute("DELETE FROM suggest_run_service", [])?;
    let mut keep = conn.prepare_cached(
        "INSERT OR IGNORE INTO suggest_run_service (service_id, shown_name, shown_domains)
         SELECT id, ?2, ?3 FROM service WHERE organization = ?1",
    )?;
    for (organization, row) in shown {
        let domains = serde_json::to_string(&row.domains).map_err(|err| {
            freeorbit_plugin_api::rusqlite::Error::ToSqlConversionFailure(Box::new(err))
        })?;
        keep.execute(params![organization, row.name, domains])?;
    }
    Ok(())
}

/// The services the current Suggest categories run may send, by
/// organization, with what its confirmation showed of each.
pub(crate) fn run_services(conn: &Connection) -> Result<BTreeMap<String, Shown>> {
    conn.prepare_cached(
        "SELECT service.organization, suggest_run_service.shown_name,
                suggest_run_service.shown_domains
         FROM suggest_run_service
         JOIN service ON service.id = suggest_run_service.service_id",
    )?
    .query_map([], |row| {
        let domains: String = row.get(2)?;
        let domains = serde_json::from_str(&domains).map_err(|err| {
            freeorbit_plugin_api::rusqlite::Error::FromSqlConversionFailure(
                2,
                freeorbit_plugin_api::rusqlite::types::Type::Text,
                Box::new(err),
            )
        })?;
        Ok((
            row.get(0)?,
            Shown {
                name: row.get(1)?,
                domains,
            },
        ))
    })?
    .collect()
}

/// Forget the run's services, once it has sent them all.
pub(crate) fn clear_run_services(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM suggest_run_service", [])?;
    Ok(())
}
