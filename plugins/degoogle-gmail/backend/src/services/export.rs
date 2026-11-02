//! Export the whole checklist (GM-27), in the user's order and whatever the
//! list is filtered to. It holds the service, category, status, whether a
//! shipped guide existed, the user's own guide marked as theirs, and whether
//! the user added it. It never holds the addresses or domains seen in the
//! archive, message text, or secrets.

use std::io::Write;

use dealphabet_plugin_api::{PluginContext, PluginError};

use crate::services::catalog::{GuideBody, GuideSection};
use crate::services::checklist::ServiceStatus;
use crate::services::guide::OwnGuide;
use crate::services::scan::FoundService;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Markdown,
    Csv,
}

impl ExportFormat {
    /// The format with this id.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "markdown" => Some(Self::Markdown),
            "csv" => Some(Self::Csv),
            _ => None,
        }
    }
}

struct Line {
    service: String,
    category: String,
    status: &'static str,
    shipped_guide: bool,
    own: Option<OwnGuide>,
    added: bool,
}

/// The save target the user picked in the export dialog.
pub const TARGET: &str = "checklist-export-file";

/// Write the checklist to the file the user picked under [`TARGET`].
pub fn write_checklist(ctx: &PluginContext, format_id: &str) -> Result<(), PluginError> {
    let text = export_checklist(ctx, format_id)?;
    let mut out = ctx.create_file(TARGET, false)?;
    out.write_all(text.as_bytes())?;
    Ok(())
}

/// The whole checklist as Markdown or CSV (GM-27).
pub fn export_checklist(ctx: &PluginContext, format_id: &str) -> Result<String, PluginError> {
    let format = ExportFormat::parse(format_id)
        .ok_or_else(|| PluginError::Other(format!("no export format `{format_id}`")))?;
    let (mut rows, _) = crate::services::scan::load_visible(ctx)?;
    rows.sort_by(|a, b| {
        (a.group_position, a.position, &a.name).cmp(&(b.group_position, b.position, &b.name))
    });
    let mut own = crate::services::guide::own_guides(ctx)?;
    let lines: Vec<Line> = rows
        .iter()
        .map(|row| line(row, own.remove(&row.organization)))
        .collect();
    Ok(match format {
        ExportFormat::Markdown => markdown(&lines),
        ExportFormat::Csv => csv(&lines),
    })
}

fn line(row: &FoundService, own: Option<OwnGuide>) -> Line {
    let service = crate::services::guide::shipped_for(row, crate::services::catalog::shipped());
    let shipped_guide = service.is_some_and(|service| !service.sections.is_empty());
    Line {
        service: row.name.clone(),
        category: row.category.clone(),
        status: status_label(row.status),
        shipped_guide,
        own,
        added: row.added,
    }
}

/// The count labels on the checklist.
fn status_label(status: ServiceStatus) -> &'static str {
    match status {
        ServiceStatus::Todo => "To do",
        ServiceStatus::Done => "Done",
        ServiceStatus::Unsubscribe => "Unsubscribe",
        ServiceStatus::DeleteAccount => "Delete account",
        ServiceStatus::Skipped => "Skipped",
    }
}

fn yes_no(value: bool) -> &'static str {
    if value {
        "Yes"
    } else {
        "No"
    }
}

fn markdown(lines: &[Line]) -> String {
    let mut out = String::from(
        "# Gmail checklist\n\n\
         Exported from Dealphabet.\n\n\
         | Service | Category | Status | Shipped guide | Your guide | Added by you |\n\
         | --- | --- | --- | --- | --- | --- |\n",
    );
    for line in lines {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            markdown_cell(&line.service),
            markdown_cell(&line.category),
            line.status,
            yes_no(line.shipped_guide),
            yes_no(line.own.is_some()),
            yes_no(line.added),
        ));
    }
    let written: Vec<_> = lines
        .iter()
        .filter_map(|line| line.own.as_ref().map(|own| (&line.service, own)))
        .collect();
    if !written.is_empty() {
        out.push_str("\n## Your guides\n\nYou wrote these in Dealphabet.\n");
        for (service, own) in written {
            out.push_str(&format!("\n### {}\n", markdown_text(service)));
            match own {
                OwnGuide::Note { note } => {
                    out.push('\n');
                    out.push_str(&markdown_lines(note));
                    out.push('\n');
                }
                OwnGuide::Sections { sections, sources } => {
                    for section in sections {
                        markdown_section(&mut out, section);
                    }
                    if !sources.is_empty() {
                        out.push_str("\n#### Sources for the first version\n\n");
                    }
                    for source in sources {
                        markdown_link(&mut out, &source.label, &source.address);
                    }
                }
            }
        }
    }
    out
}

