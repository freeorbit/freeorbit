//! `plan` and `status`, from the plan's "Tests that matter".

mod support;

use std::fs;

use freeorbit_catalog::apply::apply;
use freeorbit_catalog::check::check;
use freeorbit_catalog::flag::flag;
use freeorbit_catalog::plan::{plan, PlanOptions};
use freeorbit_catalog::request::Request;
use freeorbit_catalog::scan::{write_candidates, Candidate};
use freeorbit_catalog::status::{status, ServiceState};
use support::{changed, PageServer, TestRepo, TODAY};

fn plan_all(test: &TestRepo) -> freeorbit_catalog::plan::PlanReport {
    plan(&test.repo, &PlanOptions::default(), TODAY).unwrap()
}

fn candidate(organization: &str, service: Option<&str>, domains: &[&str]) -> Candidate {
    Candidate {
        organization: organization.to_owned(),
        name: "Bright Loom".to_owned(),
        service: service.map(str::to_owned),
        messages: 4242,
        domains: domains.iter().map(|d| (*d).to_owned()).collect(),
        addresses: vec![format!("noreply@{}", domains[0])],
        kinds: Vec::new(),
        ticked: true,
    }
}

fn list(test: &TestRepo, candidates: &[Candidate]) {
    let path = test.root.join(".cache/catalog/candidates.toml");
    write_candidates(&path, candidates).unwrap();
}

fn state_of(test: &TestRepo, id: &str) -> (ServiceState, Vec<String>) {
    let report = status(&test.repo, TODAY).unwrap();
    let row = report
        .services
        .into_iter()
        .find(|row| row.id == id)
        .unwrap();
    (row.state, row.reasons)
}

#[test]
fn a_second_plan_with_nothing_changed_writes_no_requests() {
    let test = TestRepo::new();
    let first = plan_all(&test);
    assert_eq!(first.written, ["harbor", "quill", "tally"]);
    let before = test.files();
    let second = plan_all(&test);
    assert!(second.written.is_empty());
    assert_eq!(second.batches, first.batches);
    assert_eq!(changed(&before, &test.files()), Vec::<String>::new());
}

#[test]
fn a_stopped_batch_requests_only_what_has_no_response() {
    let test = TestRepo::new();
    plan_all(&test);
    fs::write(test.repo.response_file("quill"), "{}").unwrap();
    let before = test.files();
    let next = plan_all(&test);
    assert_eq!(next.batches, [["harbor", "tally"]]);
    assert_eq!(next.answered, ["quill"]);
    assert_eq!(changed(&before, &test.files()), Vec::<String>::new());
}

#[test]
fn a_plan_touches_only_the_files_of_its_services() {
    let test = TestRepo::new();
    let before = test.files();
    let options = PlanOptions {
        only: vec!["quill".to_owned(), "tally".to_owned()],
        limit: Some(1),
        batch: 5,
    };
    let report = plan(&test.repo, &options, TODAY).unwrap();
    assert_eq!(report.written, ["quill"]);
    assert_eq!(
        changed(&before, &test.files()),
        [".cache/catalog/batch/quill.request.json"]
    );
}

#[test]
fn the_batch_size_groups_the_requests() {
    let test = TestRepo::new();
    let options = PlanOptions {
        batch: 2,
        ..PlanOptions::default()
    };
    let report = plan(&test.repo, &options, TODAY).unwrap();
    assert_eq!(report.batches, vec![vec!["harbor", "quill"], vec!["tally"]]);
}

#[test]
fn a_service_nobody_named_stops_the_plan() {
    let test = TestRepo::new();
    let options = PlanOptions {
        only: vec!["../../etc".to_owned()],
        ..PlanOptions::default()
    };
    let err = plan(&test.repo, &options, TODAY).unwrap_err();
    assert!(err.to_string().contains("No service"), "{err}");
}

#[test]
fn a_new_domain_changes_the_file_and_makes_no_request() {
    let test = TestRepo::new();
    list(
        &test,
        &[candidate("lumen.test", Some("lumen"), &["lumen-mail.test"])],
    );
    assert_eq!(state_of(&test, "lumen").1, ["new domain"]);
    plan_all(&test);
    assert!(!test.repo.request_file("lumen").exists());

    let server = PageServer::start();
    let report = apply(&test.repo, &server.pages(), TODAY).unwrap();
    assert_eq!(report.domains_added, ["lumen"]);
    let service = test.repo.catalog().unwrap();
    let lumen = service.get("lumen").unwrap();
    assert_eq!(lumen.domains, ["lumen.test", "lumen-mail.test"]);
    assert_eq!(lumen.addresses, ["noreply@lumen-mail.test"]);
    assert_eq!(lumen.sections.len(), 1);
    let text = fs::read_to_string(test.repo.service_file("lumen")).unwrap();
    assert!(text.starts_with("# Work. Matched"), "{text}");
    assert_eq!(state_of(&test, "lumen").0, ServiceState::Current);
}

