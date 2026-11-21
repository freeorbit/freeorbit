//! The Residence part's SQL (FREE-STORE, D-APP-087): the one `residence`
//! row, as docs/plugins/downlink/data-model.md#residence says.

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result};

/// The country and state codes the user last gave, or None before they say.
pub(super) fn read(conn: &Connection) -> Result<Option<(String, Option<String>)>> {
    conn.query_row(
        "SELECT country_code, state_code FROM residence",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

/// Keep where the user lives, in place of the last (DR-02).
pub(super) fn save(conn: &Connection, country: &str, state: Option<&str>) -> Result<()> {
    conn.execute(
        "INSERT INTO residence (id, country_code, state_code) VALUES (1, ?1, ?2)
         ON CONFLICT(id) DO UPDATE SET country_code = excluded.country_code,
             state_code = excluded.state_code",
        params![country, state],
    )?;
    Ok(())
}
