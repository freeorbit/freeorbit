//! Companies: the shipped list (DR-03) and the companies on the user's list.

pub(crate) mod handover;
pub(crate) mod list;
pub(crate) mod mine;
pub(crate) mod own;
pub(crate) mod search;

/// Text folded for matching: lower case, with accents taken off ("Ü" is "u").
pub(crate) fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ą' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'ď' => 'd',
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => 'e',
            'ì' | 'í' | 'î' | 'ï' | 'ī' => 'i',
            'ł' | 'ľ' | 'ĺ' => 'l',
            'ñ' | 'ń' | 'ň' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => 'o',
            'ŕ' | 'ř' => 'r',
            'ś' | 'š' | 'ş' => 's',
            'ť' | 'ţ' => 't',
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => 'u',
            'ý' | 'ÿ' => 'y',
            'ź' | 'ż' | 'ž' => 'z',
            other => other,
        })
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect()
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
            existing.domains.extend(domains.lines().map(str::to_owned));
        }
        Ok(existing)
    }

    /// Whether a company with this name, list slug, or domain is there.
    pub(crate) fn has(&self, name: &str, slug: Option<&str>, domains: &[String]) -> bool {
        self.names.contains(&fold(name.trim()))
            || slug.is_some_and(|slug| self.slugs.contains(slug))
            || domains.iter().any(|domain| self.domains.contains(domain))
    }

    /// Count a company as there from now on.
    pub(crate) fn add(&mut self, name: &str, slug: Option<&str>, domains: &[String]) {
        self.names.insert(fold(name.trim()));
        self.slugs.extend(slug.map(str::to_owned));
        self.domains.extend(domains.iter().cloned());
    }
}
