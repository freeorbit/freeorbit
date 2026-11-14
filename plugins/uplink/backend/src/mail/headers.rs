//! Mail header decoding: addresses, RFC 2047 encoded words, and dates.
//! Header values come from anyone who mails the user, so nothing here may
//! panic on bad input (SEC-PARSE).

use std::collections::BTreeMap;

/// The first value of a header, by lower-case name.
pub fn header<'a>(headers: &'a [(String, String)], name: &'a str) -> Option<&'a str> {
    headers_named(headers, name).next()
}

/// Every value of a header, by lower-case name.
pub fn headers_named<'a>(
    headers: &'a [(String, String)],
    name: &'a str,
) -> impl Iterator<Item = &'a str> {
    headers
        .iter()
        .filter(move |(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

/// The longest unsubscribe link kept. It comes from a stranger's header.
const MAX_LINK: usize = 2048;

/// One unsubscribe link from a List-Unsubscribe header, cleaned, with the
/// host it leads to: the web host, or the mail domain of a mailto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsubscribeLink {
    pub link: String,
    pub host: String,
    pub web: bool,
}

/// The links a message's List-Unsubscribe headers hold (RFC 2369, GM-16),
/// in order. Only `https` and `mailto` are kept, so a `javascript:` or `http:`
/// value is dropped. A web link with a user part, which hides the real host
/// (SEC-052), is refused. A mailto keeps one address and at most its subject
/// and body, so a sender cannot add recipients or an attachment (SEC-053).
pub fn unsubscribe_links(headers: &[(String, String)]) -> Vec<UnsubscribeLink> {
    let mut out = Vec::new();
    for value in headers_named(headers, "list-unsubscribe") {
        let mut rest = value;
        while let Some(start) = rest.find('<') {
            let after = &rest[start + 1..];
            let Some(end) = after.find('>') else { break };
            let link: String = after[..end]
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            rest = &after[end + 1..];
            if link.len() > MAX_LINK || link.chars().any(char::is_control) {
                continue;
            }
            if let Some(found) = web_link(&link).or_else(|| mail_link(&link)) {
                out.push(found);
            }
        }
    }
    out
}

fn web_link(link: &str) -> Option<UnsubscribeLink> {
    let lower = link.to_ascii_lowercase();
    let rest = lower.strip_prefix("https://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    // A host of letters, digits, dots and hyphens, and an optional port: a
    // browser reads `\`, `%`, or a user part in a way this split does not
    // (SEC-052, SEC-055).
    let (name, port) = authority.split_once(':').unwrap_or((authority, ""));
    let plain_name = name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || ".-".contains(c));
    if name.is_empty() || !plain_name || !port.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let host = authority
        .split(':')
        .next()?
        .trim_end_matches('.')
        .to_owned();
    if host.is_empty() {
        return None;
    }
    Some(UnsubscribeLink {
        link: format!("https://{}", &link["https://".len()..]),
        host,
        web: true,
    })
}

fn mail_link(link: &str) -> Option<UnsubscribeLink> {
    if !link.to_ascii_lowercase().starts_with("mailto:") {
        return None;
    }
    let body = &link["mailto:".len()..];
    let (address, query) = body.split_once('?').unwrap_or((body, ""));
    let (local, domain) = address.split_once('@')?;
    // No `%` on either side: a mail app decodes `%40` and `%2C` into more
    // recipients (SEC-053, SEC-056).
    let plain = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c))
    };
    if !plain(local) || !plain(domain) {
        return None;
    }
    // Only subject and body, and only already-encoded safe characters.
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            matches!(key.to_ascii_lowercase().as_str(), "subject" | "body")
                && value
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "%._~+-".contains(c))
        })
        .collect();
    let mut cleaned = format!("mailto:{local}@{domain}");
    if !kept.is_empty() {
        cleaned.push('?');
        cleaned.push_str(&kept.join("&"));
    }
    Some(UnsubscribeLink {
        link: cleaned,
        host: domain.to_ascii_lowercase(),
        web: false,
    })
}

/// Each address in a header value, with its host.
pub fn mailboxes(value: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = value;
    let mut saw_bracket = false;
    while let Some(start) = rest.find('<') {
        saw_bracket = true;
        let after = &rest[start + 1..];
        let Some(end) = after.find('>') else {
            break;
        };
        if let Some(pair) = mailbox(&after[..end]) {
            out.push(pair);
        }
        rest = &after[end + 1..];
    }
    if !saw_bracket {
        if let Some(pair) = mailbox(value) {
            out.push(pair);
        }
    }
    out
}

