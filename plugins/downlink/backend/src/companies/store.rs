//! The Companies part's SQL and row mapping (FREE-STORE, D-APP-087): the
//! tables `company`, `company_domain`, `skipped_company`, `last_handover`, and
//! `test_company_list`, as docs/plugins/downlink/data-model.md#companies says.

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension, Result, Row};

use super::handover::Handover;
use super::mine::{is_editable, Contact, MyCompany, Origin};
use crate::dates::Date;

/// A company to add.
pub(crate) struct NewCompany<'a> {
    pub name: &'a str,
    pub email: Option<&'a str>,
    pub form: Option<&'a str>,
    pub postal: Option<&'a str>,
    pub origin: Origin,
    /// The list entry it takes its contact from, and that entry's check day.
    pub listed: Option<(&'a str, &'a str)>,
    pub domains: &'a [String],
    pub added: Date,
}

/// A company's list entry, name, and domains, to match against.
pub(crate) type MatchKey = (Option<String>, String, Vec<String>);

/// A removed company's name, typed email and form address, and domains.
pub(crate) type RemovalKey = (String, Option<String>, Option<String>, Vec<String>);

/// A company's columns, with its domains in the order found, one a line.
const SELECT: &str =
    "SELECT id, name, email, form_address, postal_address, origin, list_checked_on, \
     (SELECT group_concat(domain, char(10) ORDER BY id) FROM company_domain \
      WHERE company_domain.company_id = company.id), list_slug FROM company";

fn read_company(row: &Row<'_>) -> Result<MyCompany> {
    let origin = Origin::parse(&row.get::<_, String>(5)?);
    let matched = row.get::<_, Option<String>>(8)?.is_some();
    Ok(MyCompany {
        id: row.get(0)?,
        name: row.get(1)?,
        contact: Contact {
            email: row.get(2)?,
            form: row.get(3)?,
            postal: row.get(4)?,
        },
        origin,
        checked: row.get(6)?,
        domains: lines(row.get(7)?),
        matched,
        editable: is_editable(origin, matched),
    })
}

fn lines(text: Option<String>) -> Vec<String> {
    text.map(|text| text.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Every company, in name order (DR-03, DR-04).
pub(crate) fn all(conn: &Connection) -> Result<Vec<MyCompany>> {
    // SELECT is a constant above (FREE-SQL).
    let mut statement = conn.prepare(&format!("{SELECT} ORDER BY name COLLATE NOCASE, id"))?;
    let rows = statement.query_map([], read_company)?;
    rows.collect()
}

/// Every company, in the order added.
pub(crate) fn all_by_id(conn: &Connection) -> Result<Vec<MyCompany>> {
    // SELECT is a constant above (FREE-SQL).
    let mut statement = conn.prepare(&format!("{SELECT} ORDER BY id"))?;
    let rows = statement.query_map([], read_company)?;
    rows.collect()
}

/// One company, by id.
pub(crate) fn find(conn: &Connection, id: u32) -> Result<Option<MyCompany>> {
    // SELECT is a constant above (FREE-SQL).
    conn.query_row(&format!("{SELECT} WHERE id = ?1"), [id], read_company)
        .optional()
}

/// Whether a company is on the list.
pub(crate) fn exists(conn: &Connection, id: u32) -> Result<bool> {
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM company WHERE id = ?1)",
        [id],
        |row| row.get(0),
    )
}

/// How many companies are on the list (DR-01).
pub(crate) fn count(conn: &Connection) -> Result<u32> {
    conn.query_row("SELECT COUNT(*) FROM company", [], |row| row.get(0))
}

/// Add a company and its domains; its new id.
pub(crate) fn insert(conn: &Connection, company: &NewCompany<'_>) -> Result<u32> {
    // A pick or a hand-over adds many in one transaction, so it is cached (PERF-051).
    conn.prepare_cached(
        "INSERT INTO company (name, email, form_address, postal_address, origin, list_slug,
             list_checked_on, added_on)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
    )?
    .execute(params![
        company.name,
        company.email,
        company.form,
        company.postal,
        company.origin.as_str(),
        company.listed.map(|(slug, _)| slug),
        company.listed.map(|(_, checked)| checked),
        company.added.to_string()
    ])?;
    let rowid = conn.last_insert_rowid();
    let id = u32::try_from(rowid)
        .map_err(|_| freeorbit_plugin_api::rusqlite::Error::IntegralValueOutOfRange(0, rowid))?;
    add_domains(conn, id, company.domains)?;
    Ok(id)
}

/// Change a company the user can edit: one they added, or one from Uplink
/// with no list entry, as `is_editable` says (MOD-082). False when it is not one.
pub(crate) fn update_own(
    conn: &Connection,
    id: u32,
    name: &str,
    contact: (Option<&str>, Option<&str>, Option<&str>),
    domains: &[String],
) -> Result<bool> {
    let changed = conn.execute(
        "UPDATE company SET name = ?2, email = ?3, form_address = ?4, postal_address = ?5
         WHERE id = ?1 AND (origin = 'own' OR (origin = 'uplink' AND list_slug IS NULL))",
        params![id, name, contact.0, contact.1, contact.2],
    )?;
    if changed == 0 {
        return Ok(false);
    }
    conn.execute("DELETE FROM company_domain WHERE company_id = ?1", [id])?;
    add_domains(conn, id, domains)?;
    Ok(true)
}

