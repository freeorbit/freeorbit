//! Telling contacts about the new address (GM-19, GM-20). The user picks who
//! to tell and edits the message. Nothing is sent until they confirm. Where
//! this app can send from the new provider, each person gets their own
//! message over SMTP, and a failure is per person. Elsewhere the user copies
//! the addresses and the message and sends it at the provider, and says so.
//!
//! The contacts stay on this computer. Nothing is sent anywhere except the
//! messages the user chooses to send from the new mailbox.

use std::collections::{BTreeMap, BTreeSet};

use dealphabet_plugin_api::rusqlite::{params, OptionalExtension};
use dealphabet_plugin_api::{JobRun, JobSnapshot, JobState, PluginContext, PluginError};
use lettre::message::{header::ContentType, Mailbox};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::provider::providers::{self, MailCopy};

/// SMTP with implicit TLS, which every listed provider takes.
const SMTP_PORT: u16 = 465;

pub const JOB_KIND: &str = "tell-send";
pub const JOB_TITLE: &str = "Telling your contacts";
/// The journey part the send job belongs to.
pub const JOB_PART: &str = "accounts";
pub const HOST_ID: &str = "new-mailbox-smtp";

pub const SUBJECT: &str = "My new email address";

/// What a user reads when TLS cannot be set up for the approved server.
const NO_TLS: &str = "This app could not set up a secure connection to the mail server. Try again.";
/// What a user reads when a message cannot be put together for one person.
const NOT_BUILT: &str = "This message could not be put together. Check the subject and try again.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Sent,
    Failed,
    /// The user said they told this person themselves, at a provider this
    /// app cannot send from.
    Told,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub name: String,
    /// The address this app would use: the contact's first. None when the
    /// contact has no address, so they cannot be told.
    pub email: Option<String>,
    pub picked: bool,
    pub outcome: Option<Outcome>,
    /// Why sending failed, when it did.
    pub message: String,
}

