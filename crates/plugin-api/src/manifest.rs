use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::ManifestError;
use crate::handover::{is_id, HandoverKind};

/// Kept for the app's own jobs, so no plugin can be named this.
pub const RESERVED_ID: &str = "app";

/// What a plugin declares in `manifest.toml`. The user approves it at install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub story_prefix: String,
    pub summary: String,
    #[serde(default)]
    pub accounts: Vec<AccountRequest>,
    #[serde(default)]
    pub hosts: Vec<HostRequest>,
    /// What the plugin keeps in its SQLite file, in plain words.
    #[serde(default)]
    pub storage: Vec<String>,
    /// Inert while AI is off.
    #[serde(default)]
    pub ai_actions: Vec<AiAction>,
    /// What it can use of the user's tool servers, in plain words (APP-33).
    #[serde(default)]
    pub tool_uses: Vec<ToolUse>,
    /// A model from the app's own list to suggest. It cannot name anything else.
    #[serde(default)]
    pub recommended_model: Option<RecommendedModel>,
    /// The lists it can hand to another plugin (APP-37).
    #[serde(default)]
    pub hands_over: Vec<HandoverKind>,
    /// The lists it can take from another plugin (APP-37).
    #[serde(default)]
    pub takes: Vec<HandoverKind>,
    /// The secrets it saves in the keychain, named for Remove all (D-APP-159).
    #[serde(default)]
    pub secrets: Vec<SecretName>,
}

/// One secret a plugin may save in the keychain, by its key, in plain words
/// (APP-49). `used_for` says what stops until the user signs in again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct SecretName {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub used_for: Option<String>,
}

