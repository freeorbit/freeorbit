//! The test company list of `shared/companies.md`: the named entries, list
//! v1 and v2 written in the shipped list's shape (R-DR-33, R-DR-59), and the
//! company typed by hand. The plugin has no call that loads a list in place
//! of the shipped one, so a state puts a named entry on my list as a company
//! of my own with the test list's contact, and the lists are fixtures.

use freeorbit_downlink as downlink;

use crate::Rng;

/// One named entry of `shared/companies.md`.
pub struct Entry {
    pub key: &'static str,
    pub name: &'static str,
    pub domain: &'static str,
    pub email: Option<&'static str>,
    pub form: Option<&'static str>,
    pub postal: Option<&'static str>,
    /// ISO codes, or `ALL` for everywhere.
    pub region: &'static str,
    pub in_v1: bool,
    pub in_v2: bool,
}

const fn entry(
    key: &'static str,
    name: &'static str,
    domain: &'static str,
    email: Option<&'static str>,
    region: &'static str,
) -> Entry {
    Entry {
        key,
        name,
        domain,
        email,
        form: None,
        postal: None,
        region,
        in_v1: true,
        in_v2: true,
    }
}

/// Hollin & Daughters' postal address, the post-only shape.
pub const HOLLIN_POST: &str = "Hollin & Daughters, 12 Testing Lane, Leeds ZZ99 4HD";

/// The named entries, in the spec's order.
pub const ENTRIES: [Entry; 13] = [
    entry(
        "c-bright",
        "Bright Kettle",
        "brightkettle.test",
        Some("privacy@brightkettle.test"),
        "ALL",
    ),
    Entry {
        form: Some("https://netflix.invalid/privacy"),
        ..entry(
            "c-netflix",
            "Netflix",
            "netflix.com",
            Some("privacy@netflix.invalid"),
            "ALL",
        )
    },
    Entry {
        form: Some("https://quillon.test/privacy/request"),
        postal: Some("Quillon Bank, Data Protection, 1 Test Square, Leeds ZZ99 1QB"),
        ..entry(
            "c-quillon",
            "Quillon Bank",
            "quillon.test",
            Some("privacy@quillon.test"),
            "ALL",
        )
    },
    Entry {
        form: Some("https://larkspurrail.test/privacy/request"),
        ..entry(
            "c-larkspur",
            "Larkspur Rail",
            "larkspurrail.test",
            None,
            "GB",
        )
    },
    Entry {
        postal: Some(HOLLIN_POST),
        ..entry("c-hollin", "Hollin & Daughters", "hollin.test", None, "GB")
    },
    entry(
        "c-wurm",
        "Bücherwurm",
        "bücher.test",
        Some("privacy@xn--bcher-kva.test"),
        "DE",
    ),
    // Stored NFD: `u` and a combining diaeresis.
    entry(
        "c-stube",
        "Bu\u{308}cherstube",
        "buecherstube.test",
        Some("privacy@buecherstube.test"),
        "DE",
    ),
    entry(
        "c-fjord",
        "Fjordlys",
        "fjordlys.test",
        Some("personvern@fjordlys.test"),
        "NO",
    ),
    entry(
        "c-tamarind",
        "Tamarind Outfitters",
        "tamarind.test",
        Some("privacy@tamarind.test"),
        "ALL",
    ),
    Entry {
        in_v2: false,
        ..entry(
            "c-ostrava",
            "Ostrava Lamps",
            "ostravalamps.test",
            Some("privacy@ostravalamps.test"),
            "ALL",
        )
    },
    entry(
        "c-birch",
        "Birch Pages",
        "b.github.io",
        Some("privacy@birchpages.invalid"),
        "ALL",
    ),
    entry(
        "c-bbc",
        "BBC",
        "bbc.co.uk",
        Some("privacy@bbc.invalid"),
        "GB",
    ),
    Entry {
        in_v1: false,
        ..entry(
            "c-wren",
            "Wrenfield Post",
            "wrenfield.test",
            Some("privacy@wrenfield.test"),
            "ALL",
        )
    },
];

/// `h-moss`, typed by hand and never on the list.
pub const MOSS: Entry = Entry {
    in_v1: false,
    in_v2: false,
    ..entry(
        "h-moss",
        "Moss & Pike",
        "mosspike.test",
        Some("privacy@mosspike.test"),
        "ALL",
    )
};

/// Bright Kettle's email in list v2.
pub const BRIGHT_V2_EMAIL: &str = "dpo@brightkettle.test";

