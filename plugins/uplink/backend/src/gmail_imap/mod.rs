//! Gmail over IMAP with an app password (GM-26), the Advanced way in. While it
//! is connected it is where mail comes from: the read builds the same summary and
//! folder sets a Takeout archive does, and the scan and the copy read mail
//! from it. Every folder is opened with EXAMINE and fetched with PEEK, so
//! nothing in Gmail changes. A Takeout brought in while it is connected adds
//! only contacts, calendars, and filters (see `takeout::read`).
//!
//! The server is the one the user approved for the manifest's `gmail-imap`
//! line. The app password is in the keychain and is never shown again.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::Connection;
use freeorbit_plugin_api::{CoreStep, JobRun, PluginContext, PluginError};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::imap::{self, Account, Folder, ImapError};

mod pass;
pub(crate) mod store;
use crate::mail::mbox;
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
pub(crate) struct GmailMessage {
    pub(crate) bytes: Vec<u8>,
    pub(crate) labels: String,
    pub(crate) flags: String,
    pub(crate) date: Option<String>,
    pub(crate) no_body: bool,
}

/// Mail comes from Gmail over IMAP while an account is kept.
pub fn mail_is_from_gmail(conn: &Connection) -> Result<bool, PluginError> {
    Ok(store::username(conn)?.is_some())
}

/// The Gmail sign-in as Prepare shows it.
pub fn view(ctx: &PluginContext) -> Result<GmailImap, PluginError> {
    let server = ctx.host(HOST_ID)?.map(|s| s.host);
    let (user, folders) = ctx.with_db(|conn| Ok((load_user(conn)?, store::folders(conn)?)))?;
    let connected = user.is_some() && ctx.server_secret(HOST_ID, PASSWORD_KEY)?.is_some();
    Ok(GmailImap {
        server,
        user,
        connected,
        folders,
    })
}

/// What a sign-in did: the line to show if Gmail refused or could not be
/// read, and what core does next.
#[derive(Debug, PartialEq, Eq)]
pub struct SignIn {
    pub problem: Option<String>,
    pub steps: Vec<CoreStep>,
}

impl SignIn {
    fn refused(problem: String) -> Self {
        Self {
            problem: Some(problem),
            steps: Vec::new(),
        }
    }
}

/// After a sign-in the folders are read again. An archive that was the mail
/// source stops and is forgotten, since Gmail is now.
fn after_sign_in(was_origin: bool) -> Vec<CoreStep> {
    let mut steps = Vec::new();
    if !was_origin {
        let archive_jobs = crate::shell::archive_jobs().into_iter();
        steps.extend(archive_jobs.map(|kind| CoreStep::DeleteJob { kind: kind.into() }));
        steps.push(CoreStep::ForgetFile {
            key: crate::takeout::FILE_KEY.into(),
        });
    }
    steps.push(CoreStep::DeleteJob {
        kind: JOB_KIND.into(),
    });
    steps.push(CoreStep::StartJob {
        kind: JOB_KIND.into(),
        title: JOB_TITLE.into(),
        part: crate::takeout::JOB_PART.into(),
    });
    steps
}

/// Sign in with the app password the user typed and count the folders. On
/// success the password is kept in the keychain, an earlier archive's mail
/// is forgotten, and Gmail becomes where mail comes from. A refusal is returned as
/// the line to show, and the password is not kept.
pub fn connect(ctx: &PluginContext, user: &str, password: &str) -> Result<SignIn, PluginError> {
    let Some(password) = imap::app_password(password) else {
        return Ok(SignIn::refused(imap::NO_APP_PASSWORD.into()));
    };
    let account = imap::typed_account(ctx, HOST_ID, user, &password)?;
    let counted = count_folders(&account);
    let folders = match counted {
        Ok(folders) => folders,
        Err(ImapError::Refused) => return Ok(SignIn::refused(REFUSED.into())),
        Err(err) => return Ok(SignIn::refused(err.to_string())),
    };
    let was_origin = ctx.with_db(mail_is_from_gmail)?;
    if !was_origin {
        crate::takeout::clear_all(ctx)?;
    }
    // A read under way belongs to the sign-in before; the read starts over
    // (ERR-083).
    ctx.with_db(|conn| Ok(store::clear_read(conn)?))?;
    ctx.set_server_secret(HOST_ID, PASSWORD_KEY, &password)?;
    ctx.with_tx(|conn| {
        store::save_username(conn, &account.user)?;
        save_folders(conn, &folders)
    })?;
    Ok(SignIn {
        problem: None,
        steps: after_sign_in(was_origin),
    })
}

