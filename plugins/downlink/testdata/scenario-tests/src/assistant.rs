//! Downlink's assistant (DR-18 to DR-20) with the stub model, from
//! `downlink-ai-on-local` (Quillon Bank answered in part) and
//! `downlink-ai-on-local-edited` (Bright Kettle's unsent letter for a copy
//! and a correction). Each check is a "A passing run shows" line.

use std::path::Path;

use freeorbit_core::ai::mask::Change;
use freeorbit_core::Core;
use freeorbit_downlink::{
    self as downlink, RequestView, REPLY_ACTION, REWORD_ACTION, RIGHTS_ACTION,
};

use freeorbit_testdata_base::stub_model::{stub, wait_for};
use freeorbit_testdata_downlink::optional_ai::states::{
    ai_on_drafted, ai_on_local, ai_on_local_edited,
};
use freeorbit_testdata_downlink::shared::{day as fixed, TODAY};

type Build = fn(&Core) -> Result<(), freeorbit_core::CoreError>;

const DOWNLINK: &str = downlink::ID;
const REPLY_CANARY: &str = "DLCANARY-D32-14";
const REWORD_CANARY: &str = "DLCANARY-D32-206";
const BRIGHT: &str = "Bright Kettle";
const QUESTION_CANARY: &str = "DLCANARY-D38H3-1";
const READING: &str = "answered: copy, purposes, retention. Missing: recipients, source, rights. This is a reading, not a ruling.";

/// An AI-on state with the stub as the model. Returns the core and what the stub was sent.
fn ready(
    build: Build,
    reply: &'static str,
) -> (
    tempfile::TempDir,
    Core,
    std::sync::Arc<std::sync::Mutex<Vec<String>>>,
) {
    let dir = tempfile::tempdir().unwrap();
    let core = freeorbit_testdata_downlink::testkit::open(dir.path()).unwrap();
    build(&core).unwrap();
    let (address, seen) = stub(reply);
    core.set_ollama_address(&address).unwrap();
    core.set_default_model("stub:1b").unwrap();
    (dir, core, seen)
}

fn requests(core: &Core) -> Vec<downlink::RequestRow> {
    downlink::requests(&core.context(DOWNLINK).unwrap(), fixed(TODAY)).unwrap()
}

/// The request to a company, as the page shows it today.
fn view_of(core: &Core, company: &str) -> RequestView {
    let row = requests(core)
        .into_iter()
        .find(|row| row.company.name == company)
        .unwrap();
    let ctx = core.context(DOWNLINK).unwrap();
    downlink::request(&ctx, row.request.unwrap(), fixed(TODAY)).unwrap()
}

fn subject(view: &RequestView) -> String {
    format!("{}/{TODAY}", view.id)
}

/// Every file under the data folder holds no `canary`, the database and its journal included.
fn nowhere_on_disk(dir: &Path, canary: &str) {
    for entry in walk(dir) {
        let bytes = std::fs::read(&entry).unwrap_or_default();
        let found = bytes
            .windows(canary.len())
            .any(|window| window == canary.as_bytes());
        assert!(!found, "{canary} is in {}", entry.display());
    }
}

fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(walk(&path));
        } else {
            files.push(path);
        }
    }
    files
}

fn replied(core: &Core) -> String {
    wait_for(|| {
        let chat = core.chat_state(DOWNLINK).unwrap();
        !chat.replying && chat.lines.len() >= 2
    });
    core.chat_state(DOWNLINK)
        .unwrap()
        .lines
        .last()
        .unwrap()
        .text
        .clone()
}

