//! The service catalog that ships in `data/services/`, one TOML file per
//! service (GM-14). A hit on a domain or a service address names the service
//! and sets its category. Guide sections are stored for a later chunk.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use specta::Type;

/// One place a service can sit. Unsorted is the miss. The suggested order
/// lives with the checklist, not in this declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    Finance,
    Shopping,
    Social,
    Work,
    Subscriptions,
    Newsletters,
    Government,
    Health,
    Unsorted,
}

impl Category {
    /// Finance, then Government, then Health, then the unranked middle, then
    /// Shopping and Newsletters, then Unsorted. The frame marks Finance as
    /// suggested first.
    pub const SUGGESTED: [Category; 9] = [
        Category::Finance,
        Category::Government,
        Category::Health,
        Category::Subscriptions,
        Category::Social,
        Category::Work,
        Category::Shopping,
        Category::Newsletters,
        Category::Unsorted,
    ];

    pub fn parse(value: &str) -> Option<Self> {
        Self::SUGGESTED
            .into_iter()
            .find(|category| category.id() == value)
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Finance => "finance",
            Self::Shopping => "shopping",
            Self::Social => "social",
            Self::Work => "work",
            Self::Subscriptions => "subscriptions",
            Self::Newsletters => "newsletters",
            Self::Government => "government",
            Self::Health => "health",
            Self::Unsorted => "unsorted",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Finance => "Finance",
            Self::Shopping => "Shopping",
            Self::Social => "Social",
            Self::Work => "Work",
            Self::Subscriptions => "Subscriptions",
            Self::Newsletters => "Newsletters",
            Self::Government => "Government",
            Self::Health => "Health",
            Self::Unsorted => "Unsorted",
        }
    }

    pub fn position(self) -> u32 {
        Self::SUGGESTED
            .iter()
            .position(|category| *category == self)
            .unwrap_or(0) as u32
    }
}

