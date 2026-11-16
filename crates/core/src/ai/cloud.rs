//! A cloud model (APP-14): any service with an OpenAI-compatible API. It is set
//! up beside the local models and changes none of them. Its key is only in the
//! keychain, tied to the address it was saved for, so an address from a
//! restored backup never gets it. Nothing goes to an address until the user has
//! confirmed that address, which core checks as well as the screen.

use std::io::Read;
use std::time::Duration;

use reqwest::blocking::Response;
use reqwest::header::{CONTENT_TYPE, USER_AGENT};
use reqwest::{StatusCode, Url};
use serde::Serialize;
use serde_json::{json, Value};
use specta::Type;

use crate::ai::assistant::{address_host, check_address, is_this_computer, ModelChoice};
use crate::ai::claude::{is_claude, ADDRESS as CLAUDE_ADDRESS};
use crate::ai::types::Target;
use crate::app::secrets::service_name;
use crate::net::{no_redirect_client, random_key};
use crate::{app::settings, Core, CoreError};
use freeorbit_plugin_api::RESERVED_ID;

/// Marks a model id as the cloud model, so it never meets an Ollama name.
const CLOUD_PREFIX: &str = "cloud:";
const KEY_NAME: &str = "cloud_api_key";
const CHECK_LIMIT: Duration = Duration::from_secs(30);
/// How a client names itself. Some services require it.
pub(crate) const APP_NAME: &str = concat!("Freeorbit/", env!("CARGO_PKG_VERSION"));
/// A random id for one conversation. Some services route by it, and others ignore it.
pub(crate) const SESSION_HEADER: &str = "x-opencode-session";
/// All Connect and Check again send. It is never anything the user asked.
const TEST_MESSAGE: &str = "Reply with the word OK.";
const MAX_ERROR_BYTES: u64 = 16 * 1024;
const MAX_ERROR_CHARS: usize = 200;
const LOCKED: &str = "The system keychain could not be reached.";

/// The Cloud service group in Settings. It never holds the key.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CloudService {
    pub address: Option<String>,
    pub host: Option<String>,
    pub model: Option<String>,
    /// True when a key is saved, so the model is on the lists.
    pub connected: bool,
    /// True when the user has agreed to send to this address.
    pub confirmed: bool,
}

/// Whether a model id is the cloud model.
/// Claude counts as one, so it gets the same confirmation and fresh start.
pub(crate) fn is_cloud(model: &str) -> bool {
    model.starts_with(CLOUD_PREFIX) || is_claude(model)
}

/// The id a cloud model has in the Model list.
fn cloud_id(model: &str) -> String {
    format!("{CLOUD_PREFIX}{model}")
}

/// The setting that says the user confirmed this address.
fn confirmed_key(address: &str) -> String {
    format!("cloud_confirmed:{address}")
}

/// Whether a piece of an address names an API version, such as `v1beta`.
fn is_version(part: &str) -> bool {
    part.strip_prefix('v')
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// Where chat goes. An address that already names a version is used as given,
/// since some services keep theirs in a different place.
pub(crate) fn chat_url(address: &str) -> String {
    let base = address.trim_end_matches('/');
    let versioned = Url::parse(base).is_ok_and(|url| {
        url.path_segments()
            .is_some_and(|mut parts| parts.any(is_version))
    });
    match versioned {
        true => format!("{base}/chat/completions"),
        false => format!("{base}/v1/chat/completions"),
    }
}

/// `text` with every run of 4 or more of the key's characters hidden, so a
/// service that echoes the key, or a part of it, shows none of it (R-APP-04).
pub(crate) fn scrub_key(text: &str, key: &str) -> String {
    let key: Vec<char> = key.chars().collect();
    let mut out = text.to_owned();
    for len in (4..=key.len()).rev() {
        for start in 0..=key.len() - len {
            let run: String = key[start..start + len].iter().collect();
            if out.contains(&run) {
                out = out.replace(&run, "…");
            }
        }
    }
    out
}

/// What a service said when it refused something, short, without the key.
pub(crate) fn service_problem(reply: Response, key: &str) -> String {
    let status = reply.status().as_u16();
    let mut body = Vec::new();
    let _ = reply.take(MAX_ERROR_BYTES).read_to_end(&mut body);
    let parsed: Value = serde_json::from_slice(&body).unwrap_or_default();
    let said = parsed["error"]["message"]
        .as_str()
        .or(parsed["message"].as_str())
        .or(parsed["error"].as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("status {status}."));
    let said: String = scrub_key(&said, key)
        .chars()
        .take(MAX_ERROR_CHARS)
        .collect();
    format!("The cloud service said: {said}")
}

/// Send one fixed message, so a wrong model or a missing requirement shows now
/// and not at the user's first question.
fn check_service(address: &str, model: &str, key: &str) -> Result<(), CoreError> {
    let silent = || CoreError::Refused("That service did not answer.".into());
    let client = no_redirect_client(address, CHECK_LIMIT, None).ok_or_else(silent)?;
    let body = json!({ "model": model, "messages": [{ "role": "user", "content": TEST_MESSAGE }] });
    let reply = client
        .post(chat_url(address))
        .header(USER_AGENT, APP_NAME)
        .header(SESSION_HEADER, random_key().map_err(|_| silent())?)
        .header(CONTENT_TYPE, "application/json")
        .bearer_auth(key)
        .body(body.to_string())
        .send()
        .map_err(|_| silent())?;
    match reply.status() {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            Err(CoreError::Refused("That service refused the key.".into()))
        }
        status if status.is_success() => Ok(()),
        _ => Err(CoreError::Refused(service_problem(reply, key))),
    }
}

