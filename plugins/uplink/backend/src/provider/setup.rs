//! Setting up the new account (GM-06, GM-24). The plugin shows the picked
//! provider's signup steps and keeps the new address. It never creates the
//! account, and it does not look the address up on the network.
//!
//! An address on any domain is accepted. The Advanced help is for a domain the
//! user controls. Nothing is saved until "Use this address", so
//! leaving the step is the pause.

use freeorbit_plugin_api::rusqlite::{params, OptionalExtension};
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use crate::provider::providers::{self, Catalog};

/// The setup step for the picked provider. Absent until a provider is picked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Setup {
    pub provider_id: String,
    pub provider_name: String,
    pub site_name: String,
    pub signup: String,
    pub example: String,
    pub signup_note: String,
    pub address: Option<NewAddress>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NewAddress {
    pub address: String,
    /// The provider picked when the address was entered. It differs from the
    /// current pick after a re-pick, and the address is kept.
    pub provider_name: String,
    pub same_provider: bool,
}

/// What "Use this address" did. A refused address keeps the user on the step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UseAddress {
    pub setup: Option<Setup>,
    pub refused: Option<String>,
}

pub fn setup(ctx: &PluginContext) -> Result<Option<Setup>, PluginError> {
    setup_with(ctx, providers::catalog())
}

