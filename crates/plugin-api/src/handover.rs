//! A hand-over passes a list the user approved from one plugin to another
//! (APP-37). Each manifest declares the kinds it sends and receives, with
//! their fields. Core shows the sender's items, keeps only the fields both
//! declared, and gives the receiver one copy of what the user ticked. Neither
//! plugin gets the other's context.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use specta::Type;

/// A kind of list a plugin sends or receives, as its manifest declares it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct HandoverKind {
    /// Such as `services`. Sender and receiver meet on this id.
    pub kind: String,
    /// What it is, in plain words, for the install prompt.
    pub label: String,
    /// The fields of each item, such as `name` and `domains`.
    pub fields: Vec<String>,
    /// For a list it takes: the plugins it takes it from, by id. Empty takes
    /// it from any plugin that hands it over. Unused for a list it hands over.
    #[serde(default)]
    pub from: Vec<String>,
}

/// The fields of one item: each field's values. A one-value field, such as
/// a name, holds one value.
pub type HandoverFields = BTreeMap<String, Vec<String>>;

/// One item the sender offers. Only `fields` can reach the receiver.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HandoverItem {
    /// The sender's key for the item, so the user's ticks come back to it.
    /// It is never passed on.
    pub key: String,
    pub fields: HandoverFields,
    /// Whether it starts ticked.
    pub ticked: bool,
    /// A short line the dialog shows after the fields, such as "skipped in
    /// Uplink". It is never passed on.
    pub note: Option<String>,
}

/// What the receiver did with a copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HandoverReceipt {
    /// Items it did not have before.
    pub added: u32,
    /// Items it already had, which it left as they were.
    pub already: u32,
}

/// Whether `value` is a usable kind or field id: lowercase letters, digits,
/// and hyphens.
pub(crate) fn is_id(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}
