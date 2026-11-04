//! What the Requests page shows: the list, and one request with its letter
//! as the user sees it now (DR-06 to DR-08).

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use super::letter::{compose, Details, BLANK_ACCOUNT, BLANK_NAME};
use super::store::{company_of, details_for, law_of, offer_for, read, stored, Stored, SELECT};
use super::SentBy;
use crate::companies::mine::{my_companies, Contact, MyCompany};
use crate::dates::{due_date, Date};
use crate::laws::{shipped, Law, RightId};

/// When a sent letter is due, and whether the day the company got it is a guess.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Due {
    pub received: Date,
    /// For post, the day it arrived is a guess from the law's days for post.
    pub received_is_guess: bool,
    pub due: Date,
}

/// The day the company got a letter, and the day an answer is due.
pub fn due_for(law: &Law, sent: Date, by: SentBy) -> Due {
    let (received, guess) = match by {
        SentBy::Post => (sent.add_days(i64::from(law.rule.post_days)), true),
        SentBy::Email | SentBy::Form => (sent, false),
    };
    Due {
        received,
        received_is_guess: guess,
        due: due_date(received, law.rule.months),
    }
}

/// One row of the Requests list: a request, or a company with none yet.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestRow {
    pub company: MyCompany,
    /// None for a company not asked yet.
    pub request: Option<u32>,
    pub rights: Vec<RightId>,
    /// What was asked, in the law's words, such as "A copy of my data".
    pub asked: Vec<String>,
    /// Kept by hand, with no law and no due date.
    pub by_hand: bool,
    pub sent_on: Option<Date>,
    pub due: Option<Date>,
    /// The letter has no blank the user was asked to fill.
    pub letter_ready: bool,
}

/// A request, open on the Requests page.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RequestView {
    pub id: u32,
    pub company: MyCompany,
    /// The law's name, or None for a request kept by hand.
    pub law: Option<String>,
    pub rights: Vec<RightId>,
    /// What can be asked, with a line on what each gets and does not (DR-06).
    /// A request by hand takes the wording of the first law, with no article.
    pub choices: Vec<RightChoice>,
    pub correction: String,
    pub details: Details,
    /// The name and address used with another company, offered, not filled (DR-07).
    pub offer: Option<Offer>,
    /// The letter as the user sees it: the template filled in, or their own words.
    pub letter: String,
    /// The template filled in, for "Use the template". Empty for a request by hand.
    pub template: String,
    pub edited: bool,
    /// Blanks the user was asked to fill and has not.
    pub blanks: Vec<String>,
    pub sent_on: Option<Date>,
    pub sent_by: Option<SentBy>,
    /// The ways the company takes requests, in the order the page offers them (DR-08).
    pub ways: Vec<SentBy>,
    /// For a request sent under a law: when it is due.
    pub due: Option<Due>,
}

/// One right offered on the Ask step (DR-06).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RightChoice {
    pub id: RightId,
    pub label: String,
    pub gets: String,
    pub does_not: String,
    /// None for a request kept by hand.
    pub article: Option<String>,
}

pub(super) fn choices(law: Option<&Law>) -> Vec<RightChoice> {
    let Some(source) = law.or_else(|| shipped().laws.first()) else {
        return Vec::new();
    };
    source
        .rights
        .iter()
        .map(|right| RightChoice {
            id: right.id,
            label: right.label.clone(),
            gets: right.gets.clone(),
            does_not: right.does_not.clone(),
            article: law.map(|_| right.article.clone()),
        })
        .collect()
}

/// What a new request would offer, under the law for where the user lives (DR-06).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NewChoices {
    /// None where the request would be kept by hand.
    pub law: Option<String>,
    pub choices: Vec<RightChoice>,
}

/// The choices for a request not started yet.
pub fn new_choices(ctx: &PluginContext) -> Result<NewChoices, PluginError> {
    let law = crate::residence(ctx)?
        .and_then(|lives| lives.law)
        .and_then(|law| shipped().law(&law.id));
    Ok(NewChoices {
        law: law.map(|law| law.name.clone()),
        choices: choices(law),
    })
}

/// Details used with another company, which the user can choose to use (DR-07).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub company: String,
    pub name: String,
    pub account: String,
}

