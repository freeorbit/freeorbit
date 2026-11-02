//! The command door: the same result with and without `--json`, and nothing
//! waits for input. Each case runs the built program on twin checkouts.

mod support;

use std::path::Path;
use std::process::{Command, Output, Stdio};

use dealphabet_catalog::apply::apply;
use dealphabet_catalog::plan::{plan, PlanOptions};
use serde_json::Value;
use support::{good_response, serve_guide_pages, PageServer, TestRepo, LUMEN, TODAY};

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_dealphabet-catalog"))
        .args(args)
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Run a command on both twins and hold them to the same exit, facts, and files.
fn same_with_and_without_json(
    prepare: &dyn Fn() -> TestRepo,
    args: &[&str],
    facts: &[&str],
    code: i32,
) {
    let plain = prepare();
    let json = prepare();
    let plain_out = run(&plain.root, args);
    let mut with_flag = args.to_vec();
    with_flag.push("--json");
    let json_out = run(&json.root, &with_flag);

    assert_eq!(plain_out.status.code(), Some(code), "{args:?}");
    assert_eq!(json_out.status.code(), Some(code), "{args:?}");
    let parsed: Value = serde_json::from_slice(&json_out.stdout).unwrap();
    let plain_text = text(&plain_out.stdout) + &text(&plain_out.stderr);
    for fact in facts {
        assert!(plain_text.contains(fact), "{args:?} {fact}: {plain_text}");
        assert!(
            parsed.to_string().contains(fact),
            "{args:?} {fact}: {parsed}"
        );
    }
    assert_eq!(plain.files(), json.files(), "{args:?} left different files");
}

#[test]
fn state_creates_the_file_the_same_way() {
    let prepare = || {
        let test = TestRepo::empty();
        test.service("lumen", LUMEN);
        test
    };
    same_with_and_without_json(&prepare, &["state"], &["1"], 0);
}

#[test]
fn status_agrees() {
    same_with_and_without_json(
        &TestRepo::new,
        &["status"],
        &["harbor", "missing", "no guide", "lumen", "current"],
        0,
    );
}

#[test]
fn flag_agrees() {
    same_with_and_without_json(
        &TestRepo::new,
        &["flag", "lumen", "steps", "look", "wrong"],
        &["lumen", "steps look wrong"],
        0,
    );
}

#[test]
fn plan_agrees() {
    same_with_and_without_json(
        &TestRepo::new,
        &[
            "plan", "--only", "harbor", "quill", "--limit", "2", "--batch", "1",
        ],
        &["harbor", "quill"],
        0,
    );
}

#[test]
fn apply_agrees_on_a_good_and_a_bad_queue() {
    same_with_and_without_json(&TestRepo::new, &["apply"], &[], 0);
    let bad = || {
        let test = TestRepo::new();
        plan(&test.repo, &PlanOptions::default(), TODAY).unwrap();
        std::fs::write(test.repo.response_file("harbor"), "{\"id\": 1}").unwrap();
        test
    };
    same_with_and_without_json(&bad, &["apply"], &["harbor", "response shape"], 1);
}

#[test]
fn accept_agrees() {
    let server = PageServer::start();
    serve_guide_pages(&server, "harbor");
    let drafted = || {
        let test = TestRepo::new();
        plan(&test.repo, &PlanOptions::default(), TODAY).unwrap();
        test.respond("harbor", &good_response("harbor"));
        apply(&test.repo, &server.pages(), TODAY).unwrap();
        test
    };
    same_with_and_without_json(&drafted, &["accept", "harbor"], &["harbor"], 0);
}

#[test]
fn check_agrees() {
    let server = PageServer::start();
    server.page("/help", "<p>Help</p>");
    let source = server.address("/help");
    let local = || {
        let test = TestRepo::empty();
        let file = LUMEN.replace("https://help.lumen.test/email", &source);
        test.service("lumen", &file);
        test
    };
    same_with_and_without_json(&local, &["check"], &["changed", "aged"], 0);
}

#[test]
fn a_failure_exits_non_zero_with_the_reason_both_ways() {
    for args in [
        &["flag", "nobody", "why"][..],
        &["plan", "--batch", "none"][..],
        &["accept"][..],
        &["accept", "harbor"][..],
        &["nonsense"][..],
    ] {
        let reason = |output: &Output| text(&output.stderr);
        let test = TestRepo::new();
        let plain = run(&test.root, args);
        assert_eq!(plain.status.code(), Some(1), "{args:?}");
        assert!(!reason(&plain).is_empty(), "{args:?}");
        let mut with_flag = args.to_vec();
        with_flag.push("--json");
        let json = run(&test.root, &with_flag);
        assert_eq!(json.status.code(), Some(1), "{args:?}");
        assert_eq!(reason(&plain), reason(&json), "{args:?}");
    }
}

#[test]
fn outside_a_checkout_the_tool_says_so() {
    let folder = tempfile::TempDir::new().unwrap();
    let output = run(folder.path(), &["status"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("Dealphabet repo"));
}

#[test]
fn no_command_prints_the_help_and_exits() {
    let test = TestRepo::new();
    let output = run(&test.root, &[]);
    assert_eq!(output.status.code(), Some(0));
    for command in [
        "state", "status", "check", "flag", "plan", "apply", "accept",
    ] {
        assert!(text(&output.stdout).contains(command), "{command}");
    }
}
