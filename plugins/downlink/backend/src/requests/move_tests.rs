//! What a change of where I live does to requests (DR-02, DR-07), and the
//! plain reminder of a request kept by hand.

use freeorbit_plugin_api::PluginContext;

use super::*;
use crate::companies::own::OwnCompany;
use crate::{installed, save_own, set_residence, OwnSaved, ID};

fn day(text: &str) -> Date {
    text.parse().unwrap()
}

const TODAY: &str = "2026-04-08";

fn add(ctx: &PluginContext, name: &str) -> u32 {
    let own = OwnCompany {
        name: name.into(),
        email: format!("privacy@{}.example", name.to_lowercase().replace(' ', "")),
        form: String::new(),
        postal: String::new(),
    };
    match save_own(ctx, None, &own, day(TODAY)).unwrap() {
        OwnSaved::Saved { company, .. } => company.id,
        other => panic!("{other:?}"),
    }
}

/// An access request to a new company, with Rhea's details, not sent.
fn drafted(ctx: &PluginContext, name: &str) -> u32 {
    let today = day(TODAY);
    let id = start_request(ctx, add(ctx, name), today).unwrap();
    set_rights(ctx, id, &[RightId::Access], "", today).unwrap();
    let rhea = Details {
        name: "Rhea Marlow".into(),
        account: "rhea@example.com".into(),
        reference: String::new(),
    };
    set_details(ctx, id, &rhea, today).unwrap();
    id
}

const OWN: &str = "Dear Larkspur Rail, send me my data. Rhea";

#[test]
fn an_unsent_unedited_letter_takes_the_new_law_and_an_edited_one_keeps_my_text_with_a_note() {
    // DR-02.7, DR-07.8
    let (_dir, core) = installed();
    let ctx = core.context(ID).unwrap();
    let today = day(TODAY);
    set_residence(&ctx, "GB", None).unwrap();
    let plain = drafted(&ctx, "Hollin Daughters");
    let edited = drafted(&ctx, "Larkspur Rail");
    set_letter(&ctx, edited, Some(OWN), today).unwrap();
    assert!(request(&ctx, plain, today)
        .unwrap()
        .letter
        .contains("article 15 of the UK GDPR"));
    assert!(request(&ctx, edited, today).unwrap().move_note.is_none());

    set_residence(&ctx, "DE", Some("DE-BY")).unwrap();
    let view = request(&ctx, plain, today).unwrap();
    assert_eq!(view.law.as_deref(), Some("GDPR"));
    assert!(view.letter.contains("article 15 of the GDPR"));
    assert!(!view.letter.contains("UK GDPR") && !view.edited);
    assert!(view.move_note.is_none(), "a redrafted letter needs no note");
    let view = request(&ctx, edited, today).unwrap();
    assert_eq!(view.law.as_deref(), Some("GDPR"));
    assert_eq!(view.letter, OWN);
    assert!(view.template.contains("article 15 of the GDPR"));
    assert_eq!(
        view.move_note,
        Some(MoveNote {
            country: "Germany".into(),
            from_law: Some("UK GDPR".into()),
            law: Some("GDPR".into()),
        })
    );

    // A second move under the same law keeps the note; back under the law it
    // was written for, there is nothing left to check.
    set_residence(&ctx, "NO", None).unwrap();
    let note = request(&ctx, edited, today).unwrap().move_note.unwrap();
    assert_eq!(note.country, "Norway");
    assert_eq!(note.from_law.as_deref(), Some("UK GDPR"));
    set_residence(&ctx, "GB", None).unwrap();
    let view = request(&ctx, edited, today).unwrap();
    assert!(view.move_note.is_none() && view.letter == OWN);
    assert!(view.template.contains("article 15 of the UK GDPR"));
}

#[test]
fn saving_the_letter_or_using_the_template_answers_the_note() {
    // DR-02.7
    let (_dir, core) = installed();
    let ctx = core.context(ID).unwrap();
    let today = day(TODAY);
    set_residence(&ctx, "GB", None).unwrap();
    let id = drafted(&ctx, "Larkspur Rail");
    set_letter(&ctx, id, Some(OWN), today).unwrap();
    set_residence(&ctx, "IE", None).unwrap();
    assert!(request(&ctx, id, today).unwrap().move_note.is_some());
    let saved = set_letter(&ctx, id, Some("Checked, and still mine."), today).unwrap();
    assert!(saved.move_note.is_none() && saved.edited);

    set_residence(&ctx, "GB", None).unwrap();
    assert!(request(&ctx, id, today).unwrap().move_note.is_some());
    let template = set_letter(&ctx, id, None, today).unwrap();
    assert!(template.move_note.is_none() && !template.edited);
    assert!(template.letter.contains("article 15 of the UK GDPR"));
}