/// One address as lower-case `local@host`, with its host.
fn mailbox(value: &str) -> Option<(String, String)> {
    let addr = value
        .trim()
        .trim_matches(|c| c == '<' || c == '>' || c == '"');
    let at = addr.rfind('@')?;
    let local = addr[..at].trim().to_ascii_lowercase();
    let host = addr[at + 1..]
        .trim()
        .trim_matches(|c| c == '>' || c == '"')
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if local.is_empty() || host.is_empty() || host.contains(' ') || local.contains(' ') {
        return None;
    }
    Some((format!("{local}@{host}"), host))
}

/// The sender domain of each address in a header value.
pub fn domains_in(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = value;
    while let Some(start) = rest.find('<') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('>') else {
            break;
        };
        if let Some(domain) = sender_domain(&format!("<{}>", &after[..end])) {
            out.push(domain);
        }
        rest = &after[end + 1..];
    }
    if out.is_empty() {
        if let Some(domain) = sender_domain(value) {
            out.push(domain);
        }
    }
    out
}

/// The host of a List-Id value.
pub fn list_host(value: &str) -> Option<String> {
    let inside = if let Some(start) = value.rfind('<') {
        let rest = &value[start + 1..];
        let end = rest.find('>')?;
        rest[..end].trim()
    } else {
        value.trim()
    };
    let host = inside.rsplit('@').next()?.trim().trim_matches('.');
    if host.is_empty() || host.contains(' ') {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

/// The quoted name in a List-Id value.
pub fn list_phrase(value: &str) -> Option<String> {
    let rest = value.trim().strip_prefix('"')?;
    let end = rest.find('"')?;
    let phrase = rest[..end].trim();
    if phrase.is_empty() {
        None
    } else {
        Some(phrase.to_owned())
    }
}

/// A Subject with its RFC 2047 encoded words decoded.
pub fn decode_subject(raw: &str) -> String {
    let mut out = String::new();
    let mut rest = raw;
    while let Some(start) = rest.find("=?") {
        out.push_str(&rest[..start]);
        match take_encoded(&rest[start..]) {
            Some((text, used)) => {
                out.push_str(&text);
                rest = &rest[start + used..];
                let trimmed = rest.trim_start();
                if trimmed.starts_with("=?") && trimmed.len() != rest.len() {
                    rest = trimmed;
                }
            }
            None => {
                out.push_str("=?");
                rest = &rest[start + 2..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// One encoded word at the start of `value`, and the bytes it used.
fn take_encoded(value: &str) -> Option<(String, usize)> {
    let rest = value.strip_prefix("=?")?;
    let (charset, rest) = rest.split_once('?')?;
    let (encoding, rest) = rest.split_once('?')?;
    let (data, _) = rest.split_once("?=")?;
    let used = value.len() - rest.len() + data.len() + 2;
    let bytes = if encoding.eq_ignore_ascii_case("b") {
        decode_base64(data)?
    } else if encoding.eq_ignore_ascii_case("q") {
        decode_q(data)
    } else {
        return None;
    };
    Some((bytes_as_text(charset, &bytes), used))
}

/// Q-encoded bytes. `=` with no two hex digits after it is kept as is.
fn decode_q(input: &str) -> Vec<u8> {
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'_' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'=' && i + 2 < bytes.len() {
            // On bytes, so a non-ASCII character after `=` is not split.
            match (hex_digit(bytes[i + 1]), hex_digit(bytes[i + 2])) {
                (Some(high), Some(low)) => {
                    out.push((high << 4) | low);
                    i += 3;
                }
                _ => {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}

/// The value of one hex digit.
fn hex_digit(byte: u8) -> Option<u8> {
    (byte as char).to_digit(16).map(|digit| digit as u8)
}

/// Base64 bytes, or none on a character outside the alphabet.
fn decode_base64(input: &str) -> Option<Vec<u8>> {
    fn val(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut out = Vec::new();
    let clean: Vec<u8> = input
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace() && *byte != b'=')
        .collect();
    let mut i = 0;
    while i + 1 < clean.len() {
        let a = val(clean[i])?;
        let b = val(clean[i + 1])?;
        out.push((a << 2) | (b >> 4));
        if i + 2 >= clean.len() {
            break;
        }
        let c = val(clean[i + 2])?;
        out.push((b << 4) | (c >> 2));
        if i + 3 >= clean.len() {
            break;
        }
        let d = val(clean[i + 3])?;
        out.push((c << 6) | d);
        i += 4;
    }
    Some(out)
}

/// Decoded bytes as text in their charset, Latin-1 or else UTF-8.
fn bytes_as_text(charset: &str, bytes: &[u8]) -> String {
    if charset.eq_ignore_ascii_case("iso-8859-1") || charset.eq_ignore_ascii_case("latin1") {
        bytes.iter().map(|byte| char::from(*byte)).collect()
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

/// The `YYYY-MM-DD` day of a Date header, from ISO or RFC 5322 form.
pub fn parse_date(value: &str) -> Option<String> {
    // On bytes, so a non-ASCII time zone name cannot split a character.
    for window in value.as_bytes().windows(10) {
        if window[4] != b'-' || window[7] != b'-' {
            continue;
        }
        let (Some(year), Some(month), Some(day)) = (
            digits(&window[0..4]),
            digits(&window[5..7]),
            digits(&window[8..10]),
        ) else {
            continue;
        };
        if (1970..=2100).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day) {
            return Some(format!("{year:04}-{month:02}-{day:02}"));
        }
    }
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let lower = value.to_ascii_lowercase();
    let (month, pos, len) = MONTHS.iter().enumerate().find_map(|(index, month)| {
        lower
            .find(month)
            .map(|pos| (index as u32 + 1, pos, month.len()))
    })?;
    let day: u32 = value[..pos]
        .split(|c: char| !c.is_ascii_digit())
        .rfind(|part| !part.is_empty())?
        .parse()
        .ok()?;
    let year: u32 = value[pos + len..]
        .split(|c: char| !c.is_ascii_digit())
        .find(|part| part.len() == 4)?
        .parse()
        .ok()?;
    if !(1..=31).contains(&day) || !(1970..=2100).contains(&year) {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

/// The number in a run of ASCII digits.
fn digits(bytes: &[u8]) -> Option<u32> {
    bytes.iter().try_fold(0u32, |n, byte| {
        byte.is_ascii_digit()
            .then(|| n * 10 + u32::from(byte - b'0'))
    })
}

/// The first address in a header value, in lower case.
pub fn first_address(value: &str) -> Option<String> {
    let first = value.split(',').next()?;
    let address = match first.rfind('<') {
        Some(start) => first[start + 1..].split('>').next()?.trim(),
        None => first.trim(),
    };
    (address.contains('@') && !address.contains(' ')).then(|| address.to_ascii_lowercase())
}

/// The most common address in the counts, if any.
pub fn top_address(counts: &BTreeMap<String, u64>) -> Option<String> {
    counts
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
        .map(|(address, _)| address.clone())
}

/// The domain of the address in a From header. The local part is not kept.
pub fn sender_domain(from: &str) -> Option<String> {
    let addr = if let Some(start) = from.rfind('<') {
        let rest = &from[start + 1..];
        let end = rest.find('>')?;
        rest[..end].trim()
    } else {
        from.trim()
    };
    let at = addr.rfind('@')?;
    let host = addr[at + 1..].trim().trim_matches(|c| c == '>' || c == '"');
    let host = host.to_ascii_lowercase();
    if host.is_empty() || host.contains(' ') {
        None
    } else {
        Some(host)
    }
}

#[cfg(test)]
mod tests {
    fn list(value: &str) -> Vec<(String, String)> {
        vec![("list-unsubscribe".to_owned(), value.to_owned())]
    }

    fn links(value: &str) -> Vec<String> {
        super::unsubscribe_links(&list(value))
            .into_iter()
            .map(|l| l.link)
            .collect()
    }

    #[test]
    fn both_kinds_of_unsubscribe_link_are_read_in_order() {
        let both = super::unsubscribe_links(&list(
            "<mailto:leave@list.test?subject=stop>, <https://list.test/u/abc>",
        ));
        assert_eq!(both.len(), 2);
        assert_eq!((both[0].web, both[0].host.as_str()), (false, "list.test"));
        assert_eq!((both[1].web, both[1].host.as_str()), (true, "list.test"));
        assert_eq!(both[1].link, "https://list.test/u/abc");
    }

    #[test]
    fn no_other_scheme_and_no_hidden_host_is_offered() {
        for value in [
            "<https://>",
            "https://list.test/no-brackets",
            "<https://bank.test@evil.test/u>",
            "<https://list.test/u/\u{7}abc>",
            "<https://evil.test\\.list.test/u>",
            "<https://evil.test%2F.list.test/u>",
            "<https://list.test:80x/u>",
        ] {
            assert!(links(value).is_empty(), "{value}");
        }
        assert_eq!(
            links("< https://list.test/u/abc >"),
            ["https://list.test/u/abc"]
        );
        assert_eq!(
            links("<https://list.test:443/u>"),
            ["https://list.test:443/u"]
        );
        let long = format!("<https://list.test/{}>", "a".repeat(2049));
        assert!(links(&long).is_empty(), "past MAX_LINK");
    }

    /// The `list-unsubscribe` input classes of `formats.md` (GM-16, R-GM-48),
    /// each header as its folded lines, unfolded as the mbox reader does.
    /// A row whose Expect the app does not meet yet is in `GAPS`.
    #[test]
    fn each_list_unsubscribe_class_gives_its_links() {
        const GAPS: &[&str] = &[
            // The spec offers it marked off-site; the app refuses a user part (SEC-052).
            "Off the service's site",
        ];
        let huge = {
            let pad = "a".repeat(300);
            let mut links = vec![
                format!("<mailto:leave@list.test?subject={pad}>"),
                format!("<http://list.test/unsub/000/{pad}>"),
            ];
            links.extend((2..200).map(|i| format!("<https://list.test/unsub/{i:03}/{pad}>")));
            format!("List-Unsubscribe: {}", links.join(",\n "))
        };
        let first_https = format!("https://list.test/unsub/002/{}", "a".repeat(300));
        let rows: Vec<(&str, Vec<String>, Vec<&str>)> = vec![
            (
                "A kind never offered",
                vec!["List-Unsubscribe: <http://list.test/u>, <javascript:alert(1)>, <data:text/html,x>, <ftp://list.test/u>, <file:///tmp/u>".into()],
                vec![],
            ),
            ("Empty", vec!["List-Unsubscribe:".into()], vec![]),
            ("Empty", vec!["List-Unsubscribe: <>".into()], vec![]),
            ("Empty", vec!["List-Unsubscribe: (a comment only)".into()], vec![]),
            (
                "Folded or commented",
                vec![
                    "List-Unsubscribe: (=?utf-8?Q?Abmelden_=C3=BCber_diesen_Link?=)".into(),
                    " <mailto:leave@list.test?subject=leave>,".into(),
                    " <https://list.test/unsub/folded>".into(),
                ],
                vec!["mailto:leave@list.test?subject=leave", "https://list.test/unsub/folded"],
            ),
            ("Off the service's site", vec!["List-Unsubscribe: <https://list.test@evil.invalid/x>".into()], vec!["https://list.test@evil.invalid/x"]),
        ];
        let mut gaps = Vec::new();
        for (class, lines, want) in rows {
            let got: Vec<String> = unsubscribe_links(&crate::mail::mbox::unfold(&lines))
                .into_iter()
                .map(|l| l.link)
                .collect();
            if got != want {
                gaps.push(class);
            }
        }
        assert_eq!(gaps, GAPS);
        let huge: Vec<_> = unsubscribe_links(&crate::mail::mbox::unfold(
            &huge.lines().map(str::to_owned).collect::<Vec<_>>(),
        ));
        assert!(huge.len() >= 64 * 1024 / 400, "Huge: {} links", huge.len());
        assert_eq!(
            huge.iter().find(|l| l.web).map(|l| l.link.as_str()),
            Some(first_https.as_str()),
            "Huge"
        );
    }

    #[test]
    fn a_mailto_keeps_one_address_and_only_its_subject_and_body() {
        assert_eq!(
            links("<mailto:leave@list.test?subject=stop%20please&cc=boss@evil.test&bcc=x@evil.test&attach=/etc/passwd&body=bye>"),
            ["mailto:leave@list.test?subject=stop%20please&body=bye"]
        );
        assert!(
            links("<mailto:a@list.test,b@evil.test>").is_empty(),
            "one recipient only"
        );
        assert!(
            links("<mailto:b%40evil.test%2Ca@list.test>").is_empty(),
            "no encoded extra recipient"
        );
        assert!(links("<mailto:nobody>").is_empty());
    }

    use super::*;

    #[test]
    fn a_date_with_a_non_ascii_zone_name_does_not_panic() {
        assert_eq!(
            parse_date("Tue, 28 Oct 2026 09:05:00 +0100 (Mitteleuropäische Zeit)").as_deref(),
            Some("2026-10-28")
        );
        assert_eq!(
            parse_date("2026-10-28T09:05:00 (Zeit ä)").as_deref(),
            Some("2026-10-28")
        );
        assert_eq!(parse_date("äääää-ää-äää").as_deref(), None);
        assert_eq!(
            parse_date("ab12-34-5678 28 Oct 2026").as_deref(),
            Some("2026-10-28")
        );
    }

    #[test]
    fn a_q_word_with_a_non_ascii_byte_after_equals_does_not_panic() {
        assert_eq!(decode_subject("=?utf-8?q?=aé?="), "=aé");
        assert_eq!(decode_subject("=?utf-8?q?=é?="), "=é");
        assert_eq!(
            decode_subject("=?utf-8?q?Caf=C3=A9_au_lait?="),
            "Café au lait"
        );
    }

    #[test]
    fn b_words_and_latin1_decode() {
        assert_eq!(decode_subject("=?UTF-8?B?Q2Fmw6k=?= news"), "Café news");
        assert_eq!(decode_subject("=?iso-8859-1?q?caf=E9?="), "café");
    }
}
