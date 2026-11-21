//! The new mailbox over IMAP (chunk 14b). TLS on every real server. Plain
//! IMAP is allowed only to a loopback address, which never leaves this
//! computer: the test mail server runs there. The rule depends on the
//! address, not on a setting, so a real server cannot be downgraded.
//!
//! The calls are async (async-imap on tokio) and run on a small runtime
//! inside the calling thread, so the plugin's jobs stay synchronous.

use std::collections::BTreeMap;
use std::fmt;
use std::net::IpAddr;
use std::sync::Arc;

use async_imap::imap_proto::NameAttribute;
use async_imap::{Client, Session};
use freeorbit_plugin_api::{PluginContext, PluginError};
use futures::StreamExt;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;

/// What it takes to sign in to the new mailbox.
#[derive(Clone)]
pub struct Account {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
}

impl fmt::Debug for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Account")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("user", &self.user)
            .finish_non_exhaustive()
    }
}

/// What the sign-in says when a typed app password is only white space.
pub const NO_APP_PASSWORD: &str = "Type the app password. Spaces alone are not one.";

/// An app password as typed, with white space of every kind removed, since
/// Google shows it in groups. None when nothing is left, so it is refused
/// before connecting (GM-26.9, GM-26.10).
pub fn app_password(typed: &str) -> Option<String> {
    let kept: String = typed.chars().filter(|c| !c.is_whitespace()).collect();
    (!kept.is_empty()).then_some(kept)
}

/// The approved server with the sign-in the user just typed.
pub fn typed_account(
    ctx: &PluginContext,
    host_id: &str,
    user: &str,
    password: &str,
) -> Result<Account, PluginError> {
    let server = ctx
        .host(host_id)?
        .ok_or_else(|| PluginError::Other("Approve the server first.".into()))?;
    Ok(Account {
        host: server.host,
        port: server.port,
        user: user.trim().to_owned(),
        password: password.to_owned(),
    })
}

/// The approved server with the kept sign-in. `missing` is the line to show
/// when the server, the user, or the password is gone.
pub fn kept_account(
    ctx: &PluginContext,
    host_id: &str,
    password_key: &str,
    user: Option<String>,
    missing: &str,
) -> Result<Account, PluginError> {
    let not_connected = || PluginError::Other(missing.to_owned());
    let server = ctx.host(host_id)?.ok_or_else(not_connected)?;
    let user = user.ok_or_else(not_connected)?;
    let password = ctx
        .server_secret(host_id, password_key)?
        .ok_or_else(not_connected)?;
    Ok(Account {
        host: server.host,
        port: server.port,
        user,
        password,
    })
}

/// How many messages one fetch asks for; a pause is checked between them.
pub(crate) const HEADER_BATCH: u32 = 500;

/// What is done with one message's unfolded headers.
type HeaderVisit<'a> = dyn FnMut(&[(String, String)]) + 'a;

/// What a user reads when a mail server cannot be reached.
pub const CONNECTION_LOST: &str =
    "The connection dropped. Check the server name and your internet, then try again.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImapError {
    /// The server turned down the sign-in.
    Refused,
    /// No connection, or it dropped.
    Unreachable(String),
    /// The server said no to one command.
    No(String),
    /// The mailbox is full.
    Full(String),
}

impl fmt::Display for ImapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImapError::Refused => {
                f.write_str("The server no longer accepts the password. Connect again.")
            }
            ImapError::Unreachable(_) => f.write_str(CONNECTION_LOST),
            ImapError::No(_) => {
                f.write_str("The mail server would not do that. Try again, or check the mailbox on its website.")
            }
            ImapError::Full(_) => {
                f.write_str("The new mailbox is full. Free some space, then try again.")
            }
        }
    }
}

impl From<async_imap::error::Error> for ImapError {
    fn from(err: async_imap::error::Error) -> Self {
        use async_imap::error::Error;
        match err {
            Error::No(why) | Error::Bad(why) => {
                let upper = why.to_ascii_uppercase();
                if upper.contains("OVERQUOTA") || upper.contains("QUOTA") {
                    ImapError::Full(why)
                } else {
                    ImapError::No(why)
                }
            }
            Error::Io(err) => ImapError::Unreachable(err.to_string()),
            other => ImapError::Unreachable(other.to_string()),
        }
    }
}

