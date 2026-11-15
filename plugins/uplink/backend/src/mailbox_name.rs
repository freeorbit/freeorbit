//! Folder names on the wire in IMAP's modified UTF-7 (RFC 3501 5.1.3). The
//! app keeps names in UTF-8; only the IMAP calls see this form, so a label
//! such as `Receipts ✓` is filed under the name the count asks for.

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+,";

/// A UTF-8 folder name as the server wants it.
pub fn encode(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut run: Vec<u16> = Vec::new();
    for c in name.chars() {
        if (' '..='~').contains(&c) {
            flush(&mut out, &mut run);
            if c == '&' {
                out.push_str("&-");
            } else {
                out.push(c);
            }
        } else {
            let mut units = [0u16; 2];
            run.extend_from_slice(c.encode_utf16(&mut units));
        }
    }
    flush(&mut out, &mut run);
    out
}

/// One run of other characters, as `&` base64 of UTF-16BE `-`.
fn flush(out: &mut String, run: &mut Vec<u16>) {
    if run.is_empty() {
        return;
    }
    let bytes: Vec<u8> = run.iter().flat_map(|unit| unit.to_be_bytes()).collect();
    out.push('&');
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        let sextets = chunk.len() + 1;
        for i in 0..sextets {
            out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
        }
    }
    out.push('-');
    run.clear();
}

/// A name from the server in UTF-8. A name that is not valid modified UTF-7
/// comes back as sent, so a stranger's folder name never fails a listing
/// (SEC-PARSE).
pub fn decode(wire: &str) -> String {
    try_decode(wire).unwrap_or_else(|| wire.to_owned())
}

fn try_decode(wire: &str) -> Option<String> {
    let mut out = String::with_capacity(wire.len());
    let mut rest = wire;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let end = after.find('-')?;
        let coded = &after[..end];
        if coded.is_empty() {
            out.push('&');
        } else {
            let mut bits = 0u32;
            let mut count = 0u32;
            let mut bytes = Vec::new();
            for c in coded.bytes() {
                let value = ALPHABET.iter().position(|&a| a == c)? as u32;
                bits = (bits << 6) | value;
                count += 6;
                if count >= 8 {
                    count -= 8;
                    bytes.push((bits >> count) as u8);
                    bits &= (1 << count) - 1;
                }
            }
            if bytes.len() % 2 != 0 {
                return None;
            }
            let units: Vec<u16> = bytes
                .chunks(2)
                .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
                .collect();
            out.push_str(&String::from_utf16(&units).ok()?);
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_go_in_modified_utf7_and_come_back() {
        // RFC 3501 5.1.3's own example, then the label that lost its mail.
        let cases = [
            ("~peter/mail/台北/日本語", "~peter/mail/&U,BTFw-/&ZeVnLIqe-"),
            ("Receipts ✓", "Receipts &JxM-"),
            ("Tom & Jerry", "Tom &- Jerry"),
            ("Inbox", "Inbox"),
            ("Zoë 😀", "Zo&AOs- &2D3eAA-"),
        ];
        for (name, wire) in cases {
            assert_eq!(encode(name), wire, "{name}");
            assert_eq!(decode(wire), name, "{wire}");
        }
    }

    #[test]
    fn a_name_that_is_not_modified_utf7_comes_back_as_sent() {
        for wire in ["&", "&ZeV", "&!!-", "&AA-"] {
            assert_eq!(decode(wire), wire);
        }
    }
}
