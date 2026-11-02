//! The guide on an open service (GM-16, GM-31, APP-24). Our sections come
//! from the catalog. The user's own guide is sections or one pasted note,
//! stored in `own_guide` with a fingerprint of our sections when they saved
//! it. When our sections no longer match it, "Our guide was updated" shows.

use std::collections::{BTreeMap, BTreeSet};

use dealphabet_plugin_api::rusqlite::{params, OptionalExtension};
use dealphabet_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::services::catalog::{
    is_web_address, Catalog, GuideBody, GuideLink, GuideSection, GuideSource, Service,
};
use crate::services::scan::FoundService;

/// What the user wrote: sections, or one pasted note. Never both (GM-31).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum OwnGuide {
    Sections {
        sections: Vec<GuideSection>,
        /// From a saved proposal. A guide written by hand has none.
        #[serde(default)]
        sources: Vec<GuideSource>,
    },
    Note {
        note: String,
    },
}

/// Which guide a checklist row shows. The row line says "No guide yet" or
/// "Your own guide".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum GuideState {
    Ours,
    Yours,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ServiceGuide {
    pub organization: String,
    /// Our sections. Empty when we have no guide.
    pub shipped: Vec<GuideSection>,
    pub shipped_sources: Vec<GuideSource>,
    /// `YYYY-MM-DD`, when our guide was last checked against its sources.
    pub checked: Option<String>,
    pub own: Option<OwnGuide>,
    /// Our sections changed since the user saved theirs.
    pub ours_updated: bool,
}

/// The shipped service behind a row. An added name matches by name (GM-32).
pub(crate) fn shipped_for<'a>(row: &FoundService, catalog: &'a Catalog) -> Option<&'a Service> {
    if row.added {
        return catalog.named(&row.name);
    }
    let domains: BTreeSet<String> = row.domains.iter().cloned().collect();
    let addresses: BTreeSet<String> = row.addresses.iter().cloned().collect();
    catalog.hit(&row.organization, &domains, &addresses)
}

/// What the open service shows, against the shipped catalog.
pub fn service_guide(ctx: &PluginContext, organization: &str) -> Result<ServiceGuide, PluginError> {
    service_guide_with(ctx, organization, crate::services::catalog::shipped())
}

/// `service_guide` with the catalog passed in, as after a plugin update.
pub fn service_guide_with(
    ctx: &PluginContext,
    organization: &str,
    catalog: &Catalog,
) -> Result<ServiceGuide, PluginError> {
    let service = shipped_service(ctx, organization, catalog)?;
    let shipped = service.map(|s| s.sections.clone()).unwrap_or_default();
    let stored = load(ctx, organization)?;
    let ours_updated = !shipped.is_empty()
        && stored
            .as_ref()
            .is_some_and(|(_, seen)| *seen != fingerprint(&shipped));
    Ok(ServiceGuide {
        organization: organization.to_owned(),
        shipped,
        shipped_sources: service.map(|s| s.sources.clone()).unwrap_or_default(),
        checked: service.and_then(|s| s.checked.clone()),
        own: stored.map(|(guide, _)| guide),
        ours_updated,
    })
}

/// Save the user's guide. Blank sections and buttons are dropped. With
/// nothing left it works like Clear.
pub fn save_guide(
    ctx: &PluginContext,
    organization: &str,
    guide: OwnGuide,
) -> Result<ServiceGuide, PluginError> {
    save_guide_with(
        ctx,
        organization,
        guide,
        crate::services::catalog::shipped(),
    )
}

/// `save_guide` with the catalog passed in.
pub fn save_guide_with(
    ctx: &PluginContext,
    organization: &str,
    guide: OwnGuide,
    catalog: &Catalog,
) -> Result<ServiceGuide, PluginError> {
    let shipped = shipped_sections(ctx, organization, catalog)?;
    let Some(guide) = tidy(guide)? else {
        return clear_guide_with(ctx, organization, catalog);
    };
    let json = serde_json::to_string(&guide).map_err(|err| PluginError::Other(err.to_string()))?;
    let seen = fingerprint(&shipped);
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO own_guide (organization, guide, ours_fingerprint) VALUES (?1, ?2, ?3)
             ON CONFLICT(organization) DO UPDATE
                SET guide = excluded.guide, ours_fingerprint = excluded.ours_fingerprint",
            params![organization, json, seen],
        )?;
        Ok(())
    })?;
    service_guide_with(ctx, organization, catalog)
}

