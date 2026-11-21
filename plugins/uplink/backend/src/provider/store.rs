//! The Journey and provider part's SQL (FREE-STORE, D-APP-087): the tables
//! `journey`, `provider_pick`, and `new_address`, as
//! docs/plugins/uplink/data-model/journey-and-provider.md says.

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result};

/// The provider the user picked, by its slug in `providers.toml`.
pub(crate) fn picked(conn: &Connection) -> Result<Option<String>> {
    conn.query_row(
        "SELECT provider_slug FROM provider_pick WHERE id = 1",
        [],
        |row| row.get(0),
    )
    .optional()
}

/// Record the pick (GM-04).
pub(crate) fn save_pick(conn: &Connection, provider_slug: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO provider_pick (id, provider_slug) VALUES (1, ?1)
         ON CONFLICT(id) DO UPDATE SET provider_slug = excluded.provider_slug",
        [provider_slug],
    )?;
    Ok(())
}

/// The new address, and the provider it was typed for (GM-06).
pub(crate) fn new_address(conn: &Connection) -> Result<Option<(String, String)>> {
    conn.query_row(
        "SELECT address, provider_slug FROM new_address WHERE id = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

/// Keep the new address. One is kept; another replaces it.
pub(crate) fn save_new_address(
    conn: &Connection,
    address: &str,
    provider_slug: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO new_address (id, address, provider_slug) VALUES (1, ?1, ?2)
         ON CONFLICT(id) DO UPDATE SET
            address = excluded.address, provider_slug = excluded.provider_slug",
        params![address, provider_slug],
    )?;
    Ok(())
}

/// Mark the journey finished (APP-09, GM-23).
pub(crate) fn finish_journey(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT INTO journey (id, status) VALUES (1, 'finished')
         ON CONFLICT(id) DO UPDATE SET status = excluded.status",
        [],
    )?;
    Ok(())
}
