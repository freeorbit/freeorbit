//! The shipped company list, `data/companies.toml`, written by the importer
//! in `plugins/downlink/tools/companies` from datarequests.org's records (DR-03).

use std::collections::HashMap;
use std::sync::OnceLock;

use freeorbit_plugin_api::PluginError;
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

    /// The first entry whose name, or a name it runs, folds to this name
    /// (DR-04).
    pub(crate) fn named(&self, name: &str) -> Option<&ListedCompany> {
        let wanted = fold(name.trim());
        let found = self.folded().first.get(&wanted).copied();
        found.map(|index| &self.companies[index])
    }

    /// This list's names, folded. The shipped list's are folded once, so a
    /// search or a match folds only what it looks for (PERF-008).
    pub(crate) fn folded(&self) -> std::borrow::Cow<'_, Folded> {
        static SHIPPED: OnceLock<Folded> = OnceLock::new();
        if std::ptr::eq(self, shipped()) {
            std::borrow::Cow::Borrowed(SHIPPED.get_or_init(|| Folded::of(self)))
        } else {
            std::borrow::Cow::Owned(Folded::of(self))
        }
    }
}

/// A list's names folded by one rule, trimmed then [`fold`]ed, so `named`
/// and the search match the same names (MOD-230).
#[derive(Debug, Clone)]
pub(crate) struct Folded {
    /// Each entry's name and the names it runs, in list order; the first is
    /// the entry's own.
    pub(crate) entries: Vec<Vec<String>>,
    /// Each folded name, to the first entry that has it.
    first: HashMap<String, usize>,
}

impl Folded {
    fn of(list: &CompanyList) -> Self {
        let entries: Vec<Vec<String>> = list
            .companies
            .iter()
            .map(|entry| {
                std::iter::once(&entry.name)
                    .chain(&entry.runs)
                    .map(|name| fold(name.trim()))
                    .collect()
            })
            .collect();
        let mut first = HashMap::new();
        for (index, names) in entries.iter().enumerate() {
            for name in names {
                first.entry(name.clone()).or_insert(index);
            }
        }
        Self { entries, first }
    }
}

impl ListedCompany {
    /// Whether it is relevant everywhere or in this country.
    pub fn relevant_in(&self, country: &str) -> bool {
        self.countries
            .iter()
            .any(|code| code == "ALL" || code == country)
    }
}

/// Read a list file. The slugs must be in order, so a lookup is a binary search.
pub fn parse(text: &str) -> Result<CompanyList, PluginError> {
    let list: CompanyList =
        toml::from_str(text).map_err(|err| PluginError::Other(format!("companies.toml: {err}")))?;
    if !list
        .companies
        .windows(2)
        .all(|pair| pair[0].slug < pair[1].slug)
    {
        return Err(PluginError::Other(
            "companies.toml: the slugs are not in order, or one repeats".into(),
        ));
    }
    Ok(list)
}

/// The list that ships with the plugin.
pub fn shipped() -> &'static CompanyList {
    static LIST: OnceLock<CompanyList> = OnceLock::new();
    LIST.get_or_init(|| parse(COMPANIES).expect("the shipped company list is valid"))
}

/// The list a call uses: the shipped one, or in a debug build a test list
/// the test data loaded into the plugin's database (D-DR-060). A release
/// build never reads the test table.
pub(crate) fn current(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
) -> std::borrow::Cow<'static, CompanyList> {
    use freeorbit_plugin_api::rusqlite::OptionalExtension;
    if cfg!(debug_assertions) {
        let text: Option<String> = conn
            .query_row(
                "SELECT toml FROM test_company_list WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()
            .ok()
            .flatten();
        if let Some(list) = text.and_then(|text| parse(&text).ok()) {
            return std::borrow::Cow::Owned(list);
        }
    }
    std::borrow::Cow::Borrowed(shipped())
}

