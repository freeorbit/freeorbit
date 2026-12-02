//! What every HTTP client in core shares.

use std::fmt::Write;
use std::sync::Arc;
use std::time::Duration;

use reqwest::redirect::Policy;

use crate::ai::assistant::is_this_computer;

/// TLS with the same provider and roots the mail clients use, and certificates checked.
pub(crate) fn tls_config() -> Result<rustls::ClientConfig, rustls::Error> {
    let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    Ok(rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth())
}

/// A client with checked TLS that refuses redirects, so a reply cannot move a
/// request off the host that was checked. None when one cannot be built.
pub(crate) fn no_redirect_client(
    address: &str,
    timeout: Duration,
    connect: Option<Duration>,
) -> Option<reqwest::blocking::Client> {
    let mut builder = reqwest::blocking::Client::builder()
        .tls_backend_preconfigured(tls_config().ok()?)
        .redirect(Policy::none())
        .timeout(timeout);
    if let Some(connect) = connect {
        builder = builder.connect_timeout(connect);
    }
    if on_this_computer(address) {
        builder = builder.no_proxy();
    }
    for host in test_hosts() {
        builder = builder.no_proxy().resolve(&host, LOOPBACK);
    }
    builder.build().ok()
}

/// The longest any one request on a kept client may take; each request sets
/// its own, shorter limit with `.timeout`.
const KEPT_LIMIT: Duration = Duration::from_secs(600);

/// How many kept clients there may be; the oldest goes first, so an address
/// the user tried and left does not keep its connections (MOD-393).
const KEPT_COUNT: usize = 4;

/// One client per address, kept and shared, so repeated requests, as each
/// Claude check and chat question, reuse a connection and the TLS setup
/// instead of building both each time (PERF-057). A new one is built outside
/// the lock, so a slow build holds up no other request (MOD-393).
pub(crate) fn kept_client(address: &str, connect: Duration) -> Option<reqwest::blocking::Client> {
    type Kept = Vec<(String, Duration, reqwest::blocking::Client)>;
    static KEPT: std::sync::Mutex<Kept> = std::sync::Mutex::new(Vec::new());
    let find = |kept: &Kept| {
        kept.iter()
            .find(|(a, c, _)| a == address && *c == connect)
            .map(|(_, _, client)| client.clone())
    };
    if let Some(client) = find(&*KEPT.lock().ok()?) {
        return Some(client);
    }
    let built = no_redirect_client(address, KEPT_LIMIT, Some(connect))?;
    let mut kept = KEPT.lock().ok()?;
    if let Some(client) = find(&kept) {
        return Some(client);
    }
    if kept.len() >= KEPT_COUNT {
        kept.remove(0);
    }
    kept.push((address.to_owned(), connect, built.clone()));
    Some(built)
}

/// The async form of `no_redirect_client`, with only a connect limit.
pub(crate) fn no_redirect_async_client(
    address: &str,
    connect: Duration,
) -> Option<reqwest::Client> {
    let mut builder = reqwest::Client::builder()
        .tls_backend_preconfigured(tls_config().ok()?)
        .redirect(Policy::none())
        .connect_timeout(connect);
    if on_this_computer(address) {
        builder = builder.no_proxy();
    }
    for host in test_hosts() {
        builder = builder.no_proxy().resolve(&host, LOOPBACK);
    }
    builder.build().ok()
}

/// Where a test name goes. The port is the address's own.
const LOOPBACK: std::net::SocketAddr =
    std::net::SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 0);

/// In a debug build, `FREEORBIT_TEST_HOSTS=models.lan,tools.lan` sends those
/// names to this computer, so a screen can show a model or tool server on
/// another computer with the stand-in answering. A release build has none.
fn test_hosts() -> Vec<String> {
    if !cfg!(debug_assertions) {
        return Vec::new();
    }
    std::env::var("FREEORBIT_TEST_HOSTS")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|host| !host.is_empty() && !host.contains(['/', ':', '@']))
        .map(str::to_owned)
        .collect()
}

/// True for an address on this computer, which no proxy should ever see.
pub(crate) fn on_this_computer(address: &str) -> bool {
    reqwest::Url::parse(address)
        .ok()
        .is_some_and(|url| url.host_str().is_some_and(is_this_computer))
}

/// A long random key, as hex.
pub(crate) fn random_key() -> Result<String, rustls::Error> {
    let mut bytes = [0u8; 32];
    rustls::crypto::ring::default_provider()
        .secure_random
        .fill(&mut bytes)?;
    Ok(bytes.iter().fold(String::new(), |mut key, byte| {
        let _ = write!(key, "{byte:02x}");
        key
    }))
}
