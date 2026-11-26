//! Where a found service sits (GM-14, GM-15). A catalog hit names it and sets
//! the category. On a miss, one clear kind may suggest a category. The user's
//! move is stored here and wins over a later catalog. The suggested order
//! puts Finance, Government, and Health ahead of Newsletters and Shopping.
//! Among those three, Finance is first, matching the checklist frame. The
//! stories leave the rest unranked, so Subscriptions, Social, and Work sit
//! between the two bands, and Unsorted is last.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::services::catalog::{Catalog, Category, Service};

/// The kinds of mail the scan records, each spelled once (MOD-333). The
/// `service_kind` table's check lists the same, and a test holds them together.
pub mod kind {
    pub const SIGNUP: &str = "signup";
    pub const WELCOME: &str = "welcome";
    pub const VERIFY: &str = "verify";
    pub const SECURITY: &str = "security";
    pub const RECEIPT: &str = "receipt";
    pub const INVOICE: &str = "invoice";
    pub const STATEMENT: &str = "statement";
    pub const ORDER: &str = "order";
    pub const SHIPPING: &str = "shipping";
    pub const SUBSCRIPTION: &str = "subscription";
    pub const NEWSLETTER: &str = "newsletter";
    pub const WROTE: &str = "wrote";
    pub const WROTE_TEAM: &str = "wrote-team";
}

/// Display order for the kind words the scan already recorded.
pub const KIND_LABELS: &[(&str, &str)] = &[
    (kind::SIGNUP, "sign-up"),
    (kind::WELCOME, "welcome"),
    (kind::VERIFY, "verify"),
    (kind::SECURITY, "security"),
    (kind::RECEIPT, "receipt"),
    (kind::INVOICE, "invoice"),
    (kind::STATEMENT, "statement"),
    (kind::ORDER, "order"),
    (kind::SHIPPING, "shipping"),
    (kind::SUBSCRIPTION, "subscription"),
    (kind::NEWSLETTER, "newsletter"),
    (kind::WROTE, "you wrote to them"),
    (kind::WROTE_TEAM, "you wrote to their team"),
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
    /// One of the categories the suggested order puts first, so the page
    /// marks its group "Suggested first" (GM-15, MOD-329).
    pub leads: bool,
}

/// Where a row's category came from (GM-14.10): the user's move, our list,
/// or the kind rule and a government ending, which read the user's mail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum CategorySource {
    You,
    List,
    Mail,
    /// Unsorted: nothing placed it.
    None,
}

