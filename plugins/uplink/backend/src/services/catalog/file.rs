//! Reads a service's TOML file into a `Service`, and checks it. A bad shipped
//! file is a programmer error, so it panics and a test finds it.

use serde::Deserialize;

use super::types::{
    Category, GuideBody, GuideLink, GuideSection, GuideSource, Service, TaskGuide, TaskId,
};
use super::Catalog;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    id: String,
    name: String,
    category: String,
    #[serde(default)]
    domains: Vec<String>,
    #[serde(default)]
    addresses: Vec<String>,
    #[serde(default)]
    section: Vec<FileSection>,
    #[serde(default)]
    source: Vec<FileLink>,
    #[serde(default)]
    checked: Option<String>,
    /// `change-email` or `unsubscribe` (GM-34).
    #[serde(default)]
    suggested: Option<String>,
    /// The service's help page, shown on a task our sources do not cover.
    #[serde(default)]
    help: Option<String>,
    #[serde(default)]
    task: Vec<FileTask>,
}

/// One of the other three tasks. The top-level sections are Change email.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileTask {
    id: String,
    /// False when the pages behind the guide do not cover the task.
    #[serde(default = "covered_by_default")]
    covered: bool,
    #[serde(default)]
    section: Vec<FileSection>,
    #[serde(default)]
    source: Vec<FileLink>,
    #[serde(default)]
    checked: Option<String>,
}

fn covered_by_default() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileSection {
    heading: String,
    /// A paragraph. A section has `text` or `steps`, not both.
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    steps: Option<Vec<String>>,
    #[serde(default)]
    link: Vec<FileLink>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileLink {
    label: String,
    address: String,
}

/// Parse service files. A duplicate domain or address is a programmer error.
pub fn parse_files(files: &[(&str, &str)]) -> Catalog {
    let mut services = Vec::with_capacity(files.len());
    for (name, text) in files {
        let file: File = toml::from_str(text)
            .unwrap_or_else(|err| panic!("plugins/uplink/data/services/{name}: {err}"));
        services.push(service_from(name, file));
    }
    Catalog::from_services(services)
}

fn service_from(file_name: &str, file: File) -> Service {
    let id = file.id.trim().to_owned();
    let stem = file_name.trim_end_matches(".toml");
    if id != stem {
        panic!("service file `{file_name}` has id `{id}`");
    }
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        panic!("service id `{id}` should be lowercase words");
    }
    let name = file.name.trim().to_owned();
    if name.is_empty() {
        panic!("service `{id}` needs a name");
    }
    let category = Category::parse(&file.category)
        .filter(|category| *category != Category::Unsorted)
        .unwrap_or_else(|| panic!("service `{id}` has no category"));
    let domains = file
        .domains
        .iter()
        .map(|domain| normalize_host(domain, &id))
        .collect::<Vec<_>>();
    let addresses = file
        .addresses
        .iter()
        .map(|address| normalize_address(address, &id))
        .collect::<Vec<_>>();
    if domains.is_empty() && addresses.is_empty() {
        panic!("service `{id}` needs a domain or an address");
    }
    let sections = file
        .section
        .into_iter()
        .map(|section| section_from(&id, section))
        .collect();
    let sources = file
        .source
        .into_iter()
        .map(|source| source_from(&id, source))
        .collect();
    let checked = file.checked.map(|day| checked_day(&id, day));
    // A task that is never suggested is kept here and left out when the
    // suggestion is worked out, which falls back to the category (GM-34).
    let suggested = file.suggested.map(|value| {
        TaskId::parse(value.trim())
            .unwrap_or_else(|| panic!("service `{id}` suggests `{value}`, which is not a task"))
    });
    let help = file.help.map(|address| {
        let address = address.trim().to_owned();
        if !is_web_address(&address) {
            panic!("service `{id}` has a help page that is not a web address");
        }
        address
    });
    let mut tasks: Vec<(TaskId, TaskGuide)> = Vec::new();
    for task in file.task {
        let task_id = TaskId::parse(task.id.trim())
            .filter(|task| *task != TaskId::ChangeEmail)
            .unwrap_or_else(|| {
                panic!(
                    "service `{id}` has a task `{}` that is not one of the other three",
                    task.id
                )
            });
        if tasks.iter().any(|(seen, _)| *seen == task_id) {
            panic!("service `{id}` has the task `{}` twice", task_id.id());
        }
        tasks.push((task_id, task_from(&id, task_id, task)));
    }
    tasks.sort_by_key(|(task, _)| TaskId::ALL.iter().position(|t| t == task));
    Service {
        id,
        name,
        category,
        domains,
        addresses,
        sections,
        sources,
        checked,
        tasks,
        suggested,
        help,
    }
}

fn task_from(id: &str, task_id: TaskId, task: FileTask) -> TaskGuide {
    if !task.covered {
        if !task.section.is_empty() || !task.source.is_empty() || task.checked.is_some() {
            panic!(
                "service `{id}` task `{}` is not covered, so it has no sections or sources",
                task_id.id()
            );
        }
        return TaskGuide::NotCovered;
    }
    if task.section.is_empty() {
        panic!(
            "service `{id}` task `{}` needs a section, or covered = false",
            task_id.id()
        );
    }
    TaskGuide::Covered {
        sections: task
            .section
            .into_iter()
            .map(|section| section_from(id, section))
            .collect(),
        sources: task
            .source
            .into_iter()
            .map(|source| source_from(id, source))
            .collect(),
        checked: task.checked.map(|day| checked_day(id, day)),
    }
}

