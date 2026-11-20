//! The checks made on web addresses and hosts wherever a service's site is
//! matched: whether a host is on a domain, a host's site, and the form two
//! mentions of one page share (MOD-204, MOD-244). Each caller keeps its own
//! scheme rule.

use psl::Psl;
use url::Url;

/// Whether `host` is a subdomain of `domain`, such as `help.northbank.test`
/// of `northbank.test`. The domain itself is not.
pub(crate) fn is_subdomain(host: &str, domain: &str) -> bool {
    host.strip_suffix(domain)
        .is_some_and(|rest| rest.ends_with('.'))
}

/// Whether `host` is `domain` or one of its subdomains.
pub(crate) fn under_domain(host: &str, domain: &str) -> bool {
    host == domain || is_subdomain(host, domain)
}

/// A host's site: its registrable domain, in lower case. An IP address is
/// its own.
pub(crate) fn site(host: &str) -> String {
    let host = host.trim_end_matches('.').to_lowercase();
    // The suffix list would read 192.0.2.7 as the site 2.7 (MOD-244).
    if host
        .trim_matches(['[', ']'])
        .parse::<std::net::IpAddr>()
        .is_ok()
    {
        return host;
    }
    psl::List
        .domain(host.as_bytes())
        .and_then(|domain| std::str::from_utf8(domain.as_bytes()).ok())
        .map_or(host.clone(), str::to_owned)
}

/// The form two mentions of one page share: the address without its
/// fragment or a trailing slash.
pub(crate) fn page_key(mut url: Url) -> String {
    url.set_fragment(None);
    url.as_str().trim_end_matches('/').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_host_is_under_its_domain_and_its_subdomains_only() {
        assert!(under_domain("northbank.test", "northbank.test"));
        assert!(under_domain("help.northbank.test", "northbank.test"));
        assert!(!under_domain("evilnorthbank.test", "northbank.test"));
        assert!(!under_domain("northbank.test.evil", "northbank.test"));
        assert!(!is_subdomain("northbank.test", "northbank.test"));
    }

    #[test]
    fn a_hosts_site_is_its_registrable_domain() {
        assert_eq!(site("help.northbank.test"), "northbank.test");
        assert_eq!(site("Mail.Example.co.uk."), "example.co.uk");
        assert_eq!(site("192.0.2.7"), "192.0.2.7");
        assert_eq!(site("[2001:db8::1]"), "[2001:db8::1]");
    }

    #[test]
    fn one_page_drops_its_fragment_and_trailing_slash() {
        let key = |s: &str| page_key(Url::parse(s).unwrap());
        assert_eq!(
            key("https://help.northbank.test/email/#top"),
            key("https://help.northbank.test/email")
        );
        assert_ne!(
            key("https://help.northbank.test/email"),
            key("https://help.northbank.test/phone")
        );
    }
}
