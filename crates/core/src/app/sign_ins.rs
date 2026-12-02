//! Remove every sign-in the app saved in the keychain, before uninstalling
//! (APP-49, D-APP-153). Only the entries the app keeps a note of go, the
//! plugins' and its own; nothing else in the keychain is touched.

use serde::Serialize;
use specta::Type;

use freeorbit_plugin_api::RESERVED_ID;

use crate::app::secrets::service_name;
use crate::error::CoreError;
use crate::Core;

/// The app's own keys, named as the plugins name theirs (D-APP-159).
const APP_KEYS: &[(&str, &str, &str)] = &[
    (crate::ai::claude::KEY_NAME, "the Claude key", "use Claude"),
    (
        crate::ai::cloud::KEY_NAME,
        "the cloud service's key",
        "use the cloud service",
    ),
];

/// One saved sign-in, in plain words: whose it is and what it is. `id` is
/// unique among them, for a list's key (UI-047).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SignIn {
    pub id: String,
    pub owner: String,
    pub label: String,
}

/// What Remove all would remove, and what stops until the user signs in again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SignIns {
    pub saved: Vec<SignIn>,
    pub stops: Vec<String>,
}

/// What Remove all did: how many went, and each the keychain kept, with why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SignInsRemoved {
    pub removed: u32,
    pub kept: Vec<KeptSignIn>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct KeptSignIn {
    pub sign_in: SignIn,
    pub reason: String,
}

/// One noted entry, named: its keychain owner and key, and its plain words.
struct Named {
    owner_id: String,
    key: String,
    sign_in: SignIn,
    used_for: Option<String>,
}

impl Core {
    /// Every sign-in the app saved, named, and what stops without them.
    pub fn sign_ins(&self) -> Result<SignIns, CoreError> {
        let named = self.named_sign_ins()?;
        Ok(SignIns {
            stops: stops(&named),
            saved: named.into_iter().map(|entry| entry.sign_in).collect(),
        })
    }

    /// Remove every sign-in the app saved. One the keychain will not remove
    /// is named with why, and the others are still removed.
    pub fn remove_sign_ins(&self) -> Result<SignInsRemoved, CoreError> {
        let mut done = SignInsRemoved {
            removed: 0,
            kept: Vec::new(),
        };
        for entry in self.named_sign_ins()? {
            match self
                .secrets
                .delete(&service_name(&entry.owner_id), &entry.key)
            {
                Ok(()) => done.removed += 1,
                Err(err) => done.kept.push(KeptSignIn {
                    sign_in: entry.sign_in,
                    reason: err.to_string(),
                }),
            }
        }
        Ok(done)
    }

    fn named_sign_ins(&self) -> Result<Vec<Named>, CoreError> {
        let entries = crate::storage::plugins::keychain_entries(&*self.app_db()?)?;
        let mut named: Vec<Named> = entries
            .into_iter()
            .map(|(owner_id, key)| self.name_sign_in(owner_id, key))
            .collect();
        // The plugins' first, then the app's own, as the frames list them.
        named.sort_by_key(|entry| entry.owner_id == RESERVED_ID);
        Ok(named)
    }

    fn name_sign_in(&self, owner_id: String, key: String) -> Named {
        if owner_id == RESERVED_ID {
            let known = APP_KEYS.iter().find(|(id, _, _)| *id == key);
            return Named {
                sign_in: SignIn {
                    id: format!("{owner_id}/{key}"),
                    owner: "Assistant".into(),
                    label: known
                        .map_or("a saved sign-in", |(_, label, _)| label)
                        .into(),
                },
                used_for: known.map(|(_, _, used)| (*used).into()),
                owner_id,
                key,
            };
        }
        let plugin = self
            .plugins
            .iter()
            .find(|plugin| plugin.manifest().id == owner_id);
        let declared = plugin.and_then(|plugin| plugin.manifest().secret(&key));
        Named {
            sign_in: SignIn {
                id: format!("{owner_id}/{key}"),
                owner: plugin.map_or(owner_id.clone(), |plugin| plugin.manifest().name.clone()),
                label: declared.map_or("a saved sign-in".into(), |secret| secret.label.clone()),
            },
            used_for: declared.and_then(|secret| secret.used_for.clone()),
            owner_id,
            key,
        }
    }
}

/// One line for each owner: what it cannot do until the user signs in again,
/// such as "Uplink cannot read Gmail or copy to your new mailbox".
fn stops(named: &[Named]) -> Vec<String> {
    let mut owners: Vec<(&str, bool, Vec<&str>)> = Vec::new();
    for entry in named {
        let app_own = entry.owner_id == RESERVED_ID;
        let at = match owners
            .iter()
            .position(|(owner, _, _)| *owner == entry.sign_in.owner)
        {
            Some(at) => at,
            None => {
                owners.push((&entry.sign_in.owner, app_own, Vec::new()));
                owners.len() - 1
            }
        };
        if let Some(used) = entry.used_for.as_deref() {
            if !owners[at].2.contains(&used) {
                owners[at].2.push(used);
            }
        }
    }
    owners
        .into_iter()
        .map(|(owner, app_own, uses)| {
            let who = if app_own {
                "The assistant".to_owned()
            } else {
                owner.to_owned()
            };
            match uses.is_empty() {
                true => format!("{who} asks you to sign in again"),
                false => format!("{who} cannot {}", uses.join(" or ")),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(owner_id: &str, owner: &str, label: &str, used_for: Option<&str>) -> Named {
        Named {
            owner_id: owner_id.into(),
            key: "k".into(),
            sign_in: SignIn {
                id: format!("{owner_id}/k"),
                owner: owner.into(),
                label: label.into(),
            },
            used_for: used_for.map(Into::into),
        }
    }

    // APP-49.2: the app's own keys read as the assistant's.
    #[test]
    fn each_owner_gets_one_line_and_the_apps_own_reads_as_the_assistant() {
        let named = [
            entry(
                "uplink",
                "Uplink",
                "the Gmail app password",
                Some("read Gmail"),
            ),
            entry(
                "uplink",
                "Uplink",
                "your new mailbox's password",
                Some("copy to your new mailbox"),
            ),
            entry(
                RESERVED_ID,
                "Assistant",
                "the Claude key",
                Some("use Claude"),
            ),
            entry("other", "Other", "a saved sign-in", None),
        ];
        assert_eq!(
            stops(&named),
            vec![
                "Uplink cannot read Gmail or copy to your new mailbox",
                "The assistant cannot use Claude",
                "Other asks you to sign in again",
            ]
        );
    }
}