/// Clear and "Use our guide" both remove the user's guide.
pub fn clear_guide(ctx: &PluginContext, organization: &str) -> Result<ServiceGuide, PluginError> {
    clear_guide_with(ctx, organization, crate::services::catalog::shipped())
}

/// `clear_guide` with the catalog passed in.
pub fn clear_guide_with(
    ctx: &PluginContext,
    organization: &str,
    catalog: &Catalog,
) -> Result<ServiceGuide, PluginError> {
    shipped_sections(ctx, organization, catalog)?;
    ctx.with_db(|conn| {
        conn.execute(
            "DELETE FROM own_guide WHERE organization = ?1",
            [organization],
        )?;
        Ok(())
    })?;
    service_guide_with(ctx, organization, catalog)
}

/// The guide each row shows, against the shipped catalog.
pub(crate) fn mark_rows(ctx: &PluginContext, rows: &mut [FoundService]) -> Result<(), PluginError> {
    let own: BTreeSet<String> = ctx.with_db(|conn| {
        let mut stmt = conn.prepare("SELECT organization FROM own_guide")?;
        let keys = stmt.query_map([], |row| row.get::<_, String>(0))?;
        Ok(keys.collect::<Result<_, _>>()?)
    })?;
    let catalog = crate::services::catalog::shipped();
    for row in rows {
        row.guide = if own.contains(&row.organization) {
            GuideState::Yours
        } else if shipped_for(row, catalog).is_some_and(|service| !service.sections.is_empty()) {
            GuideState::Ours
        } else {
            GuideState::None
        };
    }
    Ok(())
}

/// Every own guide by row key, for the export (GM-27).
pub(crate) fn own_guides(ctx: &PluginContext) -> Result<BTreeMap<String, OwnGuide>, PluginError> {
    let rows = ctx.with_db(|conn| {
        let mut stmt = conn.prepare("SELECT organization, guide FROM own_guide")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    })?;
    let mut map = BTreeMap::new();
    for (organization, json) in rows {
        map.insert(organization, parse(&json)?);
    }
    Ok(map)
}

/// What a link is called: its label, or its address when the label is blank.
pub(crate) fn label_or_address(label: &str, address: &str) -> String {
    match label.trim() {
        "" => address.trim().to_owned(),
        label => label.to_owned(),
    }
}

/// A web address for a link button. One typed with no scheme gets
/// `https://`. Any other scheme is refused (GM-31).
pub fn web_address(value: &str) -> Option<String> {
    let value = value.trim();
    if is_web_address(value) {
        return Some(value.to_owned());
    }
    if has_scheme(value) {
        return None;
    }
    let address = format!("https://{value}");
    is_web_address(&address).then_some(address)
}

/// `mailto:` and `javascript:` have a scheme. `chase.com:443/x` does not,
/// because a scheme has no dot.
fn has_scheme(value: &str) -> bool {
    let Some((scheme, _)) = value.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-')
}

/// Drop what is blank from a guide. None when nothing is left.
fn tidy(guide: OwnGuide) -> Result<Option<OwnGuide>, PluginError> {
    match guide {
        OwnGuide::Note { note } => Ok((!note.trim().is_empty()).then_some(OwnGuide::Note { note })),
        OwnGuide::Sections { sections, sources } => {
            let mut kept = Vec::new();
            for section in sections {
                if let Some(section) = tidy_section(section)? {
                    kept.push(section);
                }
            }
            Ok((!kept.is_empty()).then_some(OwnGuide::Sections {
                sections: kept,
                sources: sources
                    .into_iter()
                    .filter(|source| is_web_address(&source.address))
                    .collect(),
            }))
        }
    }
}

/// Trim a section and drop its blank buttons. A bad button address is refused.
fn tidy_section(section: GuideSection) -> Result<Option<GuideSection>, PluginError> {
    let heading = section.heading.trim().to_owned();
    let body = match section.body {
        GuideBody::Paragraph { text } => GuideBody::Paragraph {
            text: text.trim().to_owned(),
        },
        GuideBody::Steps { steps } => GuideBody::Steps {
            steps: steps
                .iter()
                .map(|step| step.trim().to_owned())
                .filter(|step| !step.is_empty())
                .collect(),
        },
    };
    let mut links = Vec::new();
    for link in section.links {
        let label = link.label.trim();
        let typed = link.address.trim();
        if label.is_empty() && typed.is_empty() {
            continue;
        }
        let address = web_address(typed).ok_or_else(|| {
            PluginError::Other(format!("Use a web address for the button `{label}`."))
        })?;
        let label = label_or_address(label, &address);
        links.push(GuideLink { label, address });
    }
    let empty_body = match &body {
        GuideBody::Paragraph { text } => text.is_empty(),
        GuideBody::Steps { steps } => steps.is_empty(),
    };
    if heading.is_empty() && empty_body && links.is_empty() {
        return Ok(None);
    }
    Ok(Some(GuideSection {
        heading,
        body,
        links,
    }))
}

