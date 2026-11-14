//! The mailbox stand-in: IMAP and SMTP on loopback, in this process, for
//! the new provider (DS-GM-39, R-GM-130, R-GM-133, R-GM-157) and for the provider Move
//! copies into (R-GM-116, R-GM-152). It reaches no network (R-GM-31), logs every
//! request it gets (R-GM-32), and keeps nothing when it stops.
//!
//! As DS-GM-39, the IMAP side is a read-only Inbox: every write is refused and
//! logged. As DS-GM-28's Gmail, it is read-only too, with Gmail's folders filled
//! at the start (`folders`). As the provider Move copies into, it takes CREATE and APPEND, with
//! the fault modes of R-GM-116 and R-GM-152, and `hold` (R-GM-159). SMTP takes submission with AUTH and
//! logs each envelope and message whole.

mod imap;
mod smtp;

use std::collections::BTreeMap;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

/// One mailbox the stand-in plays, and its one accepted password.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub user: String,
    pub password: String,
}

/// What the IMAP side lets a client change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Imap {
    /// DS-GM-39: Inbox only, read-only; every write refused and logged (R-GM-133).
    ReadOnly,
    /// The provider Move copies into: CREATE and APPEND kept (R-GM-116).
    Writable(Option<Fault>),
}

/// A provider fault (R-GM-116, R-GM-152). Each names its folder or message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// Close the connection on the APPEND that would be number `after` + 1
    /// into `folder`, once; later connections copy as normal.
    Drop { folder: String, after: usize },
    /// Answer NO to every APPEND into `folder`.
    Refuse { folder: String },
    /// Answer OK to the message with this Message-ID, and not keep it.
    Lose { message_id: String },
    /// `NO [LIMIT]` (RFC 5530) to the APPEND of this message.
    RefuseOne { message_id: String },
}

/// `hold` (R-GM-159): once the stand-in keeps `at` messages in all, the reply
/// to each APPEND into `folder` waits until `release` is called. A held
/// message is kept only when it is answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hold {
    pub folder: String,
    pub at: usize,
}

/// How SMTP answers (R-GM-141).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Smtp {
    /// 250 to everything allowed.
    Ok,
    /// Each listed recipient gets its replies in turn; the last repeats.
    /// Everyone else gets 250.
    Mixed(Vec<(String, Vec<&'static str>)>),
    /// Close the connection when a transaction starts after `after`
    /// messages were accepted, once.
    DropAfter(usize),
    /// 452 4.5.3 past this many recipients in one transaction.
    Cap(usize),
    /// 535 5.7.8 to every AUTH.
    AuthRefused,
}

/// Everything a run of the stand-in plays.
#[derive(Debug, Clone)]
pub struct Config {
    pub accounts: Vec<Account>,
    pub imap: Imap,
    /// `NO [AUTHENTICATIONFAILED]` to every LOGIN (R-GM-157).
    pub imap_auth_refused: bool,
    /// Close the connection halfway through the first INBOX FETCH (R-GM-157).
    pub inbox_drop: bool,
    /// What INBOX holds at the start, as raw messages.
    pub inbox: Vec<Vec<u8>>,
    /// Other folders and what each holds at the start, such as DS-GM-28's
    /// `[Gmail]/All Mail`. An empty one is still listed.
    pub folders: Vec<(String, Vec<Vec<u8>>)>,
    /// Mail that reaches INBOX only when `release_later` is called.
    pub later: Vec<Vec<u8>>,
    pub smtp: Smtp,
    /// Hold an APPEND until the test releases it (R-GM-159); writable only.
    pub hold: Option<Hold>,
}

impl Config {
    /// A config with one account and nothing in it.
    pub fn new(user: &str, password: &str, imap: Imap) -> Self {
        Self {
            accounts: vec![Account {
                user: user.to_owned(),
                password: password.to_owned(),
            }],
            imap,
            imap_auth_refused: false,
            inbox_drop: false,
            inbox: Vec::new(),
            folders: Vec::new(),
            later: Vec::new(),
            smtp: Smtp::Ok,
            hold: None,
        }
    }
}

/// One request the stand-in got, in order (R-GM-32).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logged {
    /// `IMAP` or `SMTP`.
    pub protocol: &'static str,
    /// The command, such as `APPEND` or `RCPT`.
    pub command: String,
    /// What it named, and how it was answered.
    pub detail: String,
    /// A write the stand-in turned down (R-GM-33, R-GM-133).
    pub refused: bool,
}

