//! Every plugin call is checked against the manifest the user approved.

use dealphabet_plugin_api::{Capability, Manifest};

use crate::error::PermissionError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PluginFlags {
    pub installed: bool,
    pub enabled: bool,
}

/// Refuse a plugin that is off, not installed, or did not declare this.
pub fn check(
    manifest: Option<&Manifest>,
    plugin_id: &str,
    flags: PluginFlags,
    capability: &Capability,
) -> Result<(), PermissionError> {
    let manifest = manifest.ok_or_else(|| PermissionError::UnknownPlugin(plugin_id.to_owned()))?;
    if !flags.installed {
        return Err(PermissionError::NotInstalled(plugin_id.to_owned()));
    }
    if !flags.enabled {
        return Err(PermissionError::TurnedOff(plugin_id.to_owned()));
    }
    if !manifest.declares(capability) {
        return Err(PermissionError::NotDeclared {
            plugin: plugin_id.to_owned(),
            capability: capability.clone(),
        });
    }
    Ok(())
}