pub trait Stream: AsyncRead + AsyncWrite + Unpin + Send + fmt::Debug {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send + fmt::Debug> Stream for T {}

pub type Imap = Session<Box<dyn Stream>>;

/// A loopback address, where plain IMAP is allowed.
pub fn is_loopback(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host
            .trim_matches(['[', ']'])
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

/// A small runtime for one job's IMAP calls.
pub fn runtime() -> Result<tokio::runtime::Runtime, ImapError> {
    tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(|err| ImapError::Unreachable(err.to_string()))
}

/// Connect and sign in.
pub async fn sign_in(account: &Account) -> Result<Imap, ImapError> {
    let tcp = tokio::time::timeout(
        std::time::Duration::from_secs(20),
        TcpStream::connect((account.host.as_str(), account.port)),
    )
    .await
    .map_err(|_| ImapError::Unreachable("the server did not answer".into()))?
    .map_err(|err| ImapError::Unreachable(err.to_string()))?;
    // Each APPEND is a short line, a wait for the server's go-ahead, then the
    // message. With Nagle's algorithm on, those small writes wait on delayed
    // ACKs, about 40 ms each, which made a copy of a few hundred messages
    // take a minute.
    tcp.set_nodelay(true)
        .map_err(|err| ImapError::Unreachable(err.to_string()))?;
    let stream: Box<dyn Stream> = if is_loopback(&account.host) {
        Box::new(tcp)
    } else {
        let mut roots = RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let config = ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth();
        let name = ServerName::try_from(account.host.clone())
            .map_err(|err| ImapError::Unreachable(err.to_string()))?;
        let tls = TlsConnector::from(Arc::new(config))
            .connect(name, tcp)
            .await
            .map_err(|err| ImapError::Unreachable(err.to_string()))?;
        Box::new(tls)
    };
    let mut client = Client::new(stream);
    client
        .read_response()
        .await
        .map_err(|err| ImapError::Unreachable(err.to_string()))?
        .ok_or_else(|| ImapError::Unreachable("the server closed the connection".into()))?;
    client
        .login(&account.user, &account.password)
        .await
        .map_err(|(err, _)| match err {
            async_imap::error::Error::No(_) | async_imap::error::Error::Bad(_) => {
                ImapError::Refused
            }
            other => ImapError::from(other),
        })
}

/// A folder on the new side, from LIST.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    pub name: String,
    pub special: Option<&'static str>,
}

/// The server's folders and its delimiter.
pub async fn folders(imap: &mut Imap) -> Result<(Vec<Folder>, String), ImapError> {
    let mut out = Vec::new();
    let mut delimiter = "/".to_owned();
    let mut list = imap.list(Some(""), Some("*")).await?;
    while let Some(name) = list.next().await {
        let name = name?;
        if let Some(d) = name.delimiter() {
            delimiter = d.to_owned();
        }
        if name.attributes().contains(&NameAttribute::NoSelect) {
            continue;
        }
        let special = name.attributes().iter().find_map(|attr| match attr {
            NameAttribute::Sent => Some("sent"),
            NameAttribute::Archive => Some("archive"),
            NameAttribute::Junk => Some("junk"),
            NameAttribute::Trash => Some("trash"),
            NameAttribute::Drafts => Some("drafts"),
            NameAttribute::All => Some("all"),
            NameAttribute::Flagged => Some("flagged"),
            NameAttribute::Extension(name) if name.eq_ignore_ascii_case("\\Important") => {
                Some("important")
            }
            _ => None,
        });
        out.push(Folder {
            name: crate::mailbox_name::decode(name.name()),
            special,
        });
    }
    Ok((out, delimiter))
}

/// Where a Gmail folder goes on the new side. System folders go to the
/// server's own special-use folder when it has one, else a folder by that
/// name. A user folder keeps its name, with Gmail's `/` as the server's
/// delimiter. Returns the name and whether it exists already.
pub fn destination(gmail: &str, existing: &[Folder], delimiter: &str) -> (String, bool) {
    let special = match gmail {
        "Inbox" => return ("INBOX".to_owned(), true),
        "Sent" => Some(("sent", "Sent")),
        "Archived" => Some(("archive", "Archive")),
        "Spam" => Some(("junk", "Junk")),
        "Trash" => Some(("trash", "Trash")),
        "Drafts" => Some(("drafts", "Drafts")),
        _ => None,
    };
    if let Some((use_, fallback)) = special {
        if let Some(folder) = existing.iter().find(|f| f.special == Some(use_)) {
            return (folder.name.clone(), true);
        }
        let found = existing
            .iter()
            .any(|f| f.name.eq_ignore_ascii_case(fallback));
        return (fallback.to_owned(), found);
    }
    let name = gmail.replace('/', delimiter);
    let found = existing.iter().any(|f| f.name == name);
    (name, found)
}

/// Make a folder. One that exists already is fine.
pub async fn create(imap: &mut Imap, name: &str) -> Result<(), ImapError> {
    match imap.create(&crate::mailbox_name::encode(name)).await {
        Ok(()) => Ok(()),
        // Another client may have made it meanwhile.
        Err(async_imap::error::Error::No(why))
            if why.to_ascii_uppercase().contains("ALREADYEXISTS") =>
        {
            Ok(())
        }
        Err(err) => Err(err.into()),
    }
}

/// The header block of every message in a folder, read-only: EXAMINE and
/// PEEK leave flags and mail as they are. A block over `limit` bytes is
/// skipped, so one huge header cannot fill memory.
pub async fn each_header(
    imap: &mut Imap,
    folder: &str,
    limit: usize,
    pause: &mut dyn FnMut() -> bool,
    visit: &mut HeaderVisit<'_>,
) -> Result<bool, ImapError> {
    let mailbox = examine(imap, folder).await?;
    let mut start = 1;
    while start <= mailbox.exists {
        if pause() {
            return Ok(true);
        }
        let end = mailbox.exists.min(start + HEADER_BATCH - 1);
        let set = format!("{start}:{end}");
        let mut fetch = imap.fetch(&set, "BODY.PEEK[HEADER]").await?;
        while let Some(item) = fetch.next().await {
            visit_block(item?.header(), limit, visit);
        }
        drop(fetch);
        start = end + 1;
    }
    Ok(false)
}

/// One message's header block, unfolded, to `visit`. A block over `limit`
/// bytes is skipped, so one huge header cannot fill memory.
fn visit_block(header: Option<&[u8]>, limit: usize, visit: &mut HeaderVisit<'_>) {
    let Some(header) = header.filter(|header| header.len() <= limit) else {
        return;
    };
    let text = String::from_utf8_lossy(header);
    // Borrowed lines: no copy per header line (PERF-007).
    let lines: Vec<&str> = text.lines().collect();
    visit(&crate::mail::mbox::unfold(&lines));
}

/// Where a read of a folder's new mail got to: the folder's UIDVALIDITY and
/// the highest UID read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadTo {
    pub validity: u32,
    pub last_uid: u32,
}