/// The stand-in's mailboxes and log, shared by every connection.
#[derive(Debug, Default)]
pub(crate) struct Shared {
    pub folders: BTreeMap<String, Vec<Vec<u8>>>,
    pub log: Vec<Logged>,
    pub later: Vec<Vec<u8>>,
    pub dropped_append: bool,
    pub dropped_inbox: bool,
    pub dropped_smtp: bool,
    pub delivered: usize,
    /// `NO [AUTHENTICATIONFAILED]` to every LOGIN from now on.
    pub refuse_logins: bool,
    /// How many times each listed recipient has been answered.
    pub tries: BTreeMap<String, usize>,
    /// APPENDs waiting on `hold`, and whether the test has released them.
    pub holding: usize,
    pub released: bool,
    /// Wakes a held APPEND on release, and a test waiting for a hold.
    pub signal: Arc<Condvar>,
}

impl Shared {
    /// How many messages every folder holds together.
    pub(crate) fn kept(&self) -> usize {
        self.folders.values().map(Vec::len).sum()
    }
}

/// The special-use folders a writable provider starts with (RFC 6154).
pub(crate) const SPECIAL: [(&str, &str); 5] = [
    ("Sent", "\\Sent"),
    ("Drafts", "\\Drafts"),
    ("Junk", "\\Junk"),
    ("Trash", "\\Trash"),
    ("Archive", "\\Archive"),
];

/// A running stand-in. It stops when dropped.
pub struct MailboxStandIn {
    pub imap_port: u16,
    pub smtp_port: u16,
    shared: Arc<Mutex<Shared>>,
    stop: Arc<AtomicBool>,
}

pub(crate) fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl MailboxStandIn {
    /// Start both sides on free loopback ports.
    pub fn start(config: Config) -> Result<Self, String> {
        let mut shared = Shared::default();
        shared
            .folders
            .insert("INBOX".to_owned(), config.inbox.clone());
        if matches!(config.imap, Imap::Writable(_)) {
            for (name, _) in SPECIAL {
                shared.folders.insert(name.to_owned(), Vec::new());
            }
        }
        for (name, mail) in &config.folders {
            shared.folders.insert(name.clone(), mail.clone());
        }
        shared.later = config.later.clone();
        shared.refuse_logins = config.imap_auth_refused;
        let shared = Arc::new(Mutex::new(shared));
        let stop = Arc::new(AtomicBool::new(false));
        let config = Arc::new(config);
        let imap_port = listen(&shared, &stop, &config, imap::serve)?;
        let smtp_port = listen(&shared, &stop, &config, smtp::serve)?;
        Ok(Self {
            imap_port,
            smtp_port,
            shared,
            stop,
        })
    }

    /// Every request so far, in order.
    pub fn log(&self) -> Vec<Logged> {
        lock(&self.shared).log.clone()
    }

    /// The messages a folder holds now.
    pub fn folder(&self, name: &str) -> Vec<Vec<u8>> {
        lock(&self.shared)
            .folders
            .get(name)
            .cloned()
            .unwrap_or_default()
    }

    /// Every folder and how many messages it holds.
    pub fn folder_counts(&self) -> BTreeMap<String, usize> {
        lock(&self.shared)
            .folders
            .iter()
            .map(|(name, mail)| (name.clone(), mail.len()))
            .collect()
    }

    /// Turn every later LOGIN down, as `imap-auth-refused` does once a
    /// sign-in is kept (R-GM-157).
    pub fn refuse_logins(&self) {
        lock(&self.shared).refuse_logins = true;
    }

    /// Wait until an APPEND is held, for at most `limit`, without polling.
    /// False when none was held by then.
    pub fn wait_held(&self, limit: Duration) -> bool {
        let shared = lock(&self.shared);
        let signal = shared.signal.clone();
        let (shared, _) = signal
            .wait_timeout_while(shared, limit, |s| s.holding == 0)
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        shared.holding > 0
    }

    /// Answer every held APPEND, and hold no more (R-GM-159).
    pub fn release(&self) {
        let mut shared = lock(&self.shared);
        shared.released = true;
        shared.signal.notify_all();
    }

    /// Put one message into INBOX, as mail arriving at the mailbox, such as
    /// DS-GM-37's mail forwarded from Gmail.
    pub fn deliver(&self, raw: &[u8]) {
        lock(&self.shared)
            .folders
            .entry("INBOX".to_owned())
            .or_default()
            .push(raw.to_vec());
    }

    /// Put the held-back mail into INBOX, as `inbox-later` does once N3 is
    /// dismissed.
    pub fn release_later(&self) {
        let mut shared = lock(&self.shared);
        let later = std::mem::take(&mut shared.later);
        shared
            .folders
            .entry("INBOX".to_owned())
            .or_default()
            .extend(later);
    }
}

