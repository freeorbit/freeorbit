//! Sources: each place that holds sign-ins, with its own steps (PW-02). A
//! step is a row of `source_step`; gates are worked out on each read.

pub mod products;
pub mod steps;

use std::collections::BTreeMap;

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension};
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use crate::day::check_day;
use crate::names::{self, SOURCE_NAME_MAX};
pub(crate) use products::find as find_product;
pub use products::{Product, SourceKind, PRODUCTS};
pub use steps::Step;

/// One source the user ticked, with the steps it has reached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "CrosslinkSource")]
pub struct Source {
    pub id: u32,
    pub kind: SourceKind,
    pub product: String,
    pub name: String,
    pub added_on: String,
    /// Each step reached, in the order the journey takes them.
    pub steps: Vec<StepRow>,
}

/// A step a source has reached, with its status and day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "CrosslinkStepRow")]
pub struct StepRow {
    pub step: Step,
    pub status: String,
    pub on_day: String,
}

/// Every source, in the order they were added.
pub fn sources(ctx: &PluginContext) -> Result<Vec<Source>, PluginError> {
    ctx.with_db(|conn| read(conn, None))
}

pub(crate) fn read_all(conn: &Connection) -> Result<Vec<Source>, PluginError> {
    read(conn, None)
}

fn stored<T>(what: &str, value: &str, found: Option<T>) -> Result<T, PluginError> {
    found.ok_or_else(|| {
        PluginError::Other(format!(
            "The saved data names a {what} Crosslink does not know: `{value}`."
        ))
    })
}

