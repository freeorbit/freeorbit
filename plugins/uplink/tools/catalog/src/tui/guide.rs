//! A service file as a person reads it, for the Review screen.

use freeorbit_uplink::{GuideBody, GuideSection, GuideSource, TaskGuide, TaskId};

use crate::repo::load_catalog;

/// What the Current pane says when there is nothing to compare.
pub const NO_GUIDE: &str = "No guide yet.";

/// The guide in a service file, or a line saying it cannot be shown. Each
/// task is its own part, and the suggested one is marked (GM-16, GM-34).
pub fn readable(id: &str, text: &str) -> String {
    let files = [(format!("{id}.toml"), text.to_owned())];
    let Some(service) = load_catalog(&files).ok().and_then(|c| c.get(id).cloned()) else {
        return "This guide could not be read.".to_owned();
    };
    if service.sections.is_empty() && service.tasks.is_empty() {
        return NO_GUIDE.to_owned();
    }
    let mut out = format!("{}\n", service.name);
    let mark = |task: TaskId| {
        if service.suggested == Some(task) {
            " (suggested)"
        } else {
            ""
        }
    };
    out.push_str(&format!(
        "\n== {}{}\n",
        TaskId::ChangeEmail.label(),
        mark(TaskId::ChangeEmail)
    ));
    if service.sections.is_empty() {
        out.push_str("No guide yet.\n");
    }
    write_guide(&mut out, &service.sections, &service.sources);
    for (task, guide) in &service.tasks {
        out.push_str(&format!("\n== {}{}\n", task.label(), mark(*task)));
        match guide {
            TaskGuide::Covered {
                sections, sources, ..
            } => write_guide(&mut out, sections, sources),
            TaskGuide::NotCovered => out.push_str("Our sources do not cover this.\n"),
        }
    }
    if let Some(help) = &service.help {
        out.push_str(&format!("\nHelp page {help}\n"));
    }
    out
}

fn write_guide(out: &mut String, sections: &[GuideSection], sources: &[GuideSource]) {
    for section in sections {
        out.push_str(&format!("\n{}\n", section.heading));
        match &section.body {
            GuideBody::Paragraph { text } => out.push_str(&format!("{text}\n")),
            GuideBody::Steps { steps } => {
                for (at, step) in steps.iter().enumerate() {
                    out.push_str(&format!("{}. {step}\n", at + 1));
                }
            }
        }
        for link in &section.links {
            out.push_str(&format!("  Link: {} {}\n", link.label, link.address));
        }
    }
    if !sources.is_empty() {
        out.push_str("\nSources\n");
    }
    for source in sources {
        out.push_str(&format!("  {} {}\n", source.label, source.address));
    }
}

#[cfg(test)]
mod tests {
    use super::readable;

    const GUIDE: &str = r#"id = "lumen"
name = "Lumen"
category = "work"
domains = ["lumen.test"]
checked = "2026-11-02"

[[source]]
label = "Help"
address = "https://help.lumen.test/email"

[[section]]
heading = "Change your email"
steps = ["Open settings.", "Save."]
"#;

    #[test]
    fn a_guide_reads_as_numbered_steps_with_its_sources() {
        let text = readable("lumen", GUIDE);
        assert!(text.contains("Change your email\n1. Open settings.\n2. Save."));
        assert!(text.contains("Help https://help.lumen.test/email"));
    }

    #[test]
    fn every_task_shows_with_the_suggested_one_marked() {
        let text = GUIDE.replace(
            "checked = \"2026-11-02\"\n",
            "checked = \"2026-11-02\"\nsuggested = \"unsubscribe\"\n",
        ) + "\n[[task]]\nid = \"unsubscribe\"\ncovered = false\n";
        let shown = readable("lumen", &text);
        assert!(shown.contains("== Change email\n"), "{shown}");
        assert!(
            shown.contains("== Unsubscribe (suggested)\nOur sources do not cover this."),
            "{shown}"
        );
    }

    #[test]
    fn a_bad_file_says_so() {
        assert_eq!(
            readable("lumen", "not toml"),
            "This guide could not be read."
        );
    }
}