/// Every category, in the order the list shows them.
pub fn category_options() -> Vec<CategoryOption> {
    Category::SUGGESTED
        .into_iter()
        .map(|category| CategoryOption {
            id: category.id().to_owned(),
            label: category.label().to_owned(),
            leads: Category::LEADS.contains(&category),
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
    /// Messages from it, which breaks a tie in the score (GM-15.5). A
    /// service added by name has none, so it comes last.
    pub count: u64,
    /// Its first and last mail's day, for the score (GM-15.7).
    pub first: Option<String>,
    pub last: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoration {
    pub organization: String,
    pub name: String,
    pub category: Category,
    pub source: CategorySource,
    pub score: crate::services::importance::Score,
    /// Its only kind is mail the user wrote to a person (GM-36.11), and it
    /// has mail the user wrote to a team address (D-GM-201): worked out here,
    /// where the kinds are tokens (MOD-334).
    pub only_wrote: bool,
    pub wrote_team: bool,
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

/// The kinds that suggest a category, the first that applies winning
/// (GM-14.3, D-GM-186): bills, then a subscription, then a purchase, then
/// list headers. None of these suggests nothing (GM-14.4).
const KIND_RULE: &[(&[&str], Category)] = &[
    (&[kind::STATEMENT, kind::INVOICE], Category::Finance),
    (&[kind::SUBSCRIPTION], Category::Subscriptions),
    (
        &[kind::RECEIPT, kind::ORDER, kind::SHIPPING],
        Category::Shopping,
    ),
    (&[kind::NEWSLETTER], Category::Newsletters),
];

/// The category the first mapping kind suggests, if any (GM-14.3).
pub fn suggest(kinds: &BTreeSet<String>) -> Option<Category> {
    KIND_RULE
        .iter()
        .find(|(tokens, _)| tokens.iter().any(|token| kinds.contains(*token)))
        .map(|(_, category)| *category)
}

/// Endings a government's domains use (GM-14.5): a host ends in one, or
/// holds `.gov.` before a country code, such as `service.nsw.gov.au`.
const GOVERNMENT_ENDINGS: &[&str] = &[".gov", ".gov.uk", ".gc.ca", ".mil", ".gouv.fr"];

/// Whether a host is a government's, by its ending alone (GM-14.5).
pub fn is_government(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    GOVERNMENT_ENDINGS
        .iter()
        .any(|ending| host.ends_with(ending))
        || host.contains(".gov.")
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
    let government = || {
        std::iter::once(row.organization.as_str())
            .chain(row.domains.iter().map(String::as_str))
            .any(is_government)
    };
    let category = suggest(&row.kinds)
        .or_else(|| government().then_some(Category::Government))
        .unwrap_or(Category::Unsorted);
    Classified {
        name: row.name.clone(),
        category,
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
        first: None,
        last: None,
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
    // The score is worked out on each read, from today (D-GM-187).
    let today = crate::mail::day::Clock::today_text(ctx);
    let scores: BTreeMap<&str, crate::services::importance::Score> = rows
        .iter()
        .map(|row| {
            let facts = crate::services::importance::Facts {
                kinds: &row.kinds,
                first: row.first.as_deref(),
                last: row.last.as_deref(),
                assistant_account: false,
            };
            (
                row.organization.as_str(),
                crate::services::importance::score(&facts, &today),
            )
        })
        .collect();
    let keys: BTreeMap<&str, (i32, u64)> = rows
        .iter()
        .map(|row| {
            let points = scores
                .get(row.organization.as_str())
                .map_or(0, |score| score.points);
            (row.organization.as_str(), (points, row.count))
        })
        .collect();
    let added = crate::services::checklist::added_order(ctx)?;
    let positions = layout(
        &classified,
        &keys,
        &added,
        &stored.categories,
        &stored.services,
    );
    let decorations = classified
        .into_iter()
        .zip(rows)
        .map(|((organization, class), row)| {
            let (group_position, position) =
                positions.get(&organization).copied().unwrap_or((0, 0));
            let source = source_of(row, catalog, &choices, class.category);
            let score = scores.get(organization.as_str()).cloned().unwrap_or(
                crate::services::importance::Score {
                    points: 0,
                    reasons: Vec::new(),
                },
            );
            Decoration {
                only_wrote: crate::services::importance::only_wrote(&row.kinds, false),
                wrote_team: row.kinds.contains(kind::WROTE_TEAM),
                organization,
                name: class.name,
                category: class.category,
                source,
                score,
                group_position,
                position,
            }
        })
        .collect();
    Ok((decorations, order))
}

/// Where a row's category came from (GM-14.10): the user's move, then our
/// list, then the kind rule or a government ending; Unsorted is from nothing.
fn source_of(
    row: &BareRow,
    catalog: &Catalog,
    choices: &BTreeMap<String, Category>,
    category: Category,
) -> CategorySource {
    if choices.contains_key(&row.organization) {
        CategorySource::You
    } else if catalog
        .hit(&row.organization, &row.domains, &row.addresses)
        .is_some()
    {
        CategorySource::List
    } else if category == Category::Unsorted {
        CategorySource::None
    } else {
        CategorySource::Mail
    }
}

/// Each row's group and place. A place the user gave comes first; then, as
/// GM-15 suggests, the higher score, then more mail; then the name. A service
/// added by name has no mail, so it comes last, in the order it was added,
/// then by name.
fn layout(
    classified: &[(String, Classified)],
    keys: &BTreeMap<&str, (i32, u64)>,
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
            let (points, mail) = keys.get(org.as_str()).copied().unwrap_or((0, 0));
            let name = names.get(org.as_str()).copied().unwrap_or("");
            let added = added.get(org).map_or((false, 0), |at| (true, *at));
            (
                rank,
                added,
                std::cmp::Reverse(points),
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

/// The categories the user moved rows to, by row key (GM-14).
pub(crate) fn choices(ctx: &PluginContext) -> Result<BTreeMap<String, Category>, PluginError> {
    let stored = ctx.with_db(|conn| Ok(crate::services::store::categories(conn)?))?;
    Ok(stored
        .into_iter()
        .filter_map(|(organization, category)| {
            Category::parse(&category).map(|category| (organization, category))
        })
        .collect())
}

struct StoredRanks {
    categories: BTreeMap<String, i64>,
    services: BTreeMap<String, i64>,
}

fn ranks(ctx: &PluginContext) -> Result<StoredRanks, PluginError> {
    ctx.with_db(|conn| {
        Ok(StoredRanks {
            categories: crate::services::store::category_ranks(conn)?,
            services: crate::services::store::positions(conn)?,
        })
    })
}

/// The checklist's rows, unsorted.
fn read_bare(ctx: &PluginContext) -> Result<Vec<BareRow>, PluginError> {
    let (map, _, _) = crate::services::scan::visible_orgs(ctx)?;
    Ok(map
        .iter()
        .map(|(organization, org)| org.bare(organization))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::installed;
    use crate::services::catalog::Category;

    // GM-14.3, GM-14.4: the first kind that maps wins; none leaves it Unsorted.
    #[test]
    fn the_first_kind_that_maps_wins() {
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
        assert_eq!(
            suggest(&kinds(&["statement", "receipt"])),
            Some(Category::Finance)
        );
        assert_eq!(
            suggest(&kinds(&["newsletter", "order"])),
            Some(Category::Shopping)
        );
        assert_eq!(
            suggest(&kinds(&["newsletter", "subscription", "receipt"])),
            Some(Category::Subscriptions)
        );
        assert_eq!(suggest(&BTreeSet::new()), None);
    }

    // MOD-333: every kind token is one the service_kind table's check allows.
    #[test]
    fn every_kind_is_in_the_tables_check() {
        let sql = include_str!("../../migrations/0004-wrote-team.sql");
        for (token, _) in KIND_LABELS {
            assert!(sql.contains(&format!("'{token}'")), "{token}");
        }
    }

    // GM-14.5: a government domain ending suggests Government; a look-alike does not.
    #[test]
    fn a_government_ending_suggests_government() {
        for host in [
            "passports.gov.au",
            "service.nsw.gov.au",
            "irs.gov",
            "hmrc.gov.uk",
            "canada.gc.ca",
        ] {
            assert!(is_government(host), "{host}");
        }
        for host in [
            "govmail-shared.test",
            "gov.example",
            "mygov.com",
            "ledgerline.test",
        ] {
            assert!(!is_government(host), "{host}");
        }
    }

    fn accept(core: &freeorbit_core::Core, organization: &str, kinds: &str) {
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            let org = crate::services::store::test_org(organization, 1, kinds, "", "");
            crate::services::store::save_proposal(conn, organization, &org)?;
            crate::services::store::decide_proposal(conn, organization, true)?;
            Ok(())
        })
        .unwrap();
    }

    fn seed(core: &freeorbit_core::Core, organization: &str, name: &str, kinds: &str) {
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            let org = crate::services::store::test_org(name, 1, kinds, "", "");
            Ok(crate::services::store::seed_scanned(
                conn,
                organization,
                &org,
            )?)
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
        // GM-14.3: invoice maps before receipt, so the first kind wins.
        assert_eq!(row("odd-shop.test").category, "Finance");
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
            let org = crate::services::store::test_org(
                "Other",
                2,
                "",
                "other.test",
                "service@paypal.com",
            );
            Ok(crate::services::store::seed_scanned(
                conn,
                "other.test",
                &org,
            )?)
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
        // Equal scores here, so more mail comes first (GM-15.5).
        let counts: BTreeMap<&str, (i32, u64)> =
            [("a.test", (0, 1)), ("b.test", (0, 5)), ("added", (0, 0))].into();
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