fn add_domains(conn: &Connection, id: u32, domains: &[String]) -> Result<()> {
    let mut statement = conn.prepare_cached(
        "INSERT OR IGNORE INTO company_domain (company_id, domain) VALUES (?1, ?2)",
    )?;
    for domain in domains.iter().filter(|domain| !domain.is_empty()) {
        statement.execute(params![id, domain])?;
    }
    Ok(())
}

/// The reference the company gave the user, or None to clear it (DR-07, DR-10).
pub(crate) fn set_reference(conn: &Connection, id: u32, reference: Option<&str>) -> Result<()> {
    conn.execute(
        "UPDATE company SET reference = ?2 WHERE id = ?1",
        params![id, reference],
    )?;
    Ok(())
}

/// Each company's list entry, name, and domains, to match a pick or a
/// hand-over against (DR-03, DR-05).
pub(crate) fn match_keys(conn: &Connection) -> Result<Vec<MatchKey>> {
    let mut statement = conn.prepare(
        "SELECT list_slug, name,
             (SELECT group_concat(domain, char(10)) FROM company_domain
              WHERE company_domain.company_id = company.id)
         FROM company",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, lines(row.get(2)?))))?;
    rows.collect()
}

/// Each company's list entry and name, for a search to mark what is on the
/// list already (DR-03, PERF-053).
pub(crate) fn slugs_and_names(conn: &Connection) -> Result<Vec<(Option<String>, String)>> {
    let mut statement = conn.prepare("SELECT list_slug, name FROM company")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    rows.collect()
}

/// A company's name, typed email and form address, and domains, to put on
/// the skip list when it goes (DR-17).
pub(crate) fn removal_keys(conn: &Connection, id: u32) -> Result<RemovalKey> {
    conn.query_row(
        "SELECT name, email, form_address,
             (SELECT group_concat(domain, char(10)) FROM company_domain
              WHERE company_domain.company_id = company.id)
         FROM company WHERE id = ?1",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, lines(row.get(3)?))),
    )
}

/// A company's name.
pub(crate) fn name(conn: &Connection, id: u32) -> Result<String> {
    conn.query_row("SELECT name FROM company WHERE id = ?1", [id], |row| {
        row.get(0)
    })
}

/// Remove a company; its domains, details, and requests go by cascade (DR-17).
pub(crate) fn delete(conn: &Connection, id: u32) -> Result<()> {
    conn.execute("DELETE FROM company WHERE id = ?1", [id])?;
    Ok(())
}

/// The skip list: each removed company's domains, or its folded name (D-DR-053).
pub(crate) fn skipped(conn: &Connection) -> Result<Vec<(String, String)>> {
    let mut statement = conn.prepare("SELECT kind, value FROM skipped_company")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    rows.collect()
}

/// Put a domain or a folded name on the skip list, once.
pub(crate) fn skip(conn: &Connection, kind: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO skipped_company (kind, value) VALUES (?1, ?2)",
        params![kind, value],
    )?;
    Ok(())
}

/// Keep what the last hand-over brought, in place of the one before (D-DR-067).
pub(crate) fn save_handover(conn: &Connection, handover: &Handover) -> Result<()> {
    conn.execute(
        "INSERT INTO last_handover (id, received_on, sent_count, added_count, already_count)
         VALUES (1, ?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET received_on = excluded.received_on,
             sent_count = excluded.sent_count, added_count = excluded.added_count,
             already_count = excluded.already_count",
        params![
            handover.received,
            handover.sent,
            handover.added,
            handover.already
        ],
    )?;
    Ok(())
}

/// The last hand-over, if there was one (DR-05).
pub(crate) fn last_handover(conn: &Connection) -> Result<Option<Handover>> {
    conn.query_row(
        "SELECT received_on, sent_count, added_count, already_count FROM last_handover",
        [],
        |row| {
            Ok(Handover {
                received: row.get(0)?,
                sent: row.get(1)?,
                added: row.get(2)?,
                already: row.get(3)?,
            })
        },
    )
    .optional()
}

/// The test company list a debug build loaded, if any (D-DR-060).
pub(crate) fn test_list(conn: &Connection) -> Result<Option<String>> {
    conn.query_row("SELECT toml FROM test_company_list", [], |row| row.get(0))
        .optional()
}

/// Keep a test company list, in place of the last (D-DR-060).
pub(crate) fn save_test_list(conn: &Connection, text: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO test_company_list (id, toml) VALUES (1, ?1)
         ON CONFLICT(id) DO UPDATE SET toml = excluded.toml",
        [text],
    )?;
    Ok(())
}