/// Count each folder again, live.
pub fn recount(ctx: &PluginContext) -> Result<Option<String>, PluginError> {
    let account = account(ctx)?;
    match count_folders(&account) {
        Ok(folders) => {
            ctx.with_tx(|conn| save_folders(conn, &folders))?;
            Ok(None)
        }
        Err(err) => Ok(Some(err.to_string())),
    }
}

/// Forget the app password. Gmail stays where mail comes from, and what was read,
/// scanned, or copied from it stays, until an archive is brought in instead.
pub fn disconnect(ctx: &PluginContext) -> Result<(), PluginError> {
    ctx.delete_secret(PASSWORD_KEY)
}

/// The app password is kept, so the account can be read.
pub(crate) fn connected(ctx: &PluginContext) -> Result<bool, PluginError> {
    Ok(ctx.server_secret(HOST_ID, PASSWORD_KEY)?.is_some())
}

/// Stop taking mail from Gmail, for an archive brought in after a
/// disconnect. The caller forgets the mail read from Gmail.
pub(crate) fn forget_gmail_as_mail(conn: &Connection) -> Result<(), PluginError> {
    Ok(store::forget_account(conn)?)
}

/// The kept sign-in for Gmail.
pub(crate) fn account(ctx: &PluginContext) -> Result<Account, PluginError> {
    let user = ctx.with_db(load_user)?;
    imap::kept_account(
        ctx,
        HOST_ID,
        PASSWORD_KEY,
        user,
        "Connect to Gmail again on Prepare.",
    )
}

fn load_user(conn: &Connection) -> Result<Option<String>, PluginError> {
    Ok(store::username(conn)?)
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
    Ok(store::save_folders(conn, folders)?)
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
pub(crate) struct Seen {
    pub(crate) labels: BTreeSet<String>,
    pub(crate) read: bool,
    pub(crate) bytes: u64,
    pub(crate) domain: Option<String>,
}

/// Where a read under way got to: folders before `folder`, in the server's
/// order, are read whole, and `folder` up to `last_uid`, message number
/// `next` being the next to read (PERF-038, PERF-058).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Place {
    pub(crate) folder: String,
    pub(crate) validity: u32,
    pub(crate) last_uid: u32,
    pub(crate) next: u32,
    /// Messages counted in all, and in `folder`.
    pub(crate) done: u64,
    pub(crate) in_folder: u64,
}

/// How the read goes on in the folder it stopped in (TEST-053).
#[derive(Debug, PartialEq, Eq)]
struct FolderStart {
    number: u32,
    last_uid: u32,
    done: u64,
    in_folder: u64,
}

/// Where a read goes on in `place`'s folder, now holding `exists` messages
/// under `validity`. `newer` is None when message `next - 1` is still the
/// last one read, else how many have a UID past it. A changed UIDVALIDITY
/// reads the folder whole again, with its earlier count taken back.
fn folder_start(place: &Place, validity: u32, exists: u32, newer: Option<u32>) -> FolderStart {
    if validity == 0 || validity != place.validity {
        return FolderStart {
            number: 1,
            last_uid: 0,
            done: place.done.saturating_sub(place.in_folder),
            in_folder: 0,
        };
    }
    let number = match newer {
        None => place.next,
        Some(newer) => exists.saturating_sub(newer).saturating_add(1),
    };
    FolderStart {
        number,
        last_uid: place.last_uid,
        done: place.done,
        in_folder: place.in_folder,
    }
}

/// The read job: every folder's Message-IDs, flags, sizes, and senders,
/// merged into one entry per message. It saves the summary and the folder
/// sets the move and the scan use, and each message's labels for the copy.
/// Each page is kept as it is read, so a pause costs one page and the next
/// read goes on past it (PERF-038, PERF-055).
pub fn read(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let account = account(ctx)?;
    let rt = imap::runtime().map_err(|err| PluginError::Other(err.to_string()))?;
    // The counts saved at sign-in give the total at once, with no round trip
    // per folder before the first progress (PERF-004).
    let saved: u64 = view(ctx)?.folders.iter().map(|folder| folder.count).sum();
    let place = ctx.with_db(|conn| Ok(store::place(conn)?))?;
    let so_far = match &place {
        Some(place) => {
            // Where it got to shows before the rows read so far load.
            ctx.report(place.done, saved, "Reading Gmail");
            ctx.with_db(|conn| Ok(store::read_so_far(conn)?))?
        }
        None => {
            ctx.with_db(|conn| Ok(store::clear_read(conn)?))?;
            BTreeMap::new()
        }
    };
    let (messages, paused) =
        rt.block_on(read_folders(ctx, &account, saved, place, so_far, pause))?;
    if paused {
        return Ok(JobRun::Paused);
    }
    save_read(ctx, &account.user, &messages)?;
    Ok(JobRun::Finished)
}

