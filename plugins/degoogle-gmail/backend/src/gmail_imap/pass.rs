//! The passes over Gmail's mail for the scan and the copy (GM-26). Both are
//! one folder walk that signs in on its own and visits every distinct message
//! once, in folder order, read-only: EXAMINE, and fetches with PEEK.

use std::collections::{BTreeMap, BTreeSet};

use dealphabet_plugin_api::{PluginContext, PluginError};
use futures::StreamExt;
use tokio::runtime::Runtime;

use super::{account, key_of, label_of, SourceMessage};
use crate::imap::{self, Account, Folder, Imap, ImapError};
use crate::mail::mbox;

/// Messages fetched per round trip.
const BATCH: u32 = 200;

/// The labels the read saved for each message.
fn load_labels(ctx: &PluginContext) -> Result<BTreeMap<String, String>, PluginError> {
    ctx.with_db(|conn| {
        let mut stmt = conn.prepare("SELECT id, labels FROM gmail_imap_message")?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        Ok(rows)
    })
}

/// The session and the folder a pass is on, for its fetch and visit steps.
struct Place<'a> {
    rt: &'a Runtime,
    session: &'a mut Imap,
    folder: &'a Folder,
}

/// One folder walk: sign in on its own, then visit every distinct message
/// once, in folder order, skipping the first `skip`. `fetch` reads one batch
/// as each message's key and what `visit` needs, and `visit` gets the running
/// count and returns false to stop. The steps run one `block_on` at a time, so
/// `visit` can write to another server between messages. Returns how many
/// were visited in all and whether `pause` stopped the pass.
fn walk<T>(
    account: &Account,
    skip: u64,
    pause: &mut dyn FnMut() -> bool,
    mut fetch: impl FnMut(&mut Place<'_>, u32, u32) -> Result<Vec<(String, T)>, ImapError>,
    mut visit: impl FnMut(&mut Place<'_>, u64, &str, T) -> Result<bool, PluginError>,
) -> Result<(u64, bool), PluginError> {
    let wrap = |err: ImapError| PluginError::Other(err.to_string());
    let rt = imap::runtime().map_err(wrap)?;
    let mut session = rt.block_on(imap::sign_in(account)).map_err(wrap)?;
    let (listed, _) = rt.block_on(imap::folders(&mut session)).map_err(wrap)?;
    let mut keys = BTreeSet::new();
    let mut n = 0u64;
    let mut paused = false;
    'folders: for folder in &listed {
        let exists = rt
            .block_on(session.examine(&folder.name))
            .map_err(|e| wrap(e.into()))?
            .exists;
        let mut place = Place {
            rt: &rt,
            session: &mut session,
            folder,
        };
        let mut start = 1u32;
        while start <= exists {
            if pause() {
                paused = true;
                break 'folders;
            }
            let end = (start + BATCH - 1).min(exists);
            let batch = fetch(&mut place, start, end).map_err(wrap)?;
            start = end + 1;
            for (key, item) in batch {
                if !keys.insert(key.clone()) {
                    continue;
                }
                n += 1;
                if n <= skip {
                    continue;
                }
                if !visit(&mut place, n, &key, item)? {
                    break 'folders;
                }
            }
        }
    }
    rt.block_on(imap::sign_out(session));
    Ok((n, paused))
}

/// Visit every distinct message with its body, for the copy. `visit` returns
/// false to stop.
pub(crate) fn each_message(
    ctx: &PluginContext,
    skip: u64,
    pause: &mut dyn FnMut() -> bool,
    visit: &mut dyn FnMut(&SourceMessage) -> Result<bool, PluginError>,
) -> Result<(u64, bool), PluginError> {
    let account = account(ctx)?;
    let labels = load_labels(ctx)?;
    walk(
        &account,
        skip,
        pause,
        |place, start, end| {
            let heads = place.rt.block_on(fetch_heads(place.session, start, end))?;
            Ok(heads
                .into_iter()
                .map(|head| (key_of(&head.header, &place.folder.name, head.uid), head))
                .collect())
        },
        |place, _, key, head| {
            let too_big = head.size > crate::mail::limits::MAX_MESSAGE as u64;
            let bytes = if too_big {
                Vec::new()
            } else {
                place
                    .rt
                    .block_on(fetch_body(place.session, head.uid.unwrap_or(0)))
                    .map_err(|err| PluginError::Other(err.to_string()))?
            };
            visit(&SourceMessage {
                bytes,
                labels: labels
                    .get(key)
                    .cloned()
                    .unwrap_or_else(|| label_of(place.folder).unwrap_or_default()),
                flags: head.flags,
                date: head.date,
                too_big,
            })
        },
    )
}

/// Visit every distinct message's header block, for the scan.
pub(crate) fn each_header(
    ctx: &PluginContext,
    skip: u64,
    pause: &mut dyn FnMut() -> bool,
    progress: &mut dyn FnMut(u64),
    visit: &mut dyn FnMut(&crate::mail::mbox::MessageHeaders),
) -> Result<(u64, bool), PluginError> {
    let account = account(ctx)?;
    let labels = load_labels(ctx)?;
    walk(
        &account,
        skip,
        pause,
        |place, start, end| {
            let folder = &place.folder.name;
            place
                .rt
                .block_on(fetch_blocks(place.session, folder, start, end))
        },
        |_, n, key, header: Vec<u8>| {
            let text = String::from_utf8_lossy(&header);
            let lines: Vec<String> = text.lines().map(str::to_owned).collect();
            let mut headers = mbox::unfold(&lines);
            if let Some(list) = labels.get(key) {
                headers.push(("X-Gmail-Labels".into(), list.clone()));
            }
            visit(&headers);
            progress(n);
            Ok(true)
        },
    )
}

/// What the copy needs to know before it fetches a message's body.
struct Head {
    uid: Option<u32>,
    header: Vec<u8>,
    size: u64,
    flags: String,
    date: Option<String>,
}

async fn fetch_heads(session: &mut Imap, start: u32, end: u32) -> Result<Vec<Head>, ImapError> {
    let mut fetch = session
        .fetch(
            format!("{start}:{end}"),
            "(UID FLAGS INTERNALDATE RFC822.SIZE BODY.PEEK[HEADER.FIELDS (MESSAGE-ID)])",
        )
        .await?;
    let mut out = Vec::new();
    while let Some(item) = fetch.next().await {
        let item = item?;
        let mut flags = Vec::new();
        for flag in item.flags() {
            match flag {
                async_imap::types::Flag::Seen => flags.push("\\Seen"),
                async_imap::types::Flag::Flagged => flags.push("\\Flagged"),
                _ => {}
            }
        }
        out.push(Head {
            uid: item.uid,
            header: item.header().unwrap_or_default().to_vec(),
            size: u64::from(item.size.unwrap_or(0)),
            flags: format!("({})", flags.join(" ")),
            date: item
                .internal_date()
                .map(|d| d.format("%d-%b-%Y %H:%M:%S %z").to_string()),
        });
    }
    Ok(out)
}

/// One batch of header blocks with their keys. A block over the limit is left out.
async fn fetch_blocks(
    session: &mut Imap,
    folder: &str,
    start: u32,
    end: u32,
) -> Result<Vec<(String, Vec<u8>)>, ImapError> {
    let mut fetch = session
        .fetch(format!("{start}:{end}"), "(UID BODY.PEEK[HEADER])")
        .await?;
    let mut blocks = Vec::new();
    while let Some(item) = fetch.next().await {
        let item = item?;
        let Some(header) = item.header() else {
            continue;
        };
        if header.len() > crate::mail::limits::MAX_HEADER_BLOCK {
            continue;
        }
        blocks.push((key_of(header, folder, item.uid), header.to_vec()));
    }
    Ok(blocks)
}

async fn fetch_body(session: &mut Imap, uid: u32) -> Result<Vec<u8>, ImapError> {
    let mut fetch = session.uid_fetch(uid.to_string(), "BODY.PEEK[]").await?;
    let mut body = Vec::new();
    while let Some(item) = fetch.next().await {
        if let Some(bytes) = item?.body() {
            body = bytes.to_vec();
        }
    }
    Ok(body)
}