/// Every request, and every company with none yet (DR-06, DR-08).
pub fn requests(ctx: &PluginContext) -> Result<Vec<RequestRow>, PluginError> {
    let companies = my_companies(ctx)?;
    let stored: Vec<(Stored, Details)> = ctx.with_db(|conn| {
        let mut statement = conn.prepare(&format!("{SELECT} ORDER BY id"))?;
        let rows: Vec<Stored> = statement.query_map([], read)?.collect::<Result<_, _>>()?;
        let mut pairs = Vec::new();
        for row in rows {
            let details = details_for(conn, row.company_id)?;
            pairs.push((row, details));
        }
        Ok(pairs)
    })?;
    let mut rows = Vec::new();
    for company in &companies {
        let mine: Vec<&(Stored, Details)> = stored
            .iter()
            .filter(|(row, _)| row.company_id == company.id)
            .collect();
        if mine.is_empty() {
            rows.push(RequestRow {
                company: company.clone(),
                request: None,
                rights: Vec::new(),
                asked: Vec::new(),
                by_hand: false,
                sent_on: None,
                due: None,
                letter_ready: false,
            });
        }
        for (row, details) in mine {
            let law = law_of(row.law_id.as_deref());
            let due = match (law, row.sent_on, row.sent_by) {
                (Some(law), Some(sent), Some(by)) => Some(due_for(law, sent, by).due),
                _ => None,
            };
            rows.push(RequestRow {
                company: company.clone(),
                request: Some(row.id),
                rights: row.rights.clone(),
                asked: choices(law)
                    .into_iter()
                    .filter(|choice| row.rights.contains(&choice.id))
                    .map(|choice| choice.label)
                    .collect(),
                by_hand: law.is_none(),
                sent_on: row.sent_on,
                due,
                letter_ready: !row.rights.is_empty()
                    && !details.name.trim().is_empty()
                    && !details.account.trim().is_empty(),
            });
        }
    }
    Ok(rows)
}

/// A request, with its letter as the user sees it now.
pub fn request(ctx: &PluginContext, id: u32, today: Date) -> Result<RequestView, PluginError> {
    let companies = my_companies(ctx)?;
    let (row, details, offer) = ctx.with_db(|conn| {
        let row = stored(conn, id)?;
        let details = details_for(conn, row.company_id)?;
        let offer = if details.name.is_empty() && details.account.is_empty() {
            offer_for(conn, row.company_id)?
        } else {
            None
        };
        Ok((row, details, offer))
    })?;
    let company = company_of(&companies, row.company_id)?;
    let law = law_of(row.law_id.as_deref());
    let written = row.sent_on.unwrap_or(today);
    let composed = law.map(|law| {
        compose(
            law,
            &company.name,
            &row.rights,
            &row.correction,
            &details,
            written,
        )
    });
    let template = composed
        .as_ref()
        .map(|composed| composed.text.clone())
        .unwrap_or_default();
    let letter = match (&row.letter, row.edited || row.sent_on.is_some()) {
        (Some(own), true) => own.clone(),
        _ => template.clone(),
    };
    let blanks = match &composed {
        Some(composed) if !row.edited => composed
            .blanks
            .iter()
            .map(|blank| blank.to_string())
            .collect(),
        _ => [
            (BLANK_NAME, details.name.trim().is_empty() && law.is_some()),
            (
                BLANK_ACCOUNT,
                details.account.trim().is_empty() && law.is_some(),
            ),
        ]
        .into_iter()
        .filter(|(_, open)| *open)
        .map(|(blank, _)| blank.to_string())
        .collect(),
    };
    let due = match (law, row.sent_on, row.sent_by) {
        (Some(law), Some(sent), Some(by)) => Some(due_for(law, sent, by)),
        _ => None,
    };
    let company_ways = ways(&company.contact);
    Ok(RequestView {
        id: row.id,
        company,
        law: law.map(|law| law.name.clone()),
        rights: row.rights,
        choices: choices(law),
        correction: row.correction,
        details,
        offer,
        letter,
        template,
        edited: row.edited,
        blanks,
        sent_on: row.sent_on,
        sent_by: row.sent_by,
        ways: company_ways,
        due,
    })
}

/// The ways a company takes requests, in the order the page offers them (DR-08).
pub fn ways(contact: &Contact) -> Vec<SentBy> {
    [
        (SentBy::Email, contact.email.is_some()),
        (SentBy::Form, contact.form.is_some()),
        (SentBy::Post, contact.postal.is_some()),
    ]
    .into_iter()
    .filter(|(_, has)| *has)
    .map(|(way, _)| way)
    .collect()
}
