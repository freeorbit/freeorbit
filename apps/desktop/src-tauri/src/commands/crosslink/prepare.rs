//! Prepare: where the sign-ins are (PW-02), the manager (PW-03), its set-up
//! (PW-04), and where codes go (PW-11).

use crate::commands::blocking;
use freeorbit_crosslink::{Authenticator, Choice, Guide, Manager, Product, Source};
use serde::Serialize;
use specta::Type;
use tauri::AppHandle;

use super::{CommandError, CROSSLINK};

/// What Prepare offers, from the shipped data.
#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "CrosslinkOffer")]
pub struct Offer {
    pub products: Vec<Product>,
    pub managers: Vec<Manager>,
    pub authenticators: Vec<Authenticator>,
}

/// The products to tick, the managers, and the authenticators (PW-02, PW-03, PW-11).
#[tauri::command]
#[specta::specta]
pub async fn crosslink_offer(app: AppHandle) -> Result<Offer, CommandError> {
    blocking(app, move |core| {
        core.context(CROSSLINK)?;
        Ok(Offer {
            products: freeorbit_crosslink::PRODUCTS.to_vec(),
            managers: freeorbit_crosslink::managers().to_vec(),
            authenticators: freeorbit_crosslink::authenticators().to_vec(),
        })
    })
    .await
}

/// Every source, in the order they were added (PW-02).
#[tauri::command]
#[specta::specta]
pub async fn crosslink_sources(app: AppHandle) -> Result<Vec<Source>, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(CROSSLINK)?;
        Ok(freeorbit_crosslink::sources(&ctx)?)
    })
    .await
}

/// Tick a product, as a new source, named or by the product (PW-02.1, PW-02.2).
#[tauri::command]
#[specta::specta]
pub async fn crosslink_add_source(
    app: AppHandle,
    product: String,
    name: Option<String>,
    day: String,
) -> Result<Source, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(CROSSLINK)?;
        Ok(freeorbit_crosslink::add_source(
            &ctx,
            &product,
            name.as_deref(),
            &day,
        )?)
    })
    .await
}

/// Give a source the user's own name (PW-02.2).
#[tauri::command]
#[specta::specta]
pub async fn crosslink_rename_source(
    app: AppHandle,
    id: u32,
    name: String,
) -> Result<Source, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(CROSSLINK)?;
        Ok(freeorbit_crosslink::rename_source(&ctx, id, &name)?)
    })
    .await
}

/// Remove sources and what Crosslink kept for them, in one transaction (PW-02.5).
#[tauri::command]
#[specta::specta]
pub async fn crosslink_remove_sources(app: AppHandle, ids: Vec<u32>) -> Result<(), CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(CROSSLINK)?;
        Ok(freeorbit_crosslink::remove_sources(&ctx, &ids)?)
    })
    .await
}

/// Pick a manager, or one the user already uses with its name (PW-03).
#[tauri::command]
#[specta::specta]
pub async fn crosslink_pick_manager(
    app: AppHandle,
    manager_id: String,
    own_name: Option<String>,
) -> Result<Choice, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(CROSSLINK)?;
        Ok(freeorbit_crosslink::pick_manager(
            &ctx,
            &manager_id,
            own_name.as_deref(),
        )?)
    })
    .await
}

/// Mark the manager set up on a day, or None to take the mark back (PW-04.4).
#[tauri::command]
#[specta::specta]
pub async fn crosslink_mark_set_up(
    app: AppHandle,
    day: Option<String>,
) -> Result<Choice, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(CROSSLINK)?;
        Ok(freeorbit_crosslink::mark_set_up(&ctx, day.as_deref())?)
    })
    .await
}

/// Choose where codes go: an authenticator's id, or "manager" (PW-11).
#[tauri::command]
#[specta::specta]
pub async fn crosslink_pick_codes(
    app: AppHandle,
    codes_to: String,
) -> Result<Choice, CommandError> {
    blocking(app, move |core| {
        let ctx = core.context(CROSSLINK)?;
        Ok(freeorbit_crosslink::pick_codes(&ctx, &codes_to)?)
    })
    .await
}

/// The set-up guide for a manager id, or the general one for "own" (PW-04).
#[tauri::command]
#[specta::specta]
pub async fn crosslink_setup_guide(
    app: AppHandle,
    manager_id: String,
) -> Result<Option<Guide>, CommandError> {
    blocking(app, move |core| {
        core.context(CROSSLINK)?;
        Ok(freeorbit_crosslink::setup_guide(&manager_id).cloned())
    })
    .await
}