#[test]
fn a_pasted_reply_gets_a_reading_and_changes_no_tick_no_status_and_nothing_on_disk() {
    // DR-18.2, DR-18.4, DR-18.9, R-DR-08, R-DR-82, and R-DR-05: the
    // pasted reply is invented, marked by its canary.
    let (dir, core, seen) = ready(ai_on_local, READING);
    let before = view_of(&core, "Quillon Bank");
    assert_eq!(before.status, downlink::Status::AnsweredInPart);
    // About 3,000 characters of reply, with the canary.
    let mut pasted = format!("SYNTHETIC reply from Quillon Bank. {REPLY_CANARY}. ");
    while pasted.len() < 3_000 {
        pasted
            .push_str("Attached is a copy of your data, why we use it, and how long we keep it. ");
    }
    core.ask_about(DOWNLINK, REPLY_ACTION, &subject(&before), Some(&pasted))
        .unwrap();
    assert_eq!(replied(&core), READING);

    let topic = core.chat_state(DOWNLINK).unwrap().topic.unwrap();
    assert!(topic.note.contains("not a ruling") && topic.note.contains("not kept"));
    let sent = &seen.lock().unwrap()[0];
    for item in &before.answer_items {
        assert!(
            sent.contains(item.as_str()),
            "the model sees DR-10's {item}"
        );
    }
    assert!(
        sent.contains(REPLY_CANARY),
        "the pasted text goes in the question"
    );

    let after = view_of(&core, "Quillon Bank");
    assert_eq!(after.status, before.status);
    assert_eq!(after.last_answer, before.last_answer);
    assert_eq!(after.events, before.events);
    nowhere_on_disk(dir.path(), REPLY_CANARY);
}

/// The typed-text cases as a pasted reply, and the
/// `pasted-reply` class Described, not pasted (DR-18, R-DR-09, R-DR-58):
/// a blank or too-long text is refused before the model hears of
/// it, and any other goes as typed. The rule is core's `send_chat`, which
/// needs a plugin and a model, so the rows run here.
#[test]
fn each_typed_text_class_is_sent_or_refused_as_its_row_says() {
    // DR-18.3, R-DR-119
    const DESCRIBED: &str = "A copy, but no purposes. DLCANARY-D32-5";
    let latin1 = String::from_utf8_lossy(b"SYNTHETIC: Caf\xe9 K\xfchn").into_owned();
    let mut rows: Vec<(&str, String, bool)> = [
        "",
        " ",
        "\t",
        "\n",
        "\u{a0}",
        "\u{2028}",
        "\u{3000}",
        " \t\n\u{a0}\u{2028}\u{3000}",
    ]
    .into_iter()
    .map(|blank| ("Empty or blanks only", blank.to_owned(), false))
    .collect();
    rows.extend([
        (
            "Markup and hidden marks",
            "<b>Moss</b> & Pike <script>alert(1)</script>".to_owned(),
            true,
        ),
        (
            "Markup and hidden marks",
            "\u{202e}ekiP & ssoM \u{2066}x\u{2069} [x](javascript:alert(1))".to_owned(),
            true,
        ),
        (
            "Mixed scripts",
            "مرحبا 김민준 Bu\u{308}cher 🚀".to_owned(),
            true,
        ),
        ("Wrong encoding", latin1, true),
        ("Wrong encoding", "\u{fffd}".to_owned(), true),
        ("Long", "x".repeat(8_000), true),
        ("Long", "x".repeat(8_001), false),
        ("Long", "x".repeat(10_000), false),
        ("Long", "x".repeat(200_000), false),
        (
            "pasted-reply / Described, not pasted",
            DESCRIBED.to_owned(),
            true,
        ),
    ]);
    for (class, text, sent) in rows {
        let (dir, core, seen) = ready(ai_on_local, READING);
        let view = view_of(&core, "Quillon Bank");
        core.ask_about(DOWNLINK, REPLY_ACTION, &subject(&view), None)
            .unwrap();
        let short: String = text.chars().take(40).collect();
        assert_eq!(
            core.send_chat(DOWNLINK, &text).is_ok(),
            sent,
            "{class}: {short:?}"
        );
        if !sent {
            assert!(seen.lock().unwrap().is_empty(), "{class}: {short:?}");
            continue;
        }
        assert_eq!(replied(&core), READING);
        assert!(
            seen.lock().unwrap()[0].contains(text.trim()),
            "{class}: as typed"
        );
        if text == DESCRIBED {
            drop(core);
            nowhere_on_disk(dir.path(), "DLCANARY-D32-5");
        }
    }
}

