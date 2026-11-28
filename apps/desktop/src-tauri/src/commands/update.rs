//! Updating the app (APP-20). The check is a network call, so it runs only
//! when the user asks, or allowed it at launch. Nothing but the version
//! request leaves the app, and an update installs only if its signature
//! matches the public key built in here.

use crate::commands::{blocking, blocking_app};
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::task::Poll;
use std::time::{Duration, Instant};

use freeorbit_core::Core;
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager, Url};
use tauri_plugin_updater::{Update, UpdaterExt};

use super::{restart, CommandError};

/// The feed on freeorbit.org, then the same file on the latest GitHub release,
/// so updates keep working if the site is down or the domain is lost
/// (D-APP-108). The signature check guards an installer from either.
const UPDATE_ADDRESS: Option<&str> = Some("https://freeorbit.org/app/latest.json");
const UPDATE_FALLBACK: &str =
    "https://github.com/freeorbit/freeorbit/releases/latest/download/latest.json";
/// How long one address may take to answer a check before the next is tried, so
/// a host that accepts and never answers still falls back to GitHub (STD-022).
/// It covers the check only: the updater sets no timeout on the download,
/// which has its own stall limit, below.
const CHECK_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the download may go with no bytes arriving before the install
/// gives up, so a host that stalls cannot hold every job paused (PERF-092).
/// The whole download has no limit, so a slow line still finishes.
const STALL_LIMIT: Duration = Duration::from_secs(60);
/// How often the watch looks for a stall.
const STALL_CHECK: Duration = Duration::from_secs(5);
/// The app key's public half, as the repo variable UPDATE_PUBLIC_KEY holds it.
const UPDATE_PUBLIC_KEY: Option<&str> = Some("dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDZBOUE2OEE5MDkyNzdFNjAKUldSZ2ZpY0pxV2lhYXNvd3NhbHpJby9DcG1KMTJZVVlvU29OUDBhU1ZKQm1QYmtFbVFNTGRNbloK");

