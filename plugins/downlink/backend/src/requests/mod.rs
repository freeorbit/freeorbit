//! Requests (DR-06 to DR-08): what the user asks a company for, the letter,
//! and the day they sent it. The plugin never sends anything. Writes are
//! here; how a request is stored is in `store`, and what the page shows in `view`.

pub(crate) mod letter;
mod store;
mod view;

use freeorbit_plugin_api::rusqlite::{params, OptionalExtension};
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::dates::Date;
use crate::laws::RightId;
pub use letter::Details;
use store::{law_of, rights_text, stored, Stored};
pub use view::{
    due_for, new_choices, request, requests, ways, Due, NewChoices, Offer, RequestRow, RequestView,
    RightChoice,
};

/// How the user sent a letter, which decides the day the company got it (DR-09).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum SentBy {
    Email,
    Form,
    Post,
}

impl SentBy {
    fn as_str(self) -> &'static str {
        match self {
            SentBy::Email => "email",
            SentBy::Form => "form",
            SentBy::Post => "post",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        match text {
            "email" => Some(SentBy::Email),
            "form" => Some(SentBy::Form),
            "post" => Some(SentBy::Post),
            _ => None,
        }
    }
}

/// Start a request to a company, under the law for where the user lives.
/// Where that is not covered, the request is kept by hand, with no law (DR-02).
pub fn start_request(
    ctx: &PluginContext,
    company_id: u32,
    today: Date,
) -> Result<u32, PluginError> {
    let lives = crate::residence(ctx)?.ok_or_else(|| {
        PluginError::Other("Say where you live first. It decides the law a letter uses.".into())
    })?;
    let law_id = lives.law.map(|law| law.id);
    ctx.with_db(|conn| {
        let known: Option<u32> = conn
            .query_row(
                "SELECT id FROM company WHERE id = ?1",
                [company_id],
                |row| row.get(0),
            )
            .optional()?;
        if known.is_none() {
            return Err(PluginError::Other(
                "That company is no longer on your list.".into(),
            ));
        }
        conn.execute(
            "INSERT INTO request (company_id, rights, law_id, country, state, created)
             VALUES (?1, '', ?2, ?3, ?4, ?5)",
            params![
                company_id,
                law_id,
                lives.country,
                lives.state,
                today.to_string()
            ],
        )?;
        u32::try_from(conn.last_insert_rowid())
            .map_err(|_| PluginError::Other("There are too many requests to add more.".into()))
    })
}

fn not_sent(row: &Stored) -> Result<(), PluginError> {
    if row.sent_on.is_some() {
        return Err(PluginError::Other(
            "This letter is already sent. Make a new request to ask for more.".into(),
        ));
    }
    Ok(())
}

