//! The built-in plugins, listed once (D-APP-185). The desktop shell opens the
//! core with them, and the test data opens its scenarios with the same list.
//! `apps/desktop/src/plugins.ts` lists their pages. Each plugin crate exports
//! its own id.

use std::sync::Arc;

use freeorbit_plugin_api::Plugin;

/// Every built-in plugin, in the order the shell registers them. Crosslink is
/// in debug builds only until its last chunk, CH-103, so no release between
/// its chunks ships it half built (D-PW-037).
pub fn plugins() -> Vec<Arc<dyn Plugin>> {
    #[allow(unused_mut)]
    let mut list: Vec<Arc<dyn Plugin>> = vec![
        Arc::new(freeorbit_uplink::Uplink::new()),
        Arc::new(freeorbit_downlink::Downlink::new()),
    ];
    #[cfg(debug_assertions)]
    list.push(Arc::new(freeorbit_crosslink::Crosslink::new()));
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_plugin_is_listed_once() {
        let ids: Vec<String> = plugins().iter().map(|p| p.manifest().id.clone()).collect();
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(ids.len(), unique.len(), "{ids:?}");
        assert!(ids.iter().any(|id| id == freeorbit_uplink::ID));
        assert!(ids.iter().any(|id| id == freeorbit_downlink::ID));
        assert_eq!(
            ids.iter().any(|id| id == freeorbit_crosslink::ID),
            cfg!(debug_assertions)
        );
    }
}