fn source_from(id: &str, source: FileLink) -> GuideSource {
    let label = source.label.trim().to_owned();
    let address = source.address.trim().to_owned();
    if label.is_empty() || !is_web_address(&address) {
        panic!("service `{id}` has a source with no label or web address");
    }
    GuideSource { label, address }
}

fn checked_day(id: &str, day: String) -> String {
    let digits = day.char_indices().all(|(at, c)| {
        matches!(at, 4 | 7) && c == '-' || !matches!(at, 4 | 7) && c.is_ascii_digit()
    });
    if day.len() != 10 || !digits {
        panic!("service `{id}` has a checked date that is not YYYY-MM-DD");
    }
    day
}

fn section_from(id: &str, section: FileSection) -> GuideSection {
    let heading = section.heading.trim().to_owned();
    if heading.is_empty() {
        panic!("service `{id}` has a guide section with no heading");
    }
    let body = match (section.text, section.steps) {
        (Some(text), None) if !text.trim().is_empty() => GuideBody::Paragraph {
            text: text.trim().to_owned(),
        },
        (None, Some(steps))
            if !steps.is_empty() && steps.iter().all(|step| !step.trim().is_empty()) =>
        {
            GuideBody::Steps {
                steps: steps.iter().map(|step| step.trim().to_owned()).collect(),
            }
        }
        _ => panic!("service `{id}` section `{heading}` needs text or steps, not both"),
    };
    let links = section
        .link
        .into_iter()
        .map(|link| {
            let label = link.label.trim().to_owned();
            let address = link.address.trim().to_owned();
            if label.is_empty() || address.is_empty() {
                panic!("service `{id}` has an empty guide link");
            }
            if !is_web_address(&address) {
                panic!("service `{id}` link `{label}` is not an http or https address");
            }
            GuideLink { label, address }
        })
        .collect();
    GuideSection {
        heading,
        body,
        links,
    }
}

/// `http://` or `https://` and a host. Nothing else may open from a guide.
pub fn is_web_address(address: &str) -> bool {
    let lower = address.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"));
    match rest {
        Some(rest) => {
            let host = rest.split(['/', '?', '#']).next().unwrap_or("");
            !host.is_empty() && !address.chars().any(char::is_whitespace)
        }
        None => false,
    }
}

fn normalize_host(value: &str, id: &str) -> String {
    let host = value.trim().trim_matches('.').to_ascii_lowercase();
    if host.is_empty() || !host.contains('.') || host.contains(' ') || host.contains('@') {
        panic!("service `{id}` has a bad domain `{value}`");
    }
    host
}

fn normalize_address(value: &str, id: &str) -> String {
    let address = value.trim().to_ascii_lowercase();
    let Some((local, host)) = address.rsplit_once('@') else {
        panic!("service `{id}` has a bad address `{value}`");
    };
    if local.is_empty() || host.is_empty() || host.contains(' ') {
        panic!("service `{id}` has a bad address `{value}`");
    }
    normalize_host(host, id);
    address
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEPS: &str = r#"
id = "lumen"
name = "Lumen"
category = "work"
domains = ["lumen.test"]

[[section]]
heading = "Steps"
steps = [" Sign in. ", "Open Profile."]

[[section.link]]
label = "Profile"
address = "https://help.lumen.test/profile"
"#;

    #[test]
    #[should_panic(expected = "no label or web address")]
    fn a_source_needs_a_web_address() {
        let file = "id = \"a\"\nname = \"A\"\ncategory = \"finance\"\ndomains = [\"a.test\"]\n\n\
                    [[source]]\nlabel = \"A\"\naddress = \"mailto:a@a.test\"\n";
        parse_files(&[("a.toml", file)]);
    }

    #[test]
    #[should_panic(expected = "YYYY-MM-DD")]
    fn a_checked_date_has_one_shape() {
        let file = "id = \"a\"\nname = \"A\"\ncategory = \"finance\"\ndomains = [\"a.test\"]\n\
                    checked = \"Nov 2026\"\n";
        parse_files(&[("a.toml", file)]);
    }

    #[test]
    fn a_section_can_hold_steps() {
        let catalog = parse_files(&[("lumen.toml", STEPS)]);
        let section = &catalog.get("lumen").unwrap().sections[0];
        assert_eq!(
            section.body,
            GuideBody::Steps {
                steps: vec!["Sign in.".into(), "Open Profile.".into()]
            }
        );
    }

    #[test]
    #[should_panic(expected = "needs text or steps")]
    fn a_section_cannot_hold_text_and_steps() {
        let file = STEPS.replace(
            "heading = \"Steps\"",
            "heading = \"Steps\"\ntext = \"Both.\"",
        );
        parse_files(&[("lumen.toml", &file)]);
    }

    #[test]
    #[should_panic(expected = "not an http or https address")]
    fn a_shipped_link_must_be_a_web_address() {
        let file = STEPS.replace("https://help.lumen.test/profile", "javascript:alert(1)");
        parse_files(&[("lumen.toml", &file)]);
    }

    #[test]
    fn only_http_and_https_are_web_addresses() {
        assert!(is_web_address("https://help.lumen.test/a?b#c"));
        assert!(is_web_address("HTTP://lumen.test"));
        for address in [
            "javascript:alert(1)",
            "mailto:a@lumen.test",
            "file:///etc/passwd",
            "https://",
            "https://lumen .test",
            "lumen.test",
        ] {
            assert!(!is_web_address(address), "{address}");
        }
    }
}
