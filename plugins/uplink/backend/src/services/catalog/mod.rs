//! The service catalog that ships in `data/services/`, one TOML file per
//! service (GM-14). A hit on a domain or a service address names the service
//! and sets its category. Its guide sections are what the open service shows
//! (GM-16).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use crate::services::web_address::is_subdomain;

mod file;
mod types;

pub use file::{is_web_address, parse_files};
pub use types::{
    Category, GuideBody, GuideLink, GuideSection, GuideSource, Service, TaskGuide, TaskId,
};

// `FILES`, one entry per file in `data/services/`, from `build.rs`.
include!(concat!(env!("OUT_DIR"), "/service_files.rs"));

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    services: Vec<Service>,
    index: Index,
}

/// Where each key sits in `services`, so a lookup does not scan them all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Index {
    ids: BTreeMap<String, usize>,
    names: BTreeMap<String, usize>,
    domains: BTreeMap<String, usize>,
    addresses: BTreeMap<String, usize>,
    /// Each parent of a catalog domain, and the services under it.
    under: BTreeMap<String, Vec<usize>>,
}

/// A host, then each parent of it: `a.b.test`, `b.test`, `test`.
fn with_parents(host: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(host), |rest| rest.split_once('.').map(|(_, up)| up))
}

pub fn shipped() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| parse_files(FILES))
}

impl Catalog {
    /// Build a catalog and its lookups. A repeated domain or address is a mistake.
    pub fn from_services(services: Vec<Service>) -> Self {
        let mut index = Index::default();
        for (at, service) in services.iter().enumerate() {
            index.ids.entry(service.id.clone()).or_insert(at);
            let name = service.name.to_lowercase();
            index.names.entry(name).or_insert(at);
            for domain in &service.domains {
                if index.domains.insert(domain.clone(), at).is_some() {
                    panic!("catalog domain `{domain}` is listed twice");
                }
                for parent in with_parents(domain).skip(1) {
                    index.under.entry(parent.to_owned()).or_default().push(at);
                }
            }
            for address in &service.addresses {
                if index.addresses.insert(address.clone(), at).is_some() {
                    panic!("catalog address `{address}` is listed twice");
                }
            }
        }
        Self { services, index }
    }

    /// This catalog with another's services added.
    pub fn merge(&self, extra: &Catalog) -> Catalog {
        let mut services = self.services.clone();
        services.extend(extra.services.clone());
        Self::from_services(services)
    }

    pub fn get(&self, id: &str) -> Option<&Service> {
        self.index.ids.get(id).map(|at| &self.services[*at])
    }

    pub fn services(&self) -> &[Service] {
        &self.services
    }

    /// The service a name the user typed matches, ignoring case and blanks
    /// at either end (GM-32).
    pub fn named(&self, name: &str) -> Option<&Service> {
        let wanted = name.trim().to_lowercase();
        self.index.names.get(&wanted).map(|at| &self.services[*at])
    }

    /// The first domain of the service that lists this host or a parent of
    /// it, so a service's domains are one scan row (D-GM-105).
    pub fn first_domain(&self, host: &str) -> Option<&str> {
        let at = with_parents(host).find_map(|host| self.index.domains.get(host))?;
        self.services[*at].domains.first().map(String::as_str)
    }

    /// The services that could score for this organization.
    fn candidates(
        &self,
        organization: &str,
        domains: &BTreeSet<String>,
        addresses: &BTreeSet<String>,
    ) -> BTreeSet<usize> {
        let index = &self.index;
        let hosts = domains.iter().map(String::as_str).chain([organization]);
        let near = hosts.flat_map(with_parents);
        let mut found: BTreeSet<usize> = near
            .filter_map(|host| index.domains.get(host).copied())
            .collect();
        found.extend(index.under.get(organization).into_iter().flatten());
        let seen = addresses
            .iter()
            .filter_map(|address| index.addresses.get(address));
        found.extend(seen);
        found
    }

    /// The service this organization hits, if any. A longer, closer domain
    /// beats a shorter one. An exact address beats a domain that only shares
    /// the organization suffix.
    pub fn hit(
        &self,
        organization: &str,
        domains: &BTreeSet<String>,
        addresses: &BTreeSet<String>,
    ) -> Option<&Service> {
        let candidates = self.candidates(organization, domains, addresses);
        best_of(
            candidates.into_iter().map(|at| &self.services[at]),
            organization,
            domains,
            addresses,
        )
    }
}