/// Check an address is one a key may go to: https, or http on this computer.
fn checked_cloud_address(address: &str) -> Result<Url, CoreError> {
    let url = check_address(address)?;
    let local = url.host_str().is_some_and(is_this_computer);
    if url.scheme() != "https" && !local {
        return Err(CoreError::Refused("A cloud service must use https.".into()));
    }
    Ok(url)
}

impl Core {
    /// The saved key, if it was saved for this address.
    fn cloud_key(&self, address: &str) -> Result<Option<String>, CoreError> {
        let saved = self
            .secrets
            .get(&service_name(RESERVED_ID), KEY_NAME)
            .map_err(|_| CoreError::Refused(LOCKED.into()))?;
        Ok(saved.and_then(|saved| {
            let (for_address, key) = saved.split_once('\n')?;
            (for_address == address).then(|| key.to_owned())
        }))
    }

    /// The saved service, without its key.
    pub fn cloud_service(&self) -> Result<CloudService, CoreError> {
        let db = self.app_db()?;
        let address = settings::get(&db, settings::CLOUD_ADDRESS)?;
        let model = settings::get(&db, settings::CLOUD_MODEL)?;
        let confirmed = match &address {
            Some(address) => settings::get_flag(&db, &confirmed_key(address))?,
            None => false,
        };
        drop(db);
        let connected = match &address {
            Some(address) => self.cloud_key(address)?.is_some(),
            None => false,
        };
        Ok(CloudService {
            host: address.as_deref().and_then(address_host),
            connected,
            address,
            model,
            confirmed,
        })
    }

    /// Check a service and save it. No model in use changes, and nothing the
    /// user asked is sent. A model at the old address stops being chosen.
    pub fn connect_cloud(
        &self,
        address: &str,
        model: &str,
        key: &str,
    ) -> Result<CloudService, CoreError> {
        let url = checked_cloud_address(address)?;
        let address = url.as_str().trim_end_matches('/');
        let (model, key) = (model.trim(), key.trim());
        if model.is_empty() || key.is_empty() {
            return Err(CoreError::Refused("Enter the model and the key.".into()));
        }
        check_service(address, model, key)?;
        let old = self.cloud_service()?;
        if old.address.as_deref() != Some(address) || old.model.as_deref() != Some(model) {
            if let Some(old) = &old.model {
                self.forget_cloud_model(&cloud_id(old))?;
            }
        }
        self.secrets
            .set(
                &service_name(RESERVED_ID),
                KEY_NAME,
                &format!("{address}\n{key}"),
            )
            .map_err(|_| CoreError::Refused(LOCKED.into()))?;
        let db = self.app_db()?;
        settings::set(&db, settings::CLOUD_ADDRESS, address)?;
        settings::set(&db, settings::CLOUD_MODEL, model)?;
        drop(db);
        self.cloud_service()
    }

    /// Ask the saved service again, with the saved key.
    pub fn check_cloud(&self) -> Result<CloudService, CoreError> {
        let service = self.cloud_service()?;
        let again = || CoreError::Refused("Connect a cloud service first.".into());
        let address = service.address.as_deref().ok_or_else(again)?;
        let model = service.model.as_deref().ok_or_else(again)?;
        checked_cloud_address(address)?;
        check_service(address, model, &self.cloud_key(address)?.ok_or_else(again)?)?;
        Ok(service)
    }

    /// The user agreed to send to the saved address.
    pub fn confirm_cloud(&self) -> Result<CloudService, CoreError> {
        let service = self.cloud_service()?;
        let Some(address) = &service.address else {
            return Err(CoreError::Refused("Connect a cloud service first.".into()));
        };
        settings::set_flag(&*self.app_db()?, &confirmed_key(address), true)?;
        self.cloud_service()
    }

