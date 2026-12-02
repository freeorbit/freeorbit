//! The contract between Freeorbit core and a plugin.
//!
//! A built-in plugin implements [`Plugin`] and ships a `manifest.toml`. Core gives
//! it a [`PluginContext`] scoped to that plugin. A plugin depends on this crate
//! only, never on core, the shell, or another plugin.

mod assistant;
mod context;
mod error;
mod files;
mod handover;
mod hosts;
mod jobs;
mod journey;
mod manifest;
mod migrations;
mod secrets;
mod steps;
mod tar_records;
mod web_task;

use std::time::Duration;

pub use assistant::{
    AssistantDraft, AssistantProposal, AssistantTopic, Masked, ProposalAsk, ProposalLink,
    ProposalReplace, ProposalSection, ProposalWording,
};
pub use context::{AppDay, PluginContext};
pub use error::{ManifestError, PluginError};
pub use files::{ApprovedFile, ApprovedFiles, OfferedFile};
pub use handover::{HandoverFields, HandoverItem, HandoverKind, HandoverReceipt};
pub use hosts::{ApprovedHost, ApprovedHosts};
pub use jobs::{JobProgress, JobRun, JobSnapshot, JobState, SilentProgress};
pub use journey::JourneyStatus;
pub use manifest::RESERVED_ID;
pub use manifest::{
    AccountAccess, AccountRequest, AiAction, Capability, HostRequest, Manifest, RecommendedModel,
    SecretName, ToolKind, ToolUse,
};
pub use migrations::{assert_released_migrations, Migration};
pub use rusqlite;
pub use secrets::{SecretError, SecretStore};
pub use steps::CoreStep;
pub use tar_records::{cap_tar_records, TarCap, TarReader, MAX_TAR_RECORDS};
pub use web_task::{WebTask, WebTaskError, WebTaskFailed, WebTaskReply, WebTasks};

/// A built-in plugin.
pub trait Plugin: Send + Sync {
    /// The parsed `manifest.toml`. This is what the permission prompt shows.
    fn manifest(&self) -> &Manifest;

    /// Schema migrations for this plugin's own SQLite file.
    fn migrations(&self) -> &'static [Migration] {
        &[]
    }

    /// Run a `CoreStep::Plugin` the plugin asked for. The default has none.
    fn run_step(&self, ctx: &PluginContext, step: &str) -> Result<(), PluginError> {
        let _ = ctx;
        Err(PluginError::Other(format!("no step `{step}`")))
    }

    /// Run one job to the end, or until `pause` returns true.
    /// The default is a plugin with no jobs.
    fn run_job(
        &self,
        ctx: &PluginContext,
        kind: &str,
        pause: &mut dyn FnMut() -> bool,
    ) -> Result<JobRun, PluginError> {
        let _ = (ctx, pause);
        Err(PluginError::Other(format!("no job of kind {kind}")))
    }

    /// What the assistant is told about this plugin's journey (APP-29). The
    /// panel shows it, read only. None leaves the assistant with no instructions.
    fn instructions(&self) -> Option<&str> {
        None
    }

    /// The topic for one of this plugin's actions, about `subject` where the action
    /// takes one. None when the action has no topic, or the subject has gone.
    fn assistant_topic(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        subject: &str,
    ) -> Result<Option<AssistantTopic>, PluginError> {
        let _ = (ctx, action_id, subject);
        Ok(None)
    }

    /// The text one of this plugin's actions asks the model to write, about
    /// `subject` where the action takes one. None when the action writes
    /// nothing, cannot yet, or the subject has gone.
    fn assistant_draft(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        subject: &str,
    ) -> Result<Option<AssistantDraft>, PluginError> {
        let _ = (ctx, action_id, subject);
        Ok(None)
    }

    /// The personal details one of this plugin's actions may send, to go to the
    /// model as placeholders and come back filled in. Empty sends text as typed.
    fn assistant_masked(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        subject: &str,
    ) -> Result<Vec<Masked>, PluginError> {
        let _ = (ctx, action_id, subject);
        Ok(Vec::new())
    }

    /// The proposal one of this plugin's actions asks for. None when the action
    /// makes none, or the subject has gone.
    fn assistant_proposal_ask(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        subject: &str,
    ) -> Result<Option<ProposalAsk>, PluginError> {
        let _ = (ctx, action_id, subject);
        Ok(None)
    }

    /// Read a model's reply into a proposal. None when it cannot be read as
    /// one. `read` is the pages a tool read for it.
    fn assistant_read_proposal(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        subject: &str,
        reply: &str,
        read: &[String],
    ) -> Result<Option<AssistantProposal>, PluginError> {
        let _ = (ctx, action_id, subject, reply, read);
        Ok(None)
    }

    /// Store a proposal the user chose to save. Nothing else stores one.
    fn assistant_save_proposal(
        &self,
        ctx: &PluginContext,
        action_id: &str,
        subject: &str,
        reply: &str,
        read: &[String],
    ) -> Result<(), PluginError> {
        let _ = (ctx, action_id, subject, reply, read);
        Err(PluginError::Other("This helper cannot do that.".into()))
    }

    /// The items this plugin offers of a kind its manifest `sends` (APP-37).
    /// Core shows them to the user, and passes on only what is ticked.
    fn handover_offer(
        &self,
        ctx: &PluginContext,
        kind: &str,
    ) -> Result<Vec<HandoverItem>, PluginError> {
        let _ = ctx;
        Err(PluginError::Other(format!(
            "This plugin cannot send `{kind}`."
        )))
    }

    /// Take a copy the user approved, of a kind its manifest `receives`.
    /// `from` is the sending plugin's id, and `day` the page's today as
    /// `YYYY-MM-DD`. Each item holds only fields both manifests declare. Core
    /// calls this once for each approval.
    fn handover_receive(
        &self,
        ctx: &PluginContext,
        kind: &str,
        from: &str,
        day: &str,
        items: &[HandoverFields],
    ) -> Result<HandoverReceipt, PluginError> {
        let _ = (ctx, from, day, items);
        Err(PluginError::Other(format!(
            "This plugin cannot receive `{kind}`."
        )))
    }

    /// How often `tick` runs while the app is open. The default never does.
    fn tick_every(&self) -> Option<Duration> {
        None
    }

    /// A periodic turn, at launch and then every `tick_every`, with this
    /// plugin's jobs. It is not a background service: it stops with the app.
    fn tick(
        &self,
        ctx: &PluginContext,
        jobs: &[JobSnapshot],
    ) -> Result<Vec<CoreStep>, PluginError> {
        let _ = (ctx, jobs);
        Ok(Vec::new())
    }
}
