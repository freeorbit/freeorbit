//! GM-42: which services a run sends, and confirming a suggestion.

use super::*;

fn seed(core: &freeorbit_core::Core, organization: &str, kinds: &str, count: u64) {
    let ctx = core.context(crate::ID).unwrap();
    let kinds: Vec<&str> = kinds.split(',').filter(|k| !k.is_empty()).collect();
    ctx.with_db(|conn| {
        Ok(crate::services::store::seed_found(
            conn,
            organization,
            count,
            &kinds,
        )?)
    })
    .unwrap();
}

fn suggest(core: &freeorbit_core::Core, organization: &str, category: &str, account: &str) {
    let ctx = core.context(crate::ID).unwrap();
    ctx.with_db(|conn| {
        Ok(crate::services::store::save_suggestions(
            conn,
            &[(organization.into(), category.into(), account.into())],
            "2026-11-13",
        )?)
    })
    .unwrap();
}

fn row(ctx: &PluginContext, organization: &str) -> FoundService {
    crate::scan_status(ctx, None)
        .unwrap()
        .services
        .into_iter()
        .find(|row| row.organization == organization)
        .unwrap()
}

// GM-42.2, D-GM-191, D-GM-209, D-GM-210, suggest-request "Which rows go":
// only a kind-rule row and an Unsorted row with no suggestion are sent.
#[test]
fn only_rows_nothing_placed_are_sent() {
    let (_dir, core) = crate::installed();
    let ctx = core.context(crate::ID).unwrap();
    seed(&core, "github.com", "signup", 2);
    seed(&core, "brightcart.test", "order", 2);
    seed(&core, "harborhealth.test", "", 2);
    seed(&core, "moved.test", "", 2);
    seed(&core, "marked.test", "", 2);
    seed(&core, "confirmed.test", "", 2);
    crate::set_category(&ctx, "moved.test", "work").unwrap();
    suggest(&core, "marked.test", "health", "yes");
    suggest(&core, "confirmed.test", "finance", "no");
    confirm(&ctx, Some(vec!["confirmed.test".into()])).unwrap();
    crate::add_service(&ctx, "Lumen Ferry").unwrap();
    let preview = preview(&ctx).unwrap();
    let mut sent: Vec<&str> = preview
        .services
        .iter()
        .map(|s| s.domains[0].as_str())
        .collect();
    sent.sort();
    assert_eq!(sent, ["brightcart.test", "harborhealth.test"]);
    assert_eq!(preview.requests, 1);
    assert_eq!(preview.estimate_cents, ESTIMATE_CENTS_PER_REQUEST);
    assert_eq!(preview.most_cents, MOST_CENTS_PER_REQUEST);
}

// GM-14.10, GM-42.6, GM-42.12, D-GM-215: a suggestion places the row, marked
// as the assistant's, unless our list or I placed it; confirming makes it
// mine, and the account answer still counts in the score (GM-15.9).
#[test]
fn a_suggestion_is_marked_until_confirmed() {
    let (_dir, core) = crate::installed();
    let ctx = core.context(crate::ID).unwrap();
    seed(&core, "harborhealth.test", "", 2);
    seed(&core, "github.com", "", 2);
    seed(&core, "moved.test", "", 2);
    crate::set_category(&ctx, "moved.test", "work").unwrap();
    for organization in ["harborhealth.test", "github.com", "moved.test"] {
        suggest(&core, organization, "health", "yes");
    }
    let before = row(&ctx, "harborhealth.test").score;
    let harbor = row(&ctx, "harborhealth.test");
    assert_eq!(
        (harbor.category_id.as_str(), harbor.category_source),
        ("health", CategorySource::Assistant)
    );
    assert_eq!(
        row(&ctx, "github.com").category_source,
        CategorySource::List
    );
    assert_eq!(row(&ctx, "moved.test").category_id, "work");
    assert_eq!(confirm(&ctx, None).unwrap(), 1);
    let harbor = row(&ctx, "harborhealth.test");
    assert_eq!(
        (harbor.category_id.as_str(), harbor.category_source),
        ("health", CategorySource::You)
    );
    assert_eq!(harbor.score, before);
    assert!(harbor
        .reasons
        .iter()
        .any(|r| r.eq_ignore_ascii_case("account")));
    assert_eq!(confirm(&ctx, None).unwrap(), 0);
}

fn run_keys(ctx: &PluginContext) -> Vec<String> {
    let mut keys: Vec<String> = run_pending(ctx)
        .unwrap()
        .into_iter()
        .map(|sent| sent.key)
        .collect();
    keys.sort();
    keys
}

// SEC-117, GM-42.3: a run sends only the services its confirmation listed.
// A row scanned between the preview and the start is not sent, and one
// answered before a pause is not sent again on resume.
#[test]
fn a_row_scanned_after_the_preview_is_not_sent() {
    let (_dir, core) = crate::installed();
    let ctx = core.context(crate::ID).unwrap();
    seed(&core, "brightcart.test", "order", 2);
    seed(&core, "harborhealth.test", "", 2);
    let shown: Vec<String> = preview(&ctx)
        .unwrap()
        .services
        .into_iter()
        .map(|service| service.organization)
        .collect();
    seed(&core, "latecomer.test", "", 2);
    assert_eq!(preview(&ctx).unwrap().services.len(), 3);
    assert_eq!(start(&ctx, &shown).unwrap(), 1);
    assert_eq!(run_keys(&ctx), ["brightcart.test", "harborhealth.test"]);
    suggest(&core, "brightcart.test", "shopping", "yes");
    assert_eq!(run_keys(&ctx), ["harborhealth.test"]);
    assert!(start(&ctx, &["brightcart.test".into()]).is_err());
}