/// The picked provider's setup, against this catalog.
pub fn setup_with(ctx: &PluginContext, catalog: &Catalog) -> Result<Option<Setup>, PluginError> {
    let (picked, saved) = ctx.with_db(|conn| {
        let picked = conn
            .query_row(
                "SELECT provider_id FROM provider_pick WHERE id = 1",
                [],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        let saved = conn
            .query_row(
                "SELECT address, provider_id FROM new_address WHERE id = 1",
                [],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()?;
        Ok((picked, saved))
    })?;
    // A pick that left the snapshot is shown as no pick, as on the list.
    let Some(provider) = picked.and_then(|id| catalog.get(&id).ok()) else {
        return Ok(None);
    };
    let address = saved.map(|(address, entered_with)| NewAddress {
        address,
        provider_name: catalog
            .get(&entered_with)
            .map(|p| p.name.clone())
            .unwrap_or(entered_with.clone()),
        same_provider: entered_with == provider.id,
    });
    Ok(Some(Setup {
        provider_id: provider.id.clone(),
        provider_name: provider.name.clone(),
        site_name: provider.site_name.clone(),
        signup: provider.signup.clone(),
        example: provider.example.clone(),
        signup_note: provider.signup_note.clone(),
        address,
    }))
}

/// Check the address and keep it. One address is kept. Using another
/// replaces it.
pub fn use_address(ctx: &PluginContext, input: &str) -> Result<UseAddress, PluginError> {
    use_address_with(ctx, input, providers::catalog())
}

/// Keep the new address, against this catalog.
pub fn use_address_with(
    ctx: &PluginContext,
    input: &str,
    catalog: &Catalog,
) -> Result<UseAddress, PluginError> {
    let Some(current) = setup_with(ctx, catalog)? else {
        return Err(PluginError::Other(
            "Pick a provider before entering the new address.".into(),
        ));
    };
    let owner: Option<String> = ctx.with_db(|conn| {
        Ok(conn
            .query_row(
                "SELECT address FROM takeout_owner WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?)
    })?;
    let checked = check_address(input, &current.example)
        .and_then(|address| refuse_old(address, owner.as_deref()));
    let address = match checked {
        Ok(address) => address,
        Err(refused) => {
            return Ok(UseAddress {
                setup: Some(current),
                refused: Some(refused),
            })
        }
    };
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO new_address (id, address, provider_id) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET address = ?1, provider_id = ?2",
            params![address, current.provider_id],
        )?;
        Ok(())
    })?;
    Ok(UseAddress {
        setup: setup_with(ctx, catalog)?,
        refused: None,
    })
}

/// The Gmail-address refusal, also used for the address being moved.
const GMAIL_REFUSED: &str =
    "That is a Gmail address. Enter the address at the provider you are moving to.";

/// Refuse the address of the account being moved, on any domain (GM-06).
fn refuse_old(address: String, owner: Option<&str>) -> Result<String, String> {
    match owner {
        Some(old) if old.eq_ignore_ascii_case(&address) => Err(GMAIL_REFUSED.into()),
        _ => Ok(address),
    }
}

const LOCAL_MAX: usize = 64;
const ADDRESS_MAX: usize = 254;
const LABEL_MAX: usize = 63;

/// Whether the address looks usable (GM-06). Spaces around it are dropped.
/// The domain is kept in lower case, the part before the @ as typed.
/// `example` is the provider's sample address, used in the messages.
pub fn check_address(input: &str, example: &str) -> Result<String, String> {
    let text = input.trim();
    let not_full = || {
        format!(
            "This is not a full address. It needs a name, an @, and a domain, such as {example}."
        )
    };
    if text.is_empty() {
        return Err(format!("Enter the new address, such as {example}."));
    }
    if text.to_ascii_lowercase().starts_with("mailto:")
        || text.contains(['<', '>'])
        || text.contains(char::is_whitespace)
    {
        return Err(format!(
            "Enter just the address, such as {example}, with no name or mailto: before it."
        ));
    }
    if !text.is_ascii() {
        return Err(
            "Addresses with accented or non-Latin letters are not supported yet. Use an address in plain letters."
                .into(),
        );
    }
    let Some((local, domain)) = text.split_once('@') else {
        return Err(not_full());
    };
    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return Err(not_full());
    }
    if local.len() > LOCAL_MAX || text.len() > ADDRESS_MAX {
        return Err("This address is longer than mail servers accept.".into());
    }
    if !local_ok(local) {
        return Err("The part before the @ has characters that mail servers do not accept.".into());
    }
    let domain = domain.to_ascii_lowercase();
    let number = || {
        format!("The part after the @ is a number. Use an address with a domain name, such as {example}.")
    };
    if domain.starts_with('[') {
        return Err(number());
    }
    if domain.ends_with('.') {
        return Err("Take the dot off the end of the address.".into());
    }
    let labels: Vec<&str> = domain.split('.').collect();
    if labels.iter().any(|label| label.len() > LABEL_MAX) {
        return Err(format!(
            "A part of the domain between dots is longer than {LABEL_MAX} characters, which mail servers do not accept."
        ));
    }
    if labels.len() < 2 || !labels.iter().all(|label| label_ok(label)) {
        return Err(not_full());
    }
    let top = labels[labels.len() - 1];
    if top.chars().all(|c| c.is_ascii_digit()) {
        return Err(number());
    }
    if matches!(top, "invalid" | "localhost" | "local") {
        return Err("That domain cannot receive mail from other servers.".into());
    }
    if matches!(domain.as_str(), "gmail.com" | "googlemail.com") {
        return Err(GMAIL_REFUSED.into());
    }
    Ok(format!("{local}@{domain}"))
}

/// A dot-atom: letters, digits, and the RFC 5322 atext marks, with no dot at
/// either end and no two dots together. Quoted local parts are refused.
fn local_ok(local: &str) -> bool {
    const MARKS: &str = "!#$%&'*+-/=?^_`{|}~";
    !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && local
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || MARKS.contains(c))
}

