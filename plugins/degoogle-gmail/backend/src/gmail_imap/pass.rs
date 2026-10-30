//! The passes over Gmail's mail for the scan and the copy (GM-26). Each
//! signs in on its own and visits every distinct message once, in folder
//! order, read-only: EXAMINE, and fetches with PEEK.

use std::collections::{BTreeMap, BTreeSet};

use dealphabet_plugin_api::{PluginContext, PluginError};
use futures::StreamExt;

use super::{account, key_of, label_of, SourceMessage};
use crate::imap::{self, Imap, ImapError};
use crate::mbox;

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

/// Visit every distinct message once, in folder order, skipping the first
/// `skip`. It signs in to Gmail on its own, so `visit` can write to another
/// server between messages. `visit` returns false to stop. Returns how many
/// were visited in all and whether `pause` stopped the pass.
pub(crate) fn each_message(
    ctx: &PluginContext,
    skip: u64,
    pause: &mut dyn FnMut() -> bool,
    visit: &mut dyn FnMut(&SourceMessage) -> Result<bool, PluginError>,
) -> Result<(u64, bool), PluginError> {
    let account = account(ctx)?;
    let labels = load_labels(ctx)?;
    let wrap = |err: ImapError| PluginError::Other(err.to_string());
    let rt = imap::runtime().map_err(wrap)?;
    let mut session = rt.block_on(imap::sign_in(&account)).map_err(wrap)?;
    let (listed, _) = rt.block_on(imap::folders(&mut session)).map_err(wrap)?;
    let mut keys = BTreeSet::new();
    let mut n = 0u64;
    let mut stopped = None;
    'folders: for folder in &listed {
        let exists = rt
            .block_on(session.examine(&folder.name))
            .map_err(|e| wrap(e.into()))?
            .exists;
        let mut start = 1u32;
        while start <= exists {
            if pause() {
                stopped = Some(true);
                break 'folders;
            }
            let end = (start + BATCH - 1).min(exists);
            let heads = rt
                .block_on(fetch_heads(&mut session, start, end))
                .map_err(wrap)?;
            start = end + 1;
            for head in heads {
                let key = key_of(&head.header, &folder.name, head.uid);
                if !keys.insert(key.clone()) {
                    continue;
                }
                n += 1;
                if n <= skip {
                    continue;
                }
                let too_big = head.size > crate::limits::MAX_MESSAGE as u64;
                let bytes = if too_big {
                    Vec::new()
                } else {
                    rt.block_on(fetch_body(&mut session, head.uid.unwrap_or(0)))
                        .map_err(wrap)?
                };
                let message = SourceMessage {
                    bytes,
                    labels: labels
                        .get(&key)
                        .cloned()
                        .unwrap_or_else(|| label_of(folder).unwrap_or_default()),
                    flags: head.flags,
                    date: head.date,
                    too_big,
                };
                if !visit(&message)? {
                    stopped = Some(false);
                    break 'folders;
                }
            }
        }
    }
    rt.block_on(imap::sign_out(session));
    Ok((n, stopped.unwrap_or(false)))
}

/// Visit every distinct message's header block once, skipping the first
/// `skip`, for the scan. Returns how many were visited and whether `pause`
/// stopped the pass.
pub(crate) fn each_header(
    ctx: &PluginContext,
    skip: u64,
    pause: &mut dyn FnMut() -> bool,
    progress: &mut dyn FnMut(u64),
    visit: &mut dyn FnMut(&crate::mbox::MessageHeaders),
) -> Result<(u64, bool), PluginError> {
    let account = account(ctx)?;
    let labels = load_labels(ctx)?;
    let wrap = |err: ImapError| PluginError::Other(err.to_string());
    let rt = imap::runtime().map_err(wrap)?;
    rt.block_on(async {
        let mut session = imap::sign_in(&account).await?;
        let (listed, _) = imap::folders(&mut session).await?;
        let mut keys = BTreeSet::new();
        let mut n = 0u64;
        for folder in &listed {
            let mailbox = session.examine(&folder.name).await?;
            let mut start = 1u32;
            while start <= mailbox.exists {
                if pause() {
                    imap::sign_out(session).await;
                    return Ok((n, true));
                }
                let end = (start + BATCH - 1).min(mailbox.exists);
                let mut fetch = session
                    .fetch(format!("{start}:{end}"), "(UID BODY.PEEK[HEADER])")
                    .await?;
                let mut blocks = Vec::new();
                while let Some(item) = fetch.next().await {
                    let item = item?;
                    let Some(header) = item.header() else {
                        continue;
                    };
                    if header.len() > crate::limits::MAX_HEADER_BLOCK {
                        continue;
                    }
                    blocks.push((key_of(header, &folder.name, item.uid), header.to_vec()));
                }
                drop(fetch);
                start = end + 1;
                for (key, header) in blocks {
                    if !keys.insert(key.clone()) {
                        continue;
                    }
                    n += 1;
                    if n <= skip {
                        continue;
                    }
                    let text = String::from_utf8_lossy(&header);
                    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
                    let mut headers = mbox::unfold(&lines);
                    if let Some(list) = labels.get(&key) {
                        headers.push(("X-Gmail-Labels".into(), list.clone()));
                    }
                    visit(&headers);
                    progress(n);
                }
            }
        }
        imap::sign_out(session).await;
        Ok::<_, ImapError>((n, false))
    })
    .map_err(wrap)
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
