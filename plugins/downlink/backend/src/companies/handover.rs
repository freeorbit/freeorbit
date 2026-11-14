//! Services from Uplink (DR-05), taken through the app's hand-over (APP-37).
//! Each arrives as a company, not started. One that matches the shipped list,
//! by registered domain first and by name only when no domain matches, takes
//! that company's contact. One that matches nothing has no contact and asks
//! for one. A company already on the list is not added again. Only the name
//! and the domains are kept: Downlink never reads Uplink.

use std::collections::{HashMap, HashSet};

use freeorbit_plugin_api::rusqlite::{params, OptionalExtension};
use freeorbit_plugin_api::{HandoverFields, HandoverReceipt, PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use super::list::{CompanyList, ListedCompany};
use super::{fold, host, registered, Existing, Skipped};
use crate::dates::Date;

/// The kind the manifest `receives`.
pub const KIND: &str = "services";

/// The one plugin services come from.
pub const FROM: &str = "uplink";

/// A name longer than this is cut, so a stray payload cannot fill the page.
const MAX_NAME: usize = 200;

/// A service with more domains than this keeps the first ones.
const MAX_DOMAINS: usize = 20;

/// The last hand-over, for the line on the companies page (DR-05).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Handover {
    /// The day it arrived, `YYYY-MM-DD`.
    pub received: String,
    /// How many services came.
    pub sent: u32,
    pub added: u32,
    /// How many were already on the list.
    pub already: u32,
}

/// One service as it arrived: a name, and domains in lower case.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Service {
    name: String,
    domains: Vec<String>,
}

/// Take services from Uplink, against the shipped list.
pub fn receive(
    ctx: &PluginContext,
    kind: &str,
    from: &str,
    day: &str,
    items: &[HandoverFields],
) -> Result<HandoverReceipt, PluginError> {
    let list = ctx.with_db(|conn| Ok(super::list::current(conn)))?;
    receive_with(ctx, &list, kind, from, day, items)
}

/// Take services from Uplink, against `list`.
pub(crate) fn receive_with(
    ctx: &PluginContext,
    list: &CompanyList,
    kind: &str,
    from: &str,
    day: &str,
    items: &[HandoverFields],
) -> Result<HandoverReceipt, PluginError> {
    if kind != KIND || from != FROM {
        return Err(PluginError::Other(
            "Downlink takes only services, from Uplink.".into(),
        ));
    }
    let day: Date = day
        .parse()
        .map_err(|_| PluginError::Other("That date is not a day.".into()))?;
    let services: Vec<Service> = items.iter().filter_map(service).collect();
    let index = Index::new(list);
    ctx.with_db(|conn| {
        let tx = conn.unchecked_transaction()?;
        let mut existing = Existing::read(&tx)?;
        let skipped = Skipped::read(&tx)?;
        let mut receipt = HandoverReceipt::default();
        for service in &services {
            // A service the user removed before is not added back (DR-05).
            if skipped.has(&service.name, &service.domains) {
                continue;
            }
            let matched = index.find(service);
            let slug = matched.map(|company| company.slug.as_str());
            if existing.has(&service.name, slug, &service.domains) {
                receipt.already += 1;
                continue;
            }
            existing.add(&service.name, slug, &service.domains);
            let domains = service.domains.join("\n");
            match matched {
                Some(company) => {
                    tx.execute(
                        "INSERT INTO company
                            (name, email, form, postal, origin, slug, checked, domains, added)
                         VALUES (?1, ?2, ?3, ?4, 'uplink', ?5, ?6, ?7, ?8)",
                        params![
                            service.name,
                            company.email,
                            company.form,
                            company.postal,
                            company.slug,
                            list.imported,
                            domains,
                            day.to_string()
                        ],
                    )?;
                }
                None => {
                    tx.execute(
                        "INSERT INTO company (name, origin, domains, added)
                         VALUES (?1, 'uplink', ?2, ?3)",
                        params![service.name, domains, day.to_string()],
                    )?;
                }
            }
            receipt.added += 1;
        }
        tx.execute(
            "INSERT INTO handover (received, sent, added, already) VALUES (?1, ?2, ?3, ?4)",
            params![
                day.to_string(),
                services.len() as u32,
                receipt.added,
                receipt.already
            ],
        )?;
        tx.commit()?;
        Ok(receipt)
    })
}

