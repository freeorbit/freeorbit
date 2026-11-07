//! Chunk 35b: categories first, the queue by importance, and only the tasks a
//! category gets (decided 2026-11-07).

mod support;

use std::cell::RefCell;
use std::fs;

use freeorbit_catalog::apply::apply;
use freeorbit_catalog::categorise::categorise;
use freeorbit_catalog::error::CatalogError;
use freeorbit_catalog::model_step::ModelStep;
use freeorbit_catalog::plan::{plan, PlanOptions};
use freeorbit_catalog::request::Request;
use freeorbit_catalog::scan::{write_candidates, Candidate};
use support::{PageServer, TestRepo, TODAY};

fn candidate(organization: &str, messages: u64, kinds: &[&str]) -> Candidate {
    let name = organization.split('.').next().unwrap_or(organization);
    Candidate {
        organization: organization.to_owned(),
        name: name.to_owned(),
        service: None,
        messages,
        domains: vec![organization.to_owned()],
        addresses: Vec::new(),
        kinds: kinds.iter().map(|kind| (*kind).to_owned()).collect(),
        ticked: true,
    }
}

fn list(test: &TestRepo, candidates: &[Candidate]) {
    write_candidates(
        &test.root.join(".cache/catalog/candidates.toml"),
        candidates,
    )
    .unwrap();
}

fn request(test: &TestRepo, id: &str) -> Request {
    serde_json::from_str(&fs::read_to_string(test.repo.request_file(id)).unwrap()).unwrap()
}

/// A model that answers with a fixed reply and keeps every prompt.
struct Fixed {
    reply: String,
    prompts: RefCell<Vec<String>>,
}

impl ModelStep for Fixed {
    fn ask(&self, prompt: &str) -> Result<String, CatalogError> {
        self.prompts.borrow_mut().push(prompt.to_owned());
        Ok(self.reply.clone())
    }
}

#[test]
fn list_headers_alone_go_to_categorise_and_a_newsletter_is_a_draft_to_accept() {
    let test = TestRepo::empty();
    list(
        &test,
        &[candidate("harbor-weekly.test", 9, &["newsletter"])],
    );
    // List headers alone do not settle it: the categorise step is asked.
    let sorter = Fixed {
        reply: r#"{"harbor-weekly":"newsletters"}"#.to_owned(),
        prompts: RefCell::new(Vec::new()),
    };
    categorise(&test.repo, &sorter, TODAY).unwrap();
    assert!(sorter.prompts.borrow()[0].contains("harbor-weekly"));
    let planned = plan(&test.repo, &PlanOptions::default(), TODAY).unwrap();
    assert!(planned.batches.is_empty(), "no model for a newsletter");
    let report = apply(&test.repo, &PageServer::start().pages(), TODAY).unwrap();
    assert_eq!(report.filed, ["harbor-weekly"]);
    assert!(
        !test.repo.service_file("harbor-weekly").exists(),
        "a draft, not shipped"
    );
    let text = fs::read_to_string(test.repo.draft_file("harbor-weekly")).unwrap();
    assert!(text.contains("category = \"newsletters\""), "{text}");
    assert!(!text.contains("[[section]]"));
    let again = apply(&test.repo, &PageServer::start().pages(), TODAY).unwrap();
    assert!(again.filed.is_empty(), "a draft is filed once");
    freeorbit_catalog::accept::accept(&test.repo, &["harbor-weekly".to_owned()], TODAY).unwrap();
    assert!(test.repo.service_file("harbor-weekly").exists());
    assert!(plan(&test.repo, &PlanOptions::default(), TODAY)
        .unwrap()
        .batches
        .is_empty());
}

#[test]
fn the_queue_runs_by_category_weight_then_mail() {
    let test = TestRepo::empty();
    list(
        &test,
        &[
            candidate("shop-a.test", 50, &["receipt"]),
            candidate("bank-a.test", 2, &["statement"]),
            candidate("bank-b.test", 40, &["statement"]),
            candidate("shop-b.test", 90, &["receipt"]),
        ],
    );
    let planned = plan(&test.repo, &PlanOptions::default(), TODAY).unwrap();
    // One batch may hold two categories: each request names its own tasks.
    assert_eq!(
        planned.batches,
        [vec!["bank-b", "bank-a", "shop-b", "shop-a"]]
    );
    assert_eq!(
        request(&test, "bank-b").tasks,
        ["change-email", "other-emails"]
    );
    assert_eq!(request(&test, "shop-b").tasks, ["change-email"]);
    let text = fs::read_to_string(test.repo.request_file("bank-b")).unwrap();
    assert!(!text.contains("40"), "a count reached the model");
}

#[test]
fn categorise_places_what_the_kinds_left_and_is_asked_once() {
    let test = TestRepo::empty();
    list(
        &test,
        &[
            candidate("quiet-bank.test", 3, &[]),
            candidate("mystery.test", 1, &[]),
            candidate("loud-shop.test", 5, &["receipt"]),
        ],
    );
    let sorter = Fixed {
        reply: r#"{"quiet-bank":"finance","mystery":"not a category"}"#.to_owned(),
        prompts: RefCell::new(Vec::new()),
    };
    let report = categorise(&test.repo, &sorter, TODAY).unwrap();
    assert_eq!(report.placed.get("finance"), Some(&1));
    assert_eq!(report.unsorted, 1);
    let prompt = &sorter.prompts.borrow()[0];
    assert!(
        prompt.contains("quiet-bank") && !prompt.contains("loud-shop"),
        "only what the kinds left"
    );
    assert!(!prompt.contains("messages"), "no count reaches it");
    plan(&test.repo, &PlanOptions::default(), TODAY).unwrap();
    let bank = request(&test, "quiet-bank");
    assert_eq!(bank.category.as_deref(), Some("finance"));
    assert!(bank.categories.is_empty());
    assert_eq!(bank.tasks, ["change-email", "other-emails"]);
    categorise(&test.repo, &sorter, TODAY).unwrap();
    assert_eq!(sorter.prompts.borrow().len(), 1, "a service is asked once");
}
