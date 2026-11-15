//! The send job of Tell (GM-20): one message to each person picked, over
//! SMTP from the new mailbox, and the outcome kept per person.

use freeorbit_plugin_api::rusqlite::params;
use freeorbit_plugin_api::{JobRun, PluginContext, PluginError};
use lettre::message::{header::ContentType, Mailbox};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use super::{message_refused, state, to_send, HOST_ID, JOB_TITLE, SMTP_PORT};

/// What a user reads when TLS cannot be set up for the approved server.
const NO_TLS: &str = "This app could not set up a secure connection to the mail server. Try again.";
/// What a user reads when a message cannot be put together for one person.
const NOT_BUILT: &str = "This message could not be put together. Check the subject and try again.";

/// The send job: one message to each person, from the new address.
pub fn run(ctx: &PluginContext, pause: &mut dyn FnMut() -> bool) -> Result<JobRun, PluginError> {
    let tell = state(ctx, &[])?;
    if let Some(why) = message_refused(&tell.subject, &tell.body) {
        return Err(PluginError::Other(why));
    }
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

/// How a send connects (GM-20.11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Security {
    /// Plain, only to this computer.
    Plain,
    /// TLS from the first byte, on the SMTPS port.
    Tls,
    /// STARTTLS, required: the send stops if the server does not offer it.
    StartTls,
}

fn security(host: &str, port: u16) -> Security {
    if crate::imap::is_loopback(host) {
        Security::Plain
    } else if port == SMTP_PORT {
        Security::Tls
    } else {
        Security::StartTls
    }
}

/// The connection to the approved server: TLS, or plain only on this computer.
/// Both TLS modes check the certificate against the public roots.
fn smtp_transport(
    host: &str,
    port: u16,
    credentials: Credentials,
) -> Result<AsyncSmtpTransport<Tokio1Executor>, PluginError> {
    let no_tls = |_| PluginError::Other(NO_TLS.to_owned());
    let builder = match security(host, port) {
        Security::Plain => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host),
        Security::Tls => AsyncSmtpTransport::<Tokio1Executor>::relay(host).map_err(no_tls)?,
        Security::StartTls => {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host).map_err(no_tls)?
        }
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
    fn plain_smtp_is_only_to_this_computer() {
        // GM-20.11
        for host in ["localhost", "127.0.0.1", "[::1]"] {
            assert_eq!(security(host, 3025), Security::Plain, "{host}");
        }
        assert_eq!(security("smtp.fastmail.com", SMTP_PORT), Security::Tls);
        assert_eq!(security("smtp.fastmail.com", 587), Security::StartTls);
        assert_eq!(security("192.168.1.10", 25), Security::StartTls);
    }

    #[test]
    fn a_bad_address_fails_before_sending() {
        // GM-20.7: a malformed address fails at send, and each message has
        // one recipient.
        let from: Mailbox = "me@example.net".parse().unwrap();
        assert_eq!(
            build(&from, "X", "not an address", "s", "b").unwrap_err(),
            "That is not a usable address."
        );
        let one = build(&from, "Ana Li", "ana@example.org", "s", "b").unwrap();
        let to = one.envelope().to();
        assert_eq!(to.len(), 1);
        assert_eq!(to[0].to_string(), "ana@example.org");
        assert!(build(&from, "Lena", "lena@example.org", "Héllo 👋", "مرحبا\nline").is_ok());
    }
}