/// The last hand-over, if there was one.
pub fn last(ctx: &PluginContext) -> Result<Option<Handover>, PluginError> {
    ctx.with_db(|conn| {
        Ok(conn
            .query_row(
                "SELECT received, sent, added, already FROM handover ORDER BY id DESC LIMIT 1",
                [],
                |row| {
                    Ok(Handover {
                        received: row.get(0)?,
                        sent: row.get(1)?,
                        added: row.get(2)?,
                        already: row.get(3)?,
                    })
                },
            )
            .optional()?)
    })
}

/// The name and domains of one item. Any other field is dropped. An item
/// with no name is dropped.
fn service(item: &HandoverFields) -> Option<Service> {
    let name: String = item
        .get("name")?
        .first()?
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME)
        .collect();
    if name.is_empty() {
        return None;
    }
    let mut seen = HashSet::new();
    let domains = item
        .get("domains")
        .into_iter()
        .flatten()
        .filter_map(|domain| host(domain))
        .filter(|domain| seen.insert(domain.clone()))
        .take(MAX_DOMAINS)
        .collect();
    Some(Service { name, domains })
}

/// The shipped list by registered domain and by folded name.
struct Index<'a> {
    by_domain: HashMap<String, &'a ListedCompany>,
    by_name: HashMap<String, &'a ListedCompany>,
}

impl<'a> Index<'a> {
    fn new(list: &'a CompanyList) -> Self {
        let (mut by_domain, mut by_name) = (HashMap::new(), HashMap::new());
        for company in &list.companies {
            if let Some(web) = company.web.as_deref().and_then(web_host) {
                by_domain.entry(registered(&web)).or_insert(company);
            }
            for name in std::iter::once(&company.name).chain(&company.runs) {
                by_name.entry(fold(name.trim())).or_insert(company);
            }
        }
        Self { by_domain, by_name }
    }

    /// A domain match first. A name match counts only when no domain matches.
    fn find(&self, service: &Service) -> Option<&'a ListedCompany> {
        service
            .domains
            .iter()
            .find_map(|domain| self.by_domain.get(&registered(domain)).copied())
            .or_else(|| self.by_name.get(&fold(&service.name)).copied())
    }
}