/// The sources, or the one with `only`'s id, each with its steps: two queries
/// however many sources there are (PERF-110).
fn read(conn: &Connection, only: Option<u32>) -> Result<Vec<Source>, PluginError> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, product, name, added_on FROM source WHERE ?1 IS NULL OR id = ?1 ORDER BY id",
    )?;
    let rows: Vec<(u32, String, String, String, String)> = stmt
        .query_map([only], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    let mut steps = conn.prepare(
        "SELECT source_id, step, status, on_day FROM source_step WHERE ?1 IS NULL OR source_id = ?1",
    )?;
    let mut by_source: BTreeMap<u32, Vec<StepRow>> = BTreeMap::new();
    let found: Vec<(u32, String, String, String)> = steps
        .query_map([only], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<Result<_, _>>()?;
    for (source_id, step, status, on_day) in found {
        let step = stored("step", &step, Step::parse(&step))?;
        by_source.entry(source_id).or_default().push(StepRow {
            step,
            status,
            on_day,
        });
    }
    let mut list = Vec::with_capacity(rows.len());
    for (id, kind, product, name, added_on) in rows {
        // DATA-011: the stored kind is the fact; an unknown one is refused, not guessed.
        let kind = stored("kind", &kind, SourceKind::parse(&kind))?;
        let mut reached = by_source.remove(&id).unwrap_or_default();
        reached.sort_by_key(|s| s.step);
        list.push(Source {
            id,
            kind,
            product,
            name,
            added_on,
            steps: reached,
        });
    }
    Ok(list)
}

/// A trimmed source name, or a sentence saying why it cannot be one.
fn clean_name(name: &str) -> Result<String, PluginError> {
    names::clean(
        name,
        SOURCE_NAME_MAX,
        "Give this source a name, such as \"Chrome, work profile\".",
    )
}

/// Tick a product: a new source of it, named as given, or by the product with
/// a number when another source of it has its name (PW-02.1, PW-02.2).
pub fn add(
    ctx: &PluginContext,
    product: &str,
    name: Option<&str>,
    day: &str,
) -> Result<Source, PluginError> {
    check_day(day)?;
    let Some(found) = find_product(product) else {
        return Err(PluginError::Other(format!(
            "Crosslink does not know the source `{product}`."
        )));
    };
    let id = ctx.with_tx(|conn| {
        let name = match name {
            Some(name) => clean_name(name)?,
            None => free_name(conn, found.name)?,
        };
        conn.execute(
            "INSERT INTO source (kind, product, name, added_on) VALUES (?1, ?2, ?3, ?4)",
            params![found.kind.as_str(), found.id, name, day],
        )?;
        u32::try_from(conn.last_insert_rowid())
            .map_err(|_| PluginError::Other("Too many sources.".into()))
    })?;
    one(ctx, id)
}

/// The product's name, or "Chrome 2" and on when a source already has it.
fn free_name(conn: &Connection, base: &str) -> Result<String, PluginError> {
    let taken = |name: &str| -> Result<bool, PluginError> {
        Ok(conn
            .query_row("SELECT 1 FROM source WHERE name = ?1", [name], |_| Ok(()))
            .optional()?
            .is_some())
    };
    if !taken(base)? {
        return Ok(base.to_owned());
    }
    let mut n = 2;
    loop {
        let name = format!("{base} {n}");
        if !taken(&name)? {
            return Ok(name);
        }
        n += 1;
    }
}

/// Rename a source (PW-02.2). The name is the user's own.
pub fn rename(ctx: &PluginContext, id: u32, name: &str) -> Result<Source, PluginError> {
    let name = clean_name(name)?;
    let changed = ctx.with_db(|conn| {
        Ok(conn.execute(
            "UPDATE source SET name = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = ?2",
            params![name, id],
        )?)
    })?;
    if changed == 0 {
        return Err(gone());
    }
    one(ctx, id)
}

/// Remove sources and what Crosslink kept for them, all in one transaction,
/// so a failure removes none (PW-02.5, PERF-111): their steps go by cascade.
/// Nothing in the browser or app changes.
pub fn remove(ctx: &PluginContext, ids: &[u32]) -> Result<(), PluginError> {
    ctx.with_tx(|conn| {
        for id in ids {
            if conn.execute("DELETE FROM source WHERE id = ?1", [id])? == 0 {
                return Err(gone());
            }
        }
        Ok(())
    })
}

fn gone() -> PluginError {
    PluginError::Other("That source has gone.".into())
}

fn one(ctx: &PluginContext, id: u32) -> Result<Source, PluginError> {
    ctx.with_db(|conn| read(conn, Some(id)))?
        .into_iter()
        .next()
        .ok_or_else(gone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::installed;

    const DAY: &str = "2026-12-16";

    #[test]
    fn each_tick_is_a_source_and_the_same_browser_can_be_added_twice() {
        // PW-02.1, PW-02.2
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let first = add(&ctx, "chrome", None, DAY).unwrap();
        let second = add(&ctx, "chrome", None, DAY).unwrap();
        let named = add(&ctx, "authy", Some("  Authy on my old phone "), DAY).unwrap();
        assert_eq!(
            (first.name.as_str(), second.name.as_str()),
            ("Chrome", "Chrome 2")
        );
        assert_eq!(named.name, "Authy on my old phone");
        assert_eq!(named.kind, SourceKind::Authenticator);
        let renamed = rename(&ctx, second.id, "Chrome, work profile").unwrap();
        assert_eq!(renamed.name, "Chrome, work profile");
        let all = sources(&ctx).unwrap();
        assert_eq!(
            all.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
            ["Chrome", "Chrome, work profile", "Authy on my old phone"]
        );
    }

    #[test]
    fn an_unknown_product_an_empty_name_or_a_bad_day_is_refused() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        assert!(add(&ctx, "netscape", None, DAY).is_err());
        assert!(add(&ctx, "chrome", Some("   "), DAY).is_err());
        assert!(add(&ctx, "chrome", Some(&"x".repeat(SOURCE_NAME_MAX + 1)), DAY).is_err());
        assert!(add(&ctx, "chrome", None, "16 Dec").is_err());
        assert!(sources(&ctx).unwrap().is_empty());
    }

    #[test]
    fn removing_a_source_takes_its_steps_and_leaves_the_others() {
        // PW-02.5
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        let chrome = add(&ctx, "chrome", None, DAY).unwrap();
        let edge = add(&ctx, "edge", None, DAY).unwrap();
        ctx.with_db(|conn| {
            for id in [chrome.id, edge.id] {
                conn.execute("INSERT INTO source_step (source_id, step, status, on_day) VALUES (?1, 'exported', 'done', ?2)", params![id, DAY])?;
            }
            Ok(())
        })
        .unwrap();
        remove(&ctx, &[chrome.id]).unwrap();
        let left = sources(&ctx).unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].steps.len(), 1);
        let orphans: u32 = ctx
            .with_db(|c| {
                Ok(c.query_row(
                    "SELECT count(*) FROM source_step WHERE source_id = ?1",
                    [chrome.id],
                    |r| r.get(0),
                )?)
            })
            .unwrap();
        assert_eq!(orphans, 0);
        assert!(
            remove(&ctx, &[chrome.id]).is_err(),
            "a second remove says it has gone"
        );
        // PERF-111: a list goes in one transaction, so one gone id removes none.
        assert!(remove(&ctx, &[edge.id, chrome.id]).is_err());
        assert_eq!(sources(&ctx).unwrap().len(), 1);
        assert_eq!(left[0].steps[0].step, Step::Exported);
    }
}
