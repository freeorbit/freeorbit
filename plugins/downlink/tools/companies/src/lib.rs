//! Turns datarequests.org's company records into Downlink's
//! `data/companies.toml`. It reads a folder that already holds their
//! repository at one commit. It has no network code, so the same folder
//! always gives the same file. A person spot-checks the output before it ships.

use std::fmt;
use std::path::Path;

use freeorbit_downlink::{CompanyList, ListedCompany};
use serde::Deserialize;

/// Where the records come from, written into the list.
pub const SOURCE: &str = "https://github.com/datenanfragen/data";

/// The fields of a record this tool uses. Others are ignored.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Record {
    slug: String,
    name: String,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    webform: Option<String>,
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    web: Option<String>,
    #[serde(default)]
    runs: Vec<String>,
    #[serde(default)]
    relevant_countries: Vec<String>,
    /// Set on churches and schools, which are left out (decided 2026-11-05).
    #[serde(default)]
    facet_group: Option<String>,
}

/// A failed import, as one sentence for the maintainer who ran it (CS-ERR).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportError(String);

impl ImportError {
    /// An error with this sentence.
    pub fn new(sentence: impl Into<String>) -> Self {
        Self(sentence.into())
    }

    fn at(path: &Path, err: impl fmt::Display) -> Self {
        Self(format!("{}: {err}", path.display()))
    }
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ImportError {}

/// What an import kept and left out.
#[derive(Debug, PartialEq, Eq)]
pub struct Imported {
    pub list: CompanyList,
    pub left_out: usize,
    /// Request forms dropped because they were not `https://` (SEC-NET).
    pub plain_forms: usize,
}

fn text(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn company(record: Record) -> ListedCompany {
    ListedCompany {
        slug: record.slug,
        name: record.name.trim().to_owned(),
        email: text(record.email),
        // A form opens in the browser and gets the letter pasted in, so only https ships.
        form: text(record.webform).filter(|form| form.starts_with("https://")),
        postal: text(record.address),
        web: text(record.web),
        runs: record
            .runs
            .into_iter()
            .filter_map(|name| text(Some(name)))
            .collect(),
        countries: record
            .relevant_countries
            .iter()
            .map(|code| code.trim().to_ascii_uppercase())
            .collect(),
    }
}

/// Read every record in `<folder>/companies/` into one list, sorted by slug.
pub fn import(folder: &Path, commit: &str, date: &str) -> Result<Imported, ImportError> {
    let dir = folder.join("companies");
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .map_err(|err| ImportError::at(&dir, err))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    paths.sort();
    let mut companies = Vec::new();
    let mut left_out = 0;
    let mut plain_forms = 0;
    for path in paths {
        let bytes = std::fs::read(&path).map_err(|err| ImportError::at(&path, err))?;
        let record: Record =
            serde_json::from_slice(&bytes).map_err(|err| ImportError::at(&path, err))?;
        if record.facet_group.is_some() {
            left_out += 1;
            continue;
        }
        let had_form = text(record.webform.clone()).is_some();
        let listed = company(record);
        if had_form && listed.form.is_none() {
            plain_forms += 1;
        }
        companies.push(listed);
    }
    companies.sort_by(|a, b| a.slug.cmp(&b.slug));
    if let Some(pair) = companies
        .windows(2)
        .find(|pair| pair[0].slug == pair[1].slug)
    {
        return Err(ImportError::new(format!(
            "two records have the slug {}",
            pair[0].slug
        )));
    }
    Ok(Imported {
        list: CompanyList {
            source: SOURCE.to_owned(),
            commit: commit.to_owned(),
            imported: date.to_owned(),
            companies,
        },
        left_out,
        plain_forms,
    })
}

/// The list as the file the plugin ships.
pub fn write(list: &CompanyList) -> Result<String, ImportError> {
    let body = toml::to_string(list).map_err(|err| ImportError::new(err.to_string()))?;
    Ok(format!(
        "# Downlink's company list (DR-03). Written by plugins/downlink/tools/companies\n\
         # from datarequests.org's records (CC0 1.0). Do not edit by hand: change the\n\
         # import and run it again. Churches and schools are left out.\n\n{body}"
    ))
}