/// The header block of each message in `folder` newer than `after`, read-only
/// as [`each_header`] reads. With no `after`, or when the folder's
/// UIDVALIDITY changed since, every message is new and the folder is read a
/// page of message numbers at a time, with a pause between pages. After that,
/// one `UID FETCH n:*` returns only the messages there from UID `n`. Neither
/// trusts the UIDNEXT a server states, so the work is bounded by the messages
/// the folder holds (SEC-103). Returns whether `pause` stopped it, and where
/// it got to (D-GM-140, PERF-015).
pub async fn each_new_header(
    imap: &mut Imap,
    folder: &str,
    after: Option<ReadTo>,
    limit: usize,
    pause: &mut dyn FnMut() -> bool,
    visit: &mut HeaderVisit<'_>,
) -> Result<(bool, Option<ReadTo>), ImapError> {
    let mailbox = examine(imap, folder).await?;
    let Some(validity) = mailbox.uid_validity else {
        // No UIDVALIDITY: read it all, as before, and remember nothing.
        return Ok((each_header(imap, folder, limit, pause, visit).await?, None));
    };
    let since = after
        .filter(|to| to.validity == validity)
        .map(|to| to.last_uid);
    let mut last_uid = since.unwrap_or(0);
    if mailbox.exists == 0 {
        return Ok((false, Some(ReadTo { validity, last_uid })));
    }
    let query = "(UID BODY.PEEK[HEADER])";
    let mut take = |item: async_imap::types::Fetch, from: u32, last_uid: &mut u32| {
        // `n:*` also returns the newest message when none is newer than `n`.
        if let Some(uid) = item.uid.filter(|uid| *uid >= from) {
            *last_uid = (*last_uid).max(uid);
            visit_block(item.header(), limit, visit);
        }
    };
    match since {
        Some(last) => {
            if pause() {
                return Ok((true, Some(ReadTo { validity, last_uid })));
            }
            let from = last.saturating_add(1);
            let mut fetch = imap.uid_fetch(format!("{from}:*"), query).await?;
            while let Some(item) = fetch.next().await {
                take(item?, from, &mut last_uid);
            }
        }
        None => {
            let mut start = 1;
            while start <= mailbox.exists {
                if pause() {
                    return Ok((true, Some(ReadTo { validity, last_uid })));
                }
                let end = mailbox.exists.min(start + HEADER_BATCH - 1);
                let mut fetch = imap.fetch(format!("{start}:{end}"), query).await?;
                while let Some(item) = fetch.next().await {
                    take(item?, 0, &mut last_uid);
                }
                drop(fetch);
                start = end + 1;
            }
        }
    }
    Ok((false, Some(ReadTo { validity, last_uid })))
}

