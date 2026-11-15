//! Companies: the shipped list (DR-03) and the companies on the user's list.

use psl::Psl;

pub(crate) mod handover;
pub(crate) mod list;
pub(crate) mod mine;
pub(crate) mod own;
pub(crate) mod search;

/// Text folded for matching: lower case, with accents taken off ("Ü" is "u").
/// The text is decomposed first (NFD), so an accent typed as its own mark
/// matches the letter typed whole, for every letter (DR-04, D-DR-059). The
/// few letters with no decomposition, such as "ø" and "ł", are mapped by hand.
pub(crate) fn fold(text: &str) -> String {
    use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
    text.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ø' => 'o',
            'ł' => 'l',
            'đ' | 'ð' => 'd',
            'ħ' => 'h',
            'ı' => 'i',
            'ŧ' => 't',
            other => other,
        })
        .collect()
}

/// A domain in lower case, in its `xn--` form. None for anything that is
/// not a host name, such as an address or an IP.
pub(crate) fn host(value: &str) -> Option<String> {
    let value = value.trim().trim_end_matches('.');
    if value.is_empty() || value.contains(['@', '/', ':', ' ']) {
        return None;
    }
    let url = url::Url::parse(&format!("https://{value}/")).ok()?;
    let host = url.host_str()?.to_lowercase();
    (host.contains('.') && url::Host::parse(&host).is_ok_and(|h| matches!(h, url::Host::Domain(_))))
        .then_some(host)
}

/// The registered domain of a host, so `mail.amazon.co.uk` is `amazon.co.uk`.
/// It uses the Public Suffix List with its private section, so `a.github.io`
/// is not `b.github.io`; a host that is itself a suffix is only itself (DR-05).
pub(crate) fn registered(host: &str) -> String {
    psl::List
        .domain(host.as_bytes())
        .and_then(|domain| std::str::from_utf8(domain.as_bytes()).ok())
        .map_or_else(|| host.to_owned(), str::to_owned)
}

/// The registered domains of a typed email and form address, each once, in
/// that order (DR-04). An IP or a domain literal gives none.
pub(crate) fn contact_domains(email: Option<&str>, form: Option<&str>) -> Vec<String> {
    let from_email = email
        .and_then(|email| email.rsplit_once('@'))
        .and_then(|(_, domain)| host(domain));
    let from_form = form
        .and_then(|form| url::Url::parse(form.trim()).ok())
        .and_then(|url| url.host_str().and_then(host));
    let mut domains: Vec<String> = Vec::new();
    for domain in [from_email, from_form].into_iter().flatten() {
        let domain = registered(&domain);
        if !domains.contains(&domain) {
            domains.push(domain);
        }
    }
    domains
}

/// The removed companies a hand-over must not add back (DR-05, DR-17): their
/// registered domains, and the folded names of those that had none.
#[derive(Debug, Default)]
pub(crate) struct Skipped {
    pub domains: std::collections::HashSet<String>,
    pub names: std::collections::HashSet<String>,
}

impl Skipped {
    /// The domains and names the user removed, so a hand-over does not bring them back.
    pub(crate) fn read(
        conn: &freeorbit_plugin_api::rusqlite::Connection,
    ) -> freeorbit_plugin_api::rusqlite::Result<Self> {
        let mut skipped = Self::default();
        let mut statement = conn.prepare("SELECT kind, value FROM skipped")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (kind, value) = row?;
            if kind == "domain" {
                skipped.domains.insert(value);
            } else {
                skipped.names.insert(value);
            }
        }
        Ok(skipped)
    }

    /// Whether a service with this name and these domains was removed before:
    /// any of its registered domains, or its folded name, is on the list (D-DR-053).
    pub(crate) fn has(&self, name: &str, domains: &[String]) -> bool {
        self.names.contains(&fold(name.trim()))
            || domains
                .iter()
                .any(|domain| self.domains.contains(&registered(domain)))
    }

    /// Put a removed company on the list: every registered domain it had, or
    /// its folded name when it had none (DR-17).
    pub(crate) fn add(
        conn: &freeorbit_plugin_api::rusqlite::Connection,
        name: &str,
        domains: &[String],
    ) -> freeorbit_plugin_api::rusqlite::Result<()> {
        if domains.is_empty() {
            conn.execute(
                "INSERT OR IGNORE INTO skipped (kind, value) VALUES ('name', ?1)",
                [fold(name.trim())],
            )?;
        }
        for domain in domains {
            conn.execute(
                "INSERT OR IGNORE INTO skipped (kind, value) VALUES ('domain', ?1)",
                [registered(domain)],
            )?;
        }
        Ok(())
    }
}

/// What is on the user's list already, read once for a whole pick or
/// hand-over (MOD-056, MOD-083). A company is there when its slug, its folded
/// name, or one of its domains is (DR-03, DR-05).
#[derive(Debug, Default)]
pub(crate) struct Existing {
    pub slugs: std::collections::HashSet<String>,
    pub names: std::collections::HashSet<String>,
    pub domains: std::collections::HashSet<String>,
}

impl Existing {
    /// The companies already on the list, by slug, folded name, and domain, to match against.
    pub(crate) fn read(
        conn: &freeorbit_plugin_api::rusqlite::Connection,
    ) -> freeorbit_plugin_api::rusqlite::Result<Self> {
        let mut existing = Self::default();
        let mut statement = conn.prepare("SELECT slug, name, domains FROM company")?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        for row in rows {
            let (slug, name, domains) = row?;
            existing.slugs.extend(slug);
            existing.names.insert(fold(name.trim()));
            existing.domains.extend(domains.lines().map(registered));
        }
        Ok(existing)
    }

    /// Whether a company with this list slug, registered domain, or name is
    /// there (DR-05: the same registered domain, then the same name).
    pub(crate) fn has(&self, name: &str, slug: Option<&str>, domains: &[String]) -> bool {
        slug.is_some_and(|slug| self.slugs.contains(slug))
            || domains
                .iter()
                .any(|domain| self.domains.contains(&registered(domain)))
            || self.names.contains(&fold(name.trim()))
    }

    /// Count a company as there from now on.
    pub(crate) fn add(&mut self, name: &str, slug: Option<&str>, domains: &[String]) {
        self.names.insert(fold(name.trim()));
        self.slugs.extend(slug.map(str::to_owned));
        self.domains
            .extend(domains.iter().map(|domain| registered(domain)));
    }
}