/// Read every folder's headers a page at a time, from `place` when a read
/// under way left one, keeping each page as it goes. Returns what was read,
/// and whether a pause stopped it.
async fn read_folders(
    ctx: &PluginContext,
    account: &Account,
    saved: u64,
    place: Option<Place>,
    mut seen: BTreeMap<String, Seen>,
    pause: &mut dyn FnMut() -> bool,
) -> Result<(BTreeMap<String, Seen>, bool), PluginError> {
    let imap_failed = |err: ImapError| PluginError::Other(err.to_string());
    let mut session = imap::sign_in(account).await.map_err(imap_failed)?;
    let (listed, _) = imap::folders(&mut session).await.map_err(imap_failed)?;
    let total = if saved > 0 {
        saved
    } else {
        let mut sum = 0;
        for folder in &listed {
            sum += imap::count(&mut session, &folder.name)
                .await
                .map_err(imap_failed)?;
        }
        sum
    };
    // A place in a folder the server no longer lists starts the read over.
    let place = place.filter(|place| listed.iter().any(|folder| folder.name == place.folder));
    if place.is_none() && !seen.is_empty() {
        seen.clear();
        ctx.with_db(|conn| Ok(store::clear_read(conn)?))?;
    }
    let mut done = place.as_ref().map_or(0, |place| place.done);
    let mut skipping = place.is_some();
    for folder in &listed {
        let resume = place.as_ref().filter(|place| place.folder == folder.name);
        if skipping && resume.is_none() {
            // Read whole before the pause.
            continue;
        }
        skipping = false;
        let label = label_of(folder);
        let mailbox = imap::examine(&mut session, &folder.name)
            .await
            .map_err(imap_failed)?;
        let validity = mailbox.uid_validity.unwrap_or(0);
        let mut start = FolderStart {
            number: 1,
            last_uid: 0,
            done,
            in_folder: 0,
        };
        if let Some(place) = resume {
            // The message before the next is checked by one fetch; only when
            // it moved is the rest of the folder counted (PERF-058).
            let same = validity > 0 && validity == place.validity;
            let newer = match same && place.next > 1 {
                true => match imap::uid_at(&mut session, place.next - 1)
                    .await
                    .map_err(imap_failed)?
                {
                    Some(uid) if uid == place.last_uid => None,
                    _ => Some(
                        imap::uids_after(&mut session, place.last_uid)
                            .await
                            .map_err(imap_failed)?,
                    ),
                },
                false => None,
            };
            start = folder_start(place, validity, mailbox.exists, newer);
        }
        let FolderStart {
            number: mut first,
            mut last_uid,
            done: counted,
            mut in_folder,
        } = start;
        done = counted;
        // A page at a time, with a pause between pages, so a pause in All
        // Mail stops within one page, not after the whole folder (PERF-004).
        while first <= mailbox.exists {
            if pause() {
                imap::sign_out(session).await;
                return Ok((seen, true));
            }
            let end = mailbox.exists.min(first + imap::HEADER_BATCH - 1);
            let mut fetch = session
                .fetch(
                    format!("{first}:{end}"),
                    "(UID FLAGS RFC822.SIZE BODY.PEEK[HEADER.FIELDS (MESSAGE-ID FROM)])",
                )
                .await
                .map_err(|err| imap_failed(err.into()))?;
            let mut touched = Vec::new();
            while let Some(item) = fetch.next().await {
                let item = item.map_err(|err| imap_failed(err.into()))?;
                last_uid = last_uid.max(item.uid.unwrap_or(0));
                let header = item.header().unwrap_or_default();
                let key = key_of(header, &folder.name, item.uid);
                let entry = seen.entry(key.clone()).or_default();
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
                touched.push(key);
                done += 1;
                in_folder += 1;
            }
            drop(fetch);
            first = end + 1;
            // This page lands with where the read got to, in one commit
            // (ERR-074), so a pause or a quit costs at most one page.
            let place = Place {
                folder: folder.name.clone(),
                validity,
                last_uid,
                next: first,
                done,
                in_folder,
            };
            ctx.with_tx(|tx| {
                let rows = touched
                    .iter()
                    .filter_map(|key| seen.get(key).map(|seen| (key.as_str(), seen)));
                Ok(store::save_page(tx, rows, &place)?)
            })?;
            ctx.report(done, total, "Reading Gmail");
        }
    }
    imap::sign_out(session).await;
    Ok((seen, false))
}