const FILES: &[(&str, &str)] = &[
    (
        "amazon.toml",
        include_str!("../../data/services/amazon.toml"),
    ),
    ("chase.toml", include_str!("../../data/services/chase.toml")),
    ("etsy.toml", include_str!("../../data/services/etsy.toml")),
    (
        "facebook.toml",
        include_str!("../../data/services/facebook.toml"),
    ),
    (
        "github.toml",
        include_str!("../../data/services/github.toml"),
    ),
    ("irs.toml", include_str!("../../data/services/irs.toml")),
    (
        "kaiser.toml",
        include_str!("../../data/services/kaiser.toml"),
    ),
    (
        "linkedin.toml",
        include_str!("../../data/services/linkedin.toml"),
    ),
    (
        "netflix.toml",
        include_str!("../../data/services/netflix.toml"),
    ),
    (
        "nytimes.toml",
        include_str!("../../data/services/nytimes.toml"),
    ),
    (
        "paypal.toml",
        include_str!("../../data/services/paypal.toml"),
    ),
    (
        "spotify.toml",
        include_str!("../../data/services/spotify.toml"),
    ),
    ("wise.toml", include_str!("../../data/services/wise.toml")),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideLink {
    pub label: String,
    pub address: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideSection {
    pub heading: String,
    pub text: String,
    pub links: Vec<GuideLink>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    pub id: String,
    pub name: String,
    pub category: Category,
    pub domains: Vec<String>,
    pub addresses: Vec<String>,
    pub sections: Vec<GuideSection>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    services: Vec<Service>,
}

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
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileSection {
    heading: String,
    text: String,
    #[serde(default)]
    link: Vec<FileLink>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileLink {
    label: String,
    address: String,
}

pub fn shipped() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| parse_files(FILES))
}

/// Parse service files. A duplicate domain or address is a programmer error.
pub fn parse_files(files: &[(&str, &str)]) -> Catalog {
    let mut services = Vec::with_capacity(files.len());
    for (name, text) in files {
        let file: File = toml::from_str(text)
            .unwrap_or_else(|err| panic!("plugins/degoogle-gmail/data/services/{name}: {err}"));
        services.push(service_from(name, file));
    }
    Catalog::from_services(services)
}

impl Catalog {
    pub fn from_services(services: Vec<Service>) -> Self {
        let mut domains = std::collections::BTreeSet::new();
        let mut addresses = std::collections::BTreeSet::new();
        for service in &services {
            for domain in &service.domains {
                if !domains.insert(domain.clone()) {
                    panic!("catalog domain `{domain}` is listed twice");
                }
            }
            for address in &service.addresses {
                if !addresses.insert(address.clone()) {
                    panic!("catalog address `{address}` is listed twice");
                }
            }
        }
        Self { services }
    }

    pub fn merge(&self, extra: &Catalog) -> Catalog {
        let mut services = self.services.clone();
        services.extend(extra.services.clone());
        Self::from_services(services)
    }

    pub fn get(&self, id: &str) -> Option<&Service> {
        self.services.iter().find(|service| service.id == id)
    }

    pub fn services(&self) -> &[Service] {
        &self.services
    }

    /// The service a name the user typed matches, ignoring case and blanks
    /// at either end (GM-32).
    pub fn named(&self, name: &str) -> Option<&Service> {
        let wanted = name.trim().to_lowercase();
        self.services
            .iter()
            .find(|service| service.name.to_lowercase() == wanted)
    }

    /// The service this organization hits, if any. A longer, closer domain
    /// beats a shorter one. An exact address beats a domain that only shares
    /// the organization suffix.
    pub fn hit(
        &self,
        organization: &str,
        domains: &std::collections::BTreeSet<String>,
        addresses: &std::collections::BTreeSet<String>,
    ) -> Option<&Service> {
        let mut best: Option<(i64, &Service)> = None;
        for service in &self.services {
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
    Service {
        id,
        name,
        category,
        domains,
        addresses,
        sections,
    }
}

fn section_from(id: &str, section: FileSection) -> GuideSection {
    let heading = section.heading.trim().to_owned();
    let text = section.text.trim().to_owned();
    if heading.is_empty() || text.is_empty() {
        panic!("service `{id}` has an empty guide section");
    }
    let links = section
        .link
        .into_iter()
        .map(|link| {
            let label = link.label.trim().to_owned();
            let address = link.address.trim().to_owned();
            if label.is_empty() || address.is_empty() {
                panic!("service `{id}` has an empty guide link");
            }
            GuideLink { label, address }
        })
        .collect();
    GuideSection {
        heading,
        text,
        links,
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

fn score(
    service: &Service,
    organization: &str,
    domains: &std::collections::BTreeSet<String>,
    addresses: &std::collections::BTreeSet<String>,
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
            } else if seen.ends_with(&format!(".{domain}")) {
                1_000 + domain.len() as i64
            } else {
                0
            };
            if seen_score > 0 {
                domain_score = Some(domain_score.map_or(seen_score, |old| old.max(seen_score)));
            }
        }
        if domain.ends_with(&format!(".{organization}")) {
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
    fn every_service_file_is_in_the_catalog() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/services");
        let mut files = Vec::new();
        for entry in std::fs::read_dir(&dir).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            if let Some(stem) = name.strip_suffix(".toml") {
                files.push(stem.to_owned());
            }
        }
        files.sort();
        let mut ids: Vec<_> = shipped()
            .services()
            .iter()
            .map(|service| service.id.clone())
            .collect();
        ids.sort();
        assert_eq!(ids, files);
    }

    #[test]
    fn netflix_ships_the_enumerated_guide() {
        let netflix = shipped().get("netflix").unwrap();
        assert_eq!(netflix.category, Category::Subscriptions);
        assert_eq!(netflix.sections.len(), 1);
        assert_eq!(netflix.sections[0].heading, "Membership");
        assert_eq!(netflix.sections[0].text, "Open the membership page.");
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
}
