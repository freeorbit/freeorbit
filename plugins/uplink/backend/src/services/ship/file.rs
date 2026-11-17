//! A service file as Add to shipped catalog writes it, in the shape the
//! loader reads (GM-41, moved from the catalog tool in 37d). Serde writes the
//! TOML, so no text from a model can change its structure (SEC-INJECT).

use std::panic::{catch_unwind, AssertUnwindSafe};

use freeorbit_plugin_api::PluginError;
use serde::Serialize;

use crate::services::catalog::{
    parse_files, Catalog, GuideBody, GuideLink, GuideSection, GuideSource, TaskGuide, TaskId,
};

type Result<T> = std::result::Result<T, PluginError>;

fn fail(why: String) -> PluginError {
    PluginError::Other(why)
}

/// Load service files with the plugin's own loader. The loader panics on a
/// bad file, which is right for a shipped one and wrong for one about to be
/// written, so the panic comes back here as an error.
pub fn load_catalog(files: &[(String, String)]) -> Result<Catalog> {
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    catch_unwind(AssertUnwindSafe(|| parse_files(&borrowed))).map_err(|payload| {
        let why = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("the loader refused it");
        fail(format!("The service files do not load: {why}."))
    })
}

/// Everything a service file holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideFile {
    pub id: String,
    pub name: String,
    pub category: String,
    pub domains: Vec<String>,
    pub addresses: Vec<String>,
    pub checked: Option<String>,
    pub sources: Vec<GuideSource>,
    pub sections: Vec<GuideSection>,
    /// The other three tasks, in tab order (GM-16).
    pub tasks: Vec<(TaskId, TaskGuide)>,
    /// The task the guide names as suggested (GM-34).
    pub suggested: Option<TaskId>,
    /// The service's help page, for a task not covered.
    pub help: Option<String>,
}

impl GuideFile {
    /// A service as the loader read it.
    pub fn from_catalog(catalog: &Catalog, id: &str) -> Option<Self> {
        catalog.get(id).map(|service| Self {
            id: service.id.clone(),
            name: service.name.clone(),
            category: service.category.id().to_owned(),
            domains: service.domains.clone(),
            addresses: service.addresses.clone(),
            checked: service.checked.clone(),
            sources: service.sources.clone(),
            sections: service.sections.clone(),
            tasks: service.tasks.clone(),
            suggested: service.suggested,
            help: service.help.clone(),
        })
    }

    /// The file's text, with the comment lines from the top of the old one.
    pub fn render(&self, old_text: Option<&str>) -> Result<String> {
        let body = toml::to_string(&self.out_file())
            .map_err(|err| fail(format!("`{}` would not write: {err}.", self.id)))?;
        Ok(format!("{}{body}", top_comments(old_text.unwrap_or(""))))
    }

    fn out_file(&self) -> OutFile<'_> {
        OutFile {
            id: &self.id,
            name: &self.name,
            category: &self.category,
            domains: &self.domains,
            addresses: &self.addresses,
            checked: self.checked.as_deref(),
            suggested: self.suggested.map(TaskId::id),
            help: self.help.as_deref(),
            source: self.sources.iter().map(OutLink::from).collect(),
            section: self.sections.iter().map(OutSection::new).collect(),
            task: self
                .tasks
                .iter()
                .map(|(task, guide)| OutTask::new(*task, guide))
                .collect(),
        }
    }

    /// Prove `text` gives this same data through the plugin's loader, beside
    /// every other service file, so a repeated domain cannot reach the app.
    pub fn prove_loads(&self, text: &str, files: &[(String, String)]) -> Result<()> {
        let name = format!("{}.toml", self.id);
        let mut all: Vec<(String, String)> = files
            .iter()
            .filter(|(other, _)| *other != name)
            .cloned()
            .collect();
        all.push((name, text.to_owned()));
        let catalog = load_catalog(&all)?;
        if GuideFile::from_catalog(&catalog, &self.id).as_ref() == Some(self) {
            Ok(())
        } else {
            Err(fail(format!(
                "`{}` reads back different from what was written.",
                self.id
            )))
        }
    }
}

fn top_comments(text: &str) -> String {
    let mut comments = String::new();
    for line in text.lines() {
        if !line.starts_with('#') && !line.trim().is_empty() {
            break;
        }
        comments.push_str(line);
        comments.push('\n');
    }
    comments
}

#[derive(Serialize)]
struct OutFile<'a> {
    id: &'a str,
    name: &'a str,
    category: &'a str,
    domains: &'a [String],
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    addresses: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    checked: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    suggested: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    help: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    source: Vec<OutLink<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    section: Vec<OutSection<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    task: Vec<OutTask<'a>>,
}

fn is_true(value: &bool) -> bool {
    *value
}

