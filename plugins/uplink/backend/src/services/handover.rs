//! Send to Downlink (GM-33): the checklist's services, offered to the app's
//! hand-over (APP-37). Each item is the shown name and the domains seen for
//! that row. Nothing else goes: no mail, status, category, guide, or address.
//! Sending reads the checklist and changes nothing in it.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::{HandoverItem, PluginContext, PluginError};

use crate::services::checklist::ServiceStatus;
use crate::services::scan::FoundService;

/// The kind the manifest `sends`.
pub const KIND: &str = "services";

/// Every row on the checklist, whatever it is filtered to, in the user's order.
pub fn offer(ctx: &PluginContext, kind: &str) -> Result<Vec<HandoverItem>, PluginError> {
    if kind != KIND {
        return Err(PluginError::Other(format!("Uplink cannot send `{kind}`.")));
    }
    let (mut rows, _) = crate::services::scan::load_visible(ctx)?;
    rows.sort_by(|a, b| {
        (a.group_position, a.position, &a.name).cmp(&(b.group_position, b.position, &b.name))
    });
    Ok(rows.iter().map(item).collect())
}

fn item(row: &FoundService) -> HandoverItem {
    let skipped = row.status == ServiceStatus::Skipped;
    let note = if skipped {
        Some("skipped in Uplink".to_owned())
    } else if row.added {
        Some("you added this".to_owned())
    } else {
        None
    };
    HandoverItem {
        key: row.organization.clone(),
        fields: BTreeMap::from([
            ("name".to_owned(), vec![row.name.clone()]),
            ("domains".to_owned(), domains(row)),
        ]),
        ticked: !skipped,
        note,
    }
}

/// The row's own domain, then the hosts seen for it. A row the user added
/// has no mail behind it, so it has none.
fn domains(row: &FoundService) -> Vec<String> {
    if row.added {
        return Vec::new();
    }
    let mut seen = BTreeSet::new();
    std::iter::once(&row.organization)
        .chain(&row.domains)
        .map(|domain| domain.trim_end_matches('.').to_lowercase())
        .filter(|domain| is_host(domain))
        .filter(|domain| seen.insert(domain.clone()))
        .collect()
}

/// A host name, never an address or anything else seen in a header.
fn is_host(value: &str) -> bool {
    value.contains('.')
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
}

#[cfg(test)]
mod tests {
    use freeorbit_core::Core;

    use super::*;
    use crate::installed;

    fn seed(core: &Core, organization: &str, name: &str, domains: &str) {
        let ctx = core.context(crate::ID).unwrap();
        ctx.with_db(|conn| {
            // The unsubscribe link carries a canary, so the check below
            // shows it is never handed over (GM-16, GM-33).
            let org = crate::services::scan::Org {
                unsubscribe: Some(crate::services::scan::Unsubscribe {
                    link: "https://list.test/u/DLPH-CANARY-unsub".to_owned(),
                    date: "2026-11-03".to_owned(),
                    at: None,
                    off_site: false,
                }),
                ..crate::services::store::test_org(
                    name,
                    3,
                    "invoice",
                    domains,
                    "DLPH-CANARY-a@harbor.test",
                )
            };
            Ok(crate::services::store::seed_scanned(
                conn,
                organization,
                &org,
            )?)
        })
        .unwrap();
    }

    #[test]
    fn each_row_goes_with_its_name_and_domains_only() {
        // GM-33.2, GM-33.3, R-GM-24
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        seed(&core, "harbor.test", "Harbor", "mail.harbor.test");
        seed(&core, "spotify.com", "Spotify", "spotify.com");
        crate::set_status(&ctx, "spotify.com", "skipped").unwrap();
        crate::set_status(&ctx, "harbor.test", "done").unwrap();
        let added = crate::add_service(&ctx, "@Pier 9 | \"North, Dock\"").unwrap();
        let before = crate::services::scan::load_visible(&ctx).unwrap().0;

        let items = offer(&ctx, KIND).unwrap();
        assert_eq!(items.len(), 3);
        let by_key: BTreeMap<_, _> = items.iter().map(|i| (i.key.as_str(), i)).collect();

        let harbor = by_key["harbor.test"];
        assert_eq!(harbor.fields["name"], ["Harbor"]);
        assert_eq!(
            harbor.fields["domains"],
            ["harbor.test", "mail.harbor.test"]
        );
        assert!(harbor.ticked);
        assert_eq!(harbor.fields.len(), 2);

        let spotify = by_key["spotify.com"];
        assert!(!spotify.ticked);
        assert_eq!(spotify.note.as_deref(), Some("skipped in Uplink"));

        let pier = by_key[added.organization.as_str()];
        assert_eq!(pier.fields["name"], ["@Pier 9 | \"North, Dock\""]);
        assert!(pier.fields["domains"].is_empty());
        assert_eq!(pier.note.as_deref(), Some("you added this"));

        let text = format!("{items:?}");
        assert!(!text.contains("DLPH-CANARY"), "{text}");
        assert!(items
            .iter()
            .flat_map(|i| &i.fields["domains"])
            .all(|d| !d.contains('@')));
        assert_eq!(crate::services::scan::load_visible(&ctx).unwrap().0, before);
    }

    #[test]
    fn another_kind_is_refused() {
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        assert!(offer(&ctx, "contacts").is_err());
    }
}
