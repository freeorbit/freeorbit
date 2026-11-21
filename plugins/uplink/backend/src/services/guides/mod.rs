//! The Guides tab (GM-35 to GM-40): the services that need a guide, a run that
//! fetches them through core's Claude web task within a cap, and the guides it
//! found. See the Uplink architecture, "Guides tab".

pub(crate) mod check;
pub(crate) mod list;
pub(crate) mod reply;
pub(crate) mod request;
pub(crate) mod run;
pub(crate) use crate::services::guide_store::store;
pub(crate) mod tasks;
pub(crate) mod view;
