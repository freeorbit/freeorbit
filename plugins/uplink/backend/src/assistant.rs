//! Gmail's assistant actions (GM-05, GM-28, GM-30). The guide proposal (GM-29)
//! is in `guide_proposal`. Each adds only the fields
//! its story allows, and none can change the list, the pick, the category, or
//! a status. What a tool reads never includes mail, subjects, or contacts.

use freeorbit_plugin_api::{AssistantDraft, AssistantTopic, PluginContext, PluginError};

use crate::provider::choice::{provider_choice_with, ProviderChoice};
use crate::provider::providers::{self, Catalog};
use crate::services::checklist::ServiceStatus;
use crate::services::guide_proposal::{cut_name, guide_row, guide_topic, GUIDE_ACTION};
use crate::services::scan::{self, FoundService};
use crate::tell;

pub const PROVIDERS_ACTION: &str = "ask-providers";
pub const SENDER_ACTION: &str = "explain-sender";
pub const DRAFT_ACTION: &str = "draft-notification";

const DRAFT_INSTRUCTIONS: &str = "Write a short, friendly note telling someone that the writer moved to a new email address. Keep both addresses exactly as given. Reply with only the text of the note, with no subject line and no comment about it. Add no name and no facts that were not given.";

/// What the panel shows and sends for a tool, when the tool has a topic.
pub fn topic(
    ctx: &PluginContext,
    action_id: &str,
    subject: &str,
) -> Result<Option<AssistantTopic>, PluginError> {
    match action_id {
        PROVIDERS_ACTION => providers_topic_with(ctx, providers::catalog()).map(Some),
        SENDER_ACTION => sender_topic(ctx, subject),
        GUIDE_ACTION => Ok(guide_row(ctx, subject)?.as_ref().map(guide_topic)),
        _ => Ok(None),
    }
}

/// The rows on the list and the snapshot date (GM-05). The pick is left out.
pub fn providers_topic_with(
    ctx: &PluginContext,
    catalog: &Catalog,
) -> Result<AssistantTopic, PluginError> {
    let choice = provider_choice_with(ctx, catalog)?;
    Ok(AssistantTopic {
        label: "the providers on screen".to_owned(),
        placeholder: "Ask about these providers".to_owned(),
        note: "Based on the list on screen. Your pick is not changed.".to_owned(),
        prompts: provider_prompts(&choice),
        context: provider_context(&choice),
        warning: None,
        rewrites: false,
    })
}

/// The suggested questions for the provider list.
fn provider_prompts(choice: &ProviderChoice) -> Vec<String> {
    let mut prompts = Vec::new();
    if let [first, second, ..] = choice.providers.as_slice() {
        prompts.push(format!("Compare {} and {}", first.name, second.name));
    }
    prompts.push("Which ones let me use my own domain?".to_owned());
    prompts.push("What does end-to-end encryption mean for my mail?".to_owned());
    prompts
}

/// The provider rows, as text for the model.
fn provider_context(choice: &ProviderChoice) -> String {
    let mut lines = vec![format!("Provider list, snapshot of {}.", choice.snapshot)];
    for row in &choice.providers {
        lines.push(format!(
            "- {}. Privacy: {}. Price: {}. Own domain: {}. Encryption: {}. Storage: {}.",
            row.name, row.privacy, row.price, row.domain, row.encryption, row.storage
        ));
    }
    lines.join("\n")
}

/// The row as shown (GM-28), without the domains and addresses seen. A service
/// the user added has no mail behind it, so there is nothing to explain.
fn sender_topic(
    ctx: &PluginContext,
    organization: &str,
) -> Result<Option<AssistantTopic>, PluginError> {
    let services = scan::status(ctx, None)?.services;
    let row = services
        .iter()
        .find(|row| row.organization == organization && !row.added);
    Ok(row.map(|row| AssistantTopic {
        label: format!("{}, this row", row.name),
        placeholder: format!("Ask about {}", row.name),
        note: "Based on this row. The category and status are not changed.".to_owned(),
        prompts: Vec::new(),
        context: sender_context(row),
        warning: None,
        rewrites: false,
    }))
}

/// One sender's row, as text for the model.
fn sender_context(row: &FoundService) -> String {
    let status = match row.status {
        ServiceStatus::Todo => "To do",
        ServiceStatus::Done => "Changed",
        ServiceStatus::Skipped => "Skipped",
        ServiceStatus::DeleteAccount => "Delete",
        ServiceStatus::Unsubscribe => "Unsubscribed",
    };
    let kinds = if row.kinds.is_empty() {
        "none named".to_owned()
    } else {
        row.kinds.join(", ")
    };
    format!(
        "One row of the checklist. It is on the list because of mail headers.\nOrganization: {}\nCategory: {}\nStatus: {}\nMessages: {}\nEarliest: {}\nLatest: {}\nKinds found: {}",
        cut_name(&row.name),
        row.category,
        status,
        row.count,
        row.earliest.as_deref().unwrap_or("unknown"),
        row.latest.as_deref().unwrap_or("unknown"),
        kinds,
    )
}

/// The two addresses and the current message (GM-30). None until both are known.
pub fn draft(ctx: &PluginContext, action_id: &str) -> Result<Option<AssistantDraft>, PluginError> {
    if action_id != DRAFT_ACTION {
        return Ok(None);
    }
    let tell = tell::state(ctx, &[])?;
    let (Some(old), Some(new)) = (tell.old_address, tell.new_address) else {
        return Ok(None);
    };
    Ok(Some(AssistantDraft {
        instructions: DRAFT_INSTRUCTIONS.to_owned(),
        request: format!(
            "Old address: {old}\nNew address: {new}\n\nThe note as it stands:\n{}",
            tell.body
        ),
    }))
}