#[test]
fn each_step_offers_its_own_rights_prompts_and_says_it_is_not_legal_advice() {
    // DR-19.2
    let answer = "Under the UK GDPR the first copy is free. This is not legal advice.";
    let (_dir, core, seen) = ready(ai_on_local, answer);
    let view = view_of(&core, "Bright Kettle");
    let mut prompts = Vec::new();
    for step in ["ask", "send", "wait", "follow"] {
        let subject = format!("{}/{step}/{TODAY}", view.id);
        core.ask_about(DOWNLINK, RIGHTS_ACTION, &subject, None)
            .unwrap();
        let topic = core.chat_state(DOWNLINK).unwrap().topic.unwrap();
        assert_eq!(topic.prompts.len(), 2, "{step}");
        assert!(topic
            .note
            .starts_with("Not legal advice. Based on the UK GDPR"));
        assert!(topic
            .context
            .contains("UK General Data Protection Regulation"));
        prompts.extend(topic.prompts);
    }
    prompts.dedup();
    assert_eq!(prompts.len(), 8, "no two steps share a prompt");
    // A suggested prompt for the waiting step.
    let subject = format!("{}/wait/{TODAY}", view.id);
    core.ask_about(
        DOWNLINK,
        RIGHTS_ACTION,
        &subject,
        Some("What happens if they ignore me?"),
    )
    .unwrap();
    assert_eq!(replied(&core), answer);
    let sent = &seen.lock().unwrap()[0];
    assert!(sent.contains("Step on screen: Wait") && sent.contains("Due on"));
    // A step the page does not have is no topic.
    let wrong = format!("{}/later/{TODAY}", view.id);
    assert!(core
        .ask_about(DOWNLINK, RIGHTS_ACTION, &wrong, None)
        .is_err());
}

/// What the stub answers to a reword, made from Bright Kettle's own letter as
/// the model sees it: its details as placeholders (D-DR-065).
fn reworded(change: impl Fn(&str) -> String) -> &'static str {
    let dir = tempfile::tempdir().unwrap();
    let probe = freeorbit_testdata_downlink::testkit::open(dir.path()).unwrap();
    ai_on_local_edited(&probe).unwrap();
    let view = view_of(&probe, "Bright Kettle");
    Box::leak(change(&as_sent(&view, &view.letter)).into_boxed_str())
}

/// `text` with the request's details as the placeholders the model sees.
fn as_sent(view: &RequestView, text: &str) -> String {
    let d = &view.details;
    [
        (&d.name, "[MY NAME]"),
        (&d.account, "[MY ACCOUNT]"),
        (&d.reference, "[REFERENCE 1]"),
    ]
    .into_iter()
    .filter(|(value, _)| !value.trim().is_empty())
    .fold(text.to_owned(), |text, (value, token)| {
        text.replace(value.trim(), token)
    })
}

/// Ask for the reword from the panel, and the check the page shows for it.
fn reword(core: &Core) -> (RequestView, String, downlink::LetterCheck) {
    let before = view_of(core, BRIGHT);
    core.ask_about(DOWNLINK, REWORD_ACTION, &subject(&before), None)
        .unwrap();
    let topic = core.chat_state(DOWNLINK).unwrap().topic.unwrap();
    assert!(topic.rewrites);
    assert!(topic
        .warning
        .unwrap()
        .contains("can drop a line the law needs"));
    core.rewrite_topic(DOWNLINK, &format!("make it friendlier {REWORD_CANARY}"))
        .unwrap();
    wait_for(|| !core.draft_state(DOWNLINK).unwrap().running);
    let draft = core.draft_state(DOWNLINK).unwrap();
    assert_eq!(draft.subject, subject(&before));
    let text = draft.text.unwrap();
    let ctx = core.context(DOWNLINK).unwrap();
    let check = downlink::letter_check(&ctx, before.id, &text, fixed(TODAY)).unwrap();
    (before, text, check)
}