impl Person {
    /// Picked, and not yet sent or told.
    fn still_to_tell(&self) -> bool {
        self.picked && !matches!(self.outcome, Some(Outcome::Sent | Outcome::Told))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Tell {
    /// The port the confirmation sends to.
    pub port: u16,
    /// Why the last send stopped before it reached anyone, if it did.
    pub problem: Option<String>,
    pub people: Vec<Person>,
    /// Everyone picked who is not yet sent or told.
    #[specta(type = specta_typescript::Number)]
    pub pending: u64,
    pub subject: String,
    pub body: String,
    /// The body came from the assistant, so it can go back to the template.
    pub drafted: bool,
    pub old_address: Option<String>,
    pub new_address: Option<String>,
    /// This app can send from the new provider, and is signed in to it.
    pub can_send: bool,
    /// The provider is one this app sends from, but the user has not signed
    /// in yet (on Move).
    pub needs_sign_in: bool,
    /// The SMTP server sending would use.
    pub server: Option<String>,
    /// The provider's short name, and where to write a new message there,
    /// for the copy path.
    pub site_name: Option<String>,
    pub compose_url: Option<String>,
    pub sending: bool,
    /// The user chose to finish without telling anyone.
    pub nobody: bool,
    /// The archive has contacts, but was read before they were kept, so it
    /// has to be read again to list them.
    pub needs_reread: bool,
}

/// The message with both addresses filled in. Used until the user edits it.
pub fn template(old: Option<&str>, new: Option<&str>) -> String {
    let old = old.unwrap_or("my Gmail address");
    let new = new.unwrap_or("my new address");
    format!(
        "Hi,\n\nI have moved my email from {old} to {new}. Please use the new address from now on.\n\nMail to the old address still reaches me for a while.\n\nThanks,"
    )
}

/// What the Tell tab has saved, read in one go.
struct SavedTell {
    contacts: Vec<(String, String)>,
    picks: BTreeSet<String>,
    message: Option<(String, String, bool)>,
    results: BTreeMap<String, (String, String)>,
    owner: Option<String>,
    nobody: bool,
}

fn load_saved(
    conn: &dealphabet_plugin_api::rusqlite::Connection,
) -> Result<SavedTell, PluginError> {
    let mut stmt = conn.prepare("SELECT name, emails FROM contact ORDER BY n")?;
    let contacts = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut stmt = conn.prepare("SELECT email FROM tell_pick")?;
    let picks = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<BTreeSet<_>, _>>()?;
    let message: Option<(String, String, bool)> = conn
        .query_row(
            "SELECT subject, body, drafted FROM tell_message WHERE id = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let mut stmt = conn.prepare("SELECT email, state, message FROM tell_result")?;
    let results = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                (row.get::<_, String>(1)?, row.get::<_, String>(2)?),
            ))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let owner: Option<String> = conn
        .query_row(
            "SELECT address FROM takeout_owner WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let nobody: Option<bool> = conn
        .query_row("SELECT nobody FROM tell_done WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()?;
    Ok(SavedTell {
        contacts,
        picks,
        message,
        results,
        owner,
        nobody: nobody.unwrap_or(false),
    })
}

/// The Tell tab: the people, the message, and how sending stands.
pub fn state(ctx: &PluginContext, jobs: &[JobSnapshot]) -> Result<Tell, PluginError> {
    let setup = crate::provider::setup::setup(ctx)?;
    let new_address = setup
        .as_ref()
        .and_then(|s| s.address.as_ref().map(|a| a.address.clone()));
    let provider = setup
        .as_ref()
        .and_then(|s| providers::get_in(providers::catalog(), &s.provider_id));
    let sends = provider.is_some_and(|p| p.mail_copy == MailCopy::Imap);
    let signed_in = crate::moving::copy::credentials(ctx)?.is_some();
    let approved = ctx.host(HOST_ID)?;
    let port = approved.as_ref().map_or(SMTP_PORT, |h| h.port);
    let server = approved
        .map(|h| h.host)
        .or_else(|| provider.and_then(|p| p.smtp_host.clone()));
    let saved = ctx.with_db(load_saved)?;
    let SavedTell {
        contacts,
        picks,
        message,
        results,
        owner,
        nobody,
    } = saved;
    let people: Vec<Person> = contacts
        .into_iter()
        .map(|(name, emails)| {
            let email = emails
                .split('\n')
                .find(|e| !e.is_empty())
                .map(str::to_owned);
            let key = email.as_deref().map(str::to_ascii_lowercase);
            let result = key.as_ref().and_then(|k| results.get(k));
            Person {
                name,
                picked: key.as_ref().is_some_and(|k| picks.contains(k)),
                outcome: result.map(|(state, _)| parse_outcome(state)),
                message: result.map(|(_, m)| m.clone()).unwrap_or_default(),
                email,
            }
        })
        .collect();
    let (subject, body, drafted) = message.unwrap_or_else(|| {
        (
            SUBJECT.to_owned(),
            template(owner.as_deref(), new_address.as_deref()),
            false,
        )
    });
    let job = jobs.iter().find(|job| job.kind == JOB_KIND);
    let archive_contacts = crate::takeout::summary(ctx)?
        .map(|s| s.contacts)
        .unwrap_or(0);
    let needs_reread = archive_contacts > 0 && people.is_empty();
    let problem = job
        .filter(|j| j.state == JobState::Failed)
        .map(|j| j.message.clone());
    let pending = people.iter().filter(|p| p.still_to_tell()).count() as u64;
    Ok(Tell {
        port,
        problem,
        pending,
        site_name: provider.map(|p| p.site_name.clone()),
        compose_url: provider.map(|p| p.mail_import.clone()),
        needs_reread,
        people,
        subject,
        body,
        drafted,
        old_address: owner,
        new_address,
        can_send: sends && signed_in,
        needs_sign_in: sends && !signed_in,
        server,
        sending: job.is_some_and(|j| matches!(j.state, JobState::Running)),
        nobody,
    })
}

fn parse_outcome(state: &str) -> Outcome {
    match state {
        "sent" => Outcome::Sent,
        "told" => Outcome::Told,
        _ => Outcome::Failed,
    }
}

/// Pick or unpick people by address.
pub fn pick(ctx: &PluginContext, emails: &[String], picked: bool) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute("DELETE FROM tell_done", [])?;
        for email in emails {
            let email = email.to_ascii_lowercase();
            if picked {
                conn.execute(
                    "INSERT OR IGNORE INTO tell_pick (email) VALUES (?1)",
                    params![email],
                )?;
            } else {
                conn.execute("DELETE FROM tell_pick WHERE email = ?1", params![email])?;
            }
        }
        Ok(())
    })
}