/// The host of a list entry's web address, in its `xn--` form.
fn web_host(web: &str) -> Option<String> {
    let url = url::Url::parse(web).ok()?;
    Some(url.host_str()?.to_lowercase())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::companies::list::parse;
    use crate::{installed, my_companies, Origin, ID};

    const DAY: &str = "2026-11-04";

    /// A small list with the entries the DS-DR-5 fixtures need.
    fn list() -> CompanyList {
        let entries = [
            ("amazon", "Amazon", "https://www.amazon.co.uk"),
            (
                "bright-kettle",
                "Bright Kettle",
                "https://brightkettle.test",
            ),
            ("buecher", "Bücherregal", "https://bücher.test"),
            ("deliveroo", "Deliveroo", "https://deliveroo.example.org"),
            ("github", "GitHub", "https://github.com"),
            ("netflix", "Netflix", "https://www.netflix.com"),
            ("spotify", "Spotify", "https://www.spotify.com"),
            ("tesco", "Tesco", "https://www.tesco.com"),
        ];
        let mut text = String::from("source = \"s\"\ncommit = \"c\"\nimported = \"2026-11-05\"\n");
        for (slug, name, web) in entries {
            text.push_str(&format!(
                "[[company]]\nslug = \"{slug}\"\nname = \"{name}\"\nemail = \"privacy@{slug}.test\"\nweb = \"{web}\"\ncountries = [\"ALL\"]\n"
            ));
        }
        parse(&text).unwrap()
    }

    fn item(name: &str, domains: &[&str]) -> HandoverFields {
        BTreeMap::from([
            ("name".to_owned(), vec![name.to_owned()]),
            (
                "domains".to_owned(),
                domains.iter().map(|d| d.to_string()).collect(),
            ),
        ])
    }

    /// The company of this name, with its slug.
    fn slug_of(ctx: &PluginContext, name: &str) -> Option<String> {
        ctx.with_db(|conn| {
            Ok(
                conn.query_row("SELECT slug FROM company WHERE name = ?1", [name], |row| {
                    row.get::<_, Option<String>>(0)
                })?,
            )
        })
        .unwrap()
    }

    /// The `uplink-domains` and `uplink-service-name` input classes of the
    /// test data's formats.md (DR-05, R-DR-50, R-DR-58, R-DR-66, R-DR-87): each row is one
    /// service as it arrives, and the name and domains it is read as. None is
    /// a service that is skipped.
    #[test]
    fn each_uplink_service_class_is_read_as_its_row_says() {
        // C-DR-60
        let usable =
            |n: usize| -> Vec<String> { (1..=n).map(|i| format!("d{i:02}.many.test")).collect() };
        let with_tamarind = |n: usize| -> Vec<String> {
            let mut all = usable(n);
            all[20] = "tamarind.test".into();
            all
        };
        let unusable = [
            "",
            " ",
            "https://netflix.com/account",
            "192.0.2.7",
            "privacy@netflix.com",
        ];
        let long: String = "Fennimore Long Name ☕ نور "
            .chars()
            .cycle()
            .take(5000)
            .collect();
        let named = |name: &str, domains: Vec<String>| {
            Some(Service {
                name: name.into(),
                domains,
            })
        };
        let strings =
            |values: &[&str]| -> Vec<String> { values.iter().map(|v| v.to_string()).collect() };
        let rows: Vec<(&str, HandoverFields, Option<Service>)> = vec![
            (
                "uplink-domains / Unusable entries",
                BTreeMap::from([
                    ("name".into(), strings(&["Netflix"])),
                    (
                        "domains".into(),
                        [strings(&unusable), strings(&["netflix.com"])].concat(),
                    ),
                ]),
                named("Netflix", strings(&["netflix.com"])),
            ),
            (
                "uplink-domains / Repeats",
                item("Netflix", &["netflix.com", "netflix.com", "netflix.com."]),
                named("Netflix", strings(&["netflix.com"])),
            ),
            (
                "uplink-domains / At the limit",
                BTreeMap::from([
                    ("name".into(), strings(&["Many"])),
                    ("domains".into(), usable(20)),
                ]),
                named("Many", usable(20)),
            ),
            (
                "uplink-domains / At the limit",
                BTreeMap::from([
                    ("name".into(), strings(&["Many"])),
                    ("domains".into(), [strings(&unusable), usable(20)].concat()),
                ]),
                named("Many", usable(20)),
            ),
            (
                "uplink-domains / Past the limit",
                BTreeMap::from([
                    ("name".into(), strings(&["Many"])),
                    ("domains".into(), with_tamarind(21)),
                ]),
                named("Many", usable(20)),
            ),
            (
                "uplink-domains / Past the limit",
                BTreeMap::from([
                    ("name".into(), strings(&["Many"])),
                    ("domains".into(), with_tamarind(50)),
                ]),
                named("Many", usable(20)),
            ),
            (
                "uplink-domains / None left",
                item("No Domains Ltd", &[]),
                named("No Domains Ltd", vec![]),
            ),
            (
                "uplink-domains / None left",
                BTreeMap::from([
                    ("name".into(), strings(&["No Domains Ltd"])),
                    ("domains".into(), strings(&unusable)),
                ]),
                named("No Domains Ltd", vec![]),
            ),
            (
                "uplink-service-name / Empty",
                BTreeMap::from([("domains".into(), strings(&["nameless.test"]))]),
                None,
            ),
            (
                "uplink-service-name / Empty",
                item("", &["nameless.test"]),
                None,
            ),
            (
                "uplink-service-name / Empty",
                item("   ", &["nameless.test"]),
                None,
            ),
            (
                "uplink-service-name / Long",
                item(&format!("\u{7}{long}"), &["longname.test"]),
                named(
                    &long.chars().take(MAX_NAME).collect::<String>(),
                    strings(&["longname.test"]),
                ),
            ),
            (
                "uplink-service-name / Text that could act",
                item(
                    "Bu\u{308}cher \u{202e}ekiP ☕ <img src=x> [x](javascript:alert(1))",
                    &["act.test"],
                ),
                named(
                    "Bu\u{308}cher \u{202e}ekiP ☕ <img src=x> [x](javascript:alert(1))",
                    strings(&["act.test"]),
                ),
            ),
        ];
        for (class, fields, want) in rows {
            assert_eq!(service(&fields), want, "{class}");
        }
    }

    #[test]
    fn each_service_matches_by_registered_domain_then_by_name() {
        // C-DR-60, C-DR-63, C-DR-68, R-DR-44, R-DR-45
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let items = [
            item("Netflix", &["netflix.com"]),                    // U1
            item("SPOTIFY AB", &["Spotify.com"]),                 // U2
            item("GitHub", &["mail.github.com"]),                 // U3
            item("Bücherregal", &["xn--bcher-kva.test"]),         // U4
            item("Nameless", &[]),                                // U6
            item("Deliveroo", &["tesco.com"]),                    // U8
            item("Amazon UK", &["mail.amazon.co.uk"]),            // U9
            item("eBay", &["ebay.co.uk"]),                        // U10
            item("Not Bright Kettle", &["notbrightkettle.test"]), // U11
        ];
        let receipt = receive_with(&ctx, &list(), KIND, FROM, DAY, &items).unwrap();
        assert_eq!(
            receipt,
            HandoverReceipt {
                added: 9,
                already: 0
            }
        );
        let expect = [
            ("Netflix", Some("netflix")),
            ("SPOTIFY AB", Some("spotify")),
            ("GitHub", Some("github")),
            ("Bücherregal", Some("buecher")),
            ("Nameless", None),
            ("Deliveroo", Some("tesco")),
            ("Amazon UK", Some("amazon")),
            ("eBay", None),
            ("Not Bright Kettle", None),
        ];
        for (name, slug) in expect {
            assert_eq!(slug_of(&ctx, name).as_deref(), slug, "{name}");
        }
        let mine = my_companies(&ctx).unwrap();
        assert!(mine.iter().all(|company| company.origin == Origin::Uplink));
        // A matched one takes the list's contact and cannot be edited; one
        // that matched nothing can, to add its contact.
        let github = mine.iter().find(|c| c.name == "GitHub").unwrap();
        assert!(github.matched && !github.editable);
        let tesco = mine.iter().find(|c| c.name == "Deliveroo").unwrap();
        assert_eq!(tesco.contact.email.as_deref(), Some("privacy@tesco.test"));
        let ebay = mine.iter().find(|c| c.name == "eBay").unwrap();
        assert_eq!(ebay.contact, crate::Contact::default());
        assert!(!ebay.matched && ebay.editable);
    }

    #[test]
    fn a_name_matches_only_when_no_domain_does() {
        // C-DR-63
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        // U5, on its own.
        receive_with(
            &ctx,
            &list(),
            KIND,
            FROM,
            DAY,
            &[item("Netflix", &["netflix.test"])],
        )
        .unwrap();
        assert_eq!(slug_of(&ctx, "Netflix").as_deref(), Some("netflix"));
    }

    #[test]
    fn a_company_already_here_or_twice_in_one_payload_is_added_once() {
        // C-DR-78, R-DR-65
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let own = crate::OwnCompany {
            name: "Bright Kettle".into(),
            email: "privacy@brightkettle.test".into(),
            form: String::new(),
            postal: String::new(),
        };
        crate::save_own(&ctx, None, &own, DAY.parse().unwrap()).unwrap();
        let first = [
            item("Bright Kettle", &["brightkettle.test"]),
            item("Quillpost", &["quillpost.test"]),
            item("Quillpost", &["quillpost.test"]), // U7
        ];
        let receipt = receive_with(&ctx, &list(), KIND, FROM, DAY, &first).unwrap();
        assert_eq!(
            receipt,
            HandoverReceipt {
                added: 1,
                already: 2
            }
        );
        // Payload 2: payload 1 again, plus a new one.
        let second = [
            first.to_vec(),
            vec![item("Tallyho Tickets", &["tallyho-tickets.test"])],
        ]
        .concat();
        let receipt = receive_with(&ctx, &list(), KIND, FROM, "2026-11-06", &second).unwrap();
        assert_eq!(
            receipt,
            HandoverReceipt {
                added: 1,
                already: 3
            }
        );
        assert_eq!(my_companies(&ctx).unwrap().len(), 3);
        assert_eq!(
            last(&ctx).unwrap(),
            Some(Handover {
                received: "2026-11-06".into(),
                sent: 4,
                added: 1,
                already: 3
            })
        );
    }

    #[test]
    fn only_names_and_domains_are_kept() {
        // C-DR-69
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        // U-X: extra fields carry a canary.
        let mut extra = item("Canary Co", &["canary.test", "DLCANARY-D5-1@canary.test"]);
        for field in ["status", "count", "address", "guide"] {
            extra.insert(field.into(), vec!["DLCANARY-D5-1".into()]);
        }
        receive_with(&ctx, &list(), KIND, FROM, DAY, &[extra]).unwrap();
        let dump: String = ctx
            .with_db(|conn| {
                let mut statement = conn.prepare(
                    "SELECT name || ifnull(email,'') || ifnull(form,'') || ifnull(postal,'')
                        || ifnull(slug,'') || domains || added FROM company",
                )?;
                let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
                Ok(rows.collect::<Result<Vec<_>, _>>()?.concat())
            })
            .unwrap();
        assert!(!dump.contains("DLCANARY"), "{dump}");
        assert!(dump.contains("canary.test"));
    }

    #[test]
    fn only_services_from_uplink_are_taken() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let items = [item("Netflix", &["netflix.com"])];
        assert!(receive_with(&ctx, &list(), "contacts", FROM, DAY, &items).is_err());
        assert!(receive_with(&ctx, &list(), KIND, "other", DAY, &items).is_err());
        assert!(receive_with(&ctx, &list(), KIND, FROM, "4 Nov", &items).is_err());
        assert!(my_companies(&ctx).unwrap().is_empty());
        assert!(last(&ctx).unwrap().is_none());
    }

    /// A name typed with a decomposed accent folds to the same text as the
    /// letter typed whole, for every letter (DR-04, D-DR-059).
    #[test]
    fn a_decomposed_accent_folds_like_the_whole_letter() {
        for (whole, decomposed) in [
            ("Bücherregal", "Bu\u{308}cherregal"),
            ("Ștefan", "S\u{326}tefan"),
            ("Țara", "T\u{326}ara"),
            ("Ğalata", "G\u{306}alata"),
            ("Ǿrsted", "\u{d8}\u{301}rsted"),
        ] {
            assert_eq!(fold(whole), fold(decomposed), "{whole}");
        }
        assert_eq!(fold("Łódź Ørsted"), "lodz orsted");
    }

    /// DR-05, DR-17: a removed company's registered domains, or its folded
    /// name when it had none, keep a later hand-over from adding it back,
    /// and matching uses registered domains.
    #[test]
    fn a_removed_company_is_not_added_back_by_a_later_handover() {
        // C-DR-77, C-DR-159, R-DR-65, R-DR-91
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let first = receive_with(
            &ctx,
            &list(),
            KIND,
            FROM,
            DAY,
            &[
                item("Halcyon Gym", &["halcyongym.test"]),
                item("Corner Shop", &[]),
                item("Tesco", &["www.tesco.com"]),
            ],
        )
        .unwrap();
        assert_eq!((first.added, first.already), (3, 0));
        // The same registered domain under another host is already there.
        let again = receive_with(
            &ctx,
            &list(),
            KIND,
            FROM,
            DAY,
            &[item("Halcyon", &["mail.halcyongym.test"])],
        )
        .unwrap();
        assert_eq!((again.added, again.already), (0, 1));
        for company in my_companies(&ctx).unwrap() {
            if company.name != "Tesco" {
                crate::remove(&ctx, crate::Target::Company { id: company.id }).unwrap();
            }
        }
        let later = receive_with(
            &ctx,
            &list(),
            KIND,
            FROM,
            DAY,
            &[
                item("Halcyon Fitness", &["www.halcyongym.test"]),
                item("CORNER SHOP", &[]),
                item("New Bakery", &["newbakery.test"]),
            ],
        )
        .unwrap();
        assert_eq!(
            (later.added, later.already),
            (1, 0),
            "only the new one is added"
        );
        let names: Vec<String> = my_companies(&ctx)
            .unwrap()
            .into_iter()
            .map(|c| c.name)
            .collect();
        assert_eq!(names, ["New Bakery", "Tesco"]);
    }

    /// DR-04: a typed company gets the registered domains of its email and
    /// form, and a removed one goes on the skip list by them; one typed with
    /// an IP-literal email goes on it by its folded name (D-DR-053).
    #[test]
    fn a_typed_company_keeps_its_domains_and_skips_by_them_once_removed() {
        // R-DR-91
        use crate::companies::own::OwnCompany;
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let today = "2026-11-14".parse().unwrap();
        let typed = |name: &str, email: &str, form: &str| OwnCompany {
            name: name.into(),
            email: email.into(),
            form: form.into(),
            postal: String::new(),
        };
        let saved = crate::save_own(
            &ctx,
            None,
            &typed(
                "Halcyon Gym",
                "dpo@eu.halcyongym.test",
                "https://forms.gymhelp.test/p",
            ),
            today,
        )
        .unwrap();
        let crate::OwnSaved::Saved { company, listed } = saved else {
            panic!("not saved")
        };
        assert_eq!(listed, None);
        assert_eq!(company.domains, ["halcyongym.test", "gymhelp.test"]);
        crate::save_own(
            &ctx,
            None,
            &typed("Lamp Works", "privacy@[192.0.2.7]", ""),
            today,
        )
        .unwrap();
        for company in my_companies(&ctx).unwrap() {
            crate::remove(&ctx, crate::Target::Company { id: company.id }).unwrap();
        }
        let later = receive_with(
            &ctx,
            &list(),
            KIND,
            FROM,
            DAY,
            &[
                item("Gym Help", &["gymhelp.test"]),
                item("lamp works", &["lampworks.test"]),
            ],
        )
        .unwrap();
        assert_eq!(later.added, 0);
    }
}