/// The update found by the last check, kept until it is installed.
#[derive(Default)]
pub struct PendingUpdate(Mutex<Option<Update>>);

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadyUpdate {
    pub version: String,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateState {
    pub version: String,
    /// False in a build with no update address yet.
    pub available: bool,
    pub check_at_launch: bool,
    pub last_checked: Option<u32>,
    pub ready: Option<ReadyUpdate>,
}

/// The addresses, in the order to try them, and the public key. A debug build
/// can read a test address and key from the environment, so the app-testing
/// skill can use a local signed feed.
fn feed() -> Option<(Vec<String>, String)> {
    #[cfg(debug_assertions)]
    if let (Ok(address), Ok(key)) = (
        std::env::var("FREEORBIT_UPDATE_ADDRESS"),
        std::env::var("FREEORBIT_UPDATE_PUBLIC_KEY"),
    ) {
        return Some((vec![address], key));
    }
    release_feed()
}

/// A release build's feed: freeorbit.org first, then GitHub (D-APP-108).
fn release_feed() -> Option<(Vec<String>, String)> {
    let addresses = vec![UPDATE_ADDRESS?.to_owned(), UPDATE_FALLBACK.to_owned()];
    Some((addresses, UPDATE_PUBLIC_KEY?.to_owned()))
}

fn ready_of(update: &Update) -> ReadyUpdate {
    ReadyUpdate {
        version: update.version.clone(),
        notes: update.body.clone(),
    }
}

fn ready_now(pending: &PendingUpdate) -> Option<ReadyUpdate> {
    pending.0.lock().ok()?.as_ref().map(ready_of)
}

/// Ask the update address for a newer version, and keep what it offers.
async fn ask(app: &AppHandle) -> Result<Option<ReadyUpdate>, CommandError> {
    let Some((addresses, key)) = feed() else {
        return Err(CommandError {
            message: "This build has no update address yet.".into(),
        });
    };
    let endpoints = addresses
        .iter()
        .map(|address| Url::parse(address))
        .collect::<Result<Vec<_>, _>>()?;
    // A debug build accepts a plain http test feed. A release build refuses it.
    // The updater tries each address in turn until one answers.
    let updater = app
        .updater_builder()
        .pubkey(key)
        .endpoints(endpoints)?
        .timeout(CHECK_TIMEOUT)
        .build()?;
    let found = updater.check().await.map_err(|_| CommandError {
        message: "Could not reach the update server. Try again later.".into(),
    })?;
    // A database write: on the blocking pool, not the async runtime (PERF-018).
    let handle = app.clone();
    blocking(handle, |core| Ok(core.note_update_check()?)).await?;
    let ready = found.as_ref().map(ready_of);
    if let Ok(mut slot) = app.state::<PendingUpdate>().0.lock() {
        *slot = found;
    }
    Ok(ready)
}

/// With the user's allowance, look for an update once as the app opens.
pub fn check_at_launch(app: AppHandle) {
    let allowed = app
        .try_state::<Core>()
        .and_then(|core| core.update_check_allowed().ok());
    if allowed == Some(true) && feed().is_some() {
        tauri::async_runtime::spawn(async move {
            let _ = ask(&app).await;
        });
    }
}

/// The version, the allowance, and any update found (APP-20).
#[tauri::command]
#[specta::specta]
pub async fn update_state(app: AppHandle) -> Result<UpdateState, CommandError> {
    blocking_app(app, move |app| {
        let core = app.state::<Core>();
        let pending = app.state::<PendingUpdate>();
        Ok(UpdateState {
            version: app.package_info().version.to_string(),
            available: feed().is_some(),
            check_at_launch: core.update_check_allowed()?,
            last_checked: core.last_update_check()?,
            ready: ready_now(&pending),
        })
    })
    .await
}

/// Allow the check at launch, or stop it.
#[tauri::command]
#[specta::specta]
pub async fn set_update_check(app: AppHandle, allowed: bool) -> Result<(), CommandError> {
    blocking(app, move |core| {
        core.set_update_check(allowed)?;
        Ok(())
    })
    .await
}

/// Check now, because the user asked. Null means this is the newest version.
#[tauri::command]
#[specta::specta]
pub async fn check_for_update(app: AppHandle) -> Result<Option<ReadyUpdate>, CommandError> {
    ask(&app).await
}

/// Pause running jobs, install the update, and restart. A bad signature fails
/// here, before anything is replaced, and paused jobs can be resumed.
#[tauri::command]
#[specta::specta]
pub async fn install_update(app: AppHandle) -> Result<(), CommandError> {
    let update = app
        .state::<PendingUpdate>()
        .0
        .lock()
        .ok()
        .and_then(|slot| slot.clone());
    let Some(update) = update else {
        return Err(CommandError {
            message: "Check for the update again.".into(),
        });
    };
    blocking(app.clone(), move |core| Ok(core.pause_all_jobs()?)).await?;
    let failed = || CommandError {
        message: "The update could not be installed, and nothing was changed. Try again later."
            .into(),
    };
    let bytes = download_watched(&update, STALL_LIMIT)
        .await
        .ok_or_else(|| CommandError {
            message: "The download stopped, and nothing was changed. Try again later.".into(),
        })?
        .map_err(|_| failed())?;
    // The install checks the signature before it replaces anything.
    update.install(bytes).map_err(|_| failed())?;
    restart(&app);
}

/// Download the update, or None once no bytes have come for `limit`, from
/// the start or since the last chunk (PERF-092). Dropping the download stops
/// it; nothing is installed until it has finished.
async fn download_watched(
    update: &Update,
    limit: Duration,
) -> Option<tauri_plugin_updater::Result<Vec<u8>>> {
    let start = Instant::now();
    // When the last chunk came, in milliseconds from the start.
    let last = AtomicU64::new(0);
    let heard = || {
        let now = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
        last.store(now, Ordering::Relaxed);
    };
    let mut download = std::pin::pin!(update.download(|_, _| heard(), || {}));
    let mut watch = std::pin::pin!(stall(start, &last, limit));
    std::future::poll_fn(|cx| {
        if let Poll::Ready(done) = download.as_mut().poll(cx) {
            return Poll::Ready(Some(done));
        }
        watch.as_mut().poll(cx).map(|()| None)
    })
    .await
}

/// Ends once `limit` has passed since `last` without it moving.
async fn stall(start: Instant, last: &AtomicU64, limit: Duration) {
    loop {
        tokio::time::sleep(STALL_CHECK.min(limit)).await;
        let heard = Duration::from_millis(last.load(Ordering::Relaxed));
        if start.elapsed().saturating_sub(heard) >= limit {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_tries_freeorbit_org_then_github_over_https() {
        let (addresses, key) = release_feed().expect("a release build has a feed");
        assert_eq!(
            addresses,
            [
                "https://freeorbit.org/app/latest.json",
                "https://github.com/freeorbit/freeorbit/releases/latest/download/latest.json",
            ]
        );
        assert!(!key.is_empty());
    }

    fn on_time<T>(future: impl Future<Output = T>) -> Option<T> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .expect("a test runtime");
        // The timer is made inside the runtime, which it needs.
        runtime
            .block_on(async { tokio::time::timeout(Duration::from_millis(400), future).await })
            .ok()
    }

    // PERF-092: a download that hears nothing for the limit is given up,
    // and one still hearing chunks is not.
    #[test]
    fn a_stalled_download_is_given_up_and_a_moving_one_is_not() {
        let limit = Duration::from_millis(50);
        let silent = AtomicU64::new(0);
        assert!(on_time(stall(Instant::now(), &silent, limit)).is_some());
        let heard_just_now = AtomicU64::new(u64::MAX);
        assert!(on_time(stall(Instant::now(), &heard_just_now, limit)).is_none());
    }
}