/// Pick or unpick everyone with an address.
pub fn pick_all(ctx: &PluginContext, picked: bool) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute("DELETE FROM tell_pick", [])?;
        if picked {
            conn.execute("DELETE FROM tell_done", [])?;
            let mut stmt = conn.prepare("SELECT emails FROM contact")?;
            let firsts = stmt
                .query_map([], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .filter_map(|emails| {
                    emails
                        .split('\n')
                        .find(|e| !e.is_empty())
                        .map(str::to_ascii_lowercase)
                })
                .collect::<Vec<_>>();
            for email in firsts {
                conn.execute(
                    "INSERT OR IGNORE INTO tell_pick (email) VALUES (?1)",
                    params![email],
                )?;
            }
        }
        Ok(())
    })
}

/// Save the subject and body the user wrote.
pub fn set_message(ctx: &PluginContext, subject: &str, body: &str) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO tell_message (id, subject, body) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET subject = ?1, body = ?2",
            params![subject, body],
        )?;
        Ok(())
    })
}

/// Put the assistant's draft in the message box (GM-30). The subject stays.
pub fn use_draft(ctx: &PluginContext, body: &str) -> Result<(), PluginError> {
    let subject = state(ctx, &[])?.subject;
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO tell_message (id, subject, body, drafted) VALUES (1, ?1, ?2, 1)
             ON CONFLICT(id) DO UPDATE SET body = ?2, drafted = 1",
            params![subject, body],
        )?;
        Ok(())
    })
}

/// Discard a draft and return to the template with both addresses (GM-30).
pub fn use_template(ctx: &PluginContext) -> Result<(), PluginError> {
    let tell = state(ctx, &[])?;
    let body = template(tell.old_address.as_deref(), tell.new_address.as_deref());
    ctx.with_db(|conn| {
        conn.execute(
            "UPDATE tell_message SET body = ?1, drafted = 0 WHERE id = 1",
            params![body],
        )?;
        Ok(())
    })
}

/// "Finish without telling anyone" (GM-19). Picks are cleared.
pub fn finish_without(ctx: &PluginContext) -> Result<(), PluginError> {
    ctx.with_db(|conn| {
        conn.execute("DELETE FROM tell_pick", [])?;
        conn.execute(
            "INSERT INTO tell_done (id, nobody) VALUES (1, 1) ON CONFLICT(id) DO UPDATE SET nobody = 1",
            [],
        )?;
        Ok(())
    })
}

/// "I sent it": everyone picked who has not been told is recorded as told.
/// Only the address is kept: no name and no message text.
pub fn mark_told(ctx: &PluginContext) -> Result<u64, PluginError> {
    let tell = state(ctx, &[])?;
    let picked: Vec<&Person> = tell
        .people
        .iter()
        .filter(|p| p.email.is_some() && p.still_to_tell())
        .collect();
    ctx.with_db(|conn| {
        for person in &picked {
            conn.execute(
                "INSERT INTO tell_result (email, name, state, message) VALUES (?1, '', 'told', '')
                 ON CONFLICT(email) DO UPDATE SET state = 'told', message = '', name = ''",
                params![person
                    .email
                    .as_deref()
                    .unwrap_or_default()
                    .to_ascii_lowercase()],
            )?;
        }
        Ok(())
    })?;
    Ok(picked.len() as u64)
}

/// The people the send job would send to: picked, with an address, and not
/// already sent or told. A retry is the same set, which by then is only the
/// ones that failed.
pub fn to_send(tell: &Tell) -> Vec<(String, String)> {
    tell.people
        .iter()
        .filter(|p| p.still_to_tell())
        .filter_map(|p| p.email.clone().map(|e| (p.name.clone(), e)))
        .collect()
}