impl Drop for MailboxStandIn {
    fn drop(&mut self) {
        self.release();
        self.stop.store(true, Ordering::SeqCst);
        // Wake each accept loop so it sees the stop.
        let _ = TcpStream::connect(("127.0.0.1", self.imap_port));
        let _ = TcpStream::connect(("127.0.0.1", self.smtp_port));
    }
}

type Serve = fn(TcpStream, Arc<Mutex<Shared>>, Arc<Config>);

/// Accept connections on a free loopback port, one thread each.
fn listen(
    shared: &Arc<Mutex<Shared>>,
    stop: &Arc<AtomicBool>,
    config: &Arc<Config>,
    serve: Serve,
) -> Result<u16, String> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|err| err.to_string())?;
    let port = listener.local_addr().map_err(|err| err.to_string())?.port();
    let (shared, stop, config) = (shared.clone(), stop.clone(), config.clone());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            if stop.load(Ordering::SeqCst) {
                break;
            }
            let Ok(stream) = stream else { continue };
            // Each reply line is its own write: without this, Nagle holds a
            // line until the client's delayed ACK, about 40 ms a reply.
            let _ = stream.set_nodelay(true);
            let (shared, config) = (shared.clone(), config.clone());
            std::thread::spawn(move || serve(stream, shared, config));
        }
    });
    Ok(port)
}

/// Record one request.
pub(crate) fn record(
    shared: &Mutex<Shared>,
    protocol: &'static str,
    command: &str,
    detail: String,
    refused: bool,
) {
    lock(shared).log.push(Logged {
        protocol,
        command: command.to_owned(),
        detail,
        refused,
    });
}

/// The header block of a message, through its blank line.
pub(crate) fn header_of(message: &[u8]) -> &[u8] {
    let crlf = message
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|at| at + 4);
    let lf = message
        .windows(2)
        .position(|w| w == b"\n\n")
        .map(|at| at + 2);
    let end = match (crlf, lf) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) | (None, Some(a)) => a,
        (None, None) => message.len(),
    };
    &message[..end]
}

/// A message's Message-ID, without its brackets.
pub fn message_id(message: &[u8]) -> Option<String> {
    let header = String::from_utf8_lossy(header_of(message)).into_owned();
    let mut lines = header.lines().peekable();
    while let Some(line) = lines.next() {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if !name.eq_ignore_ascii_case("message-id") {
            continue;
        }
        let mut value = value.to_owned();
        while lines
            .peek()
            .is_some_and(|next| next.starts_with([' ', '\t']))
        {
            value.push_str(lines.next().unwrap_or_default());
        }
        return Some(value.trim().trim_matches(['<', '>']).to_owned());
    }
    None
}

/// The first `DLPH-` marker in a message's body, which names it in the
/// manifest beside its Message-ID (R-GM-121, R-GM-152).
pub fn body_marker(message: &[u8]) -> Option<String> {
    let header = header_of(message).len();
    let body = String::from_utf8_lossy(&message[header..]);
    let at = body.find("DLPH-")?;
    Some(
        body[at..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect(),
    )
}

#[cfg(test)]
mod tests;
