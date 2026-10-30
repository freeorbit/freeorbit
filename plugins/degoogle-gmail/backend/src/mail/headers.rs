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
