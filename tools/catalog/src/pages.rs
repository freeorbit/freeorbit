//! Reading a cited page. Behind `Pages`, so a test uses a local server.

use std::io::Read;
use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::redirect::Policy;
use reqwest::{StatusCode, Url};
use sha2::{Digest, Sha256};

/// The most of a page that is read (SEC-PARSE).
pub const MAX_PAGE_BYTES: u64 = 2 * 1024 * 1024;
const FETCH_LIMIT: Duration = Duration::from_secs(20);
const CONNECT_LIMIT: Duration = Duration::from_secs(10);
const MAX_REDIRECTS: usize = 5;
/// Bytes of the SHA-256 kept, which is plenty to see a page change.
const HASH_BYTES: usize = 8;

/// How a page answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageAnswer {
    /// The page's text, without its markup.
    Text(String),
    /// The server is there and refuses the tool. The link may be fine.
    Blocked(String),
    /// No such page, no answer, or a redirect that was refused.
    Failed(String),
}

impl PageAnswer {
    /// The hash a state entry keeps: empty unless the page gave text.
    pub fn hash(&self) -> String {
        match self {
            Self::Text(text) if !text.is_empty() => {
                let digest = Sha256::digest(text.as_bytes());
                digest[..HASH_BYTES]
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect()
            }
            _ => String::new(),
        }
    }
}

/// Something that can read a page.
pub trait Pages {
    fn fetch(&self, address: &str) -> PageAnswer;
}

/// The real reader. Certificates are checked, a redirect stays on the host
/// that was asked for, and only `https` leaves this computer (SEC-NET).
#[derive(Debug, Clone)]
pub struct HttpPages {
    limit: u64,
}

impl Default for HttpPages {
    fn default() -> Self {
        Self {
            limit: MAX_PAGE_BYTES,
        }
    }
}

impl HttpPages {
    /// A reader that stops after this many bytes.
    pub fn with_limit(limit: u64) -> Self {
        Self { limit }
    }

    fn read(&self, url: &Url) -> Result<PageAnswer, String> {
        let client = client(on_this_computer(url))?;
        let response = client
            .get(url.clone())
            .send()
            .map_err(|_| "it did not answer".to_owned())?;
        let status = response.status();
        if status.is_redirection() {
            return Ok(PageAnswer::Failed(
                "it redirects to another host, which is refused".to_owned(),
            ));
        }
        if is_block(status) {
            return Ok(PageAnswer::Blocked(format!("it answered {status}")));
        }
        if !status.is_success() {
            return Ok(PageAnswer::Failed(format!("it answered {status}")));
        }
        let mut body = Vec::new();
        response
            .take(self.limit)
            .read_to_end(&mut body)
            .map_err(|_| "its text could not be read".to_owned())?;
        Ok(PageAnswer::Text(page_text(&String::from_utf8_lossy(&body))))
    }
}

impl Pages for HttpPages {
    fn fetch(&self, address: &str) -> PageAnswer {
        let Ok(url) = Url::parse(address) else {
            return PageAnswer::Failed("it is not a web address".to_owned());
        };
        if url.scheme() != "https" && !on_this_computer(&url) {
            return PageAnswer::Failed("it is not https".to_owned());
        }
        self.read(&url).unwrap_or_else(PageAnswer::Failed)
    }
}

/// The answers that mean "not to a tool", not "no such page".
fn is_block(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::UNAUTHORIZED
            | StatusCode::FORBIDDEN
            | StatusCode::NOT_ACCEPTABLE
            | StatusCode::TOO_MANY_REQUESTS
            | StatusCode::UNAVAILABLE_FOR_LEGAL_REASONS
            | StatusCode::SERVICE_UNAVAILABLE
    )
}

fn on_this_computer(url: &Url) -> bool {
    matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"))
}

fn client(local: bool) -> Result<Client, String> {
    let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    let tls = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_| "TLS could not start".to_owned())?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let mut builder = Client::builder()
        .tls_backend_preconfigured(tls)
        .redirect(same_host_only())
        .user_agent(concat!("dealphabet-catalog/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(CONNECT_LIMIT)
        .timeout(FETCH_LIMIT);
    if local {
        builder = builder.no_proxy();
    }
    builder
        .build()
        .map_err(|_| "TLS could not start".to_owned())
}

/// A redirect may stay on the host asked for, and may not drop `https`.
fn same_host_only() -> Policy {
    Policy::custom(|attempt| {
        let first = attempt.previous().first();
        let same_host = first.is_some_and(|url| url.host_str() == attempt.url().host_str());
        let dropped = attempt.previous().iter().any(|url| url.scheme() == "https")
            && attempt.url().scheme() != "https";
        if same_host && !dropped && attempt.previous().len() <= MAX_REDIRECTS {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

/// A page's text: no markup, scripts, styles, or comments, and one space
/// between words, so a new build id in a script is not a new page.
pub fn page_text(html: &str) -> String {
    // The lower-case copy has the same byte offsets, and every cut is at `<`
    // or just after an ASCII closing mark, so each is on a char boundary.
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len() / 2);
    let mut at = 0;
    while let Some(found) = lower[at..].find('<') {
        let open = at + found;
        out.push_str(&html[at..open]);
        out.push(' ');
        let rest = &lower[open..];
        let closing = if rest.starts_with("<!--") {
            "-->"
        } else if rest.starts_with("<script") {
            "</script>"
        } else if rest.starts_with("<style") {
            "</style>"
        } else {
            ">"
        };
        match rest.find(closing) {
            Some(length) => at = open + length + closing.len(),
            None => {
                at = html.len();
                break;
            }
        }
    }
    out.push_str(&html[at..]);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_text_keeps_the_words_and_drops_the_rest() {
        let html = "<html><head><style>p{}</style><SCRIPT src=a>build(1)</script></head>\
                    <!-- b --><body><p class=\"x\">Change   your\nemail</p><p>é</p></body>";
        assert_eq!(page_text(html), "Change your email é");
    }

    #[test]
    fn a_new_script_is_not_a_new_page() {
        let first = page_text("<script>a</script><p>Same</p>");
        let second = page_text("<script>b</script><p>Same</p>");
        assert_eq!(first, second);
    }

    #[test]
    fn a_page_with_no_text_has_an_empty_hash() {
        assert_eq!(PageAnswer::Text(String::new()).hash(), "");
        assert_eq!(PageAnswer::Text("words".into()).hash().len(), 16);
    }

    #[test]
    fn plain_http_is_refused_off_this_computer() {
        let answer = HttpPages::default().fetch("http://help.lumen.test/a");
        assert_eq!(answer, PageAnswer::Failed("it is not https".to_owned()));
    }
}