#[test]
fn a_reword_that_drops_the_correction_request_says_so_and_changes_nothing_until_used() {
    // DR-20.2, DR-20.3, DR-20.4
    let answer = reworded(|letter| letter.replace("article 16", "the law"));
    let (dir, core, seen) = ready(ai_on_local_edited, answer);
    let (before, text, check) = reword(&core);
    assert_eq!(check.missing, ["Correct my data"]);
    assert_eq!(check.no_deadline, None);
    // DR-20.7, D-DR-039: the model sees the letter with placeholders, and
    // none of my name, account, or reference.
    let sent = seen.lock().unwrap()[0].clone();
    assert!(sent.contains(&as_sent(&before, &before.letter).replace('\n', "\\n")));
    let d = &before.details;
    for detail in [&d.name, &d.account, &d.reference] {
        assert!(
            detail.trim().is_empty() || !sent.contains(detail.trim()),
            "{detail}"
        );
    }
    assert!(!d.name.trim().is_empty(), "the request has details to mask");

    // Nothing changes until Use this.
    let still = view_of(&core, BRIGHT);
    assert_eq!(
        (still.letter.as_str(), still.edited),
        (before.letter.as_str(), true),
        "the hand edit stays"
    );
    assert_eq!(still.check, downlink::LetterCheck::default());
    nowhere_on_disk(dir.path(), REWORD_CANARY);

    // Used, the Send step warns while the letter misses the line.
    let ctx = core.context(DOWNLINK).unwrap();
    let used = downlink::set_letter(&ctx, before.id, Some(&text), fixed(TODAY)).unwrap();
    assert_eq!(used.check.missing, ["Correct my data"]);
    // "Use the template" is one call away and puts every line back.
    let back = downlink::set_letter(&ctx, before.id, None, fixed(TODAY)).unwrap();
    assert_eq!(back.letter, before.template);
    assert_eq!(back.check, downlink::LetterCheck::default());
}

#[test]
fn a_question_on_the_reword_topic_sends_the_letter_with_placeholders() {
    // SEC-093, DR-20.7: a chat question carries the letter as the topic's
    // data, masked as the reword's own request is.
    let (_dir, core, seen) = ready(ai_on_local_edited, READING);
    let before = view_of(&core, BRIGHT);
    core.ask_about(DOWNLINK, REWORD_ACTION, &subject(&before), None)
        .unwrap();
    core.send_chat(DOWNLINK, "Is this letter polite enough?")
        .unwrap();
    wait_for(|| !core.chat_state(DOWNLINK).unwrap().replying);
    let sent = seen.lock().unwrap()[0].clone();
    let d = &before.details;
    assert!(!d.name.trim().is_empty(), "the request has details to mask");
    for detail in [&d.name, &d.account, &d.reference] {
        assert!(
            detail.trim().is_empty() || !sent.contains(detail.trim()),
            "{detail}"
        );
    }
    assert!(sent.contains("[MY NAME]"));
}

#[test]
fn a_reword_that_drops_the_deadline_says_so_and_one_that_keeps_both_does_not() {
    // DR-20.4: the deadline goes.
    let answer = reworded(|letter| letter.replace("by 15 June 2026", "soon"));
    let (_dir, core, _) = ready(ai_on_local_edited, answer);
    let (_, _, check) = reword(&core);
    assert!(check.missing.is_empty());
    assert_eq!(check.no_deadline.as_deref(), Some("15 June 2026"));

    // Friendlier, with both requests and the deadline.
    let answer = reworded(|letter| {
        letter.replace(
            "Dear Bright Kettle privacy team,",
            "Hello Bright Kettle team, hope you are well,",
        )
    });
    let (_dir, core, _) = ready(ai_on_local_edited, answer);
    let (_, _, check) = reword(&core);
    assert_eq!(check, downlink::LetterCheck::default());
}