/// How many messages already in a folder carry each Message-ID, so a retry
/// or resume adds only what is missing, and two messages sharing an ID both
/// go (GM-07). A page of `HEADER_BATCH` at a time, with `pause` asked before
/// each, so a large folder stops within one page (PERF-040). `None` when
/// `pause` stopped it.
pub async fn message_ids(
    imap: &mut Imap,
    folder: &str,
    pause: &mut dyn FnMut() -> bool,
) -> Result<Option<BTreeMap<String, u64>>, ImapError> {
    let mailbox = examine(imap, folder).await?;
    let mut ids = BTreeMap::new();
    let mut start = 1u32;
    while start <= mailbox.exists {
        if pause() {
            return Ok(None);
        }
        let end = mailbox.exists.min(start.saturating_add(HEADER_BATCH - 1));
        let mut fetch = imap
            .fetch(
                format!("{start}:{end}"),
                "BODY.PEEK[HEADER.FIELDS (MESSAGE-ID)]",
            )
            .await?;
        while let Some(item) = fetch.next().await {
            let item = item?;
            if let Some(id) = item.header().and_then(message_id) {
                *ids.entry(id).or_insert(0) += 1;
            }
        }
        drop(fetch);
        start = end.saturating_add(1);
    }
    Ok(Some(ids))
}

/// The UID of message number `number` in the examined folder; none when the
/// folder holds fewer (PERF-058).
pub async fn uid_at(imap: &mut Imap, number: u32) -> Result<Option<u32>, ImapError> {
    let mut fetch = imap.fetch(number.to_string(), "(UID)").await?;
    let mut uid = None;
    while let Some(item) = fetch.next().await {
        uid = uid.or(item?.uid);
    }
    Ok(uid)
}

/// How many messages in the examined folder have a UID past `last`, read as
/// UIDs alone. `UID FETCH n:*` also returns the newest message when none is
/// newer, so the UIDs are filtered (PERF-038).
pub async fn uids_after(imap: &mut Imap, last: u32) -> Result<u32, ImapError> {
    let from = last.saturating_add(1);
    let mut fetch = imap.uid_fetch(format!("{from}:*"), "(UID)").await?;
    let mut newer = 0;
    while let Some(item) = fetch.next().await {
        if item?.uid.is_some_and(|uid| uid > last) {
            newer += 1;
        }
    }
    Ok(newer)
}