/// Load a test company list, such as a v2 that arrived, for test data only
/// (D-DR-060). A release build refuses, and never reads it.
pub fn load_test_list(
    ctx: &freeorbit_plugin_api::PluginContext,
    text: &str,
) -> Result<(), freeorbit_plugin_api::PluginError> {
    if !cfg!(debug_assertions) {
        return Err(freeorbit_plugin_api::PluginError::Other(
            "A test company list loads only in a debug build.".into(),
        ));
    }
    parse(text)?;
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO test_company_list (id, toml) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET toml = excluded.toml",
            [text],
        )?;
        Ok(())
    })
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

    /// DR-04: a typed name finds the first entry whose name, or a name it
    /// runs, folds to it, the same in the shipped list as in a loaded one.
    #[test]
    fn a_name_finds_the_first_entry_that_has_it() {
        let text = "source = \"s\"\ncommit = \"c\"\nimported = \"2026-11-05\"\n\
            [[company]]\nslug = \"a\"\nname = \"Àrden Mills\"\nruns = [\"Brook\"]\ncountries = [\"ALL\"]\n\
            [[company]]\nslug = \"b\"\nname = \"Brook\"\ncountries = [\"ALL\"]\n";
        let list = parse(text).unwrap();
        assert_eq!(
            list.named(" arden MILLS ").map(|c| c.slug.as_str()),
            Some("a")
        );
        assert_eq!(list.named("brook").map(|c| c.slug.as_str()), Some("a"));
        assert!(list.named("Arden").is_none());
        let first = &shipped().companies[0];
        assert_eq!(shipped().named(&first.name.to_uppercase()), Some(first));
        assert_eq!(shipped().clone().named(&first.name), Some(first));
    }

    /// MOD-230: a name with stray spaces in the list folds the same for
    /// `named` as for the search, which reads `folded().entries`.
    #[test]
    fn named_and_the_search_fold_a_name_alike() {
        let text = "source = \"s\"\ncommit = \"c\"\nimported = \"2026-11-05\"\n\
            [[company]]\nslug = \"a\"\nname = \" Àrden Mills \"\nruns = [\"Brook \"]\ncountries = [\"ALL\"]\n";
        let list = parse(text).unwrap();
        assert_eq!(list.folded().entries, vec![vec!["arden mills", "brook"]]);
        assert_eq!(list.named("brook").map(|c| c.slug.as_str()), Some("a"));
    }

    #[test]
    fn a_list_out_of_slug_order_is_refused() {
        let text = "source = \"s\"\ncommit = \"c\"\nimported = \"2026-11-05\"\n\
            [[company]]\nslug = \"b\"\nname = \"B\"\ncountries = [\"ALL\"]\n\
            [[company]]\nslug = \"a\"\nname = \"A\"\ncountries = [\"ALL\"]\n";
        assert!(parse(text)
            .unwrap_err()
            .to_string()
            .contains("not in order"));
    }

    /// D-DR-060: a debug build reads a loaded test list in place of the
    /// shipped one, and a bad list is refused.
    #[test]
    fn a_loaded_test_list_is_the_one_searched() {
        // R-DR-33
        let (_dir, core) = crate::installed();
        let ctx = core.context(crate::ID).unwrap();
        crate::set_residence(&ctx, "GB", None).unwrap();
        let text = "source = \"s\"\ncommit = \"c\"\nimported = \"2026-11-05\"\n\
            [[company]]\nslug = \"zz-lantern\"\nname = \"Larkspur Lamps\"\nemail = \"privacy@larkspur.test\"\ncountries = [\"ALL\"]\n";
        assert!(load_test_list(&ctx, "not a list").is_err());
        load_test_list(&ctx, text).unwrap();
        let found = crate::search_companies(&ctx, "Larkspur Lamps").unwrap();
        assert!(found.matches.iter().any(|m| m.slug == "zz-lantern"));
        let mine = crate::pick_companies(
            &ctx,
            &["zz-lantern".to_owned()],
            "2026-11-14".parse().unwrap(),
        );
        assert_eq!(mine.unwrap().len(), 1);
    }
}