    /// Remove the key. The address and model stay, so reconnecting needs only a
    /// new key. A default on the cloud goes back to the first local model.
    pub fn remove_cloud_key(&self) -> Result<CloudService, CoreError> {
        self.secrets
            .delete(&service_name(RESERVED_ID), KEY_NAME)
            .map_err(|_| CoreError::Refused(LOCKED.into()))?;
        if let Some(model) = self.cloud_service()?.model {
            let id = cloud_id(&model);
            let was_default = settings::get(&*self.app_db()?, settings::DEFAULT_MODEL)?
                .is_some_and(|default| default == id);
            self.forget_cloud_model(&id)?;
            if was_default {
                if let Some(first) = self.find_models()?.choices.first() {
                    settings::set(&*self.app_db()?, settings::DEFAULT_MODEL, &first.id)?;
                }
            }
        }
        self.cloud_service()
    }

    /// Stop every use of a cloud model that has gone.
    pub(crate) fn forget_cloud_model(&self, id: &str) -> Result<(), CoreError> {
        self.clear_plugin_models(id)?;
        let db = self.app_db()?;
        if settings::get(&db, settings::DEFAULT_MODEL)?.as_deref() == Some(id) {
            settings::clear(&db, settings::DEFAULT_MODEL)?;
        }
        Ok(())
    }

    /// Refuse a cloud model the user has not confirmed (APP-14).
    pub(crate) fn require_confirmed(&self, model: &str) -> Result<(), CoreError> {
        if is_claude(model) {
            return match self.claude()?.connected {
                true => Ok(()),
                false => Err(CoreError::Refused(
                    "Claude is not connected. Connect it in Settings.".into(),
                )),
            };
        }
        if is_cloud(model) && !self.cloud_service()?.confirmed {
            return Err(CoreError::Refused(
                "Confirm the cloud model before using it.".into(),
            ));
        }
        Ok(())
    }

    /// The cloud model's line in the Model list, once it is connected.
    pub(crate) fn cloud_choice(&self) -> Result<Option<ModelChoice>, CoreError> {
        let service = self.cloud_service()?;
        Ok(service
            .model
            .filter(|_| service.connected)
            .map(|model| ModelChoice {
                id: cloud_id(&model),
                label: format!("{model} (cloud)"),
                downloaded: false,
                cloud: true,
            }))
    }

    /// Where a question to the cloud model goes.
    pub(crate) fn cloud_target(&self, id: &str) -> Result<Target, CoreError> {
        self.require_confirmed(id)?;
        if is_claude(id) {
            return self.claude_target();
        }
        let service = self.cloud_service()?;
        let again = || CoreError::Refused("Connect the cloud service again in Settings.".into());
        let address = service.address.ok_or_else(again)?;
        checked_cloud_address(&address)?;
        let key = self.cloud_key(&address)?.ok_or_else(again)?;
        Ok(Target::Cloud {
            address,
            model: id.trim_start_matches(CLOUD_PREFIX).to_owned(),
            key,
        })
    }

    /// Where a cloud model, or Claude, is reached.
    pub(crate) fn cloud_model_address(&self, model: &str) -> Result<Option<String>, CoreError> {
        match is_claude(model) {
            true => Ok(Some(CLAUDE_ADDRESS.to_owned())),
            false => Ok(self.cloud_service()?.address),
        }
    }

    /// The address a plugin's questions go to, when its model is in the cloud.
    pub(crate) fn cloud_address(&self, plugin_id: &str) -> Result<Option<String>, CoreError> {
        let model = self.plugin_model(plugin_id)?;
        if model.as_deref().is_some_and(is_claude) {
            return Ok(Some(CLAUDE_ADDRESS.to_owned()));
        }
        let cloud = model.is_some_and(|m| is_cloud(&m));
        Ok(cloud
            .then(|| self.cloud_service())
            .transpose()?
            .and_then(|s| s.address))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_that_names_a_version_is_used_as_given() {
        let url = |base| chat_url(base);
        assert_eq!(
            url("https://api.example.com"),
            "https://api.example.com/v1/chat/completions"
        );
        assert_eq!(
            url("https://a.example/go/openai"),
            "https://a.example/go/openai/v1/chat/completions"
        );
        assert_eq!(
            url("https://api.example.com/v1/"),
            "https://api.example.com/v1/chat/completions"
        );
        assert_eq!(
            url("https://a.example/v1beta/openai/"),
            "https://a.example/v1beta/openai/chat/completions"
        );
    }

    // R-APP-04: no run of 4 or more of the key's characters is shown.
    #[test]
    fn no_run_of_four_key_characters_survives() {
        let key = "APPCANARY-key-0001";
        for echoed in [
            format!("Bad key {key}."),
            "Key ending 0001 refused.".to_owned(),
            "Key APPCANA\nRY-key-0001 refused.".to_owned(),
        ] {
            let shown = scrub_key(&echoed, key);
            let chars: Vec<char> = key.chars().collect();
            for window in chars.windows(4) {
                let run: String = window.iter().collect();
                assert!(!shown.contains(&run), "{shown} holds {run}");
            }
        }
        assert_eq!(scrub_key("No model big-model.", key), "No model big-model.");
    }
}