/// Choose what to ask for (DR-06). A correction keeps its text.
pub fn set_rights(
    ctx: &PluginContext,
    id: u32,
    rights: &[RightId],
    correction: &str,
    today: Date,
) -> Result<RequestView, PluginError> {
    ctx.with_db(|conn| {
        not_sent(&stored(conn, id)?)?;
        conn.execute(
            "UPDATE request SET rights = ?2, correction = ?3 WHERE id = ?1",
            params![id, rights_text(rights), correction.trim()],
        )?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// Keep the details the company needs to find the user, for this company (DR-07).
pub fn set_details(
    ctx: &PluginContext,
    id: u32,
    details: &Details,
    today: Date,
) -> Result<RequestView, PluginError> {
    ctx.with_db(|conn| {
        let row = stored(conn, id)?;
        not_sent(&row)?;
        conn.execute(
            "INSERT INTO company_detail (company_id, name, account, updated) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(company_id) DO UPDATE SET name = excluded.name, account = excluded.account,
               updated = excluded.updated",
            params![row.company_id, details.name.trim(), details.account.trim(), today.to_string()],
        )?;
        let reference = details.reference.trim();
        conn.execute(
            "UPDATE company SET reference = ?2 WHERE id = ?1",
            params![row.company_id, (!reference.is_empty()).then_some(reference)],
        )?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// Keep the user's own wording, or go back to the template with None (DR-07).
pub fn set_letter(
    ctx: &PluginContext,
    id: u32,
    text: Option<&str>,
    today: Date,
) -> Result<RequestView, PluginError> {
    ctx.with_db(|conn| {
        not_sent(&stored(conn, id)?)?;
        conn.execute(
            "UPDATE request SET letter = ?2, edited = ?3 WHERE id = ?1",
            params![id, text, i64::from(text.is_some())],
        )?;
        Ok(())
    })?;
    request(ctx, id, today)
}

/// Mark the letter sent on a day, keeping it as it is now (DR-08). The
/// deadline starts from it (DR-09).
pub fn mark_sent(
    ctx: &PluginContext,
    id: u32,
    sent: Date,
    by: SentBy,
    today: Date,
) -> Result<RequestView, PluginError> {
    let view = request(ctx, id, today)?;
    if view.sent_on.is_some() {
        return Err(PluginError::Other(
            "This letter is already marked sent.".into(),
        ));
    }
    if sent > today {
        return Err(PluginError::Other(
            "The day it went cannot be after today.".into(),
        ));
    }
    if view.letter.trim().is_empty() {
        return Err(PluginError::Other("Write the letter first.".into()));
    }
    // The guard sits in the write too, so a second Mark sent changes nothing (ERR-009).
    let changed = ctx.with_db(|conn| {
        Ok(conn.execute(
            "UPDATE request SET letter = ?2, sent_on = ?3, sent_by = ?4
             WHERE id = ?1 AND sent_on IS NULL",
            params![id, view.letter, sent.to_string(), by.as_str()],
        )?)
    })?;
    if changed == 0 {
        return Err(PluginError::Other(
            "This letter is already marked sent.".into(),
        ));
    }
    request(ctx, id, today)
}

/// When a letter sent on a day, by one way, would be due. None for a request by hand (DR-08).
pub fn due_preview(
    ctx: &PluginContext,
    id: u32,
    sent: Date,
    by: SentBy,
) -> Result<Option<Due>, PluginError> {
    let law_id = ctx.with_db(|conn| Ok(stored(conn, id)?.law_id))?;
    Ok(law_of(law_id.as_deref()).map(|law| due_for(law, sent, by)))
}

/// The save target the user picks for "Save the letter" (DR-08).
pub const LETTER_FILE: &str = "letter-file";

/// Write the letter, as it is now, to the file the user picked under [`LETTER_FILE`].
pub fn save_letter_file(ctx: &PluginContext, id: u32, today: Date) -> Result<(), PluginError> {
    use std::io::Write;
    let view = request(ctx, id, today)?;
    let mut out = ctx.create_file(LETTER_FILE, false)?;
    out.write_all(view.letter.as_bytes())?;
    out.write_all(b"\n")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::letter::{BLANK_ACCOUNT, BLANK_NAME};
    use super::*;
    use crate::companies::mine::Contact;
    use crate::companies::own::OwnCompany;
    use crate::{installed, save_own, set_residence, OwnSaved, ID};

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    fn add(ctx: &PluginContext, name: &str, email: &str, postal: &str) -> u32 {
        let own = OwnCompany {
            name: name.into(),
            email: email.into(),
            form: String::new(),
            postal: postal.into(),
        };
        match save_own(ctx, None, &own, day("2026-11-04")).unwrap() {
            OwnSaved::Saved { company } => company.id,
            other => panic!("{other:?}"),
        }
    }

    fn details(name: &str, account: &str) -> Details {
        Details {
            name: name.into(),
            account: account.into(),
            reference: String::new(),
        }
    }

    #[test]
    fn a_request_is_chosen_written_and_sent_and_keeps_its_letter() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "NL", None).unwrap();
        let company = add(&ctx, "Streamly", "privacy@streamly.example", "");
        let today = day("2026-11-04");
        let id = start_request(&ctx, company, today).unwrap();
        let view = set_rights(
            &ctx,
            id,
            &[RightId::Access, RightId::Correction],
            "4 Kade Street is 14",
            today,
        )
        .unwrap();
        assert_eq!(view.law.as_deref(), Some("GDPR"));
        assert_eq!(view.blanks, [BLANK_NAME, BLANK_ACCOUNT]);
        let view = set_details(&ctx, id, &details("Sam Rivera", "sam@example.org"), today).unwrap();
        assert!(view.blanks.is_empty());
        assert!(view.letter.contains("4 Kade Street is 14"));
        // An edit is kept, and Use the template puts the template back.
        let edited = set_letter(&ctx, id, Some("My own words."), today).unwrap();
        assert!(edited.edited && edited.letter == "My own words.");
        let back = set_letter(&ctx, id, None, today).unwrap();
        assert_eq!(back.letter, back.template);
        // Marking it sent keeps the letter as it was, and works out the due date.
        let sent = mark_sent(&ctx, id, day("2026-11-02"), SentBy::Email, today).unwrap();
        assert_eq!(
            sent.due.as_ref().map(|due| due.due),
            Some(day("2026-12-02"))
        );
        let kept = sent.letter.clone();
        set_details(&ctx, id, &details("Someone Else", "x@example.org"), today).unwrap_err();
        assert_eq!(request(&ctx, id, day("2026-11-20")).unwrap().letter, kept);
        assert!(mark_sent(&ctx, id, today, SentBy::Email, today).is_err());
        let rows = requests(&ctx).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].sent_on, Some(day("2026-11-02")));
    }

    #[test]
    fn a_sent_date_cannot_be_after_today_and_post_has_a_guessed_arrival() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "GB", None).unwrap();
        let company = add(&ctx, "Upstream Books", "", "12 Mill Lane, Leeds");
        let today = day("2026-06-01");
        let id = start_request(&ctx, company, today).unwrap();
        set_rights(&ctx, id, &[RightId::Access], "", today).unwrap();
        assert!(mark_sent(&ctx, id, day("2026-06-02"), SentBy::Post, today).is_err());
        let sent = mark_sent(&ctx, id, today, SentBy::Post, today).unwrap();
        let due = sent.due.unwrap();
        assert!(due.received_is_guess);
        assert_eq!(due.received, day("2026-06-04"));
        assert_eq!(due.due, day("2026-07-06"), "4 July 2026 is a Saturday");
    }

    #[test]
    fn details_are_kept_per_company_and_offered_for_another() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "NL", None).unwrap();
        let today = day("2026-11-04");
        let first = add(&ctx, "Brightcart", "privacy@brightcart.example", "");
        let second = add(&ctx, "Streamly", "privacy@streamly.example", "");
        let one = start_request(&ctx, first, today).unwrap();
        set_details(&ctx, one, &details("Sam Rivera", "sam@example.org"), today).unwrap();
        let two = start_request(&ctx, second, today).unwrap();
        let view = request(&ctx, two, today).unwrap();
        assert!(view.details.name.is_empty(), "offered, not filled");
        let offer = view.offer.unwrap();
        assert_eq!(
            (offer.company.as_str(), offer.name.as_str()),
            ("Brightcart", "Sam Rivera")
        );
        // A second request to the same company is its own, with the details already kept.
        let again = start_request(&ctx, first, today).unwrap();
        let view = request(&ctx, again, today).unwrap();
        assert_eq!(view.details.name, "Sam Rivera");
        assert!(view.offer.is_none());
        assert_eq!(
            requests(&ctx)
                .unwrap()
                .iter()
                .filter(|row| row.company.id == first)
                .count(),
            2
        );
    }

    #[test]
    fn where_no_law_covers_the_request_is_kept_by_hand_with_no_due_date() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "CH", None).unwrap();
        let company = add(&ctx, "Streamly", "privacy@streamly.example", "");
        let today = day("2026-11-04");
        let id = start_request(&ctx, company, today).unwrap();
        let view = request(&ctx, id, today).unwrap();
        assert!(view.law.is_none() && view.template.is_empty() && view.letter.is_empty());
        assert!(
            mark_sent(&ctx, id, today, SentBy::Email, today).is_err(),
            "an empty letter"
        );
        set_letter(&ctx, id, Some("Dear Streamly, my own letter."), today).unwrap();
        let sent = mark_sent(&ctx, id, today, SentBy::Email, today).unwrap();
        assert!(sent.due.is_none());
        // Moving to a covered country later does not give this request a law (DR-02).
        set_residence(&ctx, "NL", None).unwrap();
        assert!(request(&ctx, id, today).unwrap().law.is_none());
    }

    #[test]
    fn a_sent_request_keeps_the_law_it_was_sent_under() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "GB", None).unwrap();
        let company = add(&ctx, "Bright Kettle", "privacy@brightkettle.example", "");
        let today = day("2026-04-08");
        let id = start_request(&ctx, company, today).unwrap();
        set_rights(&ctx, id, &[RightId::Access], "", today).unwrap();
        mark_sent(&ctx, id, today, SentBy::Email, today).unwrap();
        set_residence(&ctx, "IE", None).unwrap();
        let view = request(&ctx, id, day("2026-05-14")).unwrap();
        assert_eq!(view.law.as_deref(), Some("UK GDPR"));
        assert_eq!(view.due.unwrap().due, day("2026-05-08"));
    }

    #[test]
    fn save_the_letter_writes_it_to_the_file_the_user_picked() {
        let (dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        set_residence(&ctx, "GB", None).unwrap();
        let company = add(&ctx, "Upstream Books", "", "12 Mill Lane, Leeds");
        let today = day("2026-06-01");
        let id = start_request(&ctx, company, today).unwrap();
        set_rights(&ctx, id, &[RightId::Access], "", today).unwrap();
        let path = dir.path().join("Letter to Upstream Books.txt");
        core.note_save_target(ID, LETTER_FILE, &path, false)
            .unwrap();
        save_letter_file(&core.context(ID).unwrap(), id, today).unwrap();
        let written = std::fs::read_to_string(&path).unwrap();
        assert!(written.starts_with("Dear Upstream Books privacy team,"));
        assert!(written.contains("UK GDPR"));
    }

    #[test]
    fn only_the_ways_a_company_has_are_offered() {
        let contact = Contact {
            email: None,
            form: Some("https://a.example/form".into()),
            postal: Some("1 Street".into()),
        };
        assert_eq!(ways(&contact), [SentBy::Form, SentBy::Post]);
    }
}