/// The named entry with this key, or Moss & Pike for `h-moss`.
pub fn named(key: &str) -> &'static Entry {
    if key == MOSS.key {
        return &MOSS;
    }
    ENTRIES
        .iter()
        .find(|entry| entry.key == key)
        .unwrap_or_else(|| panic!("no test company {key}"))
}

/// The day each list's entries were checked.
pub fn checked(version: u8) -> &'static str {
    if version >= 2 {
        "2026-05-01"
    } else {
        "2026-03-02"
    }
}

const FIRST: [&str; 24] = [
    "Amber",
    "Basalt",
    "Cobalt",
    "Driftwood",
    "Ember",
    "Fennel",
    "Garnet",
    "Heron",
    "Indigo",
    "Juniper",
    "Kelp",
    "Lichen",
    "Marram",
    "Nettle",
    "Oriel",
    "Pumice",
    "Quartz",
    "Rook",
    "Saffron",
    "Thistle",
    "Umber",
    "Verdigris",
    "Willow",
    "Yarrow",
];
const SECOND: [&str; 16] = [
    "Ferries",
    "Lending",
    "Grocers",
    "Telecom",
    "Studios",
    "Outdoors",
    "Insurance",
    "Books",
    "Travel",
    "Fitness",
    "Games",
    "Energy",
    "Pharmacy",
    "Couriers",
    "Cinemas",
    "Software",
];
const REGIONS: [&str; 8] = ["ALL", "GB", "DE", "NO", "FR", "NL", "IE", "PL"];

/// The seeded entries after the named ones: invented `.test` names spread
/// over the regions and the four contact shapes, never a named entry's name.
pub fn generated(count: usize, seed: u64) -> Vec<downlink::ListedCompany> {
    let mut rng = Rng::new(seed ^ 0x6c69_7374);
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::with_capacity(count);
    let mut n = 0u64;
    while out.len() < count {
        n += 1;
        let base = format!("{} {}", rng.pick(&FIRST), rng.pick(&SECOND));
        let name = if n > 300 { format!("{base} {n}") } else { base };
        if !seen.insert(name.clone()) {
            continue;
        }
        let host: String = name
            .to_lowercase()
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect();
        let shape = out.len() % 4;
        let email = (shape == 0 || shape == 3).then(|| format!("privacy@{host}.test"));
        let form = (shape == 1 || shape == 3).then(|| format!("https://{host}.test/privacy"));
        let postal =
            (shape == 2 || shape == 3).then(|| format!("{name}, {n} Test Road, Leeds ZZ99 9TT"));
        out.push(downlink::ListedCompany {
            slug: format!("t-{host}"),
            name,
            email,
            form,
            postal,
            web: Some(format!("https://{host}.test/")),
            runs: Vec::new(),
            countries: vec![rng.pick(&REGIONS).to_string()],
        });
    }
    out
}

fn listed(entry: &Entry, version: u8) -> downlink::ListedCompany {
    let email = match (entry.key, version) {
        ("c-bright", 2..) => Some(BRIGHT_V2_EMAIL),
        _ => entry.email,
    };
    downlink::ListedCompany {
        slug: entry.key.to_owned(),
        name: entry.name.to_owned(),
        email: email.map(str::to_owned),
        form: entry.form.map(str::to_owned),
        postal: entry.postal.map(str::to_owned),
        web: Some(format!("https://{}/", entry.domain)),
        runs: Vec::new(),
        countries: vec![entry.region.to_owned()],
    }
}

/// List v1 or v2 of `total` entries, as the plugin's list parser reads it.
pub fn list(version: u8, total: usize, seed: u64) -> downlink::CompanyList {
    let mut companies: Vec<_> = ENTRIES
        .iter()
        .filter(|entry| {
            if version >= 2 {
                entry.in_v2
            } else {
                entry.in_v1
            }
        })
        .map(|entry| listed(entry, version))
        .collect();
    let rest = total.saturating_sub(companies.len());
    companies.extend(generated(rest, seed));
    companies.sort_by(|a, b| a.slug.cmp(&b.slug));
    downlink::CompanyList {
        source: "synthetic test list (R-DR-33)".into(),
        commit: format!("test-list-v{version}"),
        imported: checked(version).into(),
        companies,
    }
}

/// The list as the TOML the shipped file uses.
pub fn list_toml(version: u8, total: usize, seed: u64) -> String {
    let mut text = format!(
        "# Downlink test company list v{version}, {total} entries, seed {seed}. Synthetic (R-DR-33).\n"
    );
    text.push_str(&toml::to_string(&list(version, total, seed)).unwrap_or_default());
    text
}
