//! DS-GM-23's services: S1 to S12 from the spec's table, and the generated `.test`
//! extras that `small` and `typical` add. Nothing here is a real person; the
//! real domains are public service domains (R-GM-34).

/// How a service's mail carries list headers (R-GM-48, R-GM-68).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// No list headers. Subjects are taken in turn from the list.
    Plain(&'static [&'static str]),
    /// S1: one mail with an https link and RFC 8058 one-click.
    OneClick(&'static [&'static str]),
    /// S7: links of several schemes over five dates; the newest mail has none.
    LinkDates,
    /// S8: a `mailto:` link only, on every mail.
    MailtoOnly,
    /// A newsletter with a List-Id and no link.
    Newsletter,
}

/// One DS-GM-23 service.
#[derive(Debug, Clone)]
pub struct Service {
    /// 1 to 12 for S1 to S12; 101 and up for the generated extras.
    pub number: u32,
    pub name: String,
    /// The fixture-catalog file's id, when the catalog lists the service.
    pub catalog_id: Option<String>,
    /// The domains its mail comes from. S12 has none: it is added by name.
    pub hosts: Vec<String>,
    /// The category the row shows, as a category id.
    pub category: &'static str,
    /// It has a v1 guide in the fixture catalog.
    pub guide: bool,
    pub style: Style,
    /// The added task the Guides tab (parked until 37b) uses, if any.
    pub added_task: Option<&'static str>,
}

/// S12's name, which the states add by name.
pub const SPOTIFY: &str = "Spotify";
/// The added task on S5 in `gmail-updates-own-guides`.
pub const LOYALTY_TASK: &str = "Close loyalty card";
/// The Newsletters extra's added task, kept for the Guides tab (37b).
pub const EXTRA_TASK: &str = "Pause the print edition";

const NETFLIX: &[&str] = &[
    "Welcome to Netflix",
    "Your receipt",
    "Your subscription renews soon",
    "New this week",
];
const NORTHBANK: &[&str] = &["Your statement is ready", "Security notice", "Your account"];
const REVENUE: &[&str] = &[
    "Your notice is ready",
    "Reminder: lodge by 31 October",
    "Your reference",
];
const CLINIC: &[&str] = &[
    "Appointment reminder",
    "Your results are ready",
    "Clinic hours",
];
const ETSY: &[&str] = &["Your order", "Your order has shipped", "Your receipt"];
const CORNER: &[&str] = &["Your receipt", "Weekend specials", "Your order"];
const FACEBOOK: &[&str] = &[
    "Welcome to Facebook",
    "You have a new friend request",
    "New login to your account",
];
const GITHUB: &[&str] = &[
    "Please verify your email address",
    "A new SSH key was added",
    "Your weekly digest",
];
const ODD: &[&str] = &["Hello there", "A quick note", "Following up"];

#[allow(clippy::too_many_arguments)]
fn named(
    number: u32,
    name: &str,
    catalog_id: Option<&str>,
    hosts: &[&str],
    category: &'static str,
    guide: bool,
    style: Style,
) -> Service {
    Service {
        number,
        name: name.to_owned(),
        catalog_id: catalog_id.map(str::to_owned),
        hosts: hosts.iter().map(|host| (*host).to_owned()).collect(),
        category,
        guide,
        style,
        added_task: None,
    }
}

/// S1 to S12, as the spec's table lists them.
pub fn named_services() -> Vec<Service> {
    vec![
        named(
            1,
            "Netflix",
            Some("netflix"),
            &["netflix.com", "mailer.netflix.com"],
            "subscriptions",
            true,
            Style::OneClick(NETFLIX),
        ),
        named(
            2,
            "Northbank",
            Some("northbank"),
            &["northbank.test"],
            "finance",
            true,
            Style::Plain(NORTHBANK),
        ),
        named(
            3,
            "Revenue Office",
            Some("revenue-office"),
            &["revenue-office.test"],
            "government",
            true,
            Style::Plain(REVENUE),
        ),
        named(
            4,
            "Harbour Clinic",
            Some("harbour-clinic"),
            &["harbour-clinic.test"],
            "health",
            false,
            Style::Plain(CLINIC),
        ),
        named(
            5,
            "Etsy",
            Some("etsy"),
            &["etsy.com"],
            "shopping",
            true,
            Style::Plain(ETSY),
        ),
        named(
            6,
            "Corner Shop",
            Some("corner-shop"),
            &["corner-shop.test"],
            "shopping",
            false,
            Style::Plain(CORNER),
        ),
        named(
            7,
            "Weekly Digest",
            Some("weekly-digest"),
            &["weekly-digest.test"],
            "newsletters",
            false,
            Style::LinkDates,
        ),
        named(
            8,
            "Club News",
            Some("club-news"),
            &["club-news.test"],
            "newsletters",
            false,
            Style::MailtoOnly,
        ),
        named(
            9,
            "Facebook",
            Some("facebook"),
            // The spec lists facebook.com too. Mail comes from
            // facebookmail.com only, and the scan's row is facebook.com,
            // the catalog's first domain (D-GM-105).
            &["facebookmail.com"],
            "social",
            true,
            Style::Plain(FACEBOOK),
        ),
        named(
            10,
            "GitHub",
            Some("github"),
            &["github.com"],
            "work",
            true,
            Style::Plain(GITHUB),
        ),
        named(
            11,
            "Odd Sender",
            None,
            &["odd-sender.test"],
            "unsorted",
            false,
            Style::Plain(ODD),
        ),
        named(
            12,
            SPOTIFY,
            Some("spotify"),
            &[],
            "unsorted",
            true,
            Style::Plain(&[]),
        ),
    ]
}

