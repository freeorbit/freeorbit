//! The importer on a small folder of made-up records on `.test` domains.

use std::path::Path;

use freeorbit_companies::{import, write, SOURCE};

fn fixtures() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures"))
}

#[test]
fn records_become_companies_sorted_and_trimmed_and_churches_are_left_out() {
    let imported = import(fixtures(), "abc123", "2026-11-05").unwrap();
    assert_eq!(imported.left_out, 1);
    // Lumen Grocer's form is plain http, so it is dropped and counted (SEC-NET).
    assert_eq!(imported.plain_forms, 1);
    let list = &imported.list;
    assert_eq!(
        (
            list.source.as_str(),
            list.commit.as_str(),
            list.imported.as_str()
        ),
        (SOURCE, "abc123", "2026-11-05")
    );
    let slugs: Vec<&str> = list
        .companies
        .iter()
        .map(|company| company.slug.as_str())
        .collect();
    assert_eq!(slugs, ["brightkettle", "lumengrocer"]);
    let kettle = &list.companies[0];
    assert_eq!(kettle.name, "Bright Kettle Ltd.");
    assert_eq!(
        kettle.form.as_deref(),
        Some("https://brightkettle.test/privacy/request")
    );
    assert_eq!(kettle.runs, ["Kettle Club"]);
    assert_eq!(kettle.countries, ["ALL"]);
    assert_eq!(list.companies[1].countries, ["DE", "AT"]);
    assert_eq!(list.companies[1].form, None);
}

#[test]
fn the_written_file_reads_back_as_the_plugin_reads_it() {
    let imported = import(fixtures(), "abc123", "2026-11-05").unwrap();
    let text = write(&imported.list).unwrap();
    assert!(text.starts_with("# Downlink's company list"));
    assert_eq!(
        freeorbit_downlink::parse_company_list(&text).unwrap(),
        imported.list
    );
    // The same folder always gives the same bytes.
    assert_eq!(
        write(&import(fixtures(), "abc123", "2026-11-05").unwrap().list).unwrap(),
        text
    );
}
