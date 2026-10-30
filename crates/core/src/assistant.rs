//! The assistant setting and the link to an Ollama server (APP-12, APP-17).
//! With the assistant off, no runner is looked for. An address is checked when
//! it is saved, because what the user asks is sent there.

use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Arc;
use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::{settings, Core, CoreError};

pub const DEFAULT_OLLAMA_ADDRESS: &str = "http://127.0.0.1:11434";
/// Long enough for a busy server on the same network to answer a list request.
const LOOKUP_TIMEOUT: Duration = Duration::from_secs(4);
/// A model list is small. A bigger reply is not one.
const MAX_REPLY_BYTES: u64 = 1024 * 1024;

/// Where the assistant stands, for the Assistant group in Settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AssistantSettings {
    pub on: bool,
    pub address: String,
    /// False when what the user asks goes to another computer.
    pub on_this_computer: bool,
    pub default_model: Option<String>,
}

#[derive(Deserialize)]
struct TagList {
    models: Vec<Tag>,
}

#[derive(Deserialize)]
struct Tag {
    name: String,
}

fn is_private_v4(ip: Ipv4Addr) -> bool {
    ip.is_loopback() || ip.is_private() || ip.is_link_local()
}

fn is_private_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    ip.is_loopback() || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80
}

/// Whether a host is this computer or the user's own network. A name counts
/// when it has no dots, or ends in a suffix only a private network uses.
fn is_private_host(host: &str) -> bool {
    let host = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = host.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(ip) => is_private_v4(ip),
            IpAddr::V6(ip) => is_private_v6(ip),
        };
    }
    !host.contains('.')
        || [".local", ".lan", ".home.arpa"]
            .iter()
            .any(|s| host.ends_with(s))
}

fn is_this_computer(host: &str) -> bool {
    let host = host.trim_start_matches('[').trim_end_matches(']');
    host == "localhost" || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// Check a typed address, and return it in a plain form. Unencrypted http is
/// only for this computer and the user's own network (SEC-NET).
fn check_address(text: &str) -> Result<Url, CoreError> {
    let refused = |text: &str| CoreError::Refused(text.into());
    let url = Url::parse(text.trim())
        .map_err(|_| refused("Enter a full address, such as http://192.168.1.20:11434."))?;
    let host = url
        .host_str()
        .ok_or_else(|| refused("That address has no server in it."))?;
    if !url.username().is_empty() || url.password().is_some() {
        return Err(refused("Leave any sign-in out of the address."));
    }
    match url.scheme() {
        "https" => Ok(url),
        "http" if is_private_host(host) => Ok(url),
        "http" => Err(refused(
            "An address outside your own network must use https.",
        )),
        _ => Err(refused("The address must start with http or https.")),
    }
}

/// One line of the Model list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelChoice {
    pub id: String,
    pub label: String,
    /// Downloaded by the app, so it can be removed.
    pub downloaded: bool,
}

/// What the Model row shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FoundModels {
    pub ollama_answering: bool,
    pub choices: Vec<ModelChoice>,
}

/// TLS with the same provider and roots the mail clients use, and certificates checked.
pub(crate) fn tls_config() -> Result<rustls::ClientConfig, rustls::Error> {
    let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    Ok(rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth())
}

/// Ask an Ollama server which models it has. None when it does not answer.
/// Redirects are refused, so a reply cannot move the request to another host.
fn list_models(address: &str) -> Option<Vec<String>> {
    let url = check_address(address).ok()?.join("api/tags").ok()?;
    let client = reqwest::blocking::Client::builder()
        .tls_backend_preconfigured(tls_config().ok()?)
        .timeout(LOOKUP_TIMEOUT)
        .redirect(Policy::none())
        .build()
        .ok()?;
    let reply = client.get(url).send().ok()?.error_for_status().ok()?;
    let mut body = Vec::new();
    reply
        .take(MAX_REPLY_BYTES + 1)
        .read_to_end(&mut body)
        .ok()?;
    if body.len() as u64 > MAX_REPLY_BYTES {
        return None;
    }
    let list: TagList = serde_json::from_slice(&body).ok()?;
    Some(list.models.into_iter().map(|tag| tag.name).collect())
}

impl Core {
    pub fn assistant_settings(&self) -> Result<AssistantSettings, CoreError> {
        let db = self.app_db()?;
        let address = settings::get(&db, settings::OLLAMA_ADDRESS)?
            .unwrap_or_else(|| DEFAULT_OLLAMA_ADDRESS.to_owned());
        let default_model = settings::get(&db, settings::DEFAULT_MODEL)?;
        let on = settings::get_flag(&db, settings::ASSISTANT_ON)?;
        drop(db);
        // A downloaded model runs here, wherever Ollama is.
        let downloaded = self
            .ready_models()?
            .iter()
            .any(|(id, _)| Some(id) == default_model.as_ref());
        let on_this_computer = downloaded
            || Url::parse(&address)
                .ok()
                .and_then(|url| url.host_str().map(is_this_computer))
                .unwrap_or(false);
        Ok(AssistantSettings {
            on,
            address,
            on_this_computer,
            default_model,
        })
    }

    /// Turn the assistant on or off (APP-12). Plugin progress does not change.
    pub fn set_assistant_on(&self, on: bool) -> Result<settings::AppState, CoreError> {
        let db = self.app_db()?;
        settings::set_flag(&db, settings::ASSISTANT_ON, on)?;
        settings::app_state(&db)
    }

    /// Store where Ollama is (APP-17). The model picked at the old address may
    /// not exist at the new one, so the choice is cleared.
    pub fn set_ollama_address(&self, address: &str) -> Result<settings::AppState, CoreError> {
        let url = check_address(address)?;
        let text = url.as_str().trim_end_matches('/');
        let db = self.app_db()?;
        if settings::get(&db, settings::OLLAMA_ADDRESS)?.as_deref() != Some(text) {
            settings::set(&db, settings::OLLAMA_ADDRESS, text)?;
            settings::clear(&db, settings::DEFAULT_MODEL)?;
        }
        settings::app_state(&db)
    }

    /// Store the default model. Changing it leaves plugin data alone (APP-17).
    pub fn set_default_model(&self, model: &str) -> Result<settings::AppState, CoreError> {
        let db = self.app_db()?;
        settings::set(&db, settings::DEFAULT_MODEL, model)?;
        settings::app_state(&db)
    }

    /// Downloaded models, and those at the saved address. With the assistant
    /// off this asks nothing (APP-12), and it holds no lock on the network.
    pub fn find_models(&self) -> Result<FoundModels, CoreError> {
        let settings = self.assistant_settings()?;
        let mut choices: Vec<ModelChoice> = self
            .ready_models()?
            .into_iter()
            .map(|(id, label)| ModelChoice {
                id,
                label,
                downloaded: true,
            })
            .collect();
        let served = settings
            .on
            .then(|| list_models(&settings.address))
            .flatten();
        let ollama_answering = served.is_some();
        choices.extend(served.into_iter().flatten().map(|name| ModelChoice {
            id: name.clone(),
            label: name,
            downloaded: false,
        }));
        Ok(FoundModels {
            ollama_answering,
            choices,
        })
    }
}