fn label_ok(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= LABEL_MAX
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "name@proton.me";

    /// The `new-address` input classes of the test data's
    /// `provider/setup-faults.md` (GM-06, GM-24, R-GM-19, R-GM-56, R-GM-115, R-GM-158):
    /// each row is what is typed and the address kept, or None when it is
    /// refused. The account being moved is Mara's Gmail address.
    #[test]
    fn each_new_address_class_is_kept_or_refused_as_its_row_says() {
        const MARA: &str = "mara.lindqvist@newmail.example.net";
        const OLD: &str = "mara.lindqvist@gmail.test";
        let labels63 = |n: usize| {
            (0..n)
                .map(|i| char::from(b'a' + i as u8).to_string().repeat(63))
                .collect::<Vec<_>>()
                .join(".")
        };
        // A whole address of `total` octets: a local part, then 63-octet labels under example.net.
        let of_length = |total: usize| {
            let domain = format!("{}.example.net", labels63(3));
            format!("{}@{domain}", "m".repeat(total - domain.len() - 1))
        };
        let local = |n: usize| format!("{}@newmail.example.net", "m".repeat(n));
        let kept = |text: &str| Some(text.to_owned());
        let rows: Vec<(&str, String, Option<String>)> = vec![
            ("Well-formed", MARA.into(), kept(MARA)),
            (
                "Well-formed",
                "tomas@okafor.example.org".into(),
                kept("tomas@okafor.example.org"),
            ),
            (
                "Well-formed",
                "ines.varga@newmail.example.net".into(),
                kept("ines.varga@newmail.example.net"),
            ),
            ("Blanks at the edges", format!("  {MARA}"), kept(MARA)),
            ("Blanks at the edges", format!("{MARA}\t"), kept(MARA)),
            ("Blanks at the edges", format!("{MARA}\n"), kept(MARA)),
            (
                "Blanks at the edges",
                format!("\u{a0}{MARA}\u{3000}"),
                kept(MARA),
            ),
            ("Empty or malformed", String::new(), None),
            ("Empty or malformed", " \t\u{a0}".into(), None),
            ("Empty or malformed", "mara.lindqvist".into(), None),
            ("Empty or malformed", "mara.lindqvist@".into(), None),
            ("Empty or malformed", "@newmail.example.net".into(), None),
            (
                "Empty or malformed",
                "mara@@newmail.example.net".into(),
                None,
            ),
            (
                "Empty or malformed",
                format!("{MARA},ines.varga@newmail.example.net"),
                None,
            ),
            (
                "Inner space",
                "mara lindqvist@newmail.example.net".into(),
                None,
            ),
            (
                "Inner space",
                "mara.lindqvist@newmail .example.net".into(),
                None,
            ),
            (
                "Inner space",
                "\"mara lindqvist\"@newmail.example.net".into(),
                None,
            ),
            (
                "Not ASCII",
                "mara.lindqvist@bücher.example.net".into(),
                None,
            ),
            ("Not ASCII", "märta@newmail.example.net".into(), None),
            ("Not ASCII", "mara\u{200b}@newmail.example.net".into(), None),
            (
                "A-label domain",
                "mara.lindqvist@xn--bcher-kva.example.net".into(),
                kept("mara.lindqvist@xn--bcher-kva.example.net"),
            ),
            ("At and past RFC 5321 lengths", local(64), kept(&local(64))),
            ("At and past RFC 5321 lengths", local(65), None),
            (
                "At and past RFC 5321 lengths",
                of_length(254),
                kept(&of_length(254)),
            ),
            ("At and past RFC 5321 lengths", of_length(255), None),
            ("Huge paste", "a".repeat(1024 * 1024), None),
            ("The old address", OLD.into(), None),
            ("The old address", "mara.lindqvist@GMAIL.test".into(), None),
            ("Gmail's own domains", "mara.new@gmail.com".into(), None),
            ("Gmail's own domains", "mara.new@Gmail.COM".into(), None),
            (
                "Gmail's own domains",
                "mara.new@googlemail.com".into(),
                None,
            ),
            ("A domain no mail reaches", "mara@192.0.2.10".into(), None),
            ("A domain no mail reaches", "mara@[192.0.2.10]".into(), None),
            (
                "A domain no mail reaches",
                "mara@[IPv6:2001:db8::1]".into(),
                None,
            ),
            ("A domain no mail reaches", "mara@localhost".into(), None),
            ("A domain no mail reaches", "mara@box.local".into(), None),
            (
                "A domain no mail reaches",
                "mara@box.localhost".into(),
                None,
            ),
            ("A domain no mail reaches", "mara@new.invalid".into(), None),
        ];
        assert_eq!(of_length(254).len(), 254);
        for (class, typed, want) in rows {
            let got = check_address(&typed, EX).and_then(|address| refuse_old(address, Some(OLD)));
            let short: String = typed.chars().take(60).collect();
            assert_eq!(got.ok(), want, "{class}: {short:?}");
        }
    }

    #[test]
    fn a_plain_address_is_kept_with_the_domain_in_lower_case() {
        assert_eq!(
            check_address("  Mara.Lindqvist@NewMail.Example.NET ", EX).unwrap(),
            "Mara.Lindqvist@newmail.example.net"
        );
        assert!(check_address("mara+move@newmail.example.net", EX).is_ok());
        assert!(check_address(&format!("{}@x.example.net", "a".repeat(64)), EX).is_ok());
    }

    #[test]
    fn an_address_on_any_domain_is_accepted() {
        assert!(check_address("tomas@okafor.example.org", EX).is_ok());
        assert!(check_address("tomas@mail.okafor.example.org", EX).is_ok());
        assert!(check_address("tomas@xn--okfor-1qa.example", EX).is_ok());
    }

    #[test]
    fn a_partial_address_says_what_it_needs() {
        for input in [
            "you@",
            "@okafor.example.org",
            "you",
            "you@@x.example",
            "you@okafor",
        ] {
            let refused = check_address(input, EX).unwrap_err();
            assert!(refused.contains("not a full address"), "{input}: {refused}");
            assert!(refused.contains(EX));
        }
    }

    #[test]
    fn a_pasted_name_or_mailto_is_refused_not_cleaned() {
        for input in [
            "Mara <mara@x.example.net>",
            "mailto:mara@x.example.net",
            "mara @x.example.net",
        ] {
            assert!(check_address(input, EX)
                .unwrap_err()
                .contains("just the address"));
        }
    }

    #[test]
    fn limits_and_odd_parts_are_refused() {
        assert!(check_address(&format!("{}@x.example.net", "a".repeat(65)), EX).is_err());
        assert!(check_address(&format!("a@{}.example", "b".repeat(64)), EX)
            .unwrap_err()
            .contains("longer than 63"));
        assert!(check_address("you@okafor.example.org.", EX)
            .unwrap_err()
            .contains("dot off the end"));
        assert!(check_address("\"quoted\"@x.example.net", EX).is_err());
        assert!(check_address("a..b@x.example.net", EX).is_err());
        assert!(check_address("tomas@[192.0.2.10]", EX)
            .unwrap_err()
            .contains("is a number"));
        assert!(check_address("tomas@192.0.2.10", EX)
            .unwrap_err()
            .contains("is a number"));
        assert!(check_address("tomás@x.example.net", EX)
            .unwrap_err()
            .contains("not supported yet"));
        assert!(check_address("t@okafor.invalid", EX)
            .unwrap_err()
            .contains("cannot receive"));
        assert!(check_address("user@localhost", EX).is_err());
        assert!(check_address("mara@gmail.com", EX)
            .unwrap_err()
            .contains("Gmail"));
    }

    #[test]
    fn the_address_being_moved_is_refused_on_any_domain() {
        let old = Some("Mara.Lindqvist@gmail.test");
        assert!(refuse_old("mara.lindqvist@gmail.test".into(), old)
            .unwrap_err()
            .contains("Gmail address"));
        assert!(refuse_old("mara@newmail.example.net".into(), old).is_ok());
        assert!(refuse_old("mara@newmail.example.net".into(), None).is_ok());
    }
}
