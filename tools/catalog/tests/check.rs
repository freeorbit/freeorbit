//! `check` and the page reader, against a local server.

mod support;

use dealphabet_catalog::check::check;
use dealphabet_catalog::pages::{HttpPages, PageAnswer, Pages};
use dealphabet_catalog::state::CatalogState;
use dealphabet_catalog::status::{status, ServiceState};
use support::{PageServer, Route, TestRepo, TODAY};

fn lumen_hash(test: &TestRepo) -> String {
    let state = CatalogState::load(&test.repo, &test.repo.catalog().unwrap()).unwrap();
    state.service["lumen"].source[0].hash.clone()
}

fn lumen_state(test: &TestRepo, today: &str) -> ServiceState {
    let rows = status(&test.repo, today).unwrap().services;
    rows.iter().find(|row| row.id == "lumen").unwrap().state
}

#[test]
fn a_blocked_page_keeps_its_hash_and_is_not_outdated() {
    let test = TestRepo::new();
    let server = PageServer::start();
    server.page("/help.lumen.test/email", "<p>First</p>");
    check(&test.repo, &server.pages(), TODAY).unwrap();
    assert_ne!(lumen_hash(&test), "");

    server.route("/help.lumen.test/email", Route::Page(403, "No".to_owned()));
    let report = check(&test.repo, &server.pages(), TODAY).unwrap();
    assert_ne!(lumen_hash(&test), "");
    assert!(report.changed.is_empty());
    assert_eq!(report.unreadable, ["https://help.lumen.test/email"]);
    assert_eq!(lumen_state(&test, TODAY), ServiceState::Current);

    // A change made while it was blocked still shows on the next good read.
    server.page("/help.lumen.test/email", "<p>Second</p>");
    let report = check(&test.repo, &server.pages(), TODAY).unwrap();
    assert_eq!(report.changed, ["lumen"]);
}

#[test]
fn a_blocked_page_still_ages() {
    let test = TestRepo::new();
    let server = PageServer::start();
    server.route("/help.lumen.test/email", Route::Page(403, String::new()));
    let report = check(&test.repo, &server.pages(), "2027-10-02").unwrap();
    assert_eq!(report.aged, ["lumen"]);
    assert_eq!(lumen_state(&test, "2027-10-02"), ServiceState::Outdated);
}

#[test]
fn a_page_read_again_after_a_block_is_a_new_baseline() {
    let test = TestRepo::new();
    let server = PageServer::start();
    server.route("/help.lumen.test/email", Route::Page(403, String::new()));
    check(&test.repo, &server.pages(), TODAY).unwrap();
    server.page("/help.lumen.test/email", "<p>Back</p>");
    let report = check(&test.repo, &server.pages(), TODAY).unwrap();
    assert!(report.changed.is_empty());
    assert_ne!(lumen_hash(&test), "");
}

#[test]
fn only_the_text_of_a_page_counts() {
    let test = TestRepo::new();
    let server = PageServer::start();
    server.page("/help.lumen.test/email", "<script>a</script><p>Same</p>");
    check(&test.repo, &server.pages(), TODAY).unwrap();
    let path = "/help.lumen.test/email";
    server.page(path, "<script>b</script><div><p>Same</p></div>");
    let report = check(&test.repo, &server.pages(), TODAY).unwrap();
    assert!(report.changed.is_empty());
}

#[test]
fn a_redirect_may_stay_on_the_host() {
    let server = PageServer::start();
    server.route("/old", Route::Redirect(server.address("/new")));
    server.page("/new", "<p>Moved</p>");
    let answer = HttpPages::default().fetch(&server.address("/old"));
    assert_eq!(answer, PageAnswer::Text("Moved".to_owned()));
}

#[test]
fn a_redirect_to_another_host_is_refused_and_not_followed() {
    let server = PageServer::start();
    let elsewhere = format!("http://localhost:{}/elsewhere", server.port);
    server.route("/old", Route::Redirect(elsewhere));
    server.page("/elsewhere", "<p>Other host</p>");
    let answer = HttpPages::default().fetch(&server.address("/old"));
    assert!(matches!(answer, PageAnswer::Failed(_)), "{answer:?}");
    assert_eq!(answer.hash(), "");
    assert_eq!(server.hits("/elsewhere"), 0);
}

#[test]
fn a_page_past_the_limit_is_read_only_to_the_limit() {
    let server = PageServer::start();
    server.page("/long", &format!("<p>{}</p>", "a".repeat(1_000)));
    let answer = HttpPages::with_limit(10).fetch(&server.address("/long"));
    assert_eq!(answer, PageAnswer::Text("aaaaaaa".to_owned()));
}

#[test]
fn a_missing_page_is_not_a_block() {
    let server = PageServer::start();
    let answer = HttpPages::default().fetch(&server.address("/none"));
    assert!(matches!(answer, PageAnswer::Failed(_)), "{answer:?}");
}
