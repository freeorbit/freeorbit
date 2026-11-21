//! Forwarding (GM-11) and the filters and labels review (GM-12). The user
//! does both in Gmail. This app records what they said, and never writes to
//! Gmail.

use freeorbit_plugin_api::{PluginContext, PluginError};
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
        Ok((
            crate::takeout::store::has_filter_file(conn)?,
            crate::takeout::store::filters(conn)?,
            super::store::marks(conn)?,
        ))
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
        .map(|filter| {
            let key = format!("{}\u{1f}{}", filter.criteria, filter.action);
            ReviewRow {
                mark: mark("filter", &key),
                key,
                title: filter.criteria,
                detail: filter.action,
                forwards: filter.forwards,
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
    let mark = mark.map(|mark| match mark {
        Mark::Ignore => "ignore",
        _ => "recreate",
    });
    ctx.with_db(|conn| Ok(super::store::save_mark(conn, kind, key, mark)?))
}

/// The forwarding step: what was recorded so far (GM-11).
pub fn forward(ctx: &PluginContext) -> Result<Forward, PluginError> {
    let stored = ctx.with_db(|conn| Ok(super::store::forward(conn)?))?;
    Ok(match stored {
        Some([added, confirmed, turned_on, keep_copy]) => Forward {
            added,
            confirmed,
            turned_on,
            keep_copy,
        },
        None => Forward {
            keep_copy: true,
            ..Forward::default()
        },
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
            ctx.with_db(|conn| Ok(super::store::save_forward(conn, None)?))?;
            return forward(ctx);
        }
    }
    let steps = [next.added, next.confirmed, next.turned_on, next.keep_copy];
    ctx.with_db(|conn| Ok(super::store::save_forward(conn, Some(steps))?))?;
    Ok(next)
}