fn markdown_section(out: &mut String, section: &GuideSection) {
    if !section.heading.is_empty() {
        out.push_str(&format!("\n#### {}\n", markdown_text(&section.heading)));
    }
    match &section.body {
        GuideBody::Paragraph { text } if !text.is_empty() => {
            out.push('\n');
            out.push_str(&markdown_lines(text));
            out.push('\n');
        }
        GuideBody::Paragraph { .. } => {}
        GuideBody::Steps { steps } => {
            out.push('\n');
            for (n, step) in steps.iter().enumerate() {
                out.push_str(&format!("{}. {}\n", n + 1, markdown_text(step)));
            }
        }
    }
    if !section.links.is_empty() {
        out.push('\n');
        for link in &section.links {
            markdown_link(out, &link.label, &link.address);
        }
    }
}

fn markdown_link(out: &mut String, label: &str, address: &str) {
    out.push_str(&format!(
        "- [{}](<{}>)\n",
        markdown_text(label),
        address.replace('<', "%3C").replace('>', "%3E"),
    ));
}

/// A table cell: the same escaping as other text, with no bare pipe.
fn markdown_cell(value: &str) -> String {
    let text = markdown_text(value);
    let mut cell = String::with_capacity(text.len());
    let mut escaped = false;
    for c in text.chars() {
        if c == '|' && !escaped {
            cell.push('\\');
        }
        escaped = c == '\\' && !escaped;
        cell.push(c);
    }
    cell
}

