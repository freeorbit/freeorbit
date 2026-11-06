//! Own guides as stored in `own_guide` and `own_task`, read for a row and for the export (GM-27, GM-31).

use std::collections::BTreeMap;

use freeorbit_plugin_api::{PluginContext, PluginError};

use super::*;

/// One task's own guide, for the export: the tab's name and what the user wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OwnTab {
    pub(crate) label: String,
    pub(crate) added: bool,
    pub(crate) guide: Option<OwnGuide>,
}

/// Every row's own guides and added tasks, by row key, in tab order (GM-27).
pub(crate) fn own_guides(
    ctx: &PluginContext,
) -> Result<BTreeMap<String, Vec<OwnTab>>, PluginError> {
    let (guides, tasks) = ctx.with_db(|conn| {
        let mut stmt = conn.prepare("SELECT organization, task, guide FROM own_guide")?;
        let guides = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut stmt =
            conn.prepare("SELECT organization, id, name FROM own_task ORDER BY position")?;
        let tasks = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok((guides, tasks))
    })?;
    let mut by_tab: BTreeMap<(String, String), OwnGuide> = BTreeMap::new();
    for (organization, task, json) in guides {
        by_tab.insert((organization, task), parse(&json)?);
    }
    let mut map: BTreeMap<String, Vec<OwnTab>> = BTreeMap::new();
    for task in TaskId::ALL {
        let ours: Vec<String> = by_tab
            .keys()
            .filter(|(_, t)| t == task.id())
            .map(|(o, _)| o.clone())
            .collect();
        for organization in ours {
            let guide = by_tab.remove(&(organization.clone(), task.id().to_owned()));
            map.entry(organization).or_default().push(OwnTab {
                label: task.label().to_owned(),
                added: false,
                guide,
            });
        }
    }
    for (organization, id, name) in tasks {
        let guide = by_tab.remove(&(organization.clone(), id));
        map.entry(organization).or_default().push(OwnTab {
            label: name,
            added: true,
            guide,
        });
    }
    Ok(map)
}

/// Every stored guide for a row, by tab, with the fingerprint of our sections
/// on that tab when it was saved.
pub(super) fn load_all(
    ctx: &PluginContext,
    organization: &str,
) -> Result<BTreeMap<String, (OwnGuide, String)>, PluginError> {
    let rows: Vec<(String, String, String)> = ctx.with_db(|conn| {
        let mut stmt = conn.prepare(
            "SELECT task, guide, ours_fingerprint FROM own_guide WHERE organization = ?1",
        )?;
        let rows = stmt.query_map([organization], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    })?;
    rows.into_iter()
        .map(|(task, json, seen)| Ok((task, (parse(&json)?, seen))))
        .collect()
}

/// Read a stored guide.
pub(super) fn parse(json: &str) -> Result<OwnGuide, PluginError> {
    serde_json::from_str(json).map_err(|_| PluginError::Other(UNREADABLE_GUIDE.to_owned()))
}
