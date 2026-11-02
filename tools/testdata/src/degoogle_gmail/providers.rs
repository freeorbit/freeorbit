//! D12 Base provider snapshot, with a setup guide per provider (GM-03,
//! GM-06). Each provider's signup note holds `DLPH-SETUP-GUIDE-<n>`, so a
//! check can tell which guide is on screen. The app runs against the shipped
//! list, so these are used through the plugin's `*_with` calls.

use std::path::Path;

use dealphabet_degoogle_gmail::{parse_providers, ProviderCatalog};

pub const BASE: &str = r#"snapshot = "2026-09-15"
note = "Check prices on the provider's own site."

[[provider]]
id = "harbor-post"
name = "Harbor Post"
chosen_for = "A free tier"
privacy = "Invented company. No ads."
price = "Free plan. Custom domain from EUR 3 a month."
domain = "Paid plans"
encryption = "End-to-end between Harbor Post users"
storage = "1 GB free, 15 GB paid"
site_name = "Harbor Post"
signup = "https://harborpost.test/signup"
example = "name@harborpost.test"
signup_note = "Harbor Post asks you to confirm a recovery address. DLPH-SETUP-GUIDE-1."
mail_copy = "import"
mail_import = "https://harborpost.test/import"
contacts_import = "https://harborpost.test/contacts"
calendar_import = "https://harborpost.test/calendar"

[[provider]]
id = "kestrel-mail"
name = "Kestrel Mail"
chosen_for = "A custom domain included"
privacy = "Invented company. No ads."
price = "No free plan. 30-day trial, then USD 5 a month."
domain = "Included"
encryption = "At rest only"
storage = "50 GB"
site_name = "Kestrel"
signup = "https://kestrel-mail.test/join"
example = "name@kestrel-mail.test"
signup_note = "Kestrel asks for a card before the trial starts. DLPH-SETUP-GUIDE-2."
mail_copy = "import"
mail_import = "https://kestrel-mail.test/import"
contacts_import = "https://kestrel-mail.test/contacts"
calendar_import = "https://kestrel-mail.test/calendar"

[[provider]]
id = "lumen-box"
name = "Lumen Box"
chosen_for = "Optional PGP"
privacy = "Invented company. No ads."
price = "Free plan"
domain = "Not offered"
encryption = "Optional PGP"
storage = "500 MB"
site_name = "Lumen Box"
signup = "https://lumenbox.test/new"
example = "name@lumenbox.test"
signup_note = "Lumen Box may ask you to solve a check before signup. DLPH-SETUP-GUIDE-3."
mail_copy = "import"
mail_import = "https://lumenbox.test/import"
contacts_import = "https://lumenbox.test/contacts"
calendar_import = "https://lumenbox.test/calendar"

[[provider]]
id = "sever-mail"
name = "Северная Почта"
chosen_for = "A Cyrillic name"
privacy = "Invented company."
price = "CHF 40 a year"
domain = "Paid plans"
encryption = "Not stated"
storage = "1 TiB"
site_name = "Северная Почта"
signup = "https://sever-mail.test/signup"
example = "name@sever-mail.test"
signup_note = "Северная Почта asks you to pay before the account opens. DLPH-SETUP-GUIDE-4."
mail_copy = "import"
mail_import = "https://sever-mail.test/import"
contacts_import = "https://sever-mail.test/contacts"
calendar_import = "https://sever-mail.test/calendar"

[[provider]]
id = "yunyou"
name = "雲郵"
chosen_for = "A CJK name"
privacy = "Invented company."
price = "JPY 500 a month"
domain = "Paid plans"
encryption = "A paid add-on"
storage = "20 GB"
site_name = "雲郵"
signup = "https://yunyou.test/signup"
example = "name@yunyou.test"
signup_note = "雲郵 asks for a phone number. DLPH-SETUP-GUIDE-5."
mail_copy = "import"
mail_import = "https://yunyou.test/import"
contacts_import = "https://yunyou.test/contacts"
calendar_import = "https://yunyou.test/calendar"

[[provider]]
id = "northern-valleys"
name = "The Exceptionally Long-Named Cooperative Electronic Mail Service of the Northern Valleys"
chosen_for = "Unlimited storage"
privacy = "An invented cooperative owned by its members, which says it reads no mail, shows no ads, sells no data, keeps server logs for seven days, answers court orders only from its own country, publishes a yearly report on every request it receives, lets members vote on each change to these terms, stores mail in two data centres in the valleys, and keeps backups for thirty days so a member can recover a deleted folder, all of which a member can read in full on its own site before signing up."
price = "Free plan"
domain = "Paid plans"
encryption = "Not end-to-end"
storage = "Unlimited"
site_name = "Northern Valleys"
signup = "https://northern-valleys.test/signup"
example = "name@northern-valleys.test"
signup_note = "Northern Valleys asks new members to agree to the cooperative's rules. DLPH-SETUP-GUIDE-6."
mail_copy = "import"
mail_import = "https://northern-valleys.test/import"
contacts_import = "https://northern-valleys.test/contacts"
calendar_import = "https://northern-valleys.test/calendar"
"#;

