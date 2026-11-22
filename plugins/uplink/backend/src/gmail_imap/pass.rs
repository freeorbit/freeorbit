//! The passes over Gmail's mail for the scan and the copy (GM-26). Both are
//! one folder walk that signs in on its own and visits every distinct message
//! once, in folder order, read-only: EXAMINE, and fetches with PEEK.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use freeorbit_plugin_api::{PluginContext, PluginError};
use futures::StreamExt;
use tokio::runtime::Runtime;

use super::{account, key_of, label_of, GmailMessage};
use crate::imap::{self, Account, Folder, Imap, ImapError};
use crate::mail::limits::{MAX_HEADER_BLOCK, MAX_MESSAGE};
use crate::mail::mbox;

/// Messages fetched per round trip.
const BATCH: u32 = 200;
/// Messages whose key alone is fetched per round trip while a resumed pass
/// skips what it has done. Each is a UID and a Message-ID, under 1 KB.
const SKIM_BATCH: u32 = 2_000;
/// Bodies fetched in one round trip for the copy, at most, and the sizes the
/// server states for them may add up to this many bytes (PERF-039).
const BODY_GROUP: usize = 50;
const BODY_GROUP_BYTES: u64 = 8 * 1024 * 1024;

/// The labels the read saved for each message.
fn load_labels(ctx: &PluginContext) -> Result<BTreeMap<String, String>, PluginError> {
    ctx.with_db(|conn| Ok(super::store::labels(conn, super::label_list)?))
}

/// The session and the folder a pass is on, for its fetch and visit steps.
struct OnFolder<'a> {
    rt: &'a Runtime,
    session: &'a mut Imap,
    folder: &'a Folder,
}

