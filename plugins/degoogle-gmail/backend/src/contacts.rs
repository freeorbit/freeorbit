//! Contacts from the archive's vCard files, for picking who to tell (GM-19).
//! Only the name and the email addresses are kept. They stay on this
//! computer.

/// One contact: a name to show, and its email addresses, the first one
/// preferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contact {
    pub name: String,
    pub emails: Vec<String>,
}

/// Read every card in a vCard file. A card with no name shows its first
/// address. A card with neither is left out.
pub fn parse(text: &str) -> Vec<Contact> {
    let mut out = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    for raw in text.lines() {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some(rest) = raw.strip_prefix([' ', '\t']) {
            if let Some(last) = lines.last_mut() {
                last.push_str(rest);
                continue;
            }
        }
        lines.push(raw.to_owned());
    }
    let mut name = String::new();
    let mut emails: Vec<String> = Vec::new();
    let mut inside = false;
    for line in lines {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let property = key.split(';').next().unwrap_or("").to_ascii_uppercase();
        let property = property.rsplit('.').next().unwrap_or(&property).to_owned();
        match property.as_str() {
            "BEGIN" if value.eq_ignore_ascii_case("VCARD") => {
                inside = true;
                name.clear();
                emails.clear();
            }
            "END" if value.eq_ignore_ascii_case("VCARD") && inside => {
                inside = false;
                emails.dedup();
                if let Some(first) = emails.first().cloned() {
                    let shown = if name.trim().is_empty() {
                        first
                    } else {
                        name.trim().to_owned()
                    };
                    out.push(Contact {
                        name: shown,
                        emails: std::mem::take(&mut emails),
                    });
                } else if !name.trim().is_empty() {
                    out.push(Contact {
                        name: name.trim().to_owned(),
                        emails: Vec::new(),
                    });
                }
            }
            "FN" if inside => name = unescape(value),
            "EMAIL" if inside => {
                let address = value.trim().trim_start_matches("mailto:").trim().to_owned();
                if address.contains('@') && !emails.iter().any(|e| e.eq_ignore_ascii_case(&address))
                {
                    emails.push(address);
                }
            }
            _ => {}
        }
    }
    out
}

fn unescape(value: &str) -> String {
    value
        .replace("\\,", ",")
        .replace("\\;", ";")
        .replace("\\n", " ")
        .replace("\\N", " ")
        .replace("\\\\", "\\")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_give_names_and_addresses() {
        let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Lena Okafor\r\nEMAIL;TYPE=INTERNET:lena@example.org\r\nEMAIL:lena.work@example.org\r\nEND:VCARD\r\n\
                    BEGIN:VCARD\nFN:Grandad\nTEL:+61 400 000 000\nEND:VCARD\n\
                    BEGIN:VCARD\nitem1.EMAIL:only@example.net\nEND:VCARD\n\
                    BEGIN:VCARD\nFN:Long\n  Name\\, Jr\nEMAIL:long@example.com\nEND:VCARD\n";
        let cards = parse(text);
        assert_eq!(cards.len(), 4);
        assert_eq!(
            cards[0].emails,
            ["lena@example.org", "lena.work@example.org"]
        );
        assert!(cards[1].emails.is_empty());
        assert_eq!(cards[2].name, "only@example.net");
        assert_eq!(cards[3].name, "Long Name, Jr");
    }
}
