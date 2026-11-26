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
