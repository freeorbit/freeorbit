//! The provider list and the pick (GM-03, GM-04). One row holds the pick.
//! Picking again replaces it and leaves any copied mail where it is.

use freeorbit_plugin_api::rusqlite::{params, OptionalExtension};
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use crate::provider::providers::{self, Catalog};

/// The list in snapshot order, and the provider picked, if any.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProviderChoice {
    pub snapshot: String,
    /// The sentence after the snapshot date.
    pub note: String,
    pub picked_id: Option<String>,
    pub providers: Vec<ProviderRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProviderRow {
    pub id: String,
    pub name: String,
    pub chosen_for: String,
    pub privacy: String,
    pub price: String,
    pub domain: String,
    pub encryption: String,
    pub storage: String,
}

pub fn provider_choice(ctx: &PluginContext) -> Result<ProviderChoice, PluginError> {
    provider_choice_with(ctx, providers::catalog())
}

/// The provider list and the pick, against this catalog.
pub fn provider_choice_with(
    ctx: &PluginContext,
    catalog: &Catalog,
) -> Result<ProviderChoice, PluginError> {
    let picked_id = ctx.with_db(|conn| {
        let picked = conn
            .query_row(
                "SELECT provider_id FROM provider_pick WHERE id = 1",
                [],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(picked)
    })?;
    Ok(ProviderChoice {
        snapshot: catalog.snapshot.clone(),
        note: catalog.note.clone(),
        // A pick that left the snapshot is shown as no pick, not as an error.
        picked_id: picked_id.filter(|id| catalog.get(id).is_ok()),
        providers: catalog
            .providers
            .iter()
            .map(|provider| ProviderRow {
                id: provider.id.clone(),
                name: provider.name.clone(),
                chosen_for: provider.chosen_for.clone(),
                privacy: provider.privacy.clone(),
                price: provider.price.clone(),
                domain: provider.domain.clone(),
                encryption: provider.encryption.clone(),
                storage: provider.storage.clone(),
            })
            .collect(),
    })
}

/// Record the provider the user picked (GM-04).
pub fn pick_provider(
    ctx: &PluginContext,
    provider_id: &str,
) -> Result<ProviderChoice, PluginError> {
    pick_provider_with(ctx, provider_id, providers::catalog())
}

/// `pick_provider` with the catalog passed in.
pub fn pick_provider_with(
    ctx: &PluginContext,
    provider_id: &str,
    catalog: &Catalog,
) -> Result<ProviderChoice, PluginError> {
    catalog.get(provider_id)?;
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO provider_pick (id, provider_id) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET provider_id = ?1",
            params![provider_id],
        )?;
        Ok(())
    })?;
    provider_choice_with(ctx, catalog)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{installed, ID};

    #[test]
    fn the_list_is_the_snapshot_in_file_order_with_nothing_picked() {
        // GM-03.1, GM-03.2, GM-03.4
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let choice = provider_choice(&ctx).unwrap();
        assert_eq!(choice.snapshot, "October 2026");
        assert_eq!(choice.picked_id, None);
        assert_eq!(
            choice
                .providers
                .iter()
                .map(|row| row.id.as_str())
                .collect::<Vec<_>>(),
            vec!["proton", "tuta", "mailfence", "zoho", "fastmail"]
        );
        for row in &choice.providers {
            for fact in [
                &row.privacy,
                &row.price,
                &row.domain,
                &row.encryption,
                &row.storage,
            ] {
                assert!(!fact.is_empty(), "{} is missing a fact", row.id);
            }
        }
    }

    #[test]
    fn picking_again_replaces_the_pick() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let picked = pick_provider(&ctx, "mailfence").unwrap();
        assert_eq!(picked.picked_id.as_deref(), Some("mailfence"));
        let changed = pick_provider(&ctx, "zoho").unwrap();
        assert_eq!(changed.picked_id.as_deref(), Some("zoho"));
        assert_eq!(changed.providers.len(), 5);
    }

    #[test]
    fn an_unknown_provider_is_refused() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        assert!(pick_provider(&ctx, "no-such").is_err());
        assert_eq!(provider_choice(&ctx).unwrap().picked_id, None);
    }
}