/// The nine categories the extras spread over, in the list's suggested order.
const CATEGORIES: [&str; 9] = [
    "finance",
    "government",
    "health",
    "subscriptions",
    "social",
    "work",
    "shopping",
    "newsletters",
    "unsorted",
];

const FIRST: [&str; 14] = [
    "Amber", "Brisk", "Cedar", "Dune", "Ember", "Fable", "Gale", "Hazel", "Indigo", "Juniper",
    "Kestrel", "Lumen", "Maple", "Nectar",
];
const SECOND: [&str; 13] = [
    "Anchor", "Beacon", "Circle", "Depot", "Forge", "Grove", "Harbour", "Isle", "Jetty", "Ledger",
    "Mill", "Notch", "Orbit",
];

fn extra_subjects(category: &str) -> &'static [&'static str] {
    match category {
        "finance" => &["Your statement is ready", "Security notice"],
        "government" => &["Your notice is ready"],
        "health" => &["Appointment reminder"],
        "subscriptions" => &["Your subscription renews"],
        "social" => &["Welcome", "New follower"],
        "work" => &["Verify your email"],
        "shopping" => &["Your order", "Your receipt"],
        _ => &["Hello"],
    }
}

/// The Subscriptions extra that only `typical` has, whose mail comes from
/// 120 sender addresses on its own two domains, `<slug>.test` and
/// `mail.<slug>.test`. Its catalog entry, like every extra's, lists a domain
/// and an address it never uses (R-GM-69).
pub const MANY_SENDERS: u32 = 131;
/// How many sender addresses `MANY_SENDERS` writes from.
pub const MANY_SENDER_ADDRESSES: u32 = 120;

/// The `count` generated extras: invented `.test` services over all nine
/// categories. About a third have a v1 guide; the first Finance one with a
/// guide has Change email only, and the first Newsletters one has the
/// Guides tab's added task.
pub fn extras(count: usize) -> Vec<Service> {
    let mut out = Vec::with_capacity(count);
    let mut newsletter_task = false;
    let pairs = FIRST.len() * SECOND.len();
    for i in 0..count {
        // Past every pair of words, `large` and `huge` number the names.
        let j = i % pairs;
        let mut name = format!("{} {}", FIRST[j % FIRST.len()], SECOND[j / FIRST.len()]);
        if i >= pairs {
            name.push_str(&format!(" {}", i / pairs + 1));
        }
        let slug = name.to_lowercase().replace(' ', "-");
        let category = CATEGORIES[i % CATEGORIES.len()];
        let guide = category != "unsorted" && (i + i / CATEGORIES.len()).is_multiple_of(3);
        let style = if category == "newsletters" {
            Style::Newsletter
        } else {
            Style::Plain(extra_subjects(category))
        };
        let added_task = (category == "newsletters" && !newsletter_task).then(|| {
            newsletter_task = true;
            EXTRA_TASK
        });
        out.push(Service {
            number: 101 + i as u32,
            name,
            catalog_id: (category != "unsorted").then(|| format!("d23-{slug}")),
            hosts: if 101 + i as u32 == MANY_SENDERS {
                vec![format!("{slug}.test"), format!("mail.{slug}.test")]
            } else {
                vec![format!("{slug}.test")]
            },
            category,
            guide,
            style,
            added_task,
        });
    }
    out
}

/// The first Finance extra with a guide, whose guide is Change email only.
pub fn change_email_only(extras: &[Service]) -> Option<u32> {
    extras
        .iter()
        .find(|service| service.category == "finance" && service.guide)
        .map(|service| service.number)
}

/// The fixture-catalog file of one extra, as TOML (R-GM-65).
pub fn extra_catalog_file(service: &Service, only_change_email: bool) -> Option<(String, String)> {
    let id = service.catalog_id.as_ref()?;
    let n = service.number;
    let host = service.hosts.first()?;
    let help = host.trim_end_matches(".test");
    let mut text = format!(
        "# DS-GM-23 catalog, generated extra, seed 20261028.\n\nid = \"{id}\"\nname = \"{}\"\ncategory = \"{}\"\ndomains = [\"{host}\", \"{help}-online.test\"]\naddresses = [\"dlph-d23-unused-{n}@{host}\"]\n",
        service.name, service.category
    );
    if service.guide {
        let sections = 1 + n % 3;
        text.push_str(&format!(
            "\nchecked = \"2026-0{}-1{}\"\n\n[[source]]\nlabel = \"Help\"\naddress = \"https://help.{help}.invalid/DLPH-D23-SOURCE-{n}/email\"\n",
            1 + n % 9,
            n % 10
        ));
        for s in 1..=sections {
            text.push_str(&format!(
                "\n[[section]]\nheading = \"Part {s}\"\ntext = \"Open the account page. DLPH-D23-OUR-{n}-{s}\"\n"
            ));
            for l in 0..((n + s) % 3) {
                text.push_str(&format!(
                    "\n[[section.link]]\nlabel = \"Page {l} DLPH-D23-LINK-{n}{s}{l}\"\naddress = \"https://help.{help}.invalid/{s}/{l}\"\n"
                ));
            }
        }
        if !only_change_email && n.is_multiple_of(2) {
            text.push_str(&format!(
                "\n[[task]]\nid = \"other-emails\"\nchecked = \"2026-01-0{}\"\n\n[[task.source]]\nlabel = \"Alerts\"\naddress = \"https://help.{help}.invalid/DLPH-D23-SOURCE-{n}/alerts\"\n\n[[task.section]]\nheading = \"Alerts\"\ntext = \"Alerts can go to another address. DLPH-D23-OUR-{n}-9\"\n",
                1 + n % 9
            ));
        }
    }
    Some((format!("{id}.toml"), text))
}
