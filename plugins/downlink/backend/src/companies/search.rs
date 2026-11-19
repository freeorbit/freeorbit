//! Searching the shipped company list (DR-03): matches by name, or a name a
//! company runs, with the companies where the user lives first.

use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use super::fold;
use super::list::{CompanyList, ListedCompany};
use super::mine::Contact;

/// At most this many search results are sent; the rest are counted.
const MAX_RESULTS: usize = 50;

/// A search result from the shipped list.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ListMatch {
    pub slug: String,
    pub name: String,
    pub contact: Contact,
    pub checked: String,
    /// The list names no covered country for it, so the law may not reach it.
    pub may_not_reach: bool,
    /// Already on the user's list, by its slug or its name.
    pub on_list: bool,
}

/// What a search found (DR-03).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ListSearch {
    pub matches: Vec<ListMatch>,
    /// How many more matched than are sent.
    pub more: u32,
}

/// Search the shipped list by name, or a name a company runs (DR-03).
/// Companies relevant everywhere or where the user lives come first, then the rest.
pub fn search(ctx: &PluginContext, query: &str) -> Result<ListSearch, PluginError> {
    let country = crate::residence(ctx)?
        .map(|lives| lives.country)
        .unwrap_or_default();
    let (slugs, names) = ctx.with_db(|conn| {
        let mut statement = conn.prepare("SELECT slug, name FROM company")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, Option<String>>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut slugs = std::collections::HashSet::new();
        let mut names = std::collections::HashSet::new();
        for row in rows {
            let (slug, name) = row?;
            slugs.extend(slug);
            names.insert(fold(name.trim()));
        }
        Ok((slugs, names))
    })?;
    let list = ctx.with_db(|conn| Ok(super::list::current(conn)))?;
    Ok(search_in(&list, query, &country, |company| {
        slugs.contains(&company.slug) || names.contains(&fold(company.name.trim()))
    }))
}

fn search_in(
    list: &CompanyList,
    query: &str,
    country: &str,
    on_list: impl Fn(&ListedCompany) -> bool,
) -> ListSearch {
    let wanted = fold(query.trim());
    if wanted.is_empty() {
        return ListSearch {
            matches: Vec::new(),
            more: 0,
        };
    }
    // The entries' names are folded once, so each keystroke folds only the
    // query (PERF-008). The first folded name is the entry's own.
    let folded = list.folded();
    let mut found: Vec<(&ListedCompany, &str)> = list
        .companies
        .iter()
        .zip(folded.entries.iter())
        .filter(|(_, names)| names.iter().any(|name| name.contains(&wanted)))
        .map(|(company, names)| (company, names[0].as_str()))
        .collect();
    found.sort_by_key(|(company, name)| (!company.relevant_in(country), *name));
    let found: Vec<&ListedCompany> = found.into_iter().map(|(company, _)| company).collect();
    let more = found.len().saturating_sub(MAX_RESULTS) as u32;
    let laws = crate::laws::shipped();
    let matches = found
        .into_iter()
        .take(MAX_RESULTS)
        .map(|company| ListMatch {
            slug: company.slug.clone(),
            name: company.name.clone(),
            contact: Contact {
                email: company.email.clone(),
                form: company.form.clone(),
                postal: company.postal.clone(),
            },
            checked: list.imported.clone(),
            may_not_reach: !company
                .countries
                .iter()
                .any(|code| code == "ALL" || laws.law_for(code).is_some()),
            on_list: on_list(company),
        })
        .collect();
    ListSearch { matches, more }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(slug: &str, name: &str, countries: &[&str]) -> ListedCompany {
        ListedCompany {
            slug: slug.into(),
            name: name.into(),
            email: Some(format!("privacy@{slug}.test")),
            form: None,
            postal: None,
            web: None,
            runs: if slug == "kettle" {
                vec!["Kettle Club".into()]
            } else {
                vec![]
            },
            countries: countries.iter().map(|code| code.to_string()).collect(),
        }
    }

    fn test_list() -> CompanyList {
        CompanyList {
            source: "s".into(),
            commit: "c".into(),
            imported: "2026-11-05".into(),
            companies: vec![
                listed("bucher", "Bücherregal", &["DE", "AT"]),
                listed("deliveroo", "Deliveroo", &["GB", "IE"]),
                listed("kettle", "Bright Kettle", &["ALL"]),
                listed("prairie", "Prairie Ledger", &[]),
            ],
        }
    }

    #[test]
    fn companies_for_your_country_come_first_and_nothing_is_hidden() {
        let names = |country: &str| -> Vec<String> {
            search_in(&test_list(), "r", country, |_| false)
                .matches
                .into_iter()
                .map(|found| found.name)
                .collect()
        };
        assert_eq!(
            names("GB"),
            [
                "Bright Kettle",
                "Deliveroo",
                "Bücherregal",
                "Prairie Ledger"
            ]
        );
        assert_eq!(
            names("DE"),
            [
                "Bright Kettle",
                "Bücherregal",
                "Deliveroo",
                "Prairie Ledger"
            ]
        );
    }

    #[test]
    fn search_ignores_case_and_accents_and_finds_names_a_company_runs() {
        let found = |query: &str| {
            search_in(&test_list(), query, "GB", |_| false)
                .matches
                .len()
        };
        assert_eq!(found("BUCHER"), 1);
        assert_eq!(found("bu\u{308}cher"), 1);
        assert_eq!(found("kettle club"), 1);
        assert_eq!(found("   "), 0);
    }

    #[test]
    fn only_a_company_in_no_covered_country_may_be_out_of_reach() {
        // DR-03.7
        let reach: Vec<bool> = search_in(&test_list(), "e", "GB", |_| false)
            .matches
            .iter()
            .map(|found| found.may_not_reach)
            .collect();
        assert_eq!(reach.iter().filter(|out| **out).count(), 1);
        let prairie = search_in(&test_list(), "prairie", "GB", |_| false);
        assert!(prairie.matches[0].may_not_reach);
    }
}
