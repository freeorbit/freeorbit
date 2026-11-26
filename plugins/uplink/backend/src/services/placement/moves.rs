//! The user's moves on the checklist (GM-14, GM-15): a category set by
//! hand, a service or a category moved earlier or later, and the order put
//! back. Split from placement's placing and classifying (MOD-339).

use freeorbit_plugin_api::{PluginContext, PluginError};

use std::collections::BTreeSet;

use super::{decorate, ranks, read_bare, BareRow};
use crate::services::catalog::Category;

/// Move a service to a category (GM-14).
pub fn set_category(
    ctx: &PluginContext,
    organization: &str,
    category_id: &str,
) -> Result<(), PluginError> {
    let category = Category::parse(category_id)
        .ok_or_else(|| PluginError::Other(format!("no category `{category_id}`")))?;
    require_service(ctx, organization)?;
    ctx.with_db(|conn| {
        Ok(crate::services::store::set_category(
            conn,
            organization,
            category.id(),
        )?)
    })
}

/// Move a service up or down in its group (GM-15).
pub fn move_service(
    ctx: &PluginContext,
    organization: &str,
    direction: &str,
) -> Result<(), PluginError> {
    let delta = direction_delta(direction)?;
    let rows = read_bare(ctx)?;
    require_in(&rows, organization)?;
    let (decorations, _) = decorate(ctx, &rows)?;
    let index = rows
        .iter()
        .position(|row| row.organization == organization)
        .unwrap();
    let category = decorations[index].category;
    let mut places: Vec<(u32, String)> = rows
        .iter()
        .zip(&decorations)
        .filter(|(_, decoration)| decoration.category == category)
        .map(|(row, decoration)| (decoration.position, row.organization.clone()))
        .collect();
    places.sort();
    let mut group: Vec<String> = places.into_iter().map(|(_, org)| org).collect();
    swap(&mut group, organization, delta);
    write_service_ranks(ctx, &group)
}

/// Move a category up or down (GM-15).
pub fn move_category(
    ctx: &PluginContext,
    category_id: &str,
    direction: &str,
) -> Result<(), PluginError> {
    let category = Category::parse(category_id)
        .ok_or_else(|| PluginError::Other(format!("no category `{category_id}`")))?;
    let delta = direction_delta(direction)?;
    let rows = read_bare(ctx)?;
    let (decorations, _) = decorate(ctx, &rows)?;
    let shown: BTreeSet<Category> = decorations.iter().map(|item| item.category).collect();
    let stored = ranks(ctx)?;
    let category_ranks = &stored.categories;
    let mut order: Vec<Category> = Category::SUGGESTED.to_vec();
    order.sort_by_key(|item| {
        category_ranks
            .get(item.id())
            .copied()
            .unwrap_or(i64::from(item.position()))
    });
    let Some(index) = order.iter().position(|item| *item == category) else {
        return Ok(());
    };
    // Empty groups are not on screen, so a move passes the next group the user can see.
    let mut target = index as isize + delta;
    while target >= 0 && (target as usize) < order.len() && !shown.contains(&order[target as usize])
    {
        target += delta;
    }
    if target < 0 || target >= order.len() as isize {
        return Ok(());
    }
    order.swap(index, target as usize);
    let ids: Vec<&str> = order.iter().map(|item| item.id()).collect();
    ctx.with_tx(|conn| Ok(crate::services::store::set_category_ranks(conn, &ids)?))
}

/// Go back to the suggested order (GM-15).
pub fn reset_order(ctx: &PluginContext) -> Result<(), PluginError> {
    ctx.with_db(|conn| Ok(crate::services::store::reset_order(conn)?))
}

fn direction_delta(direction: &str) -> Result<isize, PluginError> {
    match direction {
        "earlier" => Ok(-1),
        "later" => Ok(1),
        _ => Err(PluginError::Other(
            "Say whether to move it earlier or later.".into(),
        )),
    }
}

fn swap(order: &mut [String], organization: &str, delta: isize) {
    let Some(index) = order.iter().position(|item| item == organization) else {
        return;
    };
    let target = index as isize + delta;
    if target < 0 || target >= order.len() as isize {
        return;
    }
    order.swap(index, target as usize);
}

fn write_service_ranks(ctx: &PluginContext, group: &[String]) -> Result<(), PluginError> {
    ctx.with_tx(|conn| Ok(crate::services::store::set_positions(conn, group)?))
}

fn require_service(ctx: &PluginContext, organization: &str) -> Result<(), PluginError> {
    let rows = read_bare(ctx)?;
    require_in(&rows, organization)
}

fn require_in(rows: &[BareRow], organization: &str) -> Result<(), PluginError> {
    if rows.iter().any(|row| row.organization == organization) {
        Ok(())
    } else {
        Err(PluginError::Other(
            crate::services::scan::NOT_LISTED.to_owned(),
        ))
    }
}
