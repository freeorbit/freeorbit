//! The places a user can tick (PW-02): each product's kind, its name, and
//! whether it holds two-factor codes, which shows Where codes go (D-PW-009).

use serde::Serialize;
use specta::Type;

/// What a source is: one browser profile, one phone, or one authenticator app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
#[serde(rename = "CrosslinkSourceKind")]
pub enum SourceKind {
    Browser,
    Phone,
    Authenticator,
}

impl SourceKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            SourceKind::Browser => "browser",
            SourceKind::Phone => "phone",
            SourceKind::Authenticator => "authenticator",
        }
    }

    /// The kind a stored name is, or None for one the schema never holds.
    pub(crate) fn parse(name: &str) -> Option<SourceKind> {
        [
            SourceKind::Browser,
            SourceKind::Phone,
            SourceKind::Authenticator,
        ]
        .into_iter()
        .find(|k| k.as_str() == name)
    }
}

/// One product the Sources step offers, in the order the step shows them.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "CrosslinkProduct")]
pub struct Product {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: SourceKind,
    /// It holds two-factor codes, so a source of it needs Where codes go.
    pub holds_codes: bool,
    /// Safari and Apple Passwords export and import only on a Mac (PW-02.3).
    pub mac_only: bool,
}

const fn product(id: &'static str, name: &'static str, kind: SourceKind) -> Product {
    Product {
        id,
        name,
        kind,
        holds_codes: matches!(kind, SourceKind::Authenticator),
        mac_only: false,
    }
}

/// Every product a source can be, browsers, then phones, then authenticators.
pub const PRODUCTS: &[Product] = &[
    product("chrome", "Chrome", SourceKind::Browser),
    product("edge", "Edge", SourceKind::Browser),
    product("brave", "Brave", SourceKind::Browser),
    product("vivaldi", "Vivaldi", SourceKind::Browser),
    product("opera", "Opera", SourceKind::Browser),
    product("firefox", "Firefox", SourceKind::Browser),
    Product {
        mac_only: true,
        ..product("safari", "Safari", SourceKind::Browser)
    },
    // Apple Passwords keeps codes beside passwords, so it waits for them too.
    Product {
        holds_codes: true,
        mac_only: true,
        ..product("apple-passwords", "Apple Passwords", SourceKind::Browser)
    },
    product("android", "Android", SourceKind::Phone),
    product("iphone", "iPhone", SourceKind::Phone),
    product(
        "google-authenticator",
        "Google Authenticator",
        SourceKind::Authenticator,
    ),
    product(
        "microsoft-authenticator",
        "Microsoft Authenticator",
        SourceKind::Authenticator,
    ),
    product("authy", "Authy", SourceKind::Authenticator),
];

/// The product with this id.
pub(crate) fn find(id: &str) -> Option<&'static Product> {
    PRODUCTS.iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stories_products_are_offered_once_each() {
        // PW-02.1
        let mut ids: Vec<&str> = PRODUCTS.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), 13);
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 13);
        let count = |kind| PRODUCTS.iter().filter(|p| p.kind == kind).count();
        assert_eq!(
            (
                count(SourceKind::Browser),
                count(SourceKind::Phone),
                count(SourceKind::Authenticator)
            ),
            (8, 2, 3)
        );
    }

    #[test]
    fn only_apple_is_mac_only_and_codes_live_in_authenticators_and_apple_passwords() {
        let mac: Vec<&str> = PRODUCTS
            .iter()
            .filter(|p| p.mac_only)
            .map(|p| p.id)
            .collect();
        assert_eq!(mac, ["safari", "apple-passwords"]);
        let codes: Vec<&str> = PRODUCTS
            .iter()
            .filter(|p| p.holds_codes)
            .map(|p| p.id)
            .collect();
        assert_eq!(
            codes,
            [
                "apple-passwords",
                "google-authenticator",
                "microsoft-authenticator",
                "authy"
            ]
        );
    }
}