#[test]
fn a_move_to_a_country_not_covered_keeps_unsent_letters_by_hand() {
    // DR-02.9, DR-02.10, DR-07.8
    let (_dir, core) = installed();
    let ctx = core.context(ID).unwrap();
    let today = day(TODAY);
    set_residence(&ctx, "GB", None).unwrap();
    let plain = drafted(&ctx, "Hollin Daughters");
    let edited = drafted(&ctx, "Larkspur Rail");
    set_letter(&ctx, edited, Some(OWN), today).unwrap();

    set_residence(&ctx, "CH", None).unwrap();
    let view = request(&ctx, plain, today).unwrap();
    assert!(view.law.is_none() && view.periods.is_none() && !view.edited);
    assert!(view.letter.contains("send me a copy of it."));
    assert!(!view.letter.contains("GDPR") && !view.letter.contains("article"));
    assert!(view.move_note.is_none());
    let rows = requests(&ctx, today).unwrap();
    assert!(rows.iter().all(|row| row.by_hand && row.due.is_none()));
    let sent = mark_sent(&ctx, plain, today, SentBy::Email, today).unwrap();
    assert!(sent.deadline.is_none(), "kept by hand, with no due date");

    let view = request(&ctx, edited, today).unwrap();
    assert!(view.law.is_none());
    assert_eq!(view.letter, OWN);
    assert_eq!(
        view.move_note,
        Some(MoveNote {
            country: "Switzerland".into(),
            from_law: Some("UK GDPR".into()),
            law: None,
        })
    );

    // Back in a covered country, the one still unsent takes its law again.
    set_residence(&ctx, "GB", None).unwrap();
    let view = request(&ctx, edited, today).unwrap();
    assert_eq!(view.law.as_deref(), Some("UK GDPR"));
    assert!(view.move_note.is_none() && view.letter == OWN);
    assert!(
        request(&ctx, plain, today).unwrap().law.is_none(),
        "sent by hand"
    );
}

#[test]
fn a_complaint_goes_to_the_regulator_for_where_i_live_now_under_the_law_it_was_sent_under() {
    // DR-02.8
    let (_dir, core) = installed();
    let ctx = core.context(ID).unwrap();
    let sent = day("2026-03-30");
    set_residence(&ctx, "GB", None).unwrap();
    let id = drafted(&ctx, "Brightcart");
    mark_sent(&ctx, id, sent, SentBy::Email, sent).unwrap();
    let late = day("2026-05-14");
    let before = request(&ctx, id, late).unwrap();
    assert!(before
        .follow
        .regulator
        .as_ref()
        .is_some_and(|regulator| regulator.name.contains("Information Commissioner")));

    set_residence(&ctx, "IE", None).unwrap();
    let after = request(&ctx, id, late).unwrap();
    assert_eq!(after.law.as_deref(), Some("UK GDPR"));
    assert_eq!(after.letter, before.letter, "the letter as sent");
    let regulator = after.follow.regulator.unwrap();
    assert!(regulator.name.contains("Data Protection Commission"));
    assert!(after
        .follow
        .complaint
        .contains("Data Protection Commission"));
    assert!(after.follow.complaint.contains("of the UK GDPR"));
}

#[test]
fn a_request_kept_by_hand_gets_a_plain_reminder_and_no_complaint() {
    // DR-07.8
    let (_dir, core) = installed();
    let ctx = core.context(ID).unwrap();
    let sent = day("2026-04-20");
    set_residence(&ctx, "CH", None).unwrap();
    let id = drafted(&ctx, "Moss Pike");
    assert!(
        !request(&ctx, id, sent).unwrap().follow.can_remind,
        "not sent yet"
    );
    mark_sent(&ctx, id, sent, SentBy::Email, sent).unwrap();

    // Offered from the day it went: with no due date it is never late.
    let view = request(&ctx, id, sent).unwrap();
    assert!(view.follow.can_remind && !view.follow.remind_again);
    assert!(!view.follow.can_complain && !view.follow.complain_any);
    assert!(view.follow.complaint.is_empty() && view.follow.regulator.is_none());
    assert_eq!(
        view.follow.reminder,
        "Dear Moss Pike privacy team,\n\nOn 20 April 2026 I asked for a copy of my personal data. I have not had an answer.\n\nPlease send it now.\n\nMy name: Rhea Marlow\nThe address I use with you: rhea@example.com\n\nKind regards,\nRhea Marlow"
    );
    // The list suggests nothing for it.
    let row = requests(&ctx, sent).unwrap().remove(0);
    assert!(row.by_hand && !row.can_remind && !row.can_complain);

    let later = day("2026-05-02");
    let reminder = RequestMark {
        kind: EventKind::ReminderSent,
        on: later,
        note: String::new(),
        value: None,
        ticks: Vec::new(),
        letter: Some(view.follow.reminder.clone()),
    };
    let reminded = mark(&ctx, id, &reminder, later).unwrap();
    assert_eq!(reminded.follow.reminded_on, Some(later));
    assert!(!reminded.follow.can_remind && reminded.follow.remind_again);
    assert!(reminded.deadline.is_none());
    let complaint = RequestMark {
        kind: EventKind::ComplaintSent,
        ..reminder.clone()
    };
    assert!(
        mark(&ctx, id, &complaint, later).is_err(),
        "no complaint by hand"
    );

    // An answer to a request by hand is full, so no reminder is offered after it.
    let answer = RequestMark {
        kind: EventKind::Answered,
        letter: None,
        ..reminder
    };
    let answered = mark(&ctx, id, &answer, later).unwrap();
    assert!(!answered.follow.can_remind);
}
