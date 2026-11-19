//! What the plugin's tests share: a day, a company of my own, a mark, and a
//! sent request (MOD-186). A core to run them on is `crate::installed`.

use freeorbit_plugin_api::PluginContext;

use crate::companies::own::OwnCompany;
use crate::dates::Date;
use crate::laws::RightId;
use crate::requests::{
    mark_sent, set_details, set_letter, set_rights, start_request, Details, EventKind, RequestMark,
    SentBy,
};
use crate::{save_own, OwnSaved};

/// A day written as `YYYY-MM-DD`.
pub(crate) fn day(text: &str) -> Date {
    text.parse().unwrap()
}

/// A company of my own with an email named after it, and its id.
pub(crate) fn add(ctx: &PluginContext, name: &str) -> u32 {
    let email = format!("privacy@{}.example", name.to_lowercase().replace(' ', ""));
    add_with(ctx, name, &email, "")
}

/// A company of my own with this email and postal address, and its id.
pub(crate) fn add_with(ctx: &PluginContext, name: &str, email: &str, postal: &str) -> u32 {
    let own = OwnCompany {
        name: name.into(),
        email: email.into(),
        form: String::new(),
        postal: postal.into(),
    };
    match save_own(ctx, None, &own, day("2026-01-01")).unwrap() {
        OwnSaved::Saved { company, .. } => company.id,
        other => panic!("{other:?}"),
    }
}

/// A mark of this kind on this day, with its value and the parts it ticks.
pub(crate) fn marked(kind: EventKind, on: &str, value: Option<&str>, ticks: &[u32]) -> RequestMark {
    RequestMark {
        kind,
        on: day(on),
        note: String::new(),
        value: value.map(str::to_owned),
        ticks: ticks.to_vec(),
        letter: None,
    }
}

/// A mark of this kind on this day, with a note and the letter it sent.
pub(crate) fn noted(kind: EventKind, on: &str, note: &str, letter: Option<String>) -> RequestMark {
    RequestMark {
        note: note.into(),
        letter,
        ..marked(kind, on, None, &[])
    }
}

/// A sent request with this letter, under UK GDPR. It asks for the first
/// right no open request to the company asks for yet (DR-06).
pub(crate) fn sent(ctx: &PluginContext, company: u32, letter: &str, reference: &str) -> u32 {
    let today = day("2026-01-05");
    let id = start_request(ctx, company, today).unwrap();
    RightId::ALL
        .into_iter()
        .find(|right| set_rights(ctx, id, &[*right], "", today).is_ok())
        .expect("a right left to ask for");
    let details = Details {
        name: "Sam Rivera".into(),
        account: "sam@example.org".into(),
        reference: reference.into(),
    };
    set_details(ctx, id, &details, today).unwrap();
    set_letter(ctx, id, Some(letter), today).unwrap();
    mark_sent(ctx, id, today, SentBy::Email, today).unwrap();
    id
}
