//! What is kept beside a service's guides, read both by its guide tabs and
//! by the Guides tab: the guides runs found, the user's flags, and the dates
//! checks gave our guides (GM-37 to GM-40). Neither reads the other's code
//! for it (NAME-016).

pub(crate) mod flags;
pub(crate) mod found;
mod found_rows;
pub(crate) mod runs;
pub(crate) mod store;

use freeorbit_plugin_api::PluginContext;

/// The app's today, `YYYY-MM-DD` in the user's zone, as found and checked
/// dates are kept (GM-38.11).
pub fn today(ctx: &PluginContext) -> String {
    crate::mail::day::Clock::today_text(ctx)
}