/// The model a plugin suggests, by its id on the app's list (APP-30).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct RecommendedModel {
    pub id: String,
    /// Why it suits this plugin, in plain words.
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct AccountRequest {
    pub id: String,
    pub label: String,
    pub access: AccountAccess,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum AccountAccess {
    ReadOnly,
    ReadWrite,
}

/// A network host. `user_entered` hosts (an IMAP server the user types in)
/// are approved when the user enters them, not at install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct HostRequest {
    pub id: String,
    pub reason: String,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub user_entered: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct AiAction {
    pub id: String,
    pub label: String,
}

/// Something a plugin can use of a tool server, without naming a tool (APP-33).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct ToolUse {
    pub id: String,
    pub kind: ToolKind,
    /// The line's name, such as "Search the web".
    pub label: String,
    /// What it sends and how often, in plain words.
    pub sends: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ToolKind {
    Search,
    ReadPage,
    /// Claude's own web search and page reading, for a fixed request (APP-44).
    ClaudeWeb,
}

/// Something a plugin call needs. Core checks it against the approved manifest.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(tag = "kind", content = "id", rename_all = "kebab-case")]
pub enum Capability {
    Storage,
    Account(String),
    Host(String),
    AiAction(String),
}

impl Manifest {
    /// Read and check a manifest.
    pub fn from_toml(source: &str) -> Result<Self, ManifestError> {
        let manifest: Manifest = toml::from_str(source)?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// What this plugin declares it hands over of `kind`.
    pub fn hands_over(&self, kind: &str) -> Option<&HandoverKind> {
        self.hands_over.iter().find(|k| k.kind == kind)
    }

    /// What this plugin declares it takes of `kind`.
    /// The plain name of a secret the plugin declared, by its key.
    pub fn secret(&self, id: &str) -> Option<&SecretName> {
        self.secrets.iter().find(|secret| secret.id == id)
    }

    pub fn takes(&self, kind: &str) -> Option<&HandoverKind> {
        self.takes.iter().find(|k| k.kind == kind)
    }

    /// True when the manifest lists this capability.
    pub fn declares(&self, capability: &Capability) -> bool {
        match capability {
            Capability::Storage => true,
            Capability::Account(id) => self.accounts.iter().any(|a| &a.id == id),
            Capability::Host(id) => self.hosts.iter().any(|h| &h.id == id),
            Capability::AiAction(id) => self.ai_actions.iter().any(|t| &t.id == id),
        }
    }

    fn validate(&self) -> Result<(), ManifestError> {
        let id_ok = !self.id.is_empty()
            && self.id != RESERVED_ID
            && !self.id.starts_with('-')
            && !self.id.ends_with('-')
            && self
                .id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !id_ok {
            return Err(ManifestError::BadId(self.id.clone()));
        }
        if self.story_prefix.is_empty()
            || !self.story_prefix.chars().all(|c| c.is_ascii_uppercase())
        {
            return Err(ManifestError::BadStoryPrefix(self.story_prefix.clone()));
        }
        let mut seen = HashSet::new();
        let ids = self
            .accounts
            .iter()
            .map(|a| format!("account {}", a.id))
            .chain(self.hosts.iter().map(|h| format!("host {}", h.id)))
            .chain(
                self.ai_actions
                    .iter()
                    .map(|t| format!("AI action {}", t.id)),
            )
            .chain(self.tool_uses.iter().map(|t| format!("tool use {}", t.id)))
            .chain(
                self.hands_over
                    .iter()
                    .map(|k| format!("hands over {}", k.kind)),
            )
            .chain(self.takes.iter().map(|k| format!("takes {}", k.kind)));
        for id in ids {
            if !seen.insert(id.clone()) {
                return Err(ManifestError::Duplicate(id));
            }
        }
        for kind in self.hands_over.iter().chain(&self.takes) {
            if !is_id(&kind.kind) || kind.fields.is_empty() || !kind.from.iter().all(|id| is_id(id))
            {
                return Err(ManifestError::BadHandover(kind.kind.clone()));
            }
            let mut fields = HashSet::new();
            for field in &kind.fields {
                if !is_id(field) || !fields.insert(field) {
                    return Err(ManifestError::BadHandover(kind.kind.clone()));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"
        id = "sample"
        name = "Sample"
        version = "0.1.0"
        story_prefix = "SM"
        summary = "A sample plugin."

        [[accounts]]
        id = "source"
        label = "Source mailbox"
        access = "read-only"
    "#;

    #[test]
    fn parses_and_declares() {
        let manifest = Manifest::from_toml(MINIMAL).unwrap();
        assert!(manifest.declares(&Capability::Storage));
        assert!(manifest.declares(&Capability::Account("source".into())));
        assert!(!manifest.declares(&Capability::Account("other".into())));
        assert_eq!(manifest.accounts[0].access, AccountAccess::ReadOnly);
    }

    #[test]
    fn rejects_bad_id() {
        let source = MINIMAL.replace("\"sample\"", "\"Sample Plugin\"");
        assert!(matches!(
            Manifest::from_toml(&source),
            Err(ManifestError::BadId(_))
        ));
    }

    #[test]
    fn rejects_the_id_kept_for_the_app() {
        let source = MINIMAL.replace("\"sample\"", "\"app\"");
        assert!(matches!(
            Manifest::from_toml(&source),
            Err(ManifestError::BadId(_))
        ));
    }

    #[test]
    fn reads_what_it_hands_over_and_takes() {
        let source = format!(
            "{MINIMAL}\n[[hands_over]]\nkind = \"services\"\nlabel = \"Services\"\nfields = [\"name\", \"domains\"]\n"
        );
        let manifest = Manifest::from_toml(&source).unwrap();
        assert_eq!(
            manifest.hands_over("services").unwrap().fields,
            ["name", "domains"]
        );
        assert!(manifest.takes("services").is_none());
    }

    #[test]
    fn rejects_a_bad_handover() {
        for kind in [
            "kind = \"Services\"\nlabel = \"S\"\nfields = [\"name\"]",
            "kind = \"services\"\nlabel = \"S\"\nfields = []",
            "kind = \"services\"\nlabel = \"S\"\nfields = [\"name\", \"name\"]",
            "kind = \"services\"\nlabel = \"S\"\nfields = [\"name\"]\nfrom = [\"Up Link\"]",
        ] {
            let source = format!("{MINIMAL}\n[[takes]]\n{kind}\n");
            assert!(
                matches!(
                    Manifest::from_toml(&source),
                    Err(ManifestError::BadHandover(_))
                ),
                "{kind}"
            );
        }
    }

    #[test]
    fn rejects_unknown_field() {
        let source = format!("{MINIMAL}\nextra = true\n");
        assert!(matches!(
            Manifest::from_toml(&source),
            Err(ManifestError::Parse(_))
        ));
    }
}
