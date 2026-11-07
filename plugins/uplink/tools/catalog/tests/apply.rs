//! `apply` and `accept`, from the plan's "Tests that matter".

mod support;

use std::fs;

use freeorbit_catalog::accept::accept;
use freeorbit_catalog::apply::apply;
use freeorbit_catalog::flag::flag;
use freeorbit_catalog::plan::{plan, PlanOptions};
use freeorbit_catalog::state::{CatalogState, EntryState};
use freeorbit_catalog::status::{status, ServiceState};
use freeorbit_uplink::parse_service_files;
use serde_json::{json, Value};
use support::{changed, good_response, serve_guide_pages, PageServer, Route, TestRepo, TODAY};

const LATER: &str = "2026-11-20";

fn planned() -> TestRepo {
    let test = TestRepo::new();
    plan(&test.repo, &PlanOptions::default(), TODAY).unwrap();
    test
}

fn accept_ids(test: &TestRepo, ids: &[&str], today: &str) {
    let ids: Vec<String> = ids.iter().map(|id| (*id).to_owned()).collect();
    let report = accept(&test.repo, &ids, today).unwrap();
    assert!(report.failed.is_empty(), "{:?}", report.failed);
}

fn sections_of(test: &TestRepo, id: &str) -> String {
    let catalog = test.repo.catalog().unwrap();
    serde_json::to_string(&catalog.get(id).unwrap().sections).unwrap()
}

#[test]
fn a_draft_does_not_reach_data_services_before_accept() {
    let test = planned();
    let server = PageServer::start();
    serve_guide_pages(&server, "harbor");
    test.respond("harbor", &good_response("harbor"));
    let before = fs::read(test.repo.service_file("harbor")).unwrap();

    let report = apply(&test.repo, &server.pages(), TODAY).unwrap();
    assert_eq!(report.drafts[0].id, "harbor");
    assert_eq!(fs::read(test.repo.service_file("harbor")).unwrap(), before);
    assert!(test.repo.draft_file("harbor").is_file());
    assert!(!test.repo.response_file("harbor").exists());
    let row = status(&test.repo, TODAY).unwrap().services;
    let row = row.iter().find(|row| row.id == "harbor").unwrap();
    assert_eq!(row.state, ServiceState::Draft);

    let again = plan(&test.repo, &PlanOptions::default(), TODAY).unwrap();
    assert_eq!(again.batches, [["quill", "tally"]]);
    assert!(!test.repo.request_file("harbor").exists());

    accept_ids(&test, &["harbor"], LATER);
    let text = fs::read_to_string(test.repo.service_file("harbor")).unwrap();
    let catalog = parse_service_files(&[("harbor.toml", &text)]);
    let harbor = catalog.get("harbor").unwrap();
    assert_eq!(harbor.sections.len(), 1);
    assert_eq!(harbor.checked.as_deref(), Some(LATER));
    assert_eq!(harbor.sources[0].address, "https://help.harbor.test/email");
    assert!(!test.repo.draft_file("harbor").exists());

    let state = CatalogState::load(&test.repo, &test.repo.catalog().unwrap()).unwrap();
    let entry = &state.service["harbor"];
    assert_eq!(entry.state, EntryState::Reviewed);
    assert_eq!(entry.source[0].hash.len(), 16);
}

#[test]
fn a_new_service_gets_its_file_only_at_accept() {
    let test = TestRepo::new();
    let path = test.root.join(".cache/catalog/candidates.toml");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        "[[candidate]]\norganization = \"bright.test\"\nname = \"Bright\"\nmessages = 9\n\
         domains = [\"bright.test\"]\naddresses = []\nticked = true\n",
    )
    .unwrap();
    plan(&test.repo, &PlanOptions::default(), TODAY).unwrap();
    let server = PageServer::start();
    serve_guide_pages(&server, "bright");
    let mut response = good_response("bright");
    response["category"] = json!("shopping");
    test.respond("bright", &response);
    apply(&test.repo, &server.pages(), TODAY).unwrap();
    assert!(!test.repo.service_file("bright").exists());
    accept_ids(&test, &["bright"], TODAY);
    let catalog = test.repo.catalog().unwrap();
    let bright = catalog.get("bright").unwrap();
    assert_eq!(bright.name, "Bright");
    assert_eq!(bright.category.id(), "shopping");
    let rows = status(&test.repo, TODAY).unwrap().services;
    let row = rows.iter().find(|row| row.id == "bright").unwrap();
    assert_eq!(row.state, ServiceState::Current);
}