/// Our sections for a row, or none when we have no guide.
fn shipped_sections(
    ctx: &PluginContext,
    organization: &str,
    catalog: &Catalog,
) -> Result<Vec<GuideSection>, PluginError> {
    let service = shipped_service(ctx, organization, catalog)?;
    Ok(service.map(|s| s.sections.clone()).unwrap_or_default())
}

/// The shipped service behind a row on the list.
fn shipped_service<'a>(
    ctx: &PluginContext,
    organization: &str,
    catalog: &'a Catalog,
) -> Result<Option<&'a Service>, PluginError> {
    let row = crate::services::scan::visible_row(ctx, organization)?
        .ok_or_else(|| PluginError::Other(format!("no service `{organization}` on the list")))?;
    Ok(if row.added {
        catalog.named(&row.name)
    } else {
        catalog.hit(organization, &row.domains, &row.addresses)
    })
}

/// The stored guide, with the fingerprint of our sections when it was saved.
fn load(
    ctx: &PluginContext,
    organization: &str,
) -> Result<Option<(OwnGuide, String)>, PluginError> {
    let row: Option<(String, String)> = ctx.with_db(|conn| {
        Ok(conn
            .query_row(
                "SELECT guide, ours_fingerprint FROM own_guide WHERE organization = ?1",
                [organization],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?)
    })?;
    row.map(|(json, seen)| Ok((parse(&json)?, seen)))
        .transpose()
}

/// Read a stored guide.
fn parse(json: &str) -> Result<OwnGuide, PluginError> {
    serde_json::from_str(json).map_err(|err| PluginError::Other(format!("own guide: {err}")))
}

/// FNV-1a over the sections as JSON. The hash is fixed, so a stored value
/// still compares after a Rust or plugin update.
fn fingerprint(sections: &[GuideSection]) -> String {
    let json = serde_json::to_string(sections).unwrap_or_default();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in json.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dealphabet_core::{Core, MemorySecrets};

    use super::*;

    const V1: &str = r#"
id = "first-harbor-bank"
name = "First Harbor Bank"
category = "finance"
domains = ["first-harbor-bank.test"]

[[section]]
heading = "Profile"
text = "Open the profile page. DLPH-OUR-GUIDE-v1-1"

[[section.link]]
label = "Contact info DLPH-LINK-1"
address = "https://help.first-harbor-bank.test/profile/contact"

[[section]]
heading = "Steps"
steps = ["Sign in.", "Open Profile.", "Change the email. DLPH-OUR-GUIDE-v1-2"]
"#;

    fn installed() -> (tempfile::TempDir, Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = Core::open(
            dir.path(),
            vec![Arc::new(crate::DegoogleGmail::new())],
            Arc::new(MemorySecrets::default()),
        )
        .unwrap();
        core.install("degoogle-gmail", &[]).unwrap();
        let ctx = core.context("degoogle-gmail").unwrap();
        ctx.with_db(|conn| {
            conn.execute(
                "INSERT INTO found_service
                    (organization, name, name_rank, count, earliest, latest, kinds, domains, addresses)
                 VALUES ('first-harbor-bank.test', 'First Harbor', 0, 3, NULL, NULL, 'invoice',
                         'first-harbor-bank.test', '')",
                [],
            )?;
            Ok(())
        })
        .unwrap();
        (dir, core)
    }

    fn v1() -> Catalog {
        crate::services::catalog::parse_files(&[("first-harbor-bank.toml", V1)])
    }

    fn v2() -> Catalog {
        let file = V1
            .replace("v1-1", "v2-1")
            .replace("v1-2", "v2-2")
            .replace("\"Change the email.", "\"Save.\", \"Change the email.");
        crate::services::catalog::parse_files(&[("first-harbor-bank.toml", &file)])
    }

    fn mine(marker: &str) -> OwnGuide {
        OwnGuide::Sections {
            sections: vec![GuideSection {
                heading: "Where I changed it".into(),
                body: GuideBody::Paragraph {
                    text: format!("Profile, then Contact. {marker}"),
                },
                links: vec![GuideLink {
                    label: "Mein Profil DLPH-LINK-31".into(),
                    address:
                        "https://help.first-harbor-bank.test/profile/contact,email|new(1)#step%202"
                            .into(),
                }],
            }],
            sources: Vec::new(),
        }
    }

    const ORG: &str = "first-harbor-bank.test";

    #[test]
    fn the_open_service_shows_our_sections_until_the_user_writes_theirs() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        let guide = service_guide_with(&ctx, ORG, &v1()).unwrap();
        assert_eq!(guide.shipped.len(), 2);
        assert!(guide.own.is_none());
        assert!(!guide.ours_updated);

        let saved = save_guide_with(&ctx, ORG, mine("DLPH-OWN-GUIDE-11-S1"), &v1()).unwrap();
        assert_eq!(saved.own, Some(mine("DLPH-OWN-GUIDE-11-S1")));
        assert!(!saved.ours_updated);

        let ours = clear_guide_with(&ctx, ORG, &v1()).unwrap();
        assert!(ours.own.is_none());
        assert_eq!(ours.shipped.len(), 2);
    }

    #[test]
    fn a_newer_guide_shows_the_note_until_the_user_saves_or_uses_ours() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        save_guide_with(&ctx, ORG, mine("DLPH-OWN-GUIDE-11-S1"), &v1()).unwrap();
        assert!(!service_guide_with(&ctx, ORG, &v1()).unwrap().ours_updated);

        let updated = service_guide_with(&ctx, ORG, &v2()).unwrap();
        assert!(updated.ours_updated);
        assert_eq!(updated.own, Some(mine("DLPH-OWN-GUIDE-11-S1")));
        assert!(format!("{:?}", updated.shipped).contains("DLPH-OUR-GUIDE-v2-2"));

        let edited = save_guide_with(&ctx, ORG, mine("DLPH-OWN-GUIDE-11-S2"), &v2()).unwrap();
        assert!(!edited.ours_updated);

        let reverted = service_guide_with(&ctx, ORG, &v1()).unwrap();
        assert!(reverted.ours_updated);
        assert!(!clear_guide_with(&ctx, ORG, &v1()).unwrap().ours_updated);
    }

    #[test]
    fn a_note_replaces_the_sections_and_sections_replace_the_note() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        save_guide_with(&ctx, ORG, mine("DLPH-OWN-GUIDE-12-S1"), &v1()).unwrap();
        let note = OwnGuide::Note {
            note: "=Find \"login\".\r\n# Not a heading DLPH-OWN-GUIDE-12-NOTE".into(),
        };
        assert_eq!(
            save_guide_with(&ctx, ORG, note.clone(), &v1()).unwrap().own,
            Some(note)
        );
        let back = save_guide_with(&ctx, ORG, mine("DLPH-OWN-GUIDE-12-S1"), &v1()).unwrap();
        assert!(!format!("{:?}", back.own).contains("NOTE"));
    }

    #[test]
    fn save_drops_blanks_and_with_nothing_left_works_like_clear() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        let guide = OwnGuide::Sections {
            sections: vec![
                GuideSection {
                    heading: " Steps ".into(),
                    body: GuideBody::Steps {
                        steps: vec![" Sign in. ".into(), "  ".into(), "Save.".into()],
                    },
                    links: vec![
                        GuideLink {
                            label: " ".into(),
                            address: "".into(),
                        },
                        GuideLink {
                            label: "".into(),
                            address: "first-harbor-bank.test/profile".into(),
                        },
                    ],
                },
                GuideSection {
                    heading: "  ".into(),
                    body: GuideBody::Paragraph { text: "\n".into() },
                    links: vec![],
                },
            ],
            sources: Vec::new(),
        };
        let saved = save_guide_with(&ctx, ORG, guide, &v1()).unwrap();
        assert_eq!(
            saved.own,
            Some(OwnGuide::Sections {
                sections: vec![GuideSection {
                    heading: "Steps".into(),
                    body: GuideBody::Steps {
                        steps: vec!["Sign in.".into(), "Save.".into()],
                    },
                    links: vec![GuideLink {
                        label: "https://first-harbor-bank.test/profile".into(),
                        address: "https://first-harbor-bank.test/profile".into(),
                    }],
                }],
                sources: Vec::new(),
            })
        );

        let nothing = OwnGuide::Sections {
            sections: vec![GuideSection {
                heading: "".into(),
                body: GuideBody::Steps { steps: vec![] },
                links: vec![],
            }],
            sources: Vec::new(),
        };
        assert!(save_guide_with(&ctx, ORG, nothing, &v1())
            .unwrap()
            .own
            .is_none());
        let blank_note = OwnGuide::Note { note: " \n".into() };
        save_guide_with(&ctx, ORG, mine("DLPH-OWN-GUIDE-11-S1"), &v1()).unwrap();
        assert!(save_guide_with(&ctx, ORG, blank_note, &v1())
            .unwrap()
            .own
            .is_none());
    }

    #[test]
    fn a_button_that_is_not_a_web_address_is_refused_and_nothing_is_saved() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        for address in [
            "javascript:alert(1)",
            "mailto:a@b.test",
            "file:///etc/passwd",
            "a b",
        ] {
            let guide = OwnGuide::Sections {
                sections: vec![GuideSection {
                    heading: "Profile".into(),
                    body: GuideBody::Paragraph {
                        text: "Open it.".into(),
                    },
                    links: vec![GuideLink {
                        label: "Open".into(),
                        address: address.into(),
                    }],
                }],
                sources: Vec::new(),
            };
            let err = save_guide_with(&ctx, ORG, guide, &v1()).unwrap_err();
            assert!(err.to_string().contains("Use a web address"), "{address}");
        }
        assert!(service_guide_with(&ctx, ORG, &v1()).unwrap().own.is_none());
    }

    #[test]
    fn web_addresses_get_https_and_other_schemes_do_not() {
        assert_eq!(
            web_address(" chase.com/profile ").as_deref(),
            Some("https://chase.com/profile")
        );
        assert_eq!(
            web_address("chase.com:443/x").as_deref(),
            Some("https://chase.com:443/x")
        );
        assert_eq!(
            web_address("http://chase.com").as_deref(),
            Some("http://chase.com")
        );
        assert_eq!(web_address("javascript:alert(1)"), None);
        assert_eq!(web_address(""), None);
    }

    #[test]
    fn a_long_note_survives_as_written() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        let mut note = String::new();
        while note.len() < 100_000 {
            note.push_str("連絡先\tline\r\nnext\n");
        }
        note.push_str("DLPH-OWN-GUIDE-15-NOTE");
        let saved =
            save_guide_with(&ctx, ORG, OwnGuide::Note { note: note.clone() }, &v1()).unwrap();
        assert_eq!(saved.own, Some(OwnGuide::Note { note }));
    }

    #[test]
    fn a_row_not_on_the_list_has_no_guide() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        assert!(service_guide_with(&ctx, "nowhere.test", &v1()).is_err());
        assert!(save_guide_with(&ctx, "nowhere.test", mine("x"), &v1()).is_err());
    }

    #[test]
    fn each_row_says_which_guide_it_shows() {
        let (_dir, core) = installed();
        let ctx = core.context("degoogle-gmail").unwrap();
        ctx.with_db(|conn| {
            conn.execute(
                "INSERT INTO found_service
                    (organization, name, name_rank, count, earliest, latest, kinds, domains, addresses)
                 VALUES ('netflix.com', 'Netflix', 0, 2, NULL, NULL, 'receipt', 'netflix.com', '')",
                [],
            )?;
            Ok(())
        })
        .unwrap();
        let guide = |org: &str| {
            crate::services::scan::status(&ctx, None)
                .unwrap()
                .services
                .into_iter()
                .find(|row| row.organization == org)
                .unwrap()
                .guide
        };
        assert_eq!(guide("netflix.com"), GuideState::Ours);
        assert_eq!(guide(ORG), GuideState::None);
        save_guide(&ctx, ORG, mine("DLPH-OWN-GUIDE-11-S1")).unwrap();
        assert_eq!(guide(ORG), GuideState::Yours);
        clear_guide(&ctx, ORG).unwrap();
        assert_eq!(guide(ORG), GuideState::None);
    }

    #[test]
    fn a_guide_saved_before_sources_still_reads() {
        let old = r#"{"kind":"sections","sections":[]}"#;
        assert_eq!(
            parse(old).unwrap(),
            OwnGuide::Sections {
                sections: Vec::new(),
                sources: Vec::new()
            }
        );
    }

    #[test]
    fn the_fingerprint_is_fixed() {
        assert_eq!(fingerprint(&[]), "09612b07b5ecb5a5");
    }
}
