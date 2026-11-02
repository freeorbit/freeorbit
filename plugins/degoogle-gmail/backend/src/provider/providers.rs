//! The providers the user chooses from (GM-03). The list ships in
//! `plugins/degoogle-gmail/data/providers.toml`, with the date it was checked.
//! Nothing is scored or sorted for the user.

use std::sync::OnceLock;

use dealphabet_plugin_api::PluginError;
use serde::Deserialize;

const FILE: &str = include_str!("../../../data/providers.toml");

#[derive(Debug, Deserialize)]
struct File {
    snapshot: String,
    note: String,
    provider: Vec<Provider>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub chosen_for: String,
    pub privacy: String,
    pub price: String,
    pub domain: String,
    pub encryption: String,
    pub storage: String,
    /// The short name the setup steps use, such as "Proton".
    pub site_name: String,
    /// The provider's own signup page (GM-06).
    pub signup: String,
    /// A sample address on the provider's domain, for the field.
    pub example: String,
    /// The provider's own line under "create the account", such as what it
    /// may ask for.
    pub signup_note: String,
    /// How mail reaches the provider (GM-07).
    pub mail_copy: MailCopy,
    /// Where the user imports each file at the provider.
    pub mail_import: String,
    pub contacts_import: String,
    pub calendar_import: String,
    /// The IMAP server to suggest when `mail_copy` is "imap". The user can
    /// change it, and approves the one used.
    #[serde(default)]
    pub imap_host: Option<String>,
    /// The SMTP server to send the notice from (GM-20), with implicit TLS on 465.
    #[serde(default)]
    pub smtp_host: Option<String>,
    /// Where the user makes an app password for this app, if the provider
    /// has them.
    #[serde(default)]
    pub app_password_page: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize, specta::Type)]
#[serde(rename_all = "kebab-case")]
pub enum MailCopy {
    /// The user brings the mail file in with the provider's own import.
    Import,
    /// This app copies mail over IMAP (chunk 14b).
    Imap,
}

pub struct Catalog {
    pub snapshot: String,
    pub note: String,
    pub providers: Vec<Provider>,
}

/// The provider list that ships with the plugin.
pub fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG
        .get_or_init(|| parse(FILE).expect("plugins/degoogle-gmail/data/providers.toml is valid"))
}

/// Read a provider list in the shipped file's shape. Test data uses this for
/// its own snapshots, as `parse_service_files` does for services.
pub fn parse(text: &str) -> Result<Catalog, String> {
    let file: File = toml::from_str(text).map_err(|err| err.to_string())?;
    Ok(Catalog {
        snapshot: file.snapshot,
        note: file.note,
        providers: file.provider,
    })
}

/// A provider by id in this catalog, or none.
pub fn get_in<'a>(catalog: &'a Catalog, id: &str) -> Option<&'a Provider> {
    catalog.providers.iter().find(|provider| provider.id == id)
}

impl Catalog {
    /// One provider by id.
    pub fn get(&self, id: &str) -> Result<&Provider, PluginError> {
        self.providers
            .iter()
            .find(|provider| provider.id == id)
            .ok_or_else(|| PluginError::Other(format!("no provider `{id}`")))
    }
}
