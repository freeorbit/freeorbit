//! Gmail over IMAP with an app password (GM-26), the Advanced way in. While it
//! is connected it is the mail source: the read builds the same summary and
//! folder sets a Takeout archive does, and the scan and the copy read mail
//! from it. Every folder is opened with EXAMINE and fetched with PEEK, so
//! nothing in Gmail changes. A Takeout brought in while it is connected adds
//! only contacts, calendars, and filters (see `takeout::read`).
//!
//! The server is the one the user approved for the manifest's `gmail-imap`
//! line. The app password is in the keychain and is never shown again.

use std::collections::{BTreeMap, BTreeSet};

use dealphabet_plugin_api::rusqlite::{params, Connection, OptionalExtension};
use dealphabet_plugin_api::{JobRun, PluginContext, PluginError};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::imap::{self, Account, Folder, ImapError};

mod pass;
use crate::mbox;
pub(crate) use pass::{each_header, each_message};

pub const HOST_ID: &str = "gmail-imap";
pub const JOB_KIND: &str = "gmail-imap-read";
pub const JOB_TITLE: &str = "Reading Gmail";
const PASSWORD_KEY: &str = "gmail-imap-password";

pub const REFUSED: &str = "Gmail did not accept that password. Use an app password made for this app, 16 letters such as abcd efgh ijkl mnop, not your Google password.";

/// One Gmail folder and its message count, read live.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GmailFolder {
    pub name: String,
    #[specta(type = specta_typescript::Number)]
    pub count: u64,
}

/// The Gmail connection as Prepare shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GmailImap {
    /// The approved server, filled in with imap.gmail.com until one is.
    pub server: Option<String>,
    pub user: Option<String>,
    pub connected: bool,
    pub folders: Vec<GmailFolder>,
}

/// One message as the copy needs it: the bytes, the Gmail labels in
/// Takeout's form, the IMAP flags, and the date the server kept.
pub(crate) struct SourceMessage {
    pub(crate) bytes: Vec<u8>,
    pub(crate) labels: String,
    pub(crate) flags: String,
    pub(crate) date: Option<String>,
    pub(crate) too_big: bool,
}

/// Gmail over IMAP is the mail source while an account is kept.
pub fn is_source(conn: &Connection) -> Result<bool, PluginError> {
    Ok(conn
        .query_row("SELECT 1 FROM gmail_imap_account WHERE id = 1", [], |_| {
            Ok(())
        })
        .optional()?
        .is_some())
}

