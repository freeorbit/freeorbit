//! The services found in mail: the scan, catalog, checklist, guides, and
//! export.

pub(crate) mod catalog;
pub(crate) mod checklist;
pub(crate) mod export;
pub(crate) mod guide;
pub(crate) mod guide_proposal;
pub(crate) mod guide_store;
pub(crate) mod guides;
pub(crate) mod handover;
pub(crate) mod importance;
pub(crate) mod placement;
pub(crate) mod scan;
#[cfg(feature = "dev-catalog")]
pub(crate) mod ship;
pub(crate) mod store;
pub(crate) mod suggest;
pub(crate) mod web_address;