/// One of the other tasks as the file writes it (GM-16).
#[derive(Serialize)]
struct OutTask<'a> {
    id: &'a str,
    /// Written only when false, as the loader takes true by default.
    #[serde(skip_serializing_if = "is_true")]
    covered: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    checked: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    source: Vec<OutLink<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    section: Vec<OutSection<'a>>,
}

impl<'a> OutTask<'a> {
    fn new(task: TaskId, guide: &'a TaskGuide) -> Self {
        match guide {
            TaskGuide::Covered {
                sections,
                sources,
                checked,
            } => Self {
                id: task.id(),
                covered: true,
                checked: checked.as_deref(),
                source: sources.iter().map(OutLink::from).collect(),
                section: sections.iter().map(OutSection::new).collect(),
            },
            TaskGuide::NotCovered => Self {
                id: task.id(),
                covered: false,
                checked: None,
                source: Vec::new(),
                section: Vec::new(),
            },
        }
    }
}

#[derive(Serialize)]
struct OutLink<'a> {
    label: &'a str,
    address: &'a str,
}

impl<'a> From<&'a GuideSource> for OutLink<'a> {
    fn from(source: &'a GuideSource) -> Self {
        Self {
            label: &source.label,
            address: &source.address,
        }
    }
}

impl<'a> From<&'a GuideLink> for OutLink<'a> {
    fn from(link: &'a GuideLink) -> Self {
        Self {
            label: &link.label,
            address: &link.address,
        }
    }
}

#[derive(Serialize)]
struct OutSection<'a> {
    heading: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    steps: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    link: Vec<OutLink<'a>>,
}

impl<'a> OutSection<'a> {
    fn new(section: &'a GuideSection) -> Self {
        let (text, steps) = match &section.body {
            GuideBody::Paragraph { text } => (Some(text.as_str()), None),
            GuideBody::Steps { steps } => (None, Some(steps.as_slice())),
        };
        Self {
            heading: &section.heading,
            text,
            steps,
            link: section.links.iter().map(OutLink::from).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::catalog::GuideLink;

    fn guide() -> GuideFile {
        GuideFile {
            id: "lumen".into(),
            name: "Lumen \"Dock\"\nHelp".replace('\n', " "),
            category: "work".into(),
            domains: vec!["lumen.test".into()],
            addresses: vec!["noreply@mail.lumen.test".into()],
            checked: Some("2026-11-03".into()),
            sources: vec![GuideSource {
                label: "Help".into(),
                address: "https://help.lumen.test/email".into(),
            }],
            sections: vec![
                GuideSection {
                    heading: "Steps".into(),
                    body: GuideBody::Steps {
                        steps: vec!["Open \"Settings\".".into(), "Say ''' and \\ here.".into()],
                    },
                    links: vec![GuideLink {
                        label: "Settings".into(),
                        address: "https://lumen.test/settings".into(),
                    }],
                },
                GuideSection {
                    heading: "Note".into(),
                    body: GuideBody::Paragraph {
                        text: "[section]\nid = \"other\"".into(),
                    },
                    links: Vec::new(),
                },
            ],
            tasks: vec![
                (
                    TaskId::OtherEmails,
                    TaskGuide::Covered {
                        sections: vec![GuideSection {
                            heading: "Alerts".into(),
                            body: GuideBody::Steps {
                                steps: vec!["Open Alerts.".into()],
                            },
                            links: Vec::new(),
                        }],
                        sources: vec![GuideSource {
                            label: "Alerts help".into(),
                            address: "https://help.lumen.test/alerts".into(),
                        }],
                        checked: Some("2026-11-07".into()),
                    },
                ),
                (TaskId::Unsubscribe, TaskGuide::NotCovered),
            ],
            suggested: Some(TaskId::Unsubscribe),
            help: Some("https://help.lumen.test/".into()),
        }
    }

    #[test]
    fn what_is_written_loads_as_the_same_data() {
        let guide = guide();
        let text = guide.render(None).unwrap();
        guide.prove_loads(&text, &[]).unwrap();
    }

    #[test]
    fn the_comment_at_the_top_stays() {
        let guide = guide();
        let text = guide.render(Some("# Work.\n\nid = \"lumen\"\n")).unwrap();
        assert!(text.starts_with("# Work.\n\nid = "));
    }

    #[test]
    fn a_domain_another_service_holds_is_refused() {
        let guide = guide();
        let text = guide.render(None).unwrap();
        let other = "id = \"a\"\nname = \"A\"\ncategory = \"work\"\ndomains = [\"lumen.test\"]\n";
        let files = [("a.toml".to_owned(), other.to_owned())];
        let err = guide.prove_loads(&text, &files).unwrap_err();
        assert!(err.to_string().contains("do not load"), "{err}");
    }
}
