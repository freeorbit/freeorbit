use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::ManifestError;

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
            .chain(self.tool_uses.iter().map(|t| format!("tool use {}", t.id)));
        for id in ids {
            if !seen.insert(id.clone()) {
                return Err(ManifestError::Duplicate(id));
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
    fn rejects_unknown_field() {
        let source = format!("{MINIMAL}\nextra = true\n");
        assert!(matches!(
            Manifest::from_toml(&source),
            Err(ManifestError::Parse(_))
        ));
    }
}
