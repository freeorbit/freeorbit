//! Forwarding (GM-11) and the filters and labels review (GM-12). The user
//! does both in Gmail. This app records what they said, and never writes to
//! Gmail.

use std::collections::BTreeMap;

use dealphabet_plugin_api::rusqlite::{params, OptionalExtension};
use dealphabet_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum Mark {
    Recreate,
    Ignore,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReviewRow {
    /// What a mark is kept under: the filter's lines, or the label's name.
    pub key: String,
    pub title: String,
    pub detail: String,
    /// A filter that forwards mail, which the user should check.
    pub forwards: bool,
    pub mark: Option<Mark>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Review {
    /// The archive had a filter file. When not, the step says where to read
    /// the filters in Gmail.
    pub filter_file: bool,
    pub filters: Vec<ReviewRow>,
    pub labels: Vec<ReviewRow>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Forward {
    pub added: bool,
    pub confirmed: bool,
    pub turned_on: bool,
    /// What the user said they picked in Gmail. Keeping a copy is the default.
    pub keep_copy: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ForwardStep {
    Added,
    Confirmed,
    /// Forwarding is on in Gmail, keeping a copy there.
    OnKeepingCopy,
    /// Forwarding is on in Gmail, and Gmail's copy is deleted.
    OnNotKeeping,
    /// The user turned it off in Gmail. The step starts again.
    Off,
}

/// The filters and labels to recreate, with what the user has marked (GM-12).
pub fn review(ctx: &PluginContext, labels: &[(String, u64)]) -> Result<Review, PluginError> {
    let (present, filters, marks) = ctx.with_db(|conn| {
        let present: Option<bool> = conn
            .query_row(
                "SELECT present FROM takeout_filter_file WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let mut stmt =
            conn.prepare("SELECT criteria, action, forwards FROM takeout_filter ORDER BY n")?;
        let filters = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, bool>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut stmt = conn.prepare("SELECT kind, key, mark FROM review_mark")?;
        let marks = stmt
            .query_map([], |row| {
                Ok((
                    (row.get::<_, String>(0)?, row.get::<_, String>(1)?),
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        Ok((present.unwrap_or(false), filters, marks))
    })?;
    let mark = |kind: &str, key: &str| {
        marks
            .get(&(kind.to_owned(), key.to_owned()))
            .map(|m| match m.as_str() {
                "ignore" => Mark::Ignore,
                _ => Mark::Recreate,
            })
    };
    let filters = filters
        .into_iter()
        .map(|(criteria, action, forwards)| {
            let key = format!("{criteria}\u{1f}{action}");
            ReviewRow {
                mark: mark("filter", &key),
                key,
                title: criteria,
                detail: action,
                forwards,
            }
        })
        .collect();
    let labels = labels
        .iter()
        .filter(|(name, _)| !crate::takeout::filters::is_system(name))
        .map(|(name, count)| ReviewRow {
            key: name.clone(),
            title: name.clone(),
            detail: if *count == 1 {
                "1 message".to_owned()
            } else {
                format!("{count} messages")
            },
            forwards: false,
            mark: mark("label", name),
        })
        .collect();
    Ok(Review {
        filter_file: present,
        filters,
        labels,
    })
}

/// Mark a filter or a label, or clear the mark.
pub fn set_mark(
    ctx: &PluginContext,
    kind: &str,
    key: &str,
    mark: Option<Mark>,
) -> Result<(), PluginError> {
    if kind != "filter" && kind != "label" {
        return Err(PluginError::Other(format!("no review list `{kind}`")));
    }
    ctx.with_db(|conn| {
        match mark {
            Some(mark) => conn.execute(
                "INSERT INTO review_mark (kind, key, mark) VALUES (?1, ?2, ?3)
                 ON CONFLICT(kind, key) DO UPDATE SET mark = ?3",
                params![
                    kind,
                    key,
                    if mark == Mark::Ignore {
                        "ignore"
                    } else {
                        "recreate"
                    }
                ],
            )?,
            None => conn.execute(
                "DELETE FROM review_mark WHERE kind = ?1 AND key = ?2",
                params![kind, key],
            )?,
        };
        Ok(())
    })
}

/// The forwarding step: what was recorded so far (GM-11).
pub fn forward(ctx: &PluginContext) -> Result<Forward, PluginError> {
    ctx.with_db(|conn| {
        Ok(conn
            .query_row(
                "SELECT added, confirmed, turned_on, keep_copy FROM forward_state WHERE id = 1",
                [],
                |row| {
                    Ok(Forward {
                        added: row.get(0)?,
                        confirmed: row.get(1)?,
                        turned_on: row.get(2)?,
                        keep_copy: row.get(3)?,
                    })
                },
            )
            .optional()?
            .unwrap_or(Forward {
                keep_copy: true,
                ..Forward::default()
            }))
    })
}

/// Record a step the user says they did in Gmail. Steps go in order: a
/// later one marks the earlier ones done too.
pub fn forward_step(ctx: &PluginContext, step: ForwardStep) -> Result<Forward, PluginError> {
    let mut next = forward(ctx)?;
    match step {
        ForwardStep::Added => next.added = true,
        ForwardStep::Confirmed => {
            next.added = true;
            next.confirmed = true;
        }
        ForwardStep::OnKeepingCopy | ForwardStep::OnNotKeeping => {
            next.added = true;
            next.confirmed = true;
            next.turned_on = true;
            next.keep_copy = step == ForwardStep::OnKeepingCopy;
        }
        ForwardStep::Off => {
            ctx.with_db(|conn| {
                conn.execute("DELETE FROM forward_state", [])?;
                Ok(())
            })?;
            return forward(ctx);
        }
    }
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO forward_state (id, added, confirmed, turned_on, keep_copy) VALUES (1, ?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET added = ?1, confirmed = ?2, turned_on = ?3, keep_copy = ?4",
            params![next.added, next.confirmed, next.turned_on, next.keep_copy],
        )?;
        Ok(())
    })?;
    Ok(next)
}