/// One folder walk: sign in on its own, then visit every distinct message
/// once, in folder order, skipping the first `skip`. The skipped messages are
/// counted from their keys alone, so a resumed pass does not fetch again what
/// it has done (PERF-038). `fetch` reads one batch as each message's key and
/// what `visit` needs, and `visit` gets the running count, the message, and
/// the rest of its batch still to visit, and returns false to stop. The steps
/// run one `block_on` at a time, so `visit` can write to another server
/// between messages. Returns how many were visited in all and whether `pause`
/// stopped the pass.
fn walk<T>(
    account: &Account,
    skip: u64,
    pause: &mut dyn FnMut() -> bool,
    mut fetch: impl FnMut(&mut OnFolder<'_>, u32, u32) -> Result<Vec<(String, T)>, ImapError>,
    mut visit: impl FnMut(&mut OnFolder<'_>, u64, &str, T, &[(String, T)]) -> Result<bool, PluginError>,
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
            .block_on(imap::examine(&mut session, &folder.name))
            .map_err(wrap)?
            .exists;
        let mut on_folder = OnFolder {
            rt: &rt,
            session: &mut session,
            folder,
        };
        let mut start = 1u32;
        // Skipping: each message's key only, counted and kept for the
        // dedup as the full fetch would, up to the first message to visit.
        while n < skip && start <= exists {
            if pause() {
                paused = true;
                break 'folders;
            }
            let end = start.saturating_add(SKIM_BATCH - 1).min(exists);
            let skimmed = rt
                .block_on(fetch_keys(on_folder.session, &folder.name, start, end))
                .map_err(wrap)?;
            start = end.saturating_add(1);
            for (at, key) in skimmed {
                if n == skip {
                    start = at;
                    break;
                }
                if keys.insert(key) {
                    n += 1;
                }
            }
        }
        while start <= exists {
            if pause() {
                paused = true;
                break 'folders;
            }
            let end = start.saturating_add(BATCH - 1).min(exists);
            let batch = fetch(&mut on_folder, start, end).map_err(wrap)?;
            start = end.saturating_add(1);
            let mut fresh: VecDeque<(String, T)> = batch
                .into_iter()
                .filter(|(key, _)| keys.insert(key.clone()))
                .collect();
            while let Some((key, item)) = fresh.pop_front() {
                // A pause between messages, not only between batches: one
                // message is fetched and copied at a time (PERF-004).
                if pause() {
                    paused = true;
                    break 'folders;
                }
                n += 1;
                if !visit(&mut on_folder, n, &key, item, fresh.make_contiguous())? {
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
    visit: &mut dyn FnMut(&GmailMessage) -> Result<bool, PluginError>,
) -> Result<(u64, bool), PluginError> {
    let account = account(ctx)?;
    let labels = load_labels(ctx)?;
    // Bodies fetched ahead with the one asked for, by UID, used up within
    // their batch (PERF-039).
    let mut bodies: BTreeMap<u32, Option<Vec<u8>>> = BTreeMap::new();
    walk(
        &account,
        skip,
        pause,
        |on_folder, start, end| {
            let folder = &on_folder.folder.name;
            on_folder
                .rt
                .block_on(fetch_heads(on_folder.session, folder, start, end))
        },
        |on_folder, _, key, head, ahead| {
            let body = if stated_too_big(head.size) {
                None
            } else {
                let uid = head.uid.unwrap_or(0);
                if !bodies.contains_key(&uid) {
                    let group = body_group(uid, head.size, ahead);
                    bodies = on_folder
                        .rt
                        .block_on(fetch_bodies(on_folder.session, &group))
                        .map_err(|err| PluginError::Other(err.to_string()))?;
                }
                match bodies.remove(&uid) {
                    // Kept only when within the limit; None is a body past it.
                    Some(kept) => kept,
                    // The server returned no body for it, as when it was
                    // deleted mid-copy, or the group's bytes ran out: asked
                    // alone once more, else turned away, never appended
                    // empty (SEC-108).
                    None => on_folder
                        .rt
                        .block_on(fetch_bodies(on_folder.session, &[uid]))
                        .map_err(|err| PluginError::Other(err.to_string()))?
                        .remove(&uid)
                        .flatten(),
                }
            };
            if ahead.is_empty() {
                bodies.clear();
            }
            let no_body = body.is_none();
            visit(&GmailMessage {
                bytes: body.unwrap_or_default(),
                labels: labels
                    .get(key)
                    .cloned()
                    .unwrap_or_else(|| label_of(on_folder.folder).unwrap_or_default()),
                flags: head.flags,
                date: head.date,
                no_body,
            })
        },
    )
}

/// The UIDs whose bodies one round trip fetches: `uid`, then the next ones
/// still to visit in its batch, while the server's stated sizes stay within
/// `BODY_GROUP_BYTES` and the count within `BODY_GROUP`. A body ruled out by
/// its stated size, or with no UID, is left out.
fn body_group(uid: u32, size: Option<u32>, ahead: &[(String, Head)]) -> Vec<u32> {
    let mut group = vec![uid];
    let mut bytes = u64::from(size.unwrap_or(0));
    for (_, head) in ahead {
        if group.len() >= BODY_GROUP {
            break;
        }
        let (Some(next), false) = (head.uid, stated_too_big(head.size)) else {
            continue;
        };
        let size = u64::from(head.size.unwrap_or(0));
        if bytes + size > BODY_GROUP_BYTES {
            break;
        }
        bytes += size;
        group.push(next);
    }
    group
}

/// True when the server's stated size rules a body out before the fetch. A
/// server that states none is not trusted to send a small one.
fn stated_too_big(size: Option<u32>) -> bool {
    size.is_none_or(|size| size as usize > MAX_MESSAGE)
}

/// The body when it really is inside the limit, whatever the server stated.
fn within_limit(body: Vec<u8>) -> Option<Vec<u8>> {
    (body.len() <= MAX_MESSAGE).then_some(body)
}

/// Visit every distinct message's header block, for the scan. A block over
/// the limit is counted but not read.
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
        |on_folder, start, end| {
            let folder = &on_folder.folder.name;
            on_folder
                .rt
                .block_on(fetch_blocks(on_folder.session, folder, start, end))
        },
        |_, n, key, header: Option<Vec<u8>>, _| {
            if let Some(header) = header {
                let text = String::from_utf8_lossy(&header);
                // Borrowed lines: no copy per header line (PERF-007).
                let lines: Vec<&str> = text.lines().collect();
                let mut headers = mbox::unfold(&lines);
                if let Some(list) = labels.get(key) {
                    headers.push(("X-Gmail-Labels".into(), list.clone()));
                }
                visit(&headers);
            }
            progress(n);
            Ok(true)
        },
    )
}

/// What the copy needs to know before it fetches a message's body.
struct Head {
    uid: Option<u32>,
    size: Option<u32>,
    flags: String,
    date: Option<String>,
}

/// The fetch items that give a message's key: its UID and Message-ID.
const KEY_ITEMS: &str = "BODY.PEEK[HEADER.FIELDS (MESSAGE-ID)]";

/// A message's key from its fetched Message-ID field, the same whichever
/// fetch read it. A field over the header limit counts as none.
fn key_from_field(field: Option<&[u8]>, folder: &str, uid: Option<u32>) -> String {
    let field = field.filter(|field| field.len() <= MAX_HEADER_BLOCK);
    key_of(field.unwrap_or_default(), folder, uid)
}

/// One batch of message numbers with their keys, for a resumed pass to skip.
async fn fetch_keys(
    session: &mut Imap,
    folder: &str,
    start: u32,
    end: u32,
) -> Result<Vec<(u32, String)>, ImapError> {
    let mut fetch = session
        .fetch(format!("{start}:{end}"), format!("(UID {KEY_ITEMS})"))
        .await?;
    let mut out = Vec::new();
    while let Some(item) = fetch.next().await {
        let item = item?;
        out.push((
            item.message,
            key_from_field(item.header(), folder, item.uid),
        ));
    }
    Ok(out)
}

async fn fetch_heads(
    session: &mut Imap,
    folder: &str,
    start: u32,
    end: u32,
) -> Result<Vec<(String, Head)>, ImapError> {
    let mut fetch = session
        .fetch(
            format!("{start}:{end}"),
            format!("(UID FLAGS INTERNALDATE RFC822.SIZE {KEY_ITEMS})"),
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
        let key = key_from_field(item.header(), folder, item.uid);
        out.push((
            key,
            Head {
                uid: item.uid,
                size: item.size,
                flags: format!("({})", flags.join(" ")),
                date: item
                    .internal_date()
                    .map(|d| d.format("%d-%b-%Y %H:%M:%S %z").to_string()),
            },
        ));
    }
    Ok(out)
}

/// One batch of header blocks with their keys. A block over the limit comes
/// back as `None`, keyed by its Message-ID still, so the count and the dedup
/// match a resumed pass's skim.
async fn fetch_blocks(
    session: &mut Imap,
    folder: &str,
    start: u32,
    end: u32,
) -> Result<Vec<(String, Option<Vec<u8>>)>, ImapError> {
    let mut fetch = session
        .fetch(format!("{start}:{end}"), "(UID BODY.PEEK[HEADER])")
        .await?;
    let mut blocks = Vec::new();
    while let Some(item) = fetch.next().await {
        let item = item?;
        let header = item.header().unwrap_or_default();
        let key = key_of(header, folder, item.uid);
        let block =
            (!header.is_empty() && header.len() <= MAX_HEADER_BLOCK).then(|| header.to_vec());
        blocks.push((key, block));
    }
    Ok(blocks)
}

/// Whether a returned body is kept: one asked for, while the bytes already
/// kept are within the group's budget (SEC-106).
fn keeps(asked: &[u32], uid: u32, held: u64) -> bool {
    asked.contains(&uid) && held < BODY_GROUP_BYTES
}

/// The bodies of the messages with these UIDs, in one round trip.
async fn fetch_bodies(
    session: &mut Imap,
    uids: &[u32],
) -> Result<BTreeMap<u32, Option<Vec<u8>>>, ImapError> {
    let set = uids
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let mut fetch = session.uid_fetch(set, "(UID BODY.PEEK[])").await?;
    let mut bodies = BTreeMap::new();
    let mut held = 0u64;
    while let Some(item) = fetch.next().await {
        let item = item?;
        let (Some(uid), Some(bytes)) = (item.uid, item.body()) else {
            continue;
        };
        // Only the UIDs asked for are kept, and the bytes kept stop at the
        // group's budget, whatever sizes the server stated; a body left out
        // is asked for alone when its turn comes (SEC-106). A body past the
        // limit is noted as None, so it is not fetched again.
        if !keeps(uids, uid, held) {
            continue;
        }
        let kept = within_limit(bytes.to_vec());
        held += kept.as_ref().map_or(0, |body| body.len() as u64);
        bodies.insert(uid, kept);
    }
    Ok(bodies)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_or_large_stated_size_is_not_fetched() {
        assert!(stated_too_big(None));
        assert!(stated_too_big(Some(MAX_MESSAGE as u32 + 1)));
        assert!(!stated_too_big(Some(MAX_MESSAGE as u32)));
        assert!(!stated_too_big(Some(0)));
    }

    // SEC-106: a body not asked for, or past the group's bytes, is not kept;
    // the one left out is asked for alone when its turn comes (SEC-108).
    #[test]
    fn a_group_keeps_only_asked_bodies_within_its_bytes() {
        assert!(keeps(&[7, 8], 8, 0));
        assert!(!keeps(&[7, 8], 9, 0));
        assert!(keeps(&[7, 8], 8, BODY_GROUP_BYTES - 1));
        assert!(!keeps(&[7, 8], 8, BODY_GROUP_BYTES));
    }

    #[test]
    fn a_body_past_the_limit_is_dropped_whatever_was_stated() {
        let body = vec![0u8; MAX_MESSAGE + 1];
        assert_eq!(within_limit(body), None);
        assert_eq!(within_limit(vec![1, 2]), Some(vec![1, 2]));
    }

    fn head(uid: Option<u32>, size: Option<u32>) -> (String, Head) {
        let head = Head {
            uid,
            size,
            flags: "()".into(),
            date: None,
        };
        (String::new(), head)
    }

    /// PERF-039: one round trip carries the next bodies of the batch, up to
    /// a count and a sum of stated sizes, and never one ruled out by its size.
    #[test]
    fn bodies_are_fetched_in_groups_capped_by_count_and_stated_size() {
        let small: Vec<_> = (2..200).map(|uid| head(Some(uid), Some(1_000))).collect();
        let group = body_group(1, Some(1_000), &small);
        assert_eq!(group, (1..=BODY_GROUP as u32).collect::<Vec<_>>());

        let big = (BODY_GROUP_BYTES / 3) as u32;
        let ahead = vec![
            head(Some(2), Some(big)),
            head(Some(3), None),
            head(None, Some(10)),
            head(Some(4), Some(MAX_MESSAGE as u32 + 1)),
            head(Some(5), Some(big)),
            head(Some(6), Some(big)),
        ];
        assert_eq!(body_group(1, Some(big), &ahead), vec![1, 2, 5]);

        // One body over the cap still goes, alone.
        let huge = Some(BODY_GROUP_BYTES as u32 + 1);
        assert_eq!(body_group(1, huge, &small), vec![1]);
    }

    #[test]
    fn a_key_is_the_same_from_the_skim_and_the_full_fetch() {
        let field = b"Message-ID: <A@b>\r\n\r\n";
        assert_eq!(key_from_field(Some(field), "INBOX", Some(3)), "a@b");
        assert_eq!(key_from_field(None, "INBOX", Some(3)), "<no-id:INBOX:3>");
        let block = b"From: x@y\r\nMessage-ID: <A@b>\r\nSubject: s\r\n\r\n";
        assert_eq!(key_of(block, "INBOX", Some(3)), "a@b");
    }
}