#[test]
fn unchanged_leaves_the_sections_and_their_fingerprint_alone() {
    let test = TestRepo::new();
    flag(&test.repo, "lumen", "look again").unwrap();
    plan(&test.repo, &PlanOptions::default(), TODAY).unwrap();
    let sections = sections_of(&test, "lumen");
    let server = PageServer::start();
    server.page("/help.lumen.test/new", "<p>New page</p>");
    test.respond(
        "lumen",
        &json!({
            "id": "lumen",
            "unchanged": true,
            "sources": [{ "label": "New help", "address": "https://help.lumen.test/new" }],
            "sign_in_email": "covered",
            "suggested": "none",
            "other_tasks": [
                { "task": "other-emails", "coverage": "not-in-sources" },
                { "task": "unsubscribe", "coverage": "not-in-sources" },
                { "task": "delete-account", "coverage": "not-in-sources" }
            ]
        }),
    );
    let report = apply(&test.repo, &server.pages(), TODAY).unwrap();
    assert!(report.drafts[0].unchanged, "{report:?}");
    accept_ids(&test, &["lumen"], TODAY);

    assert_eq!(sections_of(&test, "lumen"), sections);
    let catalog = test.repo.catalog().unwrap();
    let lumen = catalog.get("lumen").unwrap();
    assert_eq!(lumen.checked.as_deref(), Some(TODAY));
    assert_eq!(lumen.sources[0].label, "New help");
    let state = CatalogState::load(&test.repo, &catalog).unwrap();
    assert_eq!(state.service["lumen"].flag, "");
    assert_ne!(state.service["lumen"].source[0].hash, "");
    let text = fs::read_to_string(test.repo.service_file("lumen")).unwrap();
    assert!(text.starts_with("# Work. Matched"), "{text}");
}

#[test]
fn a_bad_response_changes_no_file_and_stays_in_the_queue() {
    let with = |change: fn(&mut Value)| {
        let mut response = good_response("harbor");
        change(&mut response);
        response
    };
    let cases: Vec<(Value, &str)> = vec![
        (
            with(|r| r["sources"][0]["address"] = json!("http://help.harbor.test/email")),
            "not a public https",
        ),
        (
            with(|r| r["sections"][0]["links"][0]["address"] = json!("https://127.0.0.1/a")),
            "not a public https",
        ),
        (
            with(|r| {
                r["sections"][0]["links"][0]["address"] = json!("https://harbor.test@evil.test/")
            }),
            "not a public https",
        ),
        (
            with(|r| r["sources"][0]["address"] = json!("https://help.harbor.test/gone")),
            "does not answer",
        ),
        (
            with(|r| r["category"] = json!("finance")),
            "keeps its category",
        ),
        (
            with(|r| r["category"] = json!("sports")),
            "not a known category",
        ),
        (with(|r| r["extra"] = json!(1)), "unknown field"),
        (with(|r| r["id"] = json!("quill")), "the file is for"),
        (
            with(|r| r["sections"][0]["text"] = json!("Both.")),
            "not both",
        ),
        (
            with(|r| r["sections"][0]["heading"] = json!(" ")),
            "a heading",
        ),
        (
            with(|r| r["sources"][0]["label"] = json!("")),
            "needs a label",
        ),
        (with(|r| r["sources"] = json!([])), "1 to 10 sources"),
        (with(|r| r["sections"] = json!([])), "1 to 12 sections"),
        (
            with(|r| r["sources"][0]["address"] = json!("https://other.test/a")),
            "No source is on a domain",
        ),
        (
            with(|r| r["sections"][0] = json!({ "heading": "Billing", "text": "Pay." })),
            "sign-in email",
        ),
        (
            with(|r| r["sign_in_email"] = json!("not-in-sources")),
            "Say in notes",
        ),
        (with(|r| r["unchanged"] = json!(true)), "no sections"),
        (
            with(|r| r["suggested"] = json!("delete-account")),
            "unknown variant",
        ),
        (
            with(|r| {
                r["other_tasks"].as_array_mut().unwrap().remove(0);
            }),
            "needs `other-emails` once",
        ),
        (
            with(|r| {
                r["other_tasks"][0]["sections"][0] =
                    json!({ "heading": "Alerts", "steps": ["Open Alerts."] })
            }),
            "one line, not steps",
        ),
        (
            with(|r| r["other_tasks"][1]["task"] = json!("other-emails")),
            "needs `other-emails` once",
        ),
        (
            with(|r| r["other_tasks"][2]["task"] = json!("change-email")),
            "not one of the other tasks",
        ),
        (
            with(|r| r["other_tasks"][0]["coverage"] = json!("not-in-sources")),
            "not in the sources, so it has no sections",
        ),
        (
            with(|r| {
                r["other_tasks"][0]["sources"] =
                    json!([{ "label": "Elsewhere", "address": "https://other.test/a" }])
            }),
            "No `other-emails` source is on a domain",
        ),
        (
            with(|r| r["other_tasks"][0]["coverage"] = json!(null)),
            "needs a coverage",
        ),
        (
            with(|r| r["help"] = json!("https://other.test/")),
            "not on a domain of the service",
        ),
    ];
    for (response, reason) in cases {
        let test = planned();
        let server = PageServer::start();
        serve_guide_pages(&server, "harbor");
        test.respond("harbor", &response);
        let before = test.files();
        let report = apply(&test.repo, &server.pages(), TODAY).unwrap();
        assert_eq!(
            changed(&before, &test.files()),
            Vec::<String>::new(),
            "{reason}"
        );
        assert!(
            report.failed[0].reason.contains(reason),
            "{reason}: {}",
            report.failed[0].reason
        );
    }
}