/// One line escaped so CommonMark reads it back as written: emphasis, code,
/// links, tables, and entities anywhere, and a heading, list, quote, or
/// rule at the start. Other punctuation stays readable.
fn markdown_text(value: &str) -> String {
    let value = value.replace(['\r', '\n'], " ");
    let body = value.trim_start();
    let mut out = String::with_capacity(value.len() + 8);
    out.push_str(&value[..value.len() - body.len()]);
    let digits = body.chars().take_while(char::is_ascii_digit).count();
    for (i, c) in body.chars().enumerate() {
        let at_start = i == 0 && matches!(c, '#' | '-' | '+' | '=' | '>');
        let after_number = digits > 0 && i == digits && matches!(c, '.' | ')');
        if at_start
            || after_number
            || matches!(
                c,
                '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '|' | '~' | '&'
            )
        {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Lines kept apart with hard breaks, inside one paragraph.
fn markdown_lines(value: &str) -> String {
    value
        .lines()
        .map(markdown_text)
        .collect::<Vec<_>>()
        .join("\\\n")
}

fn csv(lines: &[Line]) -> String {
    let mut out = String::from(
        "Service,Category,Status,Shipped guide,Your guide,Added by you,Your guide text\r\n",
    );
    for line in lines {
        out.push_str(&format!(
            "{},{},{},{},{},{},{}\r\n",
            csv_cell(&line.service),
            csv_cell(&line.category),
            line.status,
            yes_no(line.shipped_guide),
            yes_no(line.own.is_some()),
            yes_no(line.added),
            csv_cell(&line.own.as_ref().map(plain_text).unwrap_or_default()),
        ));
    }
    out
}

/// The user's guide as plain text for one cell: headings, numbered steps,
/// and each button as its label and address.
fn plain_text(own: &OwnGuide) -> String {
    match own {
        OwnGuide::Note { note } => note.clone(),
        OwnGuide::Sections { sections, sources } => sections
            .iter()
            .map(|section| {
                let mut lines = Vec::new();
                if !section.heading.is_empty() {
                    lines.push(section.heading.clone());
                }
                match &section.body {
                    GuideBody::Paragraph { text } if !text.is_empty() => lines.push(text.clone()),
                    GuideBody::Paragraph { .. } => {}
                    GuideBody::Steps { steps } => {
                        for (n, step) in steps.iter().enumerate() {
                            lines.push(format!("{}. {step}", n + 1));
                        }
                    }
                }
                for link in &section.links {
                    lines.push(format!("{}: {}", link.label, link.address));
                }
                lines.join("\n")
            })
            .chain((!sources.is_empty()).then(|| {
                let lines = sources
                    .iter()
                    .map(|source| format!("{}: {}", source.label, source.address));
                std::iter::once("Sources for the first version".to_owned())
                    .chain(lines)
                    .collect::<Vec<_>>()
                    .join("\n")
            }))
            .collect::<Vec<_>>()
            .join("\n\n"),
    }
}

/// A name comes from mail headers or the user, so a leading formula
/// character is defused before a spreadsheet opens the file. Everything
/// else reads back unchanged under RFC 4180.
fn csv_cell(value: &str) -> String {
    let mut value = value.to_owned();
    if value.starts_with(['=', '+', '-', '@', '\t']) {
        value.insert(0, '\'');
    }
    if value.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dealphabet_core::{Core, MemorySecrets};
    use dealphabet_plugin_api::rusqlite::params;

    use super::*;

    fn installed() -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = Core::open(
            dir.path(),
            vec![Arc::new(crate::DegoogleGmail::new())],
            Arc::new(MemorySecrets::default()),
        )
        .unwrap();
        core.install("degoogle-gmail", &[]).unwrap();
        (dir, core)
    }

    fn seed(core: &Core, organization: &str, name: &str, kinds: &str, addresses: &str) {
        let ctx = core.context("degoogle-gmail").unwrap();
        ctx.with_db(|conn| {
            conn.execute(
                "INSERT INTO found_service
                    (organization, name, name_rank, count, earliest, latest, kinds, domains, addresses)
                 VALUES (?1, ?2, 0, 3, NULL, NULL, ?3, ?1, ?4)",
                params![organization, name, kinds, addresses],
            )?;
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn both_formats_hold_every_row_and_no_addresses() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        seed(
            &core,
            "netflix.com",
            "Netflix",
            "subscription",
            "info@netflix.com",
        );
        seed(
            &core,
            "harbor.test",
            "=Harbor, \"Co\" | Ltd",
            "invoice",
            "DLPH-CANARY-x@harbor.test",
        );
        crate::set_status(&ctx, "harbor.test", "done").unwrap();
        crate::services::checklist::add_service(&ctx, "Lumen Ferry").unwrap();
        crate::services::checklist::add_service(&ctx, " spotify ").unwrap();

        let md = export_checklist(&ctx, "markdown").unwrap();
        assert!(md.contains("| Netflix | Subscriptions | To do | Yes | No | No |"));
        assert!(md.contains("| \\=Harbor, \"Co\" \\| Ltd | Finance | Done | No | No | No |"));
        assert!(md.contains("| Lumen Ferry | Unsorted | To do | No | No | Yes |"));
        assert!(md.contains("| spotify | Unsorted | To do | No | No | Yes |"));

        let csv = export_checklist(&ctx, "csv").unwrap();
        assert_eq!(csv.lines().count(), 5);
        assert!(csv.contains("\"'=Harbor, \"\"Co\"\" | Ltd\",Finance,Done,No,No,No,\r\n"));
        assert!(csv.contains("Lumen Ferry,Unsorted,To do,No,No,Yes,\r\n"));

        for text in [&md, &csv] {
            assert!(!text.contains("DLPH-CANARY"));
            assert!(!text.contains('@'));
            assert!(!text.contains("harbor.test"));
        }
        assert!(export_checklist(&ctx, "pdf").is_err());
    }

    #[test]
    fn a_csv_cell_keeps_line_breaks_and_quotes_inside_quotes() {
        assert_eq!(csv_cell("Two\nlines"), "\"Two\nlines\"");
        assert_eq!(csv_cell("Say \"hi\""), "\"Say \"\"hi\"\"\"");
        assert_eq!(csv_cell("@home"), "'@home");
        assert_eq!(csv_cell("Plain"), "Plain");
    }

    #[test]
    fn an_added_name_with_a_shipped_guide_says_so_and_stays_unsorted() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        crate::services::checklist::add_service(&ctx, " NETFLIX ").unwrap();
        let csv = export_checklist(&ctx, "csv").unwrap();
        assert!(csv.contains("NETFLIX,Unsorted,To do,Yes,No,Yes,\r\n"));
    }

    #[test]
    fn the_users_guides_are_in_both_formats_and_marked_as_theirs() {
        use crate::services::catalog::{GuideBody, GuideLink, GuideSection};

        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        seed(
            &core,
            "first-harbor-bank.test",
            "First Harbor",
            "invoice",
            "",
        );
        crate::services::checklist::add_service(&ctx, "Bright Loom").unwrap();
        let sections = OwnGuide::Sections {
            sections: vec![
                GuideSection {
                    heading: "-Where I changed it".into(),
                    body: GuideBody::Paragraph {
                        text: "Open *Profile*, then `Contact`. DLPH-OWN-GUIDE-4-S1".into(),
                    },
                    links: vec![GuideLink {
                        label: "Help | *FAQ*, \"email\" DLPH-LINK-24".into(),
                        address: "https://help.first-harbor-bank.test/profile/contact,email|new(1)#step%202".into(),
                    }],
                },
                GuideSection {
                    heading: "My steps".into(),
                    body: GuideBody::Steps {
                        steps: vec!["Sign in. DLPH-OWN-GUIDE-4-S2".into(), "# Save.".into()],
                    },
                    links: vec![],
                },
            ],
            sources: Vec::new(),
        };
        crate::services::guide::save_guide(&ctx, "first-harbor-bank.test", sections).unwrap();
        crate::services::guide::save_guide(
            &ctx,
            "added:bright loom",
            OwnGuide::Note {
                note: "=Find \"login\", then change email.\n# Not a heading DLPH-OWN-GUIDE-2-NOTE"
                    .into(),
            },
        )
        .unwrap();

        let md = export_checklist(&ctx, "markdown").unwrap();
        assert!(md.contains("| First Harbor | Finance | To do | No | Yes | No |"));
        assert!(md.contains("| Bright Loom | Unsorted | To do | No | Yes | Yes |"));
        assert!(md.contains("## Your guides\n\nYou wrote these in Dealphabet.\n"));
        assert!(md.contains("\n#### \\-Where I changed it\n"));
        assert!(md.contains("Open \\*Profile\\*, then \\`Contact\\`. DLPH-OWN-GUIDE-4-S1"));
        assert!(md.contains("1. Sign in. DLPH-OWN-GUIDE-4-S2\n2. \\# Save.\n"));
        assert!(md.contains(
            "- [Help \\| \\*FAQ\\*, \"email\" DLPH-LINK-24](<https://help.first-harbor-bank.test/profile/contact,email|new(1)#step%202>)"
        ));
        assert!(md.contains("\\=Find \"login\", then change email.\\\n\\# Not a heading"));

        let csv = export_checklist(&ctx, "csv").unwrap();
        assert!(csv.starts_with(
            "Service,Category,Status,Shipped guide,Your guide,Added by you,Your guide text\r\n"
        ));
        assert!(csv.contains(
            "First Harbor,Finance,To do,No,Yes,No,\"'-Where I changed it\nOpen *Profile*, then `Contact`. DLPH-OWN-GUIDE-4-S1\n\
             Help | *FAQ*, \"\"email\"\" DLPH-LINK-24: https://help.first-harbor-bank.test/profile/contact,email|new(1)#step%202\n\n\
             My steps\n1. Sign in. DLPH-OWN-GUIDE-4-S2\n2. # Save.\"\r\n"
        ));
        assert!(csv.contains(
            "Bright Loom,Unsorted,To do,No,Yes,Yes,\"'=Find \"\"login\"\", then change email.\n# Not a heading DLPH-OWN-GUIDE-2-NOTE\"\r\n"
        ));

        crate::services::checklist::remove_service(&ctx, "added:bright loom").unwrap();
        crate::services::guide::clear_guide(&ctx, "first-harbor-bank.test").unwrap();
        let md = export_checklist(&ctx, "markdown").unwrap();
        assert!(!md.contains("DLPH-OWN-GUIDE") && !md.contains("Your guides"));
    }

    #[test]
    fn the_export_follows_the_users_order_not_a_filter() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        seed(&core, "first-harbor.test", "First Harbor", "invoice", "");
        seed(&core, "streamy.test", "Streamy", "subscription", "");
        crate::set_status(&ctx, "first-harbor.test", "done").unwrap();
        crate::move_category(&ctx, "subscriptions", "earlier").unwrap();
        let csv = export_checklist(&ctx, "csv").unwrap();
        let names: Vec<&str> = csv
            .lines()
            .skip(1)
            .map(|line| line.split(',').next().unwrap())
            .collect();
        assert_eq!(names, vec!["Streamy", "First Harbor"]);
    }

    #[test]
    fn writes_only_to_the_picked_save_target() {
        let (dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        assert!(write_checklist(&ctx, "csv").is_err());
        let path = dir.path().join("checklist.csv");
        core.note_save_target("degoogle-gmail", TARGET, &path, false)
            .unwrap();
        write_checklist(&ctx, "csv").unwrap();
        let written = std::fs::read_to_string(&path).unwrap();
        assert_eq!(written, export_checklist(&ctx, "csv").unwrap());
    }
}
