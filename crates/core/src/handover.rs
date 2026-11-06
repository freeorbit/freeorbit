//! The hand-over between two plugins (APP-37). Core asks the sender for its
//! items, shows them, and gives the receiver a copy of what the user ticked,
//! keeping only the fields both manifests declare. It never gives either
//! plugin the other's context, and nothing leaves this computer.

use std::collections::HashMap;

use freeorbit_plugin_api::{HandoverFields, HandoverItem, HandoverReceipt, Manifest};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::{Core, CoreError, PermissionError};

/// A plugin this one can hand a list to, shown only while it is installed and on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HandoverTarget {
    pub to: String,
    pub to_name: String,
    pub kind: String,
}

/// What the hand-over dialog shows: each item, with only the fields that go.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HandoverOffer {
    pub from: String,
    pub from_name: String,
    pub to: String,
    pub to_name: String,
    pub kind: String,
    /// The fields that go, in the sender's order.
    pub fields: Vec<String>,
    pub items: Vec<HandoverItem>,
}

/// One item the user approved, with the fields the dialog showed for it.
/// Core sends it only if the sender still offers exactly these fields.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HandoverApproved {
    pub key: String,
    pub fields: HandoverFields,
}

/// What one approved hand-over did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HandoverSent {
    /// How many items went.
    pub sent: u32,
    pub receipt: HandoverReceipt,
}

/// The one rule for whether `from` can hand `kind` to `to`: the sender hands
/// it over, the receiver takes it from this sender, and they share a field.
/// The shared fields come in the sender's order. None when any part fails.
fn pair_fields(from: &Manifest, to: &Manifest, kind: &str) -> Option<Vec<String>> {
    if from.id == to.id {
        return None;
    }
    let hands_over = from.hands_over(kind)?;
    let takes = to.takes(kind)?;
    if !takes.from.is_empty() && !takes.from.contains(&from.id) {
        return None;
    }
    let fields: Vec<String> = hands_over
        .fields
        .iter()
        .filter(|field| takes.fields.contains(field))
        .cloned()
        .collect();
    (!fields.is_empty()).then_some(fields)
}

/// A day as `YYYY-MM-DD`.
fn is_day(day: &str) -> bool {
    day.len() == 10
        && day.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
}

/// The item with only the fields that go.
fn keep_fields(mut item: HandoverItem, fields: &[String]) -> HandoverItem {
    item.fields.retain(|field, _| fields.contains(field));
    item
}

impl Core {
    /// The plugins `from` can hand a list to now (APP-37).
    pub fn handover_targets(&self, from: &str) -> Result<Vec<HandoverTarget>, CoreError> {
        self.require_on(from)?;
        let sender = self.plugin(from)?.manifest().clone();
        let mut targets = Vec::new();
        for plugin in &self.plugins {
            let to = plugin.manifest();
            if to.id == from || self.require_on(&to.id).is_err() {
                continue;
            }
            for kind in &sender.hands_over {
                if pair_fields(&sender, to, &kind.kind).is_some() {
                    targets.push(HandoverTarget {
                        to: to.id.clone(),
                        to_name: to.name.clone(),
                        kind: kind.kind.clone(),
                    });
                }
            }
        }
        Ok(targets)
    }

    /// The items `from` offers to `to`, with only the fields both declared.
    pub fn handover_offer(
        &self,
        from: &str,
        to: &str,
        kind: &str,
    ) -> Result<HandoverOffer, CoreError> {
        let fields = self.handover_fields(from, to, kind)?;
        let sender = self.plugin(from)?.clone();
        let items = sender
            .handover_offer(&self.context(from)?, kind)?
            .into_iter()
            .map(|item| keep_fields(item, &fields))
            .collect();
        Ok(HandoverOffer {
            from: from.to_owned(),
            from_name: sender.manifest().name.clone(),
            to: to.to_owned(),
            to_name: self.plugin(to)?.manifest().name.clone(),
            kind: kind.to_owned(),
            fields,
            items,
        })
    }

    /// Pass a copy of the items the user approved to `to`, once. `day` is the
    /// page's today, as `YYYY-MM-DD`. Core asks the sender for its items
    /// again, so only what it offers can go. An item it no longer offers, or
    /// offers with other fields than the user saw, refuses the whole hand-over.
    pub fn handover_send(
        &self,
        from: &str,
        to: &str,
        kind: &str,
        approved: &[HandoverApproved],
        day: &str,
    ) -> Result<HandoverSent, CoreError> {
        if !is_day(day) {
            return Err(CoreError::Refused("That date is not a day.".into()));
        }
        let offer = self.handover_offer(from, to, kind)?;
        let offered: HashMap<&str, &HandoverFields> = offer
            .items
            .iter()
            .map(|item| (item.key.as_str(), &item.fields))
            .collect();
        let seen: HashMap<&str, &HandoverFields> = approved
            .iter()
            .map(|item| (item.key.as_str(), &item.fields))
            .collect();
        let unchanged = seen
            .iter()
            .all(|(key, fields)| offered.get(key) == Some(fields));
        if !unchanged {
            return Err(CoreError::Refused(
                "The list changed since you opened it. Open it again, then send.".into(),
            ));
        }
        let copy: Vec<HandoverFields> = offer
            .items
            .into_iter()
            .filter(|item| seen.contains_key(item.key.as_str()))
            .map(|item| item.fields)
            .collect();
        if copy.is_empty() {
            return Err(CoreError::Refused("Tick at least one to send.".into()));
        }
        let receiver = self.plugin(to)?.clone();
        let receipt = receiver.handover_receive(&self.context(to)?, kind, from, day, &copy)?;
        Ok(HandoverSent {
            sent: copy.len() as u32,
            receipt,
        })
    }

    /// Refuse a hand-over unless both plugins are on and the pair rule holds.
    fn handover_fields(&self, from: &str, to: &str, kind: &str) -> Result<Vec<String>, CoreError> {
        self.require_on(from)?;
        self.require_on(to)?;
        let sender = self.plugin(from)?.manifest();
        let receiver = self.plugin(to)?.manifest();
        pair_fields(sender, receiver, kind).ok_or_else(|| {
            PermissionError::HandoverNotDeclared {
                from: from.to_owned(),
                to: to.to_owned(),
                kind: kind.to_owned(),
            }
            .into()
        })
    }
}
