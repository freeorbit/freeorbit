//! The shipped company list, `data/companies.toml`, written by the importer
//! in `plugins/downlink/tools/companies` from datarequests.org's records (DR-03).

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::fold;

const COMPANIES: &str = include_str!("../../../data/companies.toml");

/// One company in the shipped list. The importer writes these, and the
/// plugin reads them, so both use this one type.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ListedCompany {
    pub slug: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web: Option<String>,
    /// Other names it answers for, such as the brands it runs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<String>,
    /// ISO country codes in upper case, or `ALL`.
    pub countries: Vec<String>,
}

/// The whole shipped list, with where it came from.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CompanyList {
    pub source: String,
    pub commit: String,
    /// The day it was imported, which is each entry's check date.
    pub imported: String,
    #[serde(rename = "company")]
    pub companies: Vec<ListedCompany>,
}

impl CompanyList {
    /// The company with this slug.
    pub fn get(&self, slug: &str) -> Option<&ListedCompany> {
        self.companies
            .binary_search_by(|company| company.slug.as_str().cmp(slug))
            .ok()
            .map(|index| &self.companies[index])
    }
}

impl ListedCompany {
    /// Whether it is relevant everywhere or in this country.
    pub fn relevant_in(&self, country: &str) -> bool {
        self.countries
            .iter()
            .any(|code| code == "ALL" || code == country)
    }

    /// Whether its name, or a name it runs, holds the folded search text.
    pub(crate) fn matches(&self, wanted: &str) -> bool {
        fold(&self.name).contains(wanted)
            || self.runs.iter().any(|name| fold(name).contains(wanted))
    }
}

/// Read a list file. The slugs must be in order, so a lookup is a binary search.
pub fn parse(text: &str) -> Result<CompanyList, String> {
    let list: CompanyList = toml::from_str(text).map_err(|err| format!("companies.toml: {err}"))?;
    if !list
        .companies
        .windows(2)
        .all(|pair| pair[0].slug < pair[1].slug)
    {
        return Err("companies.toml: the slugs are not in order, or one repeats".into());
    }
    Ok(list)
}

/// The list that ships with the plugin.
pub fn shipped() -> &'static CompanyList {
    static LIST: OnceLock<CompanyList> = OnceLock::new();
    LIST.get_or_init(|| parse(COMPANIES).expect("the shipped company list is valid"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_list_reads_and_has_contacts() {
        let list = shipped();
        assert!(list.companies.len() > 1000, "{}", list.companies.len());
        assert_eq!(list.source, "https://github.com/datenanfragen/data");
        assert!(list.companies.iter().all(|company| company.email.is_some()
            || company.form.is_some()
            || company.postal.is_some()));
        // A form opens in the browser with the letter pasted in, so it must be https (SEC-NET).
        for form in list
            .companies
            .iter()
            .filter_map(|company| company.form.as_deref())
        {
            assert!(form.starts_with("https://"), "{form}");
        }
        let first = &list.companies[0];
        assert_eq!(list.get(&first.slug), Some(first));
        assert!(list.get("no-such-company").is_none());
    }

    #[test]
    fn a_list_out_of_slug_order_is_refused() {
        let text = "source = \"s\"\ncommit = \"c\"\nimported = \"2026-11-05\"\n\
            [[company]]\nslug = \"b\"\nname = \"B\"\ncountries = [\"ALL\"]\n\
            [[company]]\nslug = \"a\"\nname = \"A\"\ncountries = [\"ALL\"]\n";
        assert!(parse(text).unwrap_err().contains("not in order"));
    }
}
