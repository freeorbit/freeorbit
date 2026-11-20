//! What core does for a plugin: checking its calls, installing and
//! removing it, carrying out its steps, and keeping its journey place, hand
//! overs, hidden help, and the files the user picked for it.

pub(crate) mod chosen;
pub(crate) mod files;
pub(crate) mod handover;
pub(crate) mod help;
pub(crate) mod in_use;
pub(crate) mod journey;
pub(crate) mod lifecycle;
pub mod permissions;
pub(crate) mod ticks;