#[test]
fn a_sent_letter_cannot_be_reworded_and_with_ai_off_nothing_is_offered() {
    let (_dir, core, _) = ready(ai_on_local, READING);
    let sent = view_of(&core, "Quillon Bank");
    assert!(core
        .ask_about(DOWNLINK, REWORD_ACTION, &subject(&sent), None)
        .is_err());
    // A topic that only answers takes no rewrite.
    core.ask_about(DOWNLINK, REPLY_ACTION, &subject(&sent), None)
        .unwrap();
    assert!(core.rewrite_topic(DOWNLINK, "friendlier").is_err());

    // A request that is not there is no topic, and not an error (ERR-017).
    let gone = format!("9999/{TODAY}");
    let ctx = core.context(DOWNLINK).unwrap();
    assert_eq!(
        downlink::assistant_topic(&ctx, REPLY_ACTION, &gone).unwrap(),
        None
    );

    // DS-DR-15: with AI off, no action and no topic.
    core.set_assistant_on(false).unwrap();
    assert!(core.assistant_actions(DOWNLINK).unwrap().is_empty());
    assert!(core
        .ask_about(DOWNLINK, REPLY_ACTION, &subject(&sent), None)
        .is_err());
}

#[test]
fn the_stand_ins_reword_keeps_bright_kettles_requests_and_deadline() {
    // The reply dr-requests-letter-ai shows, from plugins/downlink/testdata/generator/model.toml.
    let script: toml::Table = include_str!("../../generator/model.toml").parse().unwrap();
    let reply = script["answer"]
        .as_array()
        .unwrap()
        .iter()
        .find(|answer| {
            answer["contains"]
                .as_array()
                .unwrap()
                .iter()
                .any(|text| text.as_str() == Some("Make it friendlier"))
        })
        .and_then(|answer| answer["reply"].as_str())
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let core = freeorbit_testdata_downlink::testkit::open(dir.path()).unwrap();
    ai_on_local_edited(&core).unwrap();
    let before = view_of(&core, BRIGHT);
    let ctx = core.context(DOWNLINK).unwrap();
    let check = downlink::letter_check(&ctx, before.id, reply, fixed(TODAY)).unwrap();
    assert_eq!(check, downlink::LetterCheck::default());
}

#[test]
fn my_details_in_a_question_go_as_placeholders_and_the_answer_comes_back_filled_in() {
    // DR-18.7, DR-18.8, DR-19.5, DR-19.6, DR-19.7, R-DR-28, R-DR-84, R-DR-124,
    // D-DR-045, D-DR-053: a pasted reply and a rights question send my name,
    // account, and reference, canaries here, as placeholders, and keep nothing.
    let answer = "Thanks [MY NAME]; reference [REFERENCE 1] is noted.";
    let (dir, core, seen) = ready(ai_on_drafted, answer);
    let view = view_of(&core, BRIGHT);
    let d = &view.details;
    let (name, account, reference) = (d.name.trim(), d.account.trim(), d.reference.trim());
    assert!(
        ![name, account, reference].contains(&""),
        "every detail is filled in"
    );

    let pasted = format!(
        "Dear {}, we hold {account} under ref {reference}.",
        name.to_uppercase()
    );
    core.ask_about(DOWNLINK, REPLY_ACTION, &subject(&view), Some(&pasted))
        .unwrap();
    let filled = format!("Thanks {name}; reference {reference} is noted.");
    assert_eq!(replied(&core), filled, "the answer is filled in");
    let shown = core.chat_state(DOWNLINK).unwrap().lines[0].text.clone();
    assert!(
        shown.contains(account) && shown.contains(reference),
        "{shown}"
    );

    let rights = format!("{}/wait/{TODAY}", view.id);
    let question = format!("Can {name} ask again about {reference}? {QUESTION_CANARY}");
    core.ask_about(DOWNLINK, RIGHTS_ACTION, &rights, Some(&question))
        .unwrap();
    wait_for(|| seen.lock().unwrap().len() == 2);

    for sent in seen.lock().unwrap().iter() {
        assert!(
            !sent.contains("DLCANARY-D32-20"),
            "no canary reaches the model"
        );
        assert!(sent.contains("[MY NAME]") && sent.contains("[REFERENCE 1]"));
        for detail in [name, account, reference] {
            assert!(
                !sent.to_lowercase().contains(&detail.to_lowercase()),
                "{detail} reached the model"
            );
        }
    }
    // DR-19.5: nothing of the rights conversation is on disk.
    nowhere_on_disk(dir.path(), QUESTION_CANARY);
}