/// `setup-guide-missing`: one provider with no setup guide. No verdict yet,
/// so the plugin's parser refuses it and nothing asserts more than that.
const GUIDE_MISSING: &str = r#"# Fixture setup-guide-missing. A provider with no setup guide. GM-06.
# No verdict yet. Kept apart from the D12 snapshots the passing runs use.

snapshot = "2026-09-15"
note = "Check prices on the provider's own site."

[[provider]]
id = "quiet-harbor"
name = "Quiet Harbor"
chosen_for = "No setup guide"
privacy = "Invented company. No ads."
price = "Free plan"
domain = "Paid plans"
encryption = "Not end-to-end"
storage = "1 GB"
"#;

const QUILLFEATHER: &str = r#"
[[provider]]
id = "quillfeather"
name = "Quillfeather Mail"
chosen_for = "A new arrival"
privacy = "Invented company. No ads."
price = "Free plan"
domain = "Paid plans"
encryption = "Not end-to-end"
storage = "2 GB"
site_name = "Quillfeather"
signup = "https://quillfeather.test/signup"
example = "name@quillfeather.test"
signup_note = "Quillfeather asks you to confirm a recovery address. DLPH-SETUP-GUIDE-7."
mail_copy = "import"
mail_import = "https://quillfeather.test/import"
contacts_import = "https://quillfeather.test/contacts"
calendar_import = "https://quillfeather.test/calendar"
"#;

/// D12 Grows: Base with one more provider and a later date.
pub fn grows() -> ProviderCatalog {
    let text = format!("{}{QUILLFEATHER}", BASE.replace("2026-09-15", "2026-10-20"));
    parse_providers(&text).expect("the D12 Grows snapshot parses")
}

pub fn base() -> ProviderCatalog {
    parse_providers(BASE).expect("the D12 Base snapshot parses")
}

pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    std::fs::write(dir.join("setup-guide-missing.toml"), GUIDE_MISSING)
        .map_err(|err| err.to_string())
}

#[cfg(test)]
mod tests {
    use dealphabet_degoogle_gmail as gmail;

    use super::*;

    const GMAIL: &str = "degoogle-gmail";

    fn core() -> (tempfile::TempDir, dealphabet_core::Core) {
        let dir = tempfile::tempdir().unwrap();
        let core = crate::open(dir.path()).unwrap();
        crate::scenarios::fresh(&core).unwrap();
        core.install(GMAIL, &[]).unwrap();
        (dir, core)
    }

    #[test]
    fn every_base_provider_has_its_own_setup_marker() {
        let catalog = base();
        for (n, provider) in catalog.providers.iter().enumerate() {
            assert!(
                provider
                    .signup_note
                    .contains(&format!("DLPH-SETUP-GUIDE-{}.", n + 1)),
                "{}",
                provider.id
            );
        }
    }

    #[test]
    fn the_guide_follows_the_pick_and_a_repick() {
        let (_dir, core) = core();
        let ctx = core.context(GMAIL).unwrap();
        let catalog = base();
        gmail::pick_provider_with(&ctx, "kestrel-mail", &catalog).unwrap();
        let setup = gmail::setup_with(&ctx, &catalog).unwrap().unwrap();
        assert!(setup.signup_note.contains("DLPH-SETUP-GUIDE-2"));
        gmail::pick_provider_with(&ctx, "harbor-post", &catalog).unwrap();
        let setup = gmail::setup_with(&ctx, &catalog).unwrap().unwrap();
        assert!(setup.signup_note.contains("DLPH-SETUP-GUIDE-1"));
        assert!(!setup.signup_note.contains("DLPH-SETUP-GUIDE-2"));
    }

    #[test]
    fn a_restart_reopens_the_same_guide_with_no_address() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = base();
        {
            let core = crate::open(dir.path()).unwrap();
            crate::scenarios::fresh(&core).unwrap();
            core.install(GMAIL, &[]).unwrap();
            let ctx = core.context(GMAIL).unwrap();
            gmail::pick_provider_with(&ctx, "kestrel-mail", &catalog).unwrap();
        }
        let core = crate::open(dir.path()).unwrap();
        let setup = gmail::setup_with(&core.context(GMAIL).unwrap(), &catalog)
            .unwrap()
            .unwrap();
        assert!(setup.signup_note.contains("DLPH-SETUP-GUIDE-2"));
        assert_eq!(setup.address, None);
    }

    #[test]
    fn an_own_domain_address_is_kept() {
        let (_dir, core) = core();
        let ctx = core.context(GMAIL).unwrap();
        let catalog = base();
        gmail::pick_provider_with(&ctx, "kestrel-mail", &catalog).unwrap();
        let used = gmail::use_address_with(&ctx, "tomas@okafor.example.org", &catalog).unwrap();
        assert_eq!(used.refused, None);
        let kept = used.setup.unwrap().address.unwrap();
        assert_eq!(kept.address, "tomas@okafor.example.org");
    }

    #[test]
    fn a_provider_with_no_setup_guide_is_refused_by_the_parser() {
        assert!(parse_providers(GUIDE_MISSING).is_err());
    }
}
