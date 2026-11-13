//! D39, the new provider (`shared/stand-ins.md`, R-130, R-133, R-157): the
//! mailbox stand-in as `newmail.example.net` on loopback, with one script
//! per row. It serves a read-only INBOX over IMAP and SMTP submission; its
//! `proton` variant opens no port. Each script's INBOX is built here from
//! D35's and D37's data, so it carries their markers (R-131).
//!
//! The stand-in runs in this process while a state is built, as the
//! GreenMail-built states do, so an app run shows the new mailbox signed
//! out. `drop-half` plays the provider Move copies into, the one script
//! that takes APPEND, and drops halfway through D32's fault label. A state
//! signs in before `imap-auth-refused` turns LOGIN down, so a run starts
//! from `ok` and calls `refuse_logins`.

use serde_json::json;

use crate::stand_in::mailbox::{Config, Fault, Imap, MailboxStandIn, Smtp};

/// Mara's new mailbox (R-19).
pub const MARA: &str = "mara.lindqvist@newmail.example.net";
/// Tomás's own-domain mailbox, in the IMAP-door states (GM-24).
pub const TOMAS: &str = "tomas@okafor.example.org";
/// The one fake password, a canary not in a real secret's shape (R-30).
pub const PASSWORD: &str = "DLPH-D39-CANARY-NEWPW-1";

/// D39's scripts, in `shared/stand-ins.md`'s order, and `proton`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    Ok,
    DropHalf,
    InboxConfirm,
    InboxLater,
    SmtpMixed,
    SmtpDrop,
    SmtpCap,
    InboxDrop,
    InboxFlood,
    ImapAuthRefused,
    SmtpAuthRefused,
    /// Proton: no port is open; only files and the user's word.
    Proton,
}

impl Script {
    pub const ALL: [Script; 12] = [
        Script::Ok,
        Script::DropHalf,
        Script::InboxConfirm,
        Script::InboxLater,
        Script::SmtpMixed,
        Script::SmtpDrop,
        Script::SmtpCap,
        Script::InboxDrop,
        Script::InboxFlood,
        Script::ImapAuthRefused,
        Script::SmtpAuthRefused,
        Script::Proton,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Script::Ok => "ok",
            Script::DropHalf => "drop-half",
            Script::InboxConfirm => "inbox-confirm",
            Script::InboxLater => "inbox-later",
            Script::SmtpMixed => "smtp-mixed",
            Script::SmtpDrop => "smtp-drop",
            Script::SmtpCap => "smtp-cap",
            Script::InboxDrop => "inbox-drop",
            Script::InboxFlood => "inbox-flood",
            Script::ImapAuthRefused => "imap-auth-refused",
            Script::SmtpAuthRefused => "smtp-auth-refused",
            Script::Proton => "proton",
        }
    }

    /// What the stand-in does, as the spec's table says.
    pub fn does(self) -> &'static str {
        match self {
            Script::Ok => "Accepts every allowed command",
            Script::DropHalf => "Drops the IMAP connection halfway through D32's fault label's APPEND batch",
            Script::InboxConfirm => "INBOX holds Google's forwarding confirmation (R-137)",
            Script::InboxLater => "INBOX holds D37's mail; N3's third mail appears only after N3 is dismissed",
            Script::SmtpMixed => "250 for most; 550 5.1.1 for C2 every time; 451 4.3.0 for C4, then 250; 553 5.6.7 for C10",
            Script::SmtpDrop => "Closes the connection after the second accepted recipient",
            Script::SmtpCap => "452 4.5.3 past 100 recipients in one transaction",
            Script::InboxDrop => "Closes IMAP halfway through the first INBOX FETCH",
            Script::InboxFlood => "INBOX of 5,000 forwarded messages from 300 senders, 40 not on the list",
            Script::ImapAuthRefused => "NO [AUTHENTICATIONFAILED] to every LOGIN",
            Script::SmtpAuthRefused => "535 5.7.8 to every AUTH",
            Script::Proton => "No port is open",
        }
    }
}

/// The stand-in's config for a script, for `user`; none for `proton`.
pub fn config(script: Script, user: &str) -> Option<Config> {
    let mut config = Config::new(user, PASSWORD, Imap::ReadOnly);
    match script {
        Script::Proton => return None,
        Script::Ok => {}
        Script::DropHalf => {
            let (folder, half) = super::move_mail::fault_half();
            config.imap = Imap::Writable(Some(Fault::Drop {
                folder,
                after: half,
            }));
        }
        Script::InboxConfirm => config.inbox = vec![super::forwarding::confirmation(user)],
        Script::InboxLater => {
            let (now, later) = super::retire::inbox_later(user);
            config.inbox = now;
            config.later = later;
        }
        Script::SmtpMixed => config.smtp = Smtp::Mixed(super::notify::mixed_replies()),
        Script::SmtpDrop => config.smtp = Smtp::DropAfter(2),
        Script::SmtpCap => config.smtp = Smtp::Cap(100),
        Script::InboxDrop => {
            config.inbox = super::retire::inbox_later(user).0;
            config.inbox_drop = true;
        }
        Script::InboxFlood => config.inbox = super::retire::flood(user),
        Script::ImapAuthRefused => {
            config.inbox = super::retire::inbox_later(user).0;
            config.imap_auth_refused = true;
        }
        Script::SmtpAuthRefused => config.smtp = Smtp::AuthRefused,
    }
    Some(config)
}

/// Start D39 with a script, for `user`. None for `proton`, which opens no port.
pub fn start(script: Script, user: &str) -> Result<Option<MailboxStandIn>, String> {
    config(script, user).map(MailboxStandIn::start).transpose()
}

/// D39's manifest: the host, mailboxes, and each script with its INBOX
/// count. It names no message, subject, or body.
pub fn manifest_json() -> String {
    let scripts: Vec<_> = Script::ALL
        .iter()
        .map(|script| {
            let inbox = config(*script, MARA).map(|c| (c.inbox.len(), c.later.len()));
            json!({
                "script": script.name(),
                "does": script.does(),
                "port_open": inbox.is_some(),
                "inbox": inbox.map(|(now, _)| now),
                "inbox_later": inbox.map(|(_, later)| later),
            })
        })
        .collect();
    let value = json!({
        "dataset": "D39",
        "seed": crate::DEFAULT_SEED,
        "host": "newmail.example.net",
        "played_on": "127.0.0.1, free ports, in the building process",
        "mailboxes": [MARA, TOMAS],
        "imap": "INBOX only; read-only select and fetch; every write refused and logged (R-133)",
        "smtp": "Submission with AUTH PLAIN or LOGIN; each envelope and message logged whole",
        "markers": "DLPH-D39-",
        "scripts": scripts,
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}