/// The highest score among these services. An equal score goes to the lower id.
fn best_of<'a>(
    services: impl Iterator<Item = &'a Service>,
    organization: &str,
    domains: &BTreeSet<String>,
    addresses: &BTreeSet<String>,
) -> Option<&'a Service> {
    let mut best: Option<(i64, &Service)> = None;
    for service in services {
        let Some(score) = score(service, organization, domains, addresses) else {
            continue;
        };
        let replace = match best {
            None => true,
            Some((old, previous)) => score > old || (score == old && service.id < previous.id),
        };
        if replace {
            best = Some((score, service));
        }
    }
    best.map(|(_, service)| service)
}

fn score(
    service: &Service,
    organization: &str,
    domains: &BTreeSet<String>,
    addresses: &BTreeSet<String>,
) -> Option<i64> {
    let mut best = None;
    for domain in &service.domains {
        let mut domain_score = None;
        if organization == domain {
            domain_score = Some(3_000 + domain.len() as i64);
        }
        for seen in domains {
            let seen_score = if seen == domain {
                2_000 + domain.len() as i64
            } else if is_subdomain(seen, domain) {
                1_000 + domain.len() as i64
            } else {
                0
            };
            if seen_score > 0 {
                domain_score = Some(domain_score.map_or(seen_score, |old| old.max(seen_score)));
            }
        }
        if is_subdomain(domain, organization) {
            let suffix = 500 + domain.len() as i64;
            domain_score = Some(domain_score.map_or(suffix, |old| old.max(suffix)));
        }
        if let Some(domain_score) = domain_score {
            best = Some(best.map_or(domain_score, |old: i64| old.max(domain_score)));
        }
    }
    for address in &service.addresses {
        if addresses.iter().any(|seen| seen == address) {
            let address_score = 400 + address.len() as i64;
            best = Some(best.map_or(address_score, |old: i64| old.max(address_score)));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shipped_guide_with_steps_names_a_source_and_a_date() {
        // GM-16.11
        for service in &shipped().services {
            let steps = service
                .sections
                .iter()
                .any(|section| matches!(section.body, GuideBody::Steps { .. }));
            if steps {
                assert!(!service.sources.is_empty(), "{} has no source", service.id);
                assert!(service.checked.is_some(), "{} has no date", service.id);
            }
        }
    }

    /// The shape each category's guide keeps (decided 2026-11-07): no Delete
    /// account guide, no Change email steps for a newsletter, and Other emails
    /// as one line with one link, on a guide in the six categories that keep
    /// other addresses. It reads only the shape, never a fact.
    #[test]
    fn every_shipped_guide_keeps_its_categorys_shape() {
        for service in &shipped().services {
            let id = &service.id;
            assert!(
                !matches!(
                    service.task(TaskId::DeleteAccount),
                    Some(TaskGuide::Covered { .. })
                ),
                "{id} covers Delete account"
            );
            if service.category == Category::Newsletters {
                assert!(
                    service.sections.is_empty(),
                    "{id} is a newsletter with Change email steps"
                );
            }
            if let Some(TaskGuide::Covered { sections, .. }) = service.task(TaskId::OtherEmails) {
                let keeps = matches!(
                    service.category,
                    Category::Finance
                        | Category::Government
                        | Category::Health
                        | Category::Work
                        | Category::Social
                        | Category::Subscriptions
                );
                assert!(keeps, "{id} covers Other emails in {:?}", service.category);
                let [only] = sections.as_slice() else {
                    panic!("{id}'s Other emails is not one section");
                };
                assert!(
                    matches!(only.body, GuideBody::Paragraph { .. }) && only.links.len() <= 1,
                    "{id}'s Other emails is not one line with one link"
                );
            }
        }
    }

    /// Every link and source a shipped guide holds is https on the site of
    /// one of its domains, so a hand-written guide (D-GM-231) can point
    /// nowhere else (GM-16, SEC-112).
    #[test]
    fn every_shipped_address_is_https_on_its_services_site() {
        use crate::services::web_address::site;
        use psl::Psl;
        for service in &shipped().services {
            // A suffix such as gov.uk would match every sender under it.
            for domain in &service.domains {
                let suffix = psl::List.suffix(domain.as_bytes());
                assert!(
                    suffix.is_none_or(|s| s.as_bytes() != domain.as_bytes()),
                    "{}: {domain} is a public suffix",
                    service.id
                );
            }
            let sites: Vec<String> = service.domains.iter().map(|d| site(d)).collect();
            let mut sections: Vec<&GuideSection> = service.sections.iter().collect();
            let mut sources: Vec<&GuideSource> = service.sources.iter().collect();
            for (_, guide) in &service.tasks {
                if let TaskGuide::Covered {
                    sections: more,
                    sources: also,
                    ..
                } = guide
                {
                    sections.extend(more);
                    sources.extend(also);
                }
            }
            let addresses = sections
                .iter()
                .flat_map(|s| s.links.iter().map(|l| &l.address))
                .chain(sources.iter().map(|s| &s.address));
            for address in addresses {
                let host = url::Url::parse(address)
                    .ok()
                    .filter(|url| url.scheme() == "https")
                    .and_then(|url| url.host_str().map(str::to_owned));
                let Some(host) = host else {
                    panic!("{}: {address} is not an https address", service.id);
                };
                assert!(
                    sites.contains(&site(&host)),
                    "{}: {address} is off its sites {sites:?}",
                    service.id
                );
            }
        }
    }

    #[test]
    fn netflix_ships_the_enumerated_guide() {
        let netflix = shipped().get("netflix").unwrap();
        assert_eq!(netflix.category, Category::Subscriptions);
        assert_eq!(netflix.sections.len(), 1);
        assert_eq!(netflix.sections[0].heading, "Membership");
        assert_eq!(
            netflix.sections[0].body,
            GuideBody::Paragraph {
                text: "Open the membership page.".into()
            }
        );
        assert_eq!(netflix.sections[0].links.len(), 1);
        assert_eq!(netflix.sections[0].links[0].label, "Membership");
        assert_eq!(
            netflix.sections[0].links[0].address,
            "https://help.netflix.com"
        );
    }

    #[test]
    fn each_category_except_unsorted_has_a_shipped_service() {
        for category in Category::SUGGESTED {
            if category == Category::Unsorted {
                continue;
            }
            assert!(
                shipped()
                    .services()
                    .iter()
                    .any(|service| service.category == category),
                "{category:?}"
            );
        }
    }

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    const SERVICE: &str = "name = \"A\"\ncategory = \"work\"\n";

    fn test_catalog() -> Catalog {
        let file = |id: &str, rest: &str| format!("id = \"{id}\"\n{SERVICE}{rest}\n");
        parse_files(&[
            ("short.toml", &file("short", "domains = [\"lumen.test\"]")),
            (
                "long.toml",
                &file("long", "domains = [\"mail.lumen.test\"]"),
            ),
            ("deep.toml", &file("deep", "domains = [\"a.b.dock.test\"]")),
            (
                "mixed.toml",
                &file(
                    "mixed",
                    "domains = [\"ferry.test\"]\naddresses = [\"no-reply@shared.test\"]",
                ),
            ),
        ])
    }

    #[test]
    fn the_index_finds_what_a_scan_of_every_service_finds() {
        let catalog = test_catalog();
        let cases = [
            ("lumen.test", set(&["lumen.test"]), set(&[])),
            ("lumen.test", set(&["mail.lumen.test"]), set(&[])),
            ("lumen.test", set(&["x.mail.lumen.test"]), set(&[])),
            ("mail.lumen.test", set(&[]), set(&[])),
            ("dock.test", set(&[]), set(&[])),
            ("b.dock.test", set(&["c.dock.test"]), set(&[])),
            ("a.b.dock.test", set(&[]), set(&[])),
            ("other.test", set(&["news.ferry.test"]), set(&[])),
            (
                "shared.test",
                set(&["shared.test"]),
                set(&["no-reply@shared.test"]),
            ),
            ("shared.test", set(&[]), set(&["other@shared.test"])),
            ("test", set(&[]), set(&[])),
            ("nothing.test", set(&["nothing.test"]), set(&[])),
        ];
        for (organization, domains, addresses) in &cases {
            let scanned = best_of(catalog.services().iter(), organization, domains, addresses);
            let id = |service: Option<&Service>| service.map(|found| found.id.clone());
            assert_eq!(
                id(catalog.hit(organization, domains, addresses)),
                id(scanned),
                "{organization} {domains:?} {addresses:?}"
            );
        }
    }

    /// scan-message Catalog service address in `discover/scan.md` (R-GM-41):
    /// an address the catalog lists on a shared domain joins its service;
    /// another address there stays apart.
    #[test]
    fn a_catalog_address_on_a_shared_domain_joins_only_that_address() {
        let catalog = test_catalog();
        for (class, address, want) in [
            ("listed address", "no-reply@shared.test", Some("mixed")),
            ("another address", "other@shared.test", None),
        ] {
            let found = catalog.hit("shared.test", &set(&["shared.test"]), &set(&[address]));
            assert_eq!(found.map(|s| s.id.as_str()), want, "{class}");
        }
    }

    #[test]
    fn the_first_of_two_same_names_is_the_one_found() {
        let catalog = test_catalog();
        assert_eq!(catalog.named(" a ").unwrap().id, "short");
    }
}
