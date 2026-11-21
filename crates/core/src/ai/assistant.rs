//! The assistant setting and the link to an Ollama server (APP-12, APP-17).
//! With the assistant off, no runner is looked for. An address is checked when
//! it is saved, because what the user asks is sent there.

use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::Duration;

use reqwest::Url;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::ai::cloud::is_cloud;
use crate::ai::local::models::ModelHome;
use crate::net::no_redirect_client;
use crate::{storage::settings, Core, CoreError};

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
    /// The cloud service the default model is on, if it is.
    pub cloud_host: Option<String>,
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

/// This computer, a private range, link-local, or the shared range
/// 100.64.0.0/10 that Tailscale and carrier networks use (D-APP-059).
fn is_private_v4(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    let shared = a == 100 && (b & 0xc0) == 64;
    ip.is_loopback() || ip.is_private() || ip.is_link_local() || shared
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

/// Whether a host is this computer itself.
pub(crate) fn is_this_computer(host: &str) -> bool {
    let host = host.trim_start_matches('[').trim_end_matches(']');
    host == "localhost" || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// Check a typed address, and return it in a plain form. Unencrypted http is
/// only for this computer and the user's own network (SEC-NET).
pub(crate) fn check_address(text: &str) -> Result<Url, CoreError> {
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
    /// At the cloud service, so what is asked leaves this computer.
    pub cloud: bool,
}

/// What the Model row shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FoundModels {
    pub ollama_answering: bool,
    pub choices: Vec<ModelChoice>,
}

/// Ask an Ollama server which models it has. None when it does not answer.
/// Redirects are refused, so a reply cannot move the request to another host.
fn list_models(address: &str) -> Option<Vec<String>> {
    let url = check_address(address).ok()?.join("api/tags").ok()?;
    let client = no_redirect_client(address, LOOKUP_TIMEOUT, None)?;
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

/// Whether an address uses https.
pub(crate) fn is_encrypted(address: &str) -> bool {
    Url::parse(address).is_ok_and(|url| url.scheme() == "https")
}

/// The server in an address, as the panel names it.
pub(crate) fn address_host(address: &str) -> Option<String> {
    Url::parse(address).ok()?.host_str().map(str::to_owned)
}

impl Core {
    /// Whether a model runs on this computer. A downloaded one does, wherever
    /// Ollama is.
    pub(crate) fn runs_here(&self, model: Option<&str>, address: &str) -> Result<bool, CoreError> {
        if model.is_some_and(is_cloud) {
            return Ok(false);
        }
        let local = match model {
            Some(model) => !matches!(self.model_home(model)?, ModelHome::Ollama),
            None => false,
        };
        Ok(local || address_host(address).is_some_and(|host| is_this_computer(&host)))
    }

    /// The saved assistant settings, and where what the user asks would go.
    pub fn assistant_settings(&self) -> Result<AssistantSettings, CoreError> {
        let db = self.app_db()?;
        let address = settings::get(&db, settings::OLLAMA_ADDRESS)?
            .unwrap_or_else(|| DEFAULT_OLLAMA_ADDRESS.to_owned());
        let default_model = settings::get(&db, settings::DEFAULT_MODEL)?;
        let on = settings::get_flag(&db, settings::ASSISTANT_ON)?;
        drop(db);
        let on_this_computer = self.runs_here(default_model.as_deref(), &address)?;
        let cloud_host = match default_model.as_deref().filter(|model| is_cloud(model)) {
            Some(model) => self
                .cloud_model_address(model)?
                .as_deref()
                .and_then(address_host),
            None => None,
        };
        Ok(AssistantSettings {
            on,
            address,
            on_this_computer,
            cloud_host,
            default_model,
        })
    }

    /// Turn the assistant on or off (APP-12). Plugin progress does not change.
    pub fn set_assistant_on(&self, on: bool) -> Result<settings::AppState, CoreError> {
        let db = self.app_db()?;
        settings::set_flag(&db, settings::ASSISTANT_ON, on)?;
        let state = settings::app_state(&db)?;
        drop(db);
        if !on {
            self.chats.end_proposals();
            self.chats.end_replies();
        }
        Ok(state)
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
        self.require_confirmed(model)?;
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
                cloud: false,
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
            cloud: false,
        }));
        if settings.on {
            choices.extend(self.cloud_choice()?);
            choices.extend(self.claude_choice()?);
        }
        Ok(FoundModels {
            ollama_answering,
            choices,
        })
    }
}
