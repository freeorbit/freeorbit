//! The providers the user chooses from (GM-03). The list ships in
//! `plugins/degoogle-gmail/data/providers.toml`, with the date it was checked.
//! Nothing is scored or sorted for the user.

use std::sync::OnceLock;

use dealphabet_plugin_api::PluginError;
use serde::Deserialize;

const FILE: &str = include_str!("../../data/providers.toml");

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
}

pub struct Catalog {
    pub snapshot: String,
    pub note: String,
    pub providers: Vec<Provider>,
}

pub fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let file: File =
            toml::from_str(FILE).expect("plugins/degoogle-gmail/data/providers.toml is valid");
        Catalog {
            snapshot: file.snapshot,
            note: file.note,
            providers: file.provider,
        }
    })
}

pub fn get(id: &str) -> Result<&'static Provider, PluginError> {
    catalog()
        .providers
        .iter()
        .find(|provider| provider.id == id)
        .ok_or_else(|| PluginError::Other(format!("no provider `{id}`")))
}