/// The send job: one message to each person, from the new address.
pub fn run(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let tell = state(ctx, &[])?;
    let from = tell
        .new_address
        .clone()
        .ok_or_else(|| PluginError::Other("Set up the new address first.".into()))?;
    let (user, password) = crate::moving::copy::credentials(ctx)?
        .ok_or_else(|| PluginError::Other("Connect to the new mailbox on Move first.".into()))?;
    let server = ctx
        .host(HOST_ID)?
        .ok_or_else(|| PluginError::Other("Confirm the send first.".into()))?;
    let recipients = to_send(&tell);
    let total = recipients.len() as u64;
    let from: Mailbox = from
        .parse()
        .map_err(|_| PluginError::Other("The new address is not usable.".into()))?;
    let rt = crate::imap::runtime().map_err(|err| PluginError::Other(err.to_string()))?;
    let transport = smtp_transport(&server.host, server.port, Credentials::new(user, password))?;
    let mut done = 0u64;
    let mut stop: Option<String> = None;
    for (name, email) in recipients {
        if pause() {
            return Ok(JobRun::Paused);
        }
        let outcome = if let Some(why) = &stop {
            Err(why.clone())
        } else {
            match build(&from, &name, &email, &tell.subject, &tell.body) {
                Err(why) => Err(why),
                Ok(message) => match rt.block_on(transport.send(message)) {
                    Ok(_) => Ok(()),
                    Err(err) => {
                        let why = describe(&err);
                        if !err.is_permanent() && !err.is_transient() {
                            stop = Some(format!("Not sent: {why}"));
                        }
                        Err(why)
                    }
                },
            }
        };
        record(ctx, &email, &name, outcome)?;
        done += 1;
        ctx.report(done, total, JOB_TITLE);
    }
    Ok(JobRun::Finished)
}

/// The connection to the approved server: TLS, or plain only on this computer.
fn smtp_transport(
    host: &str,
    port: u16,
    credentials: Credentials,
) -> Result<AsyncSmtpTransport<Tokio1Executor>, PluginError> {
    let no_tls = |_| PluginError::Other(NO_TLS.to_owned());
    let builder = if crate::imap::is_loopback(host) {
        AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host)
    } else if port == SMTP_PORT {
        AsyncSmtpTransport::<Tokio1Executor>::relay(host).map_err(no_tls)?
    } else {
        AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host).map_err(no_tls)?
    };
    Ok(builder
        .port(port)
        .credentials(credentials)
        .timeout(Some(std::time::Duration::from_secs(30)))
        .build())
}

fn build(
    from: &Mailbox,
    name: &str,
    email: &str,
    subject: &str,
    body: &str,
) -> Result<Message, String> {
    let address = email
        .parse()
        .map_err(|_| "That is not a usable address.".to_owned())?;
    let to = Mailbox::new(
        (!name.is_empty() && name != email).then(|| name.to_owned()),
        address,
    );
    Message::builder()
        .from(from.clone())
        .to(to)
        .subject(subject)
        .header(ContentType::TEXT_PLAIN)
        .body(body.to_owned())
        .map_err(|_| NOT_BUILT.to_owned())
}

fn describe(err: &lettre::transport::smtp::Error) -> String {
    if err.is_permanent() {
        match err.status() {
            Some(code) if code.to_string().starts_with("55") => {
                "The server said the address does not exist.".to_owned()
            }
            Some(code) => format!("The server turned it down ({code})."),
            None => "The server turned it down.".to_owned(),
        }
    } else if err.is_transient() {
        "The server asked to try again later.".to_owned()
    } else {
        crate::imap::CONNECTION_LOST.to_owned()
    }
}

fn record(
    ctx: &PluginContext,
    email: &str,
    name: &str,
    outcome: Result<(), String>,
) -> Result<(), PluginError> {
    let (state, message) = match outcome {
        Ok(()) => ("sent", String::new()),
        Err(why) => ("failed", why),
    };
    ctx.with_db(|conn| {
        conn.execute(
            "INSERT INTO tell_result (email, name, state, message) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(email) DO UPDATE SET state = ?3, message = ?4, name = ?2",
            params![email.to_ascii_lowercase(), name, state, message],
        )?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_template_names_both_addresses() {
        let body = template(Some("mara@gmail.test"), Some("mara@newmail.example.net"));
        assert!(body.contains("from mara@gmail.test to mara@newmail.example.net"));
        assert!(template(None, None).contains("my Gmail address"));
    }

    #[test]
    fn a_bad_address_fails_before_sending() {
        let from: Mailbox = "me@example.net".parse().unwrap();
        assert!(build(&from, "X", "not an address", "s", "b").is_err());
        assert!(build(&from, "Lena", "lena@example.org", "Héllo 👋", "مرحبا\nline").is_ok());
    }
}