fn from_domain(header: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(header);
    // Borrowed lines: no copy per header line (PERF-007).
    let lines: Vec<&str> = text.lines().collect();
    let from = mbox::unfold(&lines)
        .into_iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("from"))?
        .1;
    let address = crate::mail::headers::first_address(&from)?;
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
    ctx.with_tx(|tx| {
        for message in seen.values() {
            // Only an unread message's labels are copied, to add Unread (PERF-062).
            let unread;
            let labels = if message.read {
                &message.labels
            } else {
                let mut with = message.labels.clone();
                with.insert("Unread".into());
                unread = with;
                &unread
            };
            let list = label_list(labels);
            *sets
                .entry(mbox::folder_key(&mbox::folders_of(&list)))
                .or_default() += 1;
            if let Some(domain) = &message.domain {
                domains.insert(domain.clone());
            }
            bytes += message.bytes;
        }
        store::save_messages_from_read(tx)?;
        let contacts = crate::takeout::store::contacts_count(tx)?;
        let calendars = crate::takeout::store::calendars(tx)?.len() as u64;
        let extras = crate::takeout::archive_extras_read(tx)?;
        let missing = if extras {
            Vec::new()
        } else {
            vec!["contacts".to_owned(), "calendars".to_owned()]
        };
        crate::takeout::write_summary(
            tx,
            &crate::takeout::TakeoutSummary {
                messages: seen.len() as u64,
                mailbox_bytes: bytes,
                contacts,
                calendars,
                service_estimate: domains.len() as u64,
                missing,
            },
        )?;
        crate::takeout::write_folder_sets(tx, &sets)?;
        crate::takeout::store::save_owner(tx, Some(&owner.to_ascii_lowercase()))?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // TEST-053: where a read goes on in the folder it stopped in: past its
    // place when the folder is as it was, from the tail when messages moved,
    // and from message 1, with that folder's count taken back, when its
    // UIDVALIDITY changed.
    #[test]
    fn a_read_goes_on_from_its_place_or_reads_the_folder_again() {
        let place = Place {
            folder: "All Mail".into(),
            validity: 7,
            last_uid: 900,
            next: 501,
            done: 1_200,
            in_folder: 500,
        };
        let cases = [
            ("as it was", 7, 1_000, None, (501, 900, 1_200, 500)),
            ("messages moved", 7, 990, Some(480), (511, 900, 1_200, 500)),
            ("UIDVALIDITY changed", 8, 1_000, None, (1, 0, 700, 0)),
            ("no UIDVALIDITY", 0, 1_000, None, (1, 0, 700, 0)),
        ];
        for (case, validity, exists, newer, (number, last_uid, done, in_folder)) in cases {
            assert_eq!(
                folder_start(&place, validity, exists, newer),
                FolderStart {
                    number,
                    last_uid,
                    done,
                    in_folder
                },
                "{case}"
            );
        }
    }

    #[test]
    fn a_new_source_stops_the_archive_and_forgets_it_before_reading_gmail() {
        // GM-01.12
        let steps = after_sign_in(false);
        for kind in crate::shell::archive_jobs() {
            assert!(steps.contains(&CoreStep::DeleteJob { kind: kind.into() }));
        }
        let forgets = CoreStep::ForgetFile {
            key: crate::takeout::FILE_KEY.into(),
        };
        let forgot_at = steps.iter().position(|step| step == &forgets).unwrap();
        assert_eq!(&steps[forgot_at + 1..], &after_sign_in(true)[..]);
    }

    #[test]
    fn signing_in_again_leaves_the_archive_alone_and_reads_gmail_again() {
        assert_eq!(
            after_sign_in(true),
            vec![
                CoreStep::DeleteJob {
                    kind: JOB_KIND.into()
                },
                CoreStep::StartJob {
                    kind: JOB_KIND.into(),
                    title: JOB_TITLE.into(),
                    part: crate::takeout::JOB_PART.into(),
                },
            ]
        );
    }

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

    /// Gmail is only read (R-GM-33, R-GM-100). GreenMail cannot refuse a write, so the
    /// check is here: this module opens folders with EXAMINE, fetches with
    /// PEEK, and never sends a command that changes a mailbox.
    #[test]
    fn the_gmail_side_never_writes() {
        // GM-13.7
        let main = include_str!("mod.rs");
        let code = format!(
            "{}{}",
            &main[..main.find("#[cfg(test)]").unwrap()],
            include_str!("pass.rs")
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
        // Folders open read-only, through imap's one wrapper (MOD-179).
        assert!(code.contains("imap::examine("));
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