pub fn view(ctx: &PluginContext) -> Result<GmailImap, PluginError> {
    let server = ctx.host(HOST_ID)?.map(|s| s.host);
    let (user, folders) = ctx.with_db(|conn| {
        let user: Option<String> = conn
            .query_row(
                "SELECT user FROM gmail_imap_account WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let mut stmt = conn.prepare("SELECT name, count FROM gmail_imap_folder ORDER BY n")?;
        let folders = stmt
            .query_map([], |row| {
                Ok(GmailFolder {
                    name: row.get(0)?,
                    count: row.get::<_, i64>(1)? as u64,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok((user, folders))
    })?;
    let connected = user.is_some() && ctx.secret(PASSWORD_KEY)?.is_some();
    Ok(GmailImap {
        server,
        user,
        connected,
        folders,
    })
}

/// Sign in with the app password the user typed and count the folders. On
/// success the password is kept in the keychain, an earlier archive's mail
/// is forgotten, and Gmail becomes the mail source. A refusal is returned as
/// the line to show, and the password is not kept.
pub fn connect(
    ctx: &PluginContext,
    user: &str,
    password: &str,
) -> Result<Option<String>, PluginError> {
    let server = ctx
        .host(HOST_ID)?
        .ok_or_else(|| PluginError::Other("Approve the server first.".into()))?;
    let account = Account {
        host: server.host,
        port: server.port,
        user: user.trim().to_owned(),
        password: password.to_owned(),
    };
    let counted = count_folders(&account);
    let folders = match counted {
        Ok(folders) => folders,
        Err(ImapError::Refused) => return Ok(Some(REFUSED.into())),
        Err(err) => return Ok(Some(err.to_string())),
    };
    let was_source = ctx.with_db(is_source)?;
    if !was_source {
        crate::takeout::clear_all(ctx)?;
    }
    ctx.set_secret(PASSWORD_KEY, password)?;
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO gmail_imap_account (id, user) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET user = ?1",
            params![account.user],
        )?;
        save_folders(conn, &folders)
    })?;
    Ok(None)
}

/// Count each folder again, live.
pub fn recount(ctx: &PluginContext) -> Result<Option<String>, PluginError> {
    let account = account(ctx)?;
    match count_folders(&account) {
        Ok(folders) => {
            ctx.with_db(|conn| save_folders(conn, &folders))?;
            Ok(None)
        }
        Err(err) => Ok(Some(err.to_string())),
    }
}

/// Forget the app password. Gmail stays the mail source, and what was read,
/// scanned, or copied from it stays, until an archive is brought in instead.
pub fn disconnect(ctx: &PluginContext) -> Result<(), PluginError> {
    ctx.delete_secret(PASSWORD_KEY)
}

/// The app password is kept, so the account can be read.
pub(crate) fn connected(ctx: &PluginContext) -> Result<bool, PluginError> {
    Ok(ctx.secret(PASSWORD_KEY)?.is_some())
}

/// Stop using Gmail as the mail source, for an archive brought in after a
/// disconnect. The caller forgets the mail read from Gmail.
pub(crate) fn forget_source(conn: &Connection) -> Result<(), PluginError> {
    conn.execute_batch("DELETE FROM gmail_imap_account; DELETE FROM gmail_imap_folder;")?;
    Ok(())
}

pub(crate) fn account(ctx: &PluginContext) -> Result<Account, PluginError> {
    let not_connected = || PluginError::Other("Connect to Gmail again on Prepare.".into());
    let server = ctx.host(HOST_ID)?.ok_or_else(not_connected)?;
    let user: String = ctx
        .with_db(|conn| {
            Ok(conn
                .query_row(
                    "SELECT user FROM gmail_imap_account WHERE id = 1",
                    [],
                    |row| row.get(0),
                )
                .optional()?)
        })?
        .ok_or_else(not_connected)?;
    let password = ctx.secret(PASSWORD_KEY)?.ok_or_else(not_connected)?;
    Ok(Account {
        host: server.host,
        port: server.port,
        user,
        password,
    })
}

/// What a Gmail folder stands for, as a Takeout label. `None` is All Mail,
/// which holds every message and is no label of its own.
fn label_of(folder: &Folder) -> Option<String> {
    if folder.name.eq_ignore_ascii_case("INBOX") {
        return Some("Inbox".into());
    }
    let system = folder
        .name
        .strip_prefix("[Gmail]/")
        .or_else(|| folder.name.strip_prefix("[Google Mail]/"));
    let special = folder.special.or(match system {
        Some("All Mail") => Some("all"),
        Some("Sent Mail") => Some("sent"),
        Some("Spam") => Some("junk"),
        Some("Trash") | Some("Bin") => Some("trash"),
        Some("Drafts") => Some("drafts"),
        Some("Starred") => Some("flagged"),
        Some("Important") => Some("important"),
        _ => None,
    });
    match special {
        Some("all") => None,
        Some("sent") => Some("Sent".into()),
        Some("junk") => Some("Spam".into()),
        Some("trash") => Some("Trash".into()),
        Some("drafts") => Some("Drafts".into()),
        Some("flagged") => Some("Starred".into()),
        Some("important") => Some("Important".into()),
        _ => Some(folder.name.clone()),
    }
}

fn count_folders(account: &Account) -> Result<Vec<GmailFolder>, ImapError> {
    let rt = imap::runtime()?;
    rt.block_on(async {
        let mut session = imap::sign_in(account).await?;
        let (listed, _) = imap::folders(&mut session).await?;
        let mut out = Vec::new();
        for folder in &listed {
            let count = imap::count(&mut session, &folder.name).await?;
            out.push(GmailFolder {
                name: shown_name(folder),
                count,
            });
        }
        imap::sign_out(session).await;
        Ok(out)
    })
}

/// A folder's name as the user knows it in Gmail.
fn shown_name(folder: &Folder) -> String {
    match label_of(folder) {
        None => "All Mail".into(),
        Some(label) if label == "Sent" => "Sent Mail".into(),
        Some(label) => label,
    }
}

fn save_folders(conn: &Connection, folders: &[GmailFolder]) -> Result<(), PluginError> {
    conn.execute("DELETE FROM gmail_imap_folder", [])?;
    for (n, folder) in folders.iter().enumerate() {
        conn.execute(
            "INSERT INTO gmail_imap_folder (n, name, count) VALUES (?1, ?2, ?3)",
            params![n as i64, folder.name, folder.count as i64],
        )?;
    }
    Ok(())
}

/// The key a message is known by across folders: its Message-ID, or the
/// folder and UID when it has none.
fn key_of(header: &[u8], folder: &str, uid: Option<u32>) -> String {
    imap::message_id(header).unwrap_or_else(|| format!("<no-id:{folder}:{}>", uid.unwrap_or(0)))
}

/// One label list in the form `X-Gmail-Labels` uses, quoting a label with a comma.
fn label_list(labels: &BTreeSet<String>) -> String {
    labels
        .iter()
        .map(|l| {
            if l.contains(',') {
                format!("\"{l}\"")
            } else {
                l.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// What the read learns about one message.
#[derive(Default)]
struct Seen {
    labels: BTreeSet<String>,
    read: bool,
    bytes: u64,
    domain: Option<String>,
}

/// The read job: every folder's Message-IDs, flags, sizes, and senders,
/// merged into one entry per message. It saves the summary and the folder
/// sets the move and the scan use, and each message's labels for the copy.
/// A pause starts the read over next time.
pub fn read(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let account = account(ctx)?;
    let rt = imap::runtime().map_err(|err| PluginError::Other(err.to_string()))?;
    let mut paused = false;
    let messages = rt
        .block_on(async {
            let mut session = imap::sign_in(&account).await?;
            let (listed, _) = imap::folders(&mut session).await?;
            let total: u64 = {
                let mut sum = 0;
                for folder in &listed {
                    sum += imap::count(&mut session, &folder.name).await?;
                }
                sum
            };
            let mut seen: BTreeMap<String, Seen> = BTreeMap::new();
            let mut done = 0u64;
            for folder in &listed {
                if pause() {
                    paused = true;
                    break;
                }
                let label = label_of(folder);
                let mailbox = session.examine(&folder.name).await?;
                if mailbox.exists == 0 {
                    continue;
                }
                let mut fetch = session
                    .fetch(
                        "1:*",
                        "(UID FLAGS RFC822.SIZE BODY.PEEK[HEADER.FIELDS (MESSAGE-ID FROM)])",
                    )
                    .await?;
                while let Some(item) = fetch.next().await {
                    let item = item?;
                    let header = item.header().unwrap_or_default();
                    let entry = seen
                        .entry(key_of(header, &folder.name, item.uid))
                        .or_default();
                    if let Some(label) = &label {
                        entry.labels.insert(label.clone());
                    }
                    if item.flags().any(|f| f == async_imap::types::Flag::Seen) {
                        entry.read = true;
                    }
                    entry.bytes = entry.bytes.max(u64::from(item.size.unwrap_or(0)));
                    if entry.domain.is_none() {
                        entry.domain = from_domain(header);
                    }
                    done += 1;
                    if done.is_multiple_of(256) {
                        ctx.report(done, total, "Reading Gmail");
                    }
                }
            }
            imap::sign_out(session).await;
            Ok::<_, ImapError>(seen)
        })
        .map_err(|err| PluginError::Other(err.to_string()))?;
    if paused {
        return Ok(JobRun::Paused);
    }
    save_read(ctx, &account.user, &messages)?;
    Ok(JobRun::Finished)
}

fn from_domain(header: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(header);
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let from = mbox::unfold(&lines)
        .into_iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("from"))?
        .1;
    let address = mbox::first_address(&from)?;
    address
        .rsplit_once('@')
        .map(|(_, domain)| domain.to_owned())
}

fn save_read(
    ctx: &PluginContext,
    owner: &str,
    seen: &BTreeMap<String, Seen>,
) -> Result<(), PluginError> {
    let mut sets: BTreeMap<String, u64> = BTreeMap::new();
    let mut domains = BTreeSet::new();
    let mut bytes = 0u64;
    ctx.with_db(|conn| {
        let tx = conn.unchecked_transaction()?;
        tx.execute("DELETE FROM gmail_imap_message", [])?;
        for (key, message) in seen {
            let mut labels = message.labels.clone();
            if !message.read {
                labels.insert("Unread".into());
            }
            let list = label_list(&labels);
            *sets
                .entry(mbox::folder_key(&mbox::folders_of(&list)))
                .or_default() += 1;
            if let Some(domain) = &message.domain {
                domains.insert(domain.clone());
            }
            bytes += message.bytes;
            tx.execute(
                "INSERT INTO gmail_imap_message (id, labels) VALUES (?1, ?2)",
                params![key, list],
            )?;
        }
        let contacts: i64 = tx.query_row("SELECT COUNT(*) FROM contact", [], |row| row.get(0))?;
        let calendars: i64 = tx.query_row("SELECT COUNT(*) FROM takeout_calendar", [], |row| {
            row.get(0)
        })?;
        let extras = crate::takeout::archive_extras_read(&tx)?;
        let missing = if extras { "" } else { "contacts,calendars" };
        tx.execute(
            "INSERT INTO takeout_summary
                (id, messages, mailbox_bytes, contacts, calendars, service_estimate, missing)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
                messages = ?1, mailbox_bytes = ?2, contacts = ?3, calendars = ?4,
                service_estimate = ?5, missing = ?6",
            params![
                seen.len() as i64,
                bytes as i64,
                contacts,
                calendars,
                domains.len() as i64,
                missing
            ],
        )?;
        tx.execute("DELETE FROM takeout_folder_set", [])?;
        for (folders, count) in &sets {
            tx.execute(
                "INSERT INTO takeout_folder_set (folders, messages) VALUES (?1, ?2)",
                params![folders, *count as i64],
            )?;
        }
        tx.execute(
            "INSERT INTO takeout_owner (id, address) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET address = ?1",
            params![owner.to_ascii_lowercase()],
        )?;
        tx.commit()?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str, special: Option<&'static str>) -> Folder {
        Folder {
            name: name.into(),
            special,
        }
    }

    #[test]
    fn gmail_folders_become_takeout_labels() {
        assert_eq!(label_of(&folder("INBOX", None)).as_deref(), Some("Inbox"));
        assert_eq!(label_of(&folder("[Gmail]/All Mail", None)), None);
        assert_eq!(
            label_of(&folder("[Gmail]/Sent Mail", None)).as_deref(),
            Some("Sent")
        );
        assert_eq!(
            label_of(&folder("[Google Mail]/Spam", None)).as_deref(),
            Some("Spam")
        );
        assert_eq!(
            label_of(&folder("[Gmail]/Starred", None)).as_deref(),
            Some("Starred")
        );
        assert_eq!(
            label_of(&folder("Mail/Sent", Some("sent"))).as_deref(),
            Some("Sent")
        );
        assert_eq!(
            label_of(&folder("Receipts", None)).as_deref(),
            Some("Receipts")
        );
    }

    /// Gmail is only read (D14). GreenMail cannot refuse a write, so the
    /// check is here: this module opens folders with EXAMINE, fetches with
    /// PEEK, and never sends a command that changes a mailbox.
    #[test]
    fn the_gmail_side_never_writes() {
        let main = include_str!("gmail_imap.rs");
        let code = format!(
            "{}{}",
            &main[..main.find("#[cfg(test)]").unwrap()],
            include_str!("gmail_imap/pass.rs")
        );
        for write in [
            ".select(",
            "imap::append",
            "imap::create",
            ".store(",
            ".uid_store(",
            ".expunge(",
            ".copy(",
            ".uid_copy(",
            ".mv(",
            ".uid_mv(",
            ".delete(",
            ".rename(",
            "BODY[]",
        ] {
            assert!(!code.contains(write), "the Gmail side calls {write}");
        }
        assert!(code.contains(".examine("));
        assert!(code.contains("BODY.PEEK[]"));
    }

    #[test]
    fn a_message_only_in_all_mail_is_archived() {
        let labels = label_list(&BTreeSet::new());
        assert_eq!(mbox::folders_of(&labels), vec!["Archived".to_owned()]);
        let mut some = BTreeSet::new();
        some.insert("Starred".to_owned());
        some.insert("Travel, 2026".to_owned());
        assert_eq!(
            mbox::folders_of(&label_list(&some)),
            vec!["Travel, 2026".to_owned()]
        );
    }
}
