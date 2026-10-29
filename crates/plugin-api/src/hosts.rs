//! A server the user typed in and approved, for one manifest host line
//! marked `user_entered`. The plugin connects only to the approved one.

use crate::error::PluginError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovedHost {
    pub host: String,
    pub port: u16,
}

pub trait ApprovedHosts: Send + Sync {
    fn host(&self, plugin_id: &str, host_id: &str) -> Result<Option<ApprovedHost>, PluginError>;
}