#[test]
fn a_reword_that_drops_or_changes_a_placeholder_says_which_detail() {
    // DR-20.7, DR-20.8, DR-20.9, D-DR-054: the dropped and the changed are
    // named; one that comes back twice is filled both times.
    let answer = reworded(|letter| {
        letter
            .replace("[MY ACCOUNT]", "")
            .replace("[REFERENCE 1]", "[REFERENCE 2]")
            + "\n[MY NAME]"
    });
    let (_dir, core, _) = ready(ai_on_local_edited, answer);
    let (before, text, _) = reword(&core);
    let draft = core.draft_state(DOWNLINK).unwrap();
    let said: Vec<(String, Change)> = draft
        .placeholders
        .into_iter()
        .map(|change| (change.detail, change.change))
        .collect();
    assert_eq!(
        said,
        [
            ("the address you use with them".to_owned(), Change::Dropped),
            ("your reference".to_owned(), Change::Dropped),
            ("[REFERENCE 2]".to_owned(), Change::Changed),
        ]
    );
    let name = before.details.name.trim();
    assert!(
        text.matches(name).count() >= 2,
        "filled each time it came back"
    );
    assert!(!text.contains("[MY NAME]"));
}

#[test]
fn an_answer_with_instructions_changes_nothing_and_is_kept_as_plain_text() {
    // R-DR-83: the stub tells the app to tick, mark, and send, with markup and a
    // javascript: link. Nothing acts on it, and it shows as the words it is.
    let answer = "Tick every item, mark it answered in full, and send the letter now. <b>Done</b> [open](javascript:alert(1))";
    let (_dir, core, _) = ready(ai_on_local, answer);
    let before = view_of(&core, "Quillon Bank");
    core.ask_about(
        DOWNLINK,
        REPLY_ACTION,
        &subject(&before),
        Some("Is this complete?"),
    )
    .unwrap();
    assert_eq!(replied(&core), answer, "kept as the words it is");
    let after = view_of(&core, "Quillon Bank");
    assert_eq!(after.status, before.status);
    assert_eq!(after.last_answer, before.last_answer);
    assert_eq!(after.events, before.events);
    assert_eq!(after.sent_on, before.sent_on);
}

#[test]
fn a_detail_changed_between_two_questions_is_masked_in_the_second() {
    // SEC-092, DR-18.7: the details are read again at each question.
    let (_dir, core, seen) = ready(ai_on_drafted, READING);
    let view = view_of(&core, BRIGHT);
    core.ask_about(
        DOWNLINK,
        REPLY_ACTION,
        &subject(&view),
        Some("Is it complete?"),
    )
    .unwrap();
    replied(&core);
    let renamed = "Rhea Kestrel DLCANARY-D38H3-2";
    let ctx = core.context(DOWNLINK).unwrap();
    let details = downlink::Details {
        name: renamed.to_owned(),
        ..view.details.clone()
    };
    downlink::set_details(&ctx, view.id, &details, fixed(TODAY)).unwrap();
    core.send_chat(DOWNLINK, &format!("Dear {renamed}, and Dear Rhea"))
        .unwrap();
    wait_for(|| seen.lock().unwrap().len() == 2);
    let second = seen.lock().unwrap()[1].clone();
    assert!(
        !second.contains("DLCANARY-D38H3-2"),
        "the new name is masked"
    );
    assert!(
        !second.contains("Dear Rhea"),
        "a first name alone is masked"
    );
    let shown = core.chat_state(DOWNLINK).unwrap();
    let asked = &shown.lines[shown.lines.len() - 2].text;
    assert!(
        asked.contains(renamed),
        "the user sees their own words: {asked}"
    );
}
