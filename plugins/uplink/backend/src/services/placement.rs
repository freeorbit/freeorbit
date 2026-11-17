//! Where a found service sits (GM-14, GM-15). A catalog hit names it and sets
//! the category. On a miss, one clear kind may suggest a category. The user's
//! move is stored here and wins over a later catalog. The suggested order
//! puts Finance, Government, and Health ahead of Newsletters and Shopping.
//! Among those three, Finance is first, matching the checklist frame. The
//! stories leave the rest unranked, so Subscriptions, Social, and Work sit
//! between the two bands, and Unsorted is last.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::params;
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::services::catalog::{Catalog, Category, Service};

/// Display order for the kind words the scan already recorded.
pub const KIND_LABELS: &[(&str, &str)] = &[
    ("signup", "sign-up"),
    ("welcome", "welcome"),
    ("verify", "verify"),
    ("security", "security"),
    ("receipt", "receipt"),
    ("invoice", "invoice"),
    ("statement", "statement"),
    ("order", "order"),
    ("shipping", "shipping"),
    ("subscription", "subscription"),
    ("newsletter", "newsletter"),
    ("wrote", "you wrote to them"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ListOrder {
    Suggested,
    Yours,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CategoryOption {
    pub id: String,
    pub label: String,
}

/// Every category, in the order the list shows them.
pub fn category_options() -> Vec<CategoryOption> {
    Category::SUGGESTED
        .into_iter()
        .map(|category| CategoryOption {
            id: category.id().to_owned(),
            label: category.label().to_owned(),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classified {
    pub name: String,
    pub category: Category,
}

#[derive(Debug, Clone)]
pub struct BareRow {
    pub organization: String,
    pub name: String,
    pub kinds: BTreeSet<String>,
    pub domains: BTreeSet<String>,
    pub addresses: BTreeSet<String>,
    /// Messages from it, which orders it in its category (GM-15). A service
    /// added by name has none, so it comes last.
    pub count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoration {
    pub organization: String,
    pub name: String,
    pub category: Category,
    pub group_position: u32,
    pub position: u32,
}

/// Labels the scan shows, in the fixed kind order.
pub fn labels_in_order(tokens: &BTreeSet<String>) -> Vec<String> {
    KIND_LABELS
        .iter()
        .filter(|(token, _)| tokens.contains(*token))
        .map(|(_, label)| (*label).to_owned())
        .collect()
}

/// The kinds behind their labels.
pub fn tokens_from_labels(labels: &[String]) -> BTreeSet<String> {
    labels
        .iter()
        .filter_map(|label| {
            KIND_LABELS
                .iter()
                .find(|(_, shown)| *shown == label)
                .map(|(token, _)| (*token).to_owned())
        })
        .collect()
}

/// One clear kind suggests a category. Two that disagree, or none of the
/// mapping kinds, suggest nothing.
pub fn suggest(kinds: &BTreeSet<String>) -> Option<Category> {
    let mut hits = BTreeSet::new();
    if kinds.contains("statement") || kinds.contains("invoice") {
        hits.insert(Category::Finance);
    }
    if kinds.contains("receipt") || kinds.contains("order") || kinds.contains("shipping") {
        hits.insert(Category::Shopping);
    }
    if kinds.contains("subscription") {
        hits.insert(Category::Subscriptions);
    }
    if kinds.contains("newsletter") {
        hits.insert(Category::Newsletters);
    }
    if hits.len() == 1 {
        hits.into_iter().next()
    } else {
        None
    }
}

/// A row's category as the list places it against a catalog: the user's move,
/// then the catalog's, then a kind rule (GM-14). The list and the open
/// service's suggested task both use this, so they agree (MOD-086).
pub(crate) fn placed_category(
    row: &BareRow,
    catalog: &Catalog,
    choices: &BTreeMap<String, Category>,
) -> Category {
    choices
        .get(&row.organization)
        .copied()
        .unwrap_or_else(|| classify(row, catalog).category)
}

/// Catalog name and category, or the scan name and a kind suggestion.
/// A category the user has not set follows the catalog on a later update.
pub fn classify(row: &BareRow, catalog: &Catalog) -> Classified {
    if let Some(service) = catalog.hit(&row.organization, &row.domains, &row.addresses) {
        return classified_hit(service);
    }
    Classified {
        name: row.name.clone(),
        category: suggest(&row.kinds).unwrap_or(Category::Unsorted),
    }
}

fn classified_hit(service: &Service) -> Classified {
    Classified {
        name: service.name.clone(),
        category: service.category,
    }
}

/// Place a row the way the checklist does, against a catalog the caller
/// chooses. Kind labels are the ones the scan shows.
pub fn place(
    organization: &str,
    name: &str,
    kind_labels: &[String],
    domains: &[String],
    addresses: &[String],
    catalog: &Catalog,
) -> Classified {
    let row = BareRow {
        organization: organization.to_owned(),
        name: name.to_owned(),
        kinds: tokens_from_labels(kind_labels),
        domains: domains.iter().cloned().collect(),
        addresses: addresses.iter().cloned().collect(),
        count: 0,
    };
    classify(&row, catalog)
}

/// Each row's name, category, and place, and which order the list is in.
pub fn decorate(
    ctx: &PluginContext,
    rows: &[BareRow],
) -> Result<(Vec<Decoration>, ListOrder), PluginError> {
    let catalog = crate::services::catalog::shipped();
    let choices = choices(ctx)?;
    let stored = ranks(ctx)?;
    let order = if stored.categories.is_empty() && stored.services.is_empty() {
        ListOrder::Suggested
    } else {
        ListOrder::Yours
    };
    let classified: Vec<(String, Classified)> = rows
        .iter()
        .map(|row| {
            let mut class = classify(row, catalog);
            class.category = placed_category(row, catalog, &choices);
            (row.organization.clone(), class)
        })
        .collect();
    let counts: BTreeMap<&str, u64> = rows
        .iter()
        .map(|row| (row.organization.as_str(), row.count))
        .collect();
    let added = crate::services::checklist::added_order(ctx)?;
    let positions = layout(
        &classified,
        &counts,
        &added,
        &stored.categories,
        &stored.services,
    );
    let decorations = classified
        .into_iter()
        .map(|(organization, class)| {
            let (group_position, position) =
                positions.get(&organization).copied().unwrap_or((0, 0));
            Decoration {
                organization,
                name: class.name,
                category: class.category,
                group_position,
                position,
            }
        })
        .collect();
    Ok((decorations, order))
}

/// Each row's group and place. A place the user gave comes first; then, as
/// GM-15 suggests, the service with the most mail; then the name. A service
/// added by name has no mail, so it comes last, in the order it was added,
/// then by name.
fn layout(
    classified: &[(String, Classified)],
    counts: &BTreeMap<&str, u64>,
    added: &BTreeMap<String, i64>,
    category_ranks: &BTreeMap<String, i64>,
    service_ranks: &BTreeMap<String, i64>,
) -> BTreeMap<String, (u32, u32)> {
    let mut grouped: BTreeMap<Category, Vec<String>> = BTreeMap::new();
    for (organization, class) in classified {
        grouped
            .entry(class.category)
            .or_default()
            .push(organization.clone());
    }
    let names: BTreeMap<&str, &str> = classified
        .iter()
        .map(|(organization, class)| (organization.as_str(), class.name.as_str()))
        .collect();
    let mut out = BTreeMap::new();
    for (category, mut orgs) in grouped {
        let group_position = category_ranks
            .get(category.id())
            .copied()
            .unwrap_or(i64::from(category.position())) as u32;
        orgs.sort_by_cached_key(|org| {
            let rank = service_ranks.get(org).copied().unwrap_or(i64::MAX);
            let mail = counts.get(org.as_str()).copied().unwrap_or(0);
            let name = names.get(org.as_str()).copied().unwrap_or("");
            let added = added.get(org).map_or((false, 0), |at| (true, *at));
            (
                rank,
                added,
                std::cmp::Reverse(mail),
                name.to_owned(),
                org.clone(),
            )
        });
        for (position, organization) in orgs.into_iter().enumerate() {
            out.insert(organization, (group_position, position as u32));
        }
    }
    out
}

/// Move a service to a category (GM-14).
pub fn set_category(
    ctx: &PluginContext,
    organization: &str,
    category_id: &str,
) -> Result<(), PluginError> {
    let category = Category::parse(category_id)
        .ok_or_else(|| PluginError::Other(format!("no category `{category_id}`")))?;
    require_service(ctx, organization)?;
    ctx.with_tx(|conn| {
        conn.execute(
            "INSERT INTO service_placement (organization, category) VALUES (?1, ?2)
             ON CONFLICT(organization) DO UPDATE SET category = excluded.category",
            params![organization, category.id()],
        )?;
        conn.execute(
            "DELETE FROM service_rank WHERE organization = ?1",
            [organization],
        )?;
        Ok(())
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
    ctx.with_tx(|conn| {
        conn.execute("DELETE FROM category_rank", [])?;
        for (position, item) in order.iter().enumerate() {
            conn.execute(
                "INSERT INTO category_rank (category, position) VALUES (?1, ?2)",
                params![item.id(), position as i64],
            )?;
        }
        Ok(())
    })
}

/// Go back to the suggested order (GM-15).
pub fn reset_order(ctx: &PluginContext) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute_batch(
            "DELETE FROM category_rank;
             DELETE FROM service_rank;",
        )?;
        Ok(())
    })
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
    ctx.with_tx(|conn| {
        for (position, organization) in group.iter().enumerate() {
            conn.execute(
                "INSERT INTO service_rank (organization, position) VALUES (?1, ?2)
                 ON CONFLICT(organization) DO UPDATE SET position = excluded.position",
                params![organization, position as i64],
            )?;
        }
        Ok(())
    })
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

/// The categories the user moved rows to, by row key (GM-14).
pub(crate) fn choices(ctx: &PluginContext) -> Result<BTreeMap<String, Category>, PluginError> {
    ctx.with_db(|conn| {
        let mut stmt = conn.prepare("SELECT organization, category FROM service_placement")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut map = BTreeMap::new();
        for row in rows {
            let (organization, category) = row?;
            if let Some(category) = Category::parse(&category) {
                map.insert(organization, category);
            }
        }
        Ok(map)
    })
}

struct StoredRanks {
    categories: BTreeMap<String, i64>,
    services: BTreeMap<String, i64>,
}

fn ranks(ctx: &PluginContext) -> Result<StoredRanks, PluginError> {
    ctx.with_db(|conn| {
        let mut categories = BTreeMap::new();
        let mut stmt = conn.prepare("SELECT category, position FROM category_rank")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        for row in rows {
            let (category, position) = row?;
            categories.insert(category, position);
        }
        drop(stmt);
        let mut services = BTreeMap::new();
        let mut stmt = conn.prepare("SELECT organization, position FROM service_rank")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        for row in rows {
            let (organization, position) = row?;
            services.insert(organization, position);
        }
        Ok(StoredRanks {
            categories,
            services,
        })
    })
}

/// The checklist's rows, unsorted.
fn read_bare(ctx: &PluginContext) -> Result<Vec<BareRow>, PluginError> {
    let (map, _) = crate::services::scan::visible_orgs(ctx)?;
    Ok(map
        .iter()
        .map(|(organization, org)| org.bare(organization))
        .collect())
}

/// A stored comma list as a set.
pub fn split_list(value: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    if !value.is_empty() {
        set.extend(value.split(',').map(|item| item.to_owned()));
    }
    set
}

pub fn join_list(values: &BTreeSet<String>) -> String {
    values.iter().cloned().collect::<Vec<_>>().join(",")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::installed;
    use crate::services::catalog::Category;

    #[test]
    fn one_clear_kind_suggests_a_category_and_a_conflict_does_not() {
        let kinds = |tokens: &[&str]| tokens.iter().map(|token| (*token).to_owned()).collect();
        assert_eq!(
            suggest(&kinds(&["invoice", "security"])),
            Some(Category::Finance)
        );
        assert_eq!(suggest(&kinds(&["receipt"])), Some(Category::Shopping));
        assert_eq!(
            suggest(&kinds(&["order", "shipping"])),
            Some(Category::Shopping)
        );
        assert_eq!(
            suggest(&kinds(&["subscription"])),
            Some(Category::Subscriptions)
        );
        assert_eq!(
            suggest(&kinds(&["newsletter"])),
            Some(Category::Newsletters)
        );
        assert_eq!(
            suggest(&kinds(&["signup", "welcome", "verify", "wrote"])),
            None
        );
        assert_eq!(suggest(&kinds(&["statement", "receipt"])), None);
        assert_eq!(suggest(&kinds(&["newsletter", "order"])), None);
        assert_eq!(suggest(&BTreeSet::new()), None);
    }

    fn accept(core: &freeorbit_core::Core, organization: &str, kinds: &str) {
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            conn.execute(
                "INSERT INTO watch_proposal
                    (organization, name, count, earliest, latest, kinds, domains, addresses, state)
                 VALUES (?1, ?1, 1, NULL, NULL, ?2, '', '', 'accepted')",
                [organization, kinds],
            )?;
            Ok(())
        })
        .unwrap();
    }

    fn seed(core: &freeorbit_core::Core, organization: &str, name: &str, kinds: &str) {
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            conn.execute(
                "INSERT INTO found_service
                    (organization, name, name_rank, count, earliest, latest, kinds, domains, addresses)
                 VALUES (?1, ?2, 0, 1, NULL, NULL, ?3, '', '')",
                [organization, name, kinds],
            )?;
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn a_service_accepted_from_the_watch_can_be_moved() {
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        seed(&core, "lane-and-co.test", "Lane", "shipping");
        accept(&core, "oak-and-ore.test", "order");
        move_service(&ctx, "oak-and-ore.test", "earlier").unwrap();
        move_category(&ctx, "shopping", "earlier").unwrap();
        set_category(&ctx, "oak-and-ore.test", "health").unwrap();
        let status = crate::scan_status(&ctx, None).unwrap();
        let oak = status
            .services
            .iter()
            .find(|row| row.organization == "oak-and-ore.test")
            .unwrap();
        assert_eq!(oak.category_id, "health");
    }

    #[test]
    fn a_row_that_has_left_the_list_says_so_in_a_sentence() {
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        for err in [
            set_category(&ctx, "gone.test", "health").unwrap_err(),
            move_service(&ctx, "gone.test", "earlier").unwrap_err(),
        ] {
            assert_eq!(err.to_string(), crate::services::scan::NOT_LISTED);
        }
    }

    #[test]
    fn a_catalog_hit_names_the_service_and_a_user_move_wins() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        seed(&core, "github.com", "Github", "verify");
        seed(&core, "odd-shop.test", "Odd Shop", "invoice,receipt");
        seed(&core, "lane-and-co.test", "Lane And Co", "shipping");
        let status = crate::scan_status(&ctx, None).unwrap();
        let row = |org: &str| {
            status
                .services
                .iter()
                .find(|row| row.organization == org)
                .unwrap()
                .clone()
        };
        assert_eq!(row("github.com").name, "GitHub");
        assert_eq!(row("github.com").category, "Work");
        assert_eq!(row("odd-shop.test").category, "Unsorted");
        assert_eq!(row("lane-and-co.test").category, "Shopping");
        assert_eq!(status.order, ListOrder::Suggested);

        set_category(&ctx, "github.com", "health").unwrap();
        let status = crate::scan_status(&ctx, None).unwrap();
        let github = status
            .services
            .iter()
            .find(|row| row.organization == "github.com")
            .unwrap();
        assert_eq!(github.category, "Health");
        assert_eq!(github.name, "GitHub");
        assert_eq!(status.order, ListOrder::Suggested);

        crate::clear_scan(&ctx).unwrap();
        seed(&core, "github.com", "Github", "verify");
        let status = crate::scan_status(&ctx, None).unwrap();
        let github = status
            .services
            .iter()
            .find(|row| row.organization == "github.com")
            .unwrap();
        assert_eq!(github.category, "Health");
    }

    #[test]
    fn an_address_hit_names_the_service_when_the_domain_does_not() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            conn.execute(
                "INSERT INTO found_service
                    (organization, name, name_rank, count, earliest, latest, kinds, domains, addresses)
                 VALUES ('other.test', 'Other', 0, 2, NULL, NULL, '', 'other.test', 'service@paypal.com')",
                [],
            )?;
            Ok(())
        })
        .unwrap();
        let status = crate::scan_status(&ctx, None).unwrap();
        assert_eq!(status.services[0].name, "PayPal");
        assert_eq!(status.services[0].category, "Finance");
    }

    // GM-15.2
    #[test]
    fn reordering_is_kept_and_the_suggestion_can_come_back() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        seed(&core, "lane-and-co.test", "Lane", "shipping");
        seed(&core, "oak-and-ore.test", "Oak", "order");
        seed(&core, "streamy.test", "Streamy", "subscription");
        move_service(&ctx, "oak-and-ore.test", "earlier").unwrap();
        let status = crate::scan_status(&ctx, None).unwrap();
        assert_eq!(status.order, ListOrder::Yours);
        let mut shopping: Vec<_> = status
            .services
            .iter()
            .filter(|row| row.category_id == "shopping")
            .collect();
        shopping.sort_by_key(|row| row.position);
        let shopping: Vec<_> = shopping
            .iter()
            .map(|row| row.organization.as_str())
            .collect();
        assert_eq!(shopping, vec!["oak-and-ore.test", "lane-and-co.test"]);

        move_category(&ctx, "shopping", "earlier").unwrap();
        let status = crate::scan_status(&ctx, None).unwrap();
        let shopping_pos = status
            .services
            .iter()
            .find(|row| row.category_id == "shopping")
            .unwrap()
            .group_position;
        assert!(shopping_pos < crate::services::catalog::Category::Shopping.position());

        reset_order(&ctx).unwrap();
        let status = crate::scan_status(&ctx, None).unwrap();
        assert_eq!(status.order, ListOrder::Suggested);
        let mut shopping: Vec<_> = status
            .services
            .iter()
            .filter(|row| row.category_id == "shopping")
            .map(|row| (row.position, row.organization.as_str()))
            .collect();
        shopping.sort();
        assert_eq!(
            shopping,
            vec![(0, "lane-and-co.test"), (1, "oak-and-ore.test")]
        );
    }

    #[test]
    fn a_group_moves_past_the_next_group_on_screen() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        seed(&core, "first-harbor.test", "First Harbor", "invoice");
        seed(&core, "streamy.test", "Streamy", "subscription");
        move_category(&ctx, "subscriptions", "earlier").unwrap();
        let status = crate::scan_status(&ctx, None).unwrap();
        let group = |id: &str| {
            status
                .services
                .iter()
                .find(|row| row.category_id == id)
                .unwrap()
                .group_position
        };
        assert!(group("subscriptions") < group("finance"));

        move_category(&ctx, "subscriptions", "earlier").unwrap();
        let again = crate::scan_status(&ctx, None).unwrap();
        assert_eq!(again.services, status.services);
    }

    #[test]
    fn the_suggestion_ranks_finance_government_and_health_ahead() {
        let ahead = Category::Shopping
            .position()
            .min(Category::Newsletters.position());
        for category in [Category::Finance, Category::Government, Category::Health] {
            assert!(category.position() < ahead, "{category:?}");
        }
        assert!(Category::Finance.position() < Category::Government.position());
        assert!(Category::Government.position() < Category::Health.position());
        assert_eq!(
            Category::Unsorted.position(),
            (Category::SUGGESTED.len() - 1) as u32
        );
    }

    // GM-15.1, GM-15.5
    #[test]
    fn within_a_category_the_most_mail_comes_first_and_a_move_wins() {
        let row = |org: &str| {
            (
                org.to_owned(),
                Classified {
                    name: org.to_owned(),
                    category: Category::Unsorted,
                },
            )
        };
        let classified = vec![
            row("a.test"),
            row("b.test"),
            row("added"),
            row("added-first"),
            row("zero.test"),
        ];
        let counts: BTreeMap<&str, u64> = [("a.test", 1), ("b.test", 5), ("added", 0)].into();
        // Added by name: "added-first", then "added", whose name sorts first.
        let added: BTreeMap<String, i64> =
            [("added-first".to_owned(), 1), ("added".to_owned(), 2)].into();
        let order = |ranks: &BTreeMap<String, i64>| {
            let places = layout(&classified, &counts, &added, &BTreeMap::new(), ranks);
            let mut orgs: Vec<_> = places.into_iter().collect();
            orgs.sort_by_key(|(_, place)| *place);
            orgs.into_iter().map(|(org, _)| org).collect::<Vec<_>>()
        };
        assert_eq!(
            order(&BTreeMap::new()),
            ["b.test", "a.test", "zero.test", "added-first", "added"]
        );
        let moved: BTreeMap<String, i64> = [("added".to_owned(), 0)].into();
        assert_eq!(
            order(&moved)[0],
            "added",
            "a place the user gave comes first"
        );
    }
}