#[test]
fn a_run_touches_only_the_files_of_its_batch() {
    let test = planned();
    let server = PageServer::start();
    for id in ["harbor", "quill"] {
        serve_guide_pages(&server, id);
        test.respond(id, &good_response(id));
    }
    let before = test.files();
    apply(&test.repo, &server.pages(), TODAY).unwrap();
    let touched = changed(&before, &test.files());
    let batch = ".cache/catalog/batch";
    let drafts = ".cache/catalog/drafts";
    assert_eq!(
        touched,
        [
            format!("{batch}/harbor.request.json"),
            format!("{batch}/harbor.response.json"),
            format!("{batch}/quill.request.json"),
            format!("{batch}/quill.response.json"),
            format!("{drafts}/harbor.sources.json"),
            format!("{drafts}/harbor.toml"),
            format!("{drafts}/quill.sources.json"),
            format!("{drafts}/quill.toml"),
            "plugins/uplink/data/catalog-state.toml".to_owned(),
        ]
    );
    let old = String::from_utf8_lossy(&before["plugins/uplink/data/catalog-state.toml"]);
    let new = fs::read_to_string(test.repo.state_file()).unwrap();
    let old: toml::Table = toml::from_str(&old).unwrap();
    let new: toml::Table = toml::from_str(&new).unwrap();
    for id in ["lumen", "tally"] {
        assert_eq!(old["service"][id], new["service"][id]);
    }
}

#[test]
fn a_page_that_blocks_the_tool_passes_with_an_empty_hash() {
    let test = planned();
    let server = PageServer::start();
    serve_guide_pages(&server, "harbor");
    server.route("/help.harbor.test/email", Route::Page(403, String::new()));
    test.respond("harbor", &good_response("harbor"));
    let report = apply(&test.repo, &server.pages(), TODAY).unwrap();
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    accept_ids(&test, &["harbor"], TODAY);
    let state = CatalogState::load(&test.repo, &test.repo.catalog().unwrap()).unwrap();
    assert_eq!(state.service["harbor"].source[0].hash, "");
}

#[test]
fn accept_refuses_a_service_with_no_draft() {
    let test = TestRepo::new();
    let before = test.files();
    let ids = ["harbor".to_owned(), "../lumen".to_owned()];
    let report = accept(&test.repo, &ids, TODAY).unwrap();
    assert_eq!(report.failed.len(), 2);
    assert_eq!(changed(&before, &test.files()), Vec::<String>::new());
}

#[test]
fn accept_refuses_a_draft_edited_into_a_file_the_loader_rejects() {
    let test = planned();
    let server = PageServer::start();
    serve_guide_pages(&server, "harbor");
    test.respond("harbor", &good_response("harbor"));
    apply(&test.repo, &server.pages(), TODAY).unwrap();
    fs::write(
        test.repo.draft_file("harbor"),
        "id = \"harbor\"\nname = \"H\"\ncategory = \"nope\"\ndomains = [\"harbor.test\"]\n",
    )
    .unwrap();
    let before = fs::read(test.repo.service_file("harbor")).unwrap();
    let report = accept(&test.repo, &["harbor".to_owned()], TODAY).unwrap();
    assert_eq!(report.failed.len(), 1);
    assert_eq!(fs::read(test.repo.service_file("harbor")).unwrap(), before);
}

#[test]
fn a_draft_holds_every_task_the_suggestion_and_the_help_page() {
    let test = planned();
    let server = PageServer::start();
    serve_guide_pages(&server, "harbor");
    test.respond("harbor", &good_response("harbor"));
    let report = apply(&test.repo, &server.pages(), TODAY).unwrap();
    assert!(report.failed.is_empty(), "{report:?}");
    accept_ids(&test, &["harbor"], TODAY);
    let catalog = test.repo.catalog().unwrap();
    let harbor = catalog.get("harbor").unwrap();
    assert_eq!(
        harbor.suggested,
        Some(freeorbit_uplink::TaskId::ChangeEmail)
    );
    assert_eq!(harbor.help.as_deref(), Some("https://help.harbor.test/"));
    let ids: Vec<&str> = harbor.tasks.iter().map(|(task, _)| task.id()).collect();
    assert_eq!(ids, ["other-emails", "unsubscribe", "delete-account"]);
    match &harbor.tasks[0].1 {
        freeorbit_uplink::TaskGuide::Covered {
            checked, sources, ..
        } => {
            assert_eq!(checked.as_deref(), Some(TODAY));
            assert!(sources[0].address.ends_with("/alerts"));
        }
        other => panic!("other-emails should be covered: {other:?}"),
    }
    assert_eq!(harbor.tasks[1].1, freeorbit_uplink::TaskGuide::NotCovered);
}