#[test]
fn a_subdomain_of_a_listed_domain_is_not_new() {
    let test = TestRepo::new();
    list(
        &test,
        &[candidate("lumen.test", Some("lumen"), &["mail.lumen.test"])],
    );
    assert_eq!(state_of(&test, "lumen").0, ServiceState::Current);
}

#[test]
fn a_new_service_request_holds_only_what_the_model_may_see() {
    let test = TestRepo::new();
    list(
        &test,
        &[candidate("bright-loom.test", None, &["bright-loom.test"])],
    );
    assert_eq!(state_of(&test, "bright-loom").1, ["no file"]);
    plan_all(&test);
    let text = fs::read_to_string(test.repo.request_file("bright-loom")).unwrap();
    let request: Request = serde_json::from_str(&text).unwrap();
    assert_eq!(request.name, "Bright Loom");
    assert_eq!(request.domains, ["bright-loom.test"]);
    assert!(request.categories.contains(&"finance".to_owned()));
    assert!(!request.categories.contains(&"unsorted".to_owned()));
    assert!(!text.contains("4242"), "a count reached the model");
    assert!(!text.contains("noreply@"), "an address reached the model");
}

#[test]
fn the_mail_kinds_settle_a_new_services_category_and_the_model_picks_only_otherwise() {
    // GM-14: one clear kind gives the category, so the model gets no list.
    let test = TestRepo::new();
    let mut shop = candidate("bright-loom.test", None, &["bright-loom.test"]);
    shop.kinds = vec!["receipt".to_owned(), "wrote".to_owned()];
    let mut mixed = candidate("ferncrest.test", None, &["ferncrest.test"]);
    mixed.name = "Ferncrest".to_owned();
    mixed.kinds = vec!["receipt".to_owned(), "statement".to_owned()];
    list(&test, &[shop, mixed]);
    plan_all(&test);
    let read = |id: &str| -> Request {
        serde_json::from_str(&fs::read_to_string(test.repo.request_file(id)).unwrap()).unwrap()
    };
    let shop = read("bright-loom");
    assert_eq!(shop.category.as_deref(), Some("shopping"));
    assert!(shop.categories.is_empty());
    // Two kinds that point apart leave it Unsorted, so the model picks.
    let mixed = read("ferncrest");
    assert_eq!(mixed.category, None);
    assert!(mixed.categories.contains(&"finance".to_owned()));
    let text = fs::read_to_string(test.repo.request_file("bright-loom")).unwrap();
    assert!(!text.contains("receipt"), "a kind reached the model");
}

#[test]
fn an_unticked_candidate_is_not_looked_at() {
    let test = TestRepo::new();
    let mut unticked = candidate("bright-loom.test", None, &["bright-loom.test"]);
    unticked.ticked = false;
    list(&test, &[unticked]);
    plan_all(&test);
    assert!(!test.repo.request_file("bright-loom").exists());
}

#[test]
fn a_refresh_carries_the_sections_and_the_reasons() {
    let test = TestRepo::new();
    flag(&test.repo, "lumen", "steps look wrong").unwrap();
    assert_eq!(state_of(&test, "lumen").0, ServiceState::Outdated);
    plan_all(&test);
    let text = fs::read_to_string(test.repo.request_file("lumen")).unwrap();
    let request: Request = serde_json::from_str(&text).unwrap();
    assert_eq!(request.current_sections.len(), 1);
    assert_eq!(request.outdated_reasons, ["flagged: steps look wrong"]);
    assert!(request.categories.is_empty());
}

#[test]
fn a_flag_with_an_address_is_refused() {
    let test = TestRepo::new();
    assert!(flag(&test.repo, "lumen", "mara wrote to a@b.test").is_err());
}

#[test]
fn age_and_rules_put_a_guide_back_in_the_queue() {
    let test = TestRepo::new();
    let path = test.repo.state_file();
    let text = fs::read_to_string(&path).unwrap();
    let now = format!("rules = {}", freeorbit_catalog::state::RULES);
    assert!(text.contains(&now), "{text}");
    let lower = text.replace(&now, "rules = 0");
    fs::write(&path, lower).unwrap();
    assert_eq!(state_of(&test, "lumen").1, ["the guide rules changed"]);
    let later = status(&test.repo, "2027-10-02").unwrap().services;
    let lumen = later.iter().find(|row| row.id == "lumen").unwrap();
    assert_eq!(
        lumen.reasons,
        ["checked more than 12 months ago", "the guide rules changed"]
    );
}

#[test]
fn a_changed_page_stays_in_the_queue_until_a_new_guide() {
    let test = TestRepo::new();
    let server = PageServer::start();
    server.page("/help.lumen.test/email", "<p>First</p>");
    check(&test.repo, &server.pages(), TODAY).unwrap();
    assert_eq!(state_of(&test, "lumen").0, ServiceState::Current);
    server.page("/help.lumen.test/email", "<p>Second</p>");
    let report = check(&test.repo, &server.pages(), TODAY).unwrap();
    assert_eq!(report.changed, ["lumen"]);
    check(&test.repo, &server.pages(), TODAY).unwrap();
    assert_eq!(state_of(&test, "lumen").1, ["a source page changed"]);
}
