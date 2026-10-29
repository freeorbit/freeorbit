//! Export the whole checklist (GM-27), in the user's order and whatever the
//! list is filtered to. It holds the service, category, status, whether a
//! shipped guide existed, and whether the user added it. It never holds the
//! addresses or domains seen in the archive, message text, or secrets.

use std::collections::BTreeSet;

use dealphabet_plugin_api::{PluginContext, PluginError};

use crate::checklist::ServiceStatus;
use crate::scan::FoundService;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Markdown,
    Csv,
}

impl ExportFormat {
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
    added: bool,
}

pub fn export_checklist(ctx: &PluginContext, format_id: &str) -> Result<String, PluginError> {
    let format = ExportFormat::parse(format_id)
        .ok_or_else(|| PluginError::Other(format!("no export format `{format_id}`")))?;
    let (mut rows, _) = crate::scan::load_visible(ctx)?;
    rows.sort_by(|a, b| {
        (a.group_position, a.position, &a.name).cmp(&(b.group_position, b.position, &b.name))
    });
    let lines: Vec<Line> = rows.iter().map(line).collect();
    Ok(match format {
        ExportFormat::Markdown => markdown(&lines),
        ExportFormat::Csv => csv(&lines),
    })
}

fn line(row: &FoundService) -> Line {
    let domains: BTreeSet<String> = row.domains.iter().cloned().collect();
    let addresses: BTreeSet<String> = row.addresses.iter().cloned().collect();
    let catalog = crate::catalog::shipped();
    let service = if row.added {
        catalog.named(&row.name)
    } else {
        catalog.hit(&row.organization, &domains, &addresses)
    };
    let shipped_guide = service.is_some_and(|service| !service.sections.is_empty());
    Line {
        service: row.name.clone(),
        category: row.category.clone(),
        status: status_label(row.status),
        shipped_guide,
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
         | Service | Category | Status | Shipped guide | Added by you |\n\
         | --- | --- | --- | --- | --- |\n",
    );
    for line in lines {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            markdown_cell(&line.service),
            markdown_cell(&line.category),
            line.status,
            yes_no(line.shipped_guide),
            yes_no(line.added),
        ));
    }
    out
}

fn markdown_cell(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('|', "\\|")
        .replace(['\r', '\n'], " ")
}

fn csv(lines: &[Line]) -> String {
    let mut out = String::from("Service,Category,Status,Shipped guide,Added by you\r\n");
    for line in lines {
        out.push_str(&format!(
            "{},{},{},{},{}\r\n",
            csv_cell(&line.service),
            csv_cell(&line.category),
            line.status,
            yes_no(line.shipped_guide),
            yes_no(line.added),
        ));
    }
    out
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
        crate::checklist::add_service(&ctx, "Lumen Ferry").unwrap();
        crate::checklist::add_service(&ctx, " spotify ").unwrap();

        let md = export_checklist(&ctx, "markdown").unwrap();
        assert!(md.contains("| Netflix | Subscriptions | To do | Yes | No |"));
        assert!(md.contains("| =Harbor, \"Co\" \\| Ltd | Finance | Done | No | No |"));
        assert!(md.contains("| Lumen Ferry | Unsorted | To do | No | Yes |"));
        assert!(md.contains("| spotify | Unsorted | To do | No | Yes |"));

        let csv = export_checklist(&ctx, "csv").unwrap();
        assert_eq!(csv.lines().count(), 5);
        assert!(csv.contains("\"'=Harbor, \"\"Co\"\" | Ltd\",Finance,Done,No,No"));
        assert!(csv.contains("Lumen Ferry,Unsorted,To do,No,Yes"));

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
        crate::checklist::add_service(&ctx, " NETFLIX ").unwrap();
        let csv = export_checklist(&ctx, "csv").unwrap();
        assert!(csv.contains("NETFLIX,Unsorted,To do,Yes,Yes"));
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
}