/// Open a folder to read, its name encoded as IMAP sends it. Every IMAP call
/// that names a folder goes through one of these wrappers, so none forgets
/// the encoding (MOD-179).
pub async fn examine(
    imap: &mut Imap,
    folder: &str,
) -> Result<async_imap::types::Mailbox, ImapError> {
    Ok(imap.examine(&crate::mailbox_name::encode(folder)).await?)
}

/// How many messages a folder holds, by the server's STATUS.
pub async fn count(imap: &mut Imap, folder: &str) -> Result<u64, ImapError> {
    Ok(u64::from(
        imap.status(&crate::mailbox_name::encode(folder), "(MESSAGES)")
            .await?
            .exists,
    ))
}

/// Add one message to a folder, with its flags and date.
pub async fn append(
    imap: &mut Imap,
    folder: &str,
    flags: &str,
    date: Option<&str>,
    message: &[u8],
) -> Result<(), ImapError> {
    let date = date.map(|d| format!("\"{d}\""));
    imap.append(
        &crate::mailbox_name::encode(folder),
        Some(flags),
        date.as_deref(),
        message,
    )
    .await
    .map_err(ImapError::from)
}

pub async fn sign_out(mut imap: Imap) {
    let _ = imap.logout().await;
}

/// The Message-ID in a header block, without angle brackets or case.
pub fn message_id(header: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(header);
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if !name.trim().eq_ignore_ascii_case("message-id") {
            continue;
        }
        let mut value = value.trim().to_owned();
        while let Some(next) = lines.peek() {
            if next.starts_with([' ', '\t']) {
                value.push_str(next.trim());
                lines.next();
            } else {
                break;
            }
        }
        let id = value
            .trim()
            .trim_start_matches('<')
            .trim_end_matches('>')
            .trim();
        if !id.is_empty() && id.len() <= crate::mail::limits::MAX_MESSAGE_ID {
            return Some(id.to_ascii_lowercase());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    // GM-26.9, GM-26.10
    #[test]
    fn an_app_password_loses_white_space_of_every_kind() {
        assert_eq!(
            app_password(" abcd efgh\u{a0}ijkl\tmnop\r\n").as_deref(),
            Some("abcdefghijklmnop")
        );
        assert_eq!(app_password(" \u{3000}\u{2009}\n"), None, "nothing left");
    }

    fn folder(name: &str, special: Option<&'static str>) -> Folder {
        Folder {
            name: name.to_owned(),
            special,
        }
    }

    #[test]
    fn only_loopback_may_skip_tls() {
        assert!(is_loopback("127.0.0.1"));
        assert!(is_loopback("::1"));
        assert!(is_loopback("[::1]"));
        assert!(is_loopback("LocalHost"));
        assert!(!is_loopback("imap.fastmail.com"));
        assert!(!is_loopback("127.0.0.1.example.com"));
        assert!(!is_loopback("10.0.0.1"));
    }

    #[test]
    fn system_folders_go_to_the_servers_own() {
        let existing = [
            folder("INBOX", None),
            folder("Sent Items", Some("sent")),
            folder("Archive", None),
        ];
        assert_eq!(destination("Inbox", &existing, "/"), ("INBOX".into(), true));
        assert_eq!(
            destination("Sent", &existing, "/"),
            ("Sent Items".into(), true)
        );
        assert_eq!(
            destination("Archived", &existing, "/"),
            ("Archive".into(), true)
        );
        assert_eq!(
            destination("Trash", &existing, "/"),
            ("Trash".into(), false)
        );
        assert_eq!(
            destination("Work/Projects", &existing, "."),
            ("Work.Projects".into(), false)
        );
    }

    #[test]
    fn message_ids_unfold_and_lose_brackets() {
        assert_eq!(
            message_id(b"Message-ID: <A.1@Host.test>\r\n").as_deref(),
            Some("a.1@host.test")
        );
        assert_eq!(
            message_id(b"message-id:\r\n <b@c>\r\n").as_deref(),
            Some("b@c")
        );
        assert_eq!(message_id(b"Subject: x\r\n"), None);
    }

    #[test]
    fn a_message_id_past_the_limit_is_not_kept() {
        let long = format!("Message-ID: <{}>\r\n", "a".repeat(999));
        assert_eq!(message_id(long.as_bytes()), None);
    }
}
