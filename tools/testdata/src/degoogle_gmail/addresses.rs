//! D13 new-address inputs (GM-06, GM-24), as one committed fixture. Every
//! line names the verdict the setup step gives. Inputs the spec leaves
//! unclear are listed under `unclear` with the verdict Ken chose on
//! 2026-10-29, so a later change to those rules shows up here.

use std::path::Path;

const ACCEPTED: &[&str] = &[
    "mara.lindqvist@newmail.example.net",
    "MARA.LINDQVIST@NEWMAIL.EXAMPLE.NET",
    "mara.lindqvist+move@newmail.example.net",
    "  mara.lindqvist@newmail.example.net  ",
    "tomas@okafor.example.org",
    "tomas@mail.okafor.example.org",
    "Tomas@OKAFOR.Example.ORG",
    "tomas+move@okafor.example.org",
    "mail@okafor.example.org",
    "mara.lindqvist@other-provider.example.net",
    "tomas@xn--okfor-1qa.example",
];

const REFUSED: &[&str] = &[
    "mara.lindqvist",
    "you@",
    "@okafor.example.org",
    "tomas@@okafor.example.org",
    "tomas@okafor.invalid",
    "user@localhost",
    "tomas@okafor",
    "tomas@okafor.example.org.",
    "tomas@[192.0.2.10]",
    "\"tomas\"@okafor.example.org",
    "Tomas Okafor <tomas@okafor.example.org>",
    "mailto:tomas@okafor.example.org",
    "tomás@okafor.example.org",
    "tomas@okáfor.example",
    "tomas@\u{043e}kafor.example.org",
    "tomas@oka\u{200b}for.example.org",
    "mara@gmail.com",
];

pub fn fixture() -> String {
    let long_local = "a".repeat(64);
    let too_long_local = "a".repeat(65);
    let long_label = "b".repeat(64);
    let long_address = format!("{}@{}.example", "c".repeat(60), "d".repeat(200));
    let mut accepted: Vec<String> = ACCEPTED.iter().map(|s| s.to_string()).collect();
    accepted.push(format!("{long_local}@newmail.example.net"));
    let mut refused: Vec<String> = REFUSED.iter().map(|s| s.to_string()).collect();
    refused.extend([
        format!("{too_long_local}@newmail.example.net"),
        format!("tomas@{long_label}.example.org"),
        long_address,
    ]);
    let list = |items: &[String]| {
        items
            .iter()
            .map(|item| format!("  {},\n", toml_string(item)))
            .collect::<String>()
    };
    format!(
        "# Fixture addr-inputs. D13 and the addr-own fixtures. GM-06, GM-24.\n\
         # Spaces around an address are trimmed. A name, mailto:, or non-ASCII\n\
         # letter is refused. Any domain is accepted with advanced mode off.\n\n\
         accepted = [\n{}]\n\nrefused = [\n{}]\n",
        list(&accepted),
        list(&refused),
    )
}

fn toml_string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if !c.is_ascii() || c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    std::fs::write(dir.join("addr-inputs.toml"), fixture()).map_err(|err| err.to_string())
}

#[cfg(test)]
mod tests {
    use dealphabet_degoogle_gmail::check_address;

    use super::*;

    fn parsed() -> (Vec<String>, Vec<String>) {
        let committed =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/degoogle-gmail/addr-inputs.toml");
        let text = std::fs::read_to_string(committed).unwrap();
        let table: toml::Table = toml::from_str(&text).unwrap();
        let strings = |key: &str| {
            table[key]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect()
        };
        (strings("accepted"), strings("refused"))
    }

    #[test]
    fn every_accepted_input_is_kept() {
        for input in parsed().0 {
            assert!(
                check_address(&input, "name@proton.me").is_ok(),
                "{input:?} was refused"
            );
        }
    }

    #[test]
    fn every_refused_input_keeps_the_user_on_the_step() {
        for input in parsed().1 {
            assert!(
                check_address(&input, "name@proton.me").is_err(),
                "{input:?} was accepted"
            );
        }
    }
}
