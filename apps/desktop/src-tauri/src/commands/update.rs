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
/// The most an update download may bring, many times the largest installer:
/// past it, or a declared size past it, the download is given up (SEC-120).
const MAX_DOWNLOAD: u64 = 512 * 1024 * 1024;
/// Where every release's installers are, as tools/release/feed.mjs writes them.
/// A release build downloads from nowhere else (SEC-120).
const RELEASE_DOWNLOADS: &str = "https://github.com/freeorbit/freeorbit/releases/download/";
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
    if !download_allowed(&update.download_url) {
        return Err(CommandError {
            message:
                "The update came from an address the app does not trust, so it was not downloaded."
                    .into(),
        });
    }
    blocking(app.clone(), move |core| Ok(core.pause_all_jobs()?)).await?;
    // The jobs stay paused when the install fails: one the user paused before
    // must not start again (ERR-095).
    let failed = |why: &str| {
        CommandError {
        message: format!("{why}, and nothing was installed. Your jobs are paused: resume each from its page. Try again later."),
    }
    };
    let bytes = match download_watched(&update, STALL_LIMIT, MAX_DOWNLOAD).await {
        Download::Done(Ok(bytes)) => bytes,
        Download::Done(Err(_)) => return Err(failed("The download failed")),
        Download::Stalled => return Err(failed("The download stopped")),
        Download::TooLarge => return Err(failed("The download was larger than any installer")),
    };
    // The install checks the signature over every byte before it replaces
    // anything, so it runs on the blocking pool (PERF-094).
    blocking_app(app.clone(), move |_| {
        update
            .install(bytes)
            .map_err(|_| failed("The update could not be installed"))
    })
    .await?;
    restart(&app);
}

/// Whether a release build may download from this address: only the
/// releases' own (SEC-120). A debug build takes the test feed's stand-in.
fn download_allowed(url: &Url) -> bool {
    cfg!(debug_assertions) || from_releases(url)
}

/// Whether an address is under the releases' own downloads, over https.
fn from_releases(url: &Url) -> bool {
    url.as_str().starts_with(RELEASE_DOWNLOADS)
}

/// How a watched download ended.
enum Download {
    Done(tauri_plugin_updater::Result<Vec<u8>>),
    /// No bytes came for the stall limit (PERF-092).
    Stalled,
    /// More bytes came, or were declared, than any installer has (SEC-120).
    TooLarge,
}

/// Download the update, giving it up once no bytes have come for `limit`,
/// from the start or since the last chunk (PERF-092), or once more than `max`
/// bytes have come or are declared (SEC-120). Dropping the download stops it;
/// nothing is installed until it has finished.
async fn download_watched(update: &Update, limit: Duration, max: u64) -> Download {
    let start = Instant::now();
    // When the last chunk came, in milliseconds from the start.
    let last = AtomicU64::new(0);
    let total = AtomicU64::new(0);
    let heard = |chunk: usize, declared: Option<u64>| {
        let now = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
        last.store(now, Ordering::Relaxed);
        count_chunk(&total, chunk, declared, max);
    };
    let mut download = std::pin::pin!(update.download(heard, || {}));
    let mut watch = std::pin::pin!(stall(start, &last, limit));
    std::future::poll_fn(|cx| {
        if let Poll::Ready(done) = download.as_mut().poll(cx) {
            return Poll::Ready(Download::Done(done));
        }
        if total.load(Ordering::Relaxed) > max {
            return Poll::Ready(Download::TooLarge);
        }
        watch.as_mut().poll(cx).map(|()| Download::Stalled)
    })
    .await
}

/// Add a chunk to the bytes so far, and whether the download is now past
/// `max`, by what came or what the server declared (SEC-120, TEST-071). Past
/// it, `total` holds `u64::MAX`, which the watch reads; the sum never wraps.
fn count_chunk(total: &AtomicU64, chunk: usize, declared: Option<u64>, max: u64) -> bool {
    let chunk = u64::try_from(chunk).unwrap_or(u64::MAX);
    // One download calls this from one place, so a load and a store are enough.
    let before = total.load(Ordering::Relaxed);
    total.store(before.saturating_add(chunk), Ordering::Relaxed);
    let over = declared.is_some_and(|size| size > max) || before.saturating_add(chunk) > max;
    if over {
        total.store(u64::MAX, Ordering::Relaxed);
    }
    over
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

    // SEC-120, TEST-071: the bytes so far, against the limit, by what came or was declared.
    #[test]
    fn a_download_past_its_limit_is_given_up() {
        let rows: [(&[usize], Option<u64>, bool); 5] = [
            (&[40, 40], Some(100), false),
            (&[50, 50], Some(100), false),
            (&[60, 41], None, true),
            (&[10], Some(101), true),
            (&[usize::MAX, 1], None, true),
        ];
        for (chunks, declared, want) in rows {
            let total = AtomicU64::new(0);
            // Every chunk is counted, as a download counts them.
            let mut over = false;
            for &chunk in chunks {
                over |= count_chunk(&total, chunk, declared, 100);
            }
            assert_eq!(over, want, "{chunks:?}, declared {declared:?}");
            assert_eq!(total.load(Ordering::Relaxed) > 100, want);
        }
    }

    // SEC-120: a release downloads only from the releases' own address.
    #[test]
    fn a_release_downloads_only_from_its_releases() {
        let url = |text: &str| Url::parse(text).expect("an address");
        assert!(from_releases(&url(
            "https://github.com/freeorbit/freeorbit/releases/download/v1.0.0/Freeorbit.AppImage"
        )));
        assert!(!from_releases(&url(
            "http://github.com/freeorbit/freeorbit/releases/download/v1.0.0/Freeorbit.AppImage"
        )));
        assert!(!from_releases(&url(
            "https://example.com/freeorbit/releases/download/v1.0.0/Freeorbit.AppImage"
        )));
        assert!(!from_releases(&url(
            "https://github.com/freeorbit/freeorbit/releases/download.example.com/x"
        )));
        assert!(!from_releases(&url(
            "https://github.com/someone/freeorbit/releases/download/v1.0.0/x"
        )));
    }
}
