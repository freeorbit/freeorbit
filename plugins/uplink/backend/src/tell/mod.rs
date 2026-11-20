//! Telling contacts about the new address (GM-19, GM-20). The user picks who
//! to tell and edits the message. Nothing is sent until they confirm. Where
//! this app can send from the new provider, each person gets their own
//! message over SMTP, and a failure is per person. Elsewhere the user copies
//! the addresses and the message and sends it at the provider, and says so.
//!
//! The contacts stay on this computer. Nothing is sent anywhere except the
//! messages the user chooses to send from the new mailbox.

use std::collections::{BTreeMap, BTreeSet};

use freeorbit_plugin_api::rusqlite::{params, OptionalExtension};
use freeorbit_plugin_api::{JobSnapshot, JobState, PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::provider::providers::{self, MailCopy};

mod send;
pub use send::run;

/// SMTP with implicit TLS, which every listed provider takes.
pub(crate) const SMTP_PORT: u16 = 465;

pub const JOB_KIND: &str = "tell-send";
pub const JOB_TITLE: &str = "Telling your contacts";
/// The journey part the send job belongs to.
pub const JOB_PART: &str = "accounts";
pub const HOST_ID: &str = "new-mailbox-smtp";

pub const SUBJECT: &str = "My new email address";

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
    /// Why the list holds fewer cards than the archive, when it does
    /// (GM-19.5).
    pub count_note: Option<String>,
    /// Mail came over Gmail's IMAP and no archive was read, so there are no
    /// contacts to list (GM-19.6).
    pub contacts_need_archive: bool,
}

/// Why a subject and body cannot be sent, if they cannot. Only blanks
/// count as empty.
pub fn message_refused(subject: &str, body: &str) -> Option<String> {
    match (subject.trim().is_empty(), body.trim().is_empty()) {
        (true, true) => Some("Write a subject and a message before sending.".to_owned()),
        (true, false) => Some("Write a subject before sending.".to_owned()),
        (false, true) => Some("Write a message before sending.".to_owned()),
        (false, false) => None,
    }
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

fn load_saved(conn: &freeorbit_plugin_api::rusqlite::Connection) -> Result<SavedTell, PluginError> {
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

/// The Tell tab's status as other pages show it: no contacts, only counts
/// (PERF-012). The Tell tab itself reads the whole list from [`state`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TellSummary {
    /// The user chose to tell nobody.
    pub nobody: bool,
    #[specta(type = specta_typescript::Number)]
    pub picked: u64,
    /// Picked and not yet sent or told.
    #[specta(type = specta_typescript::Number)]
    pub pending: u64,
    /// Someone picked was told by hand, and nobody was sent from here.
    pub by_hand: bool,
    /// The Gmail address the user is leaving, for the overview's lead line.
    pub old_address: Option<String>,
}

/// [`state`]'s counts, for the pages that show only the Tell tab's status.
/// Counted from the picks and results, without building the contact list
/// (PERF-024). A pick is always a listed person: picks are made from the
/// list, and leave with it when the archive is read again.
pub fn summary(ctx: &PluginContext, _jobs: &[JobSnapshot]) -> Result<TellSummary, PluginError> {
    let new_address =
        crate::provider::setup::setup(ctx)?.and_then(|s| s.address.map(|a| a.address));
    ctx.with_db(|conn| {
        let owner: Option<String> = conn
            .query_row(
                "SELECT address FROM takeout_owner WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        // My own card is no one to tell (GM-19.5), so a pick of it does not
        // count, by the same rule the list leaves it out by (MOD-228).
        let own = [owner.as_deref(), new_address.as_deref()];
        let mine = own_card_keys(conn, own)?;
        let states: Vec<Option<String>> = conn
            .prepare(
                "SELECT p.email, r.state FROM tell_pick p
                 LEFT JOIN tell_result r ON r.email = p.email",
            )?
            .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?
            .filter_map(|row| match row {
                Ok((email, _)) if mine.contains(&email) => None,
                Ok((_, state)) => Some(Ok(state)),
                Err(err) => Some(Err(err)),
            })
            .collect::<Result<_, _>>()?;
        let count = |state: &str| {
            states
                .iter()
                .filter(|s| s.as_deref() == Some(state))
                .count() as u64
        };
        let picked = states.len() as u64;
        let sent = count("sent");
        let told = count("told");
        let nobody = conn
            .query_row("SELECT nobody FROM tell_done WHERE id = 1", [], |row| {
                row.get::<_, bool>(0)
            })
            .optional()?
            .unwrap_or(false);
        let old_address = owner;
        Ok(TellSummary {
            nobody,
            picked,
            pending: picked - sent - told,
            by_hand: told > 0 && sent == 0,
            old_address,
        })
    })
}

/// Whether a card is my own: any of its addresses is my old or new one
/// (GM-19.5). The one rule for the list and its counts (MOD-228).
fn is_own_card(emails: &str, own: [Option<&str>; 2]) -> bool {
    emails.split('\n').any(|e| {
        own.into_iter()
            .flatten()
            .any(|own| e.eq_ignore_ascii_case(own))
    })
}

/// A card's key, as its pick is kept: its first address, in lower case.
fn pick_key(emails: &str) -> Option<String> {
    emails
        .split('\n')
        .find(|e| !e.is_empty())
        .map(str::to_ascii_lowercase)
}

/// The pick keys of my own cards, read without building the contact list
/// (PERF-024): SQL finds the cards that name an own address anywhere, and
/// `is_own_card` decides.
fn own_card_keys(
    conn: &freeorbit_plugin_api::rusqlite::Connection,
    own: [Option<&str>; 2],
) -> Result<BTreeSet<String>, PluginError> {
    let mut keys = BTreeSet::new();
    let mut stmt = conn
        .prepare_cached("SELECT emails FROM contact WHERE instr(lower(emails), lower(?1)) > 0")?;
    for address in own.into_iter().flatten() {
        let cards = stmt
            .query_map([address], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        keys.extend(
            cards
                .iter()
                .filter(|emails| is_own_card(emails, own))
                .filter_map(|emails| pick_key(emails)),
        );
    }
    Ok(keys)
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
    // My own card, under my old or new address, is no one to tell (GM-19.5).
    let own = [owner.as_deref(), new_address.as_deref()];
    let kept = contacts.len() as u64;
    let people: Vec<Person> = contacts
        .into_iter()
        .filter(|(_, emails)| !is_own_card(emails, own))
        .map(|(name, emails)| {
            let email = emails
                .split('\n')
                .find(|e| !e.is_empty())
                .map(str::to_owned);
            let key = pick_key(&emails);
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
    let count_note = (!needs_reread)
        .then(|| count_note(archive_contacts, kept, people.len() as u64))
        .flatten();
    let contacts_need_archive = archive_contacts == 0
        && ctx.with_db(|conn| {
            Ok(crate::gmail_imap::mail_is_from_gmail(conn)?
                && !crate::takeout::archive_extras_read(conn)?)
        })?;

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
        count_note,
        contacts_need_archive,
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

/// Why the list is shorter than the archive's card count, naming only what
/// happened: twin cards merged on their first address, and the user's own
/// card left out (GM-19.5).
fn count_note(archive: u64, kept: u64, listed: u64) -> Option<String> {
    if archive <= listed {
        return None;
    }
    let twins = archive.saturating_sub(kept);
    let own = kept.saturating_sub(listed);
    let mut why = Vec::new();
    if twins > 0 {
        why.push(if twins == 1 {
            "1 twin card is listed once".to_owned()
        } else {
            format!("{twins} twin cards are listed once")
        });
    }
    if own > 0 {
        why.push("your own card is left out".to_owned());
    }
    Some(format!(
        "{archive} contacts in the archive, {listed} listed: {}.",
        why.join(", and ")
    ))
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
    ctx.with_tx(|conn| {
        conn.execute("DELETE FROM tell_done", [])?;
        // One statement, prepared once for every address (PERF-032).
        let mut stmt = conn.prepare_cached(if picked {
            "INSERT OR IGNORE INTO tell_pick (email) VALUES (?1)"
        } else {
            "DELETE FROM tell_pick WHERE email = ?1"
        })?;
        for email in emails {
            stmt.execute(params![email.to_ascii_lowercase()])?;
        }
        Ok(())
    })
}

/// Pick or unpick everyone with an address.
pub fn pick_all(ctx: &PluginContext, picked: bool) -> Result<(), PluginError> {
    ctx.with_tx(|conn| {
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
            let mut insert =
                conn.prepare_cached("INSERT OR IGNORE INTO tell_pick (email) VALUES (?1)")?;
            for email in firsts {
                insert.execute(params![email])?;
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
    ctx.with_tx(|conn| {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{installed, ID};

    /// MOD-240: the Tell tab refetches only for the tables its useTell.ts
    /// lists, so `state` must read no other. Every other table is
    /// renamed away, and the read still works, with an archive read and one
    /// without.
    #[test]
    fn the_tell_tab_watches_every_table_its_read_uses() {
        let source = include_str!("../../../ui/src/pages/accounts/tell/useTell.ts");
        let start = source
            .find("const TELL_READS")
            .expect("TELL_READS in useTell.ts");
        let end = start + source[start..].find("];").unwrap();
        let watched: Vec<&str> = source[start..end].split('"').skip(1).step_by(2).collect();
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let hidden: Vec<String> = ctx
            .with_db(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
                )?;
                let names = stmt.query_map([], |row| row.get::<_, String>(0))?;
                Ok(names.collect::<Result<Vec<_>, _>>()?)
            })
            .unwrap()
            .into_iter()
            .filter(|table| !watched.contains(&table.as_str()))
            .collect();
        assert!(watched.contains(&"contact"), "{watched:?}");
        let hide = |on: bool| {
            ctx.with_db(|conn| {
                for table in &hidden {
                    let (from, to) = if on {
                        (table.clone(), format!("{table}_hidden"))
                    } else {
                        (format!("{table}_hidden"), table.clone())
                    };
                    conn.execute_batch(&format!("ALTER TABLE \"{from}\" RENAME TO \"{to}\""))?;
                }
                Ok(())
            })
            .unwrap()
        };
        hide(true);
        state(&ctx, &[]).expect("an empty Tell reads only watched tables");
        hide(false);
        ctx.with_db(|conn| {
            conn.execute_batch(
                "INSERT INTO takeout_summary (id, messages, mailbox_bytes, contacts, calendars, service_estimate, missing)
                 VALUES (1, 7, 700, 1, 0, 1, '');
                 INSERT INTO contact (n, name, emails) VALUES (1, 'Ada Lane', 'ada@example.test');",
            )?;
            Ok(())
        })
        .unwrap();
        hide(true);
        state(&ctx, &[]).expect("a filled Tell reads only watched tables");
    }

    /// PERF-030: how long the Tell tab's read takes at the contact budget
    /// (5,000, docs/app/hot-paths.md), half of them sent, and how much it
    /// sends. Run by hand:
    /// `cargo test -p freeorbit-uplink time_the_tell_state -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing"]
    fn time_the_tell_state() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        ctx.with_db(|conn| {
            let tx = conn.unchecked_transaction()?;
            for n in 0..5_000 {
                let email = format!("person{n:04}@example.test");
                tx.execute(
                    "INSERT INTO contact (n, name, emails) VALUES (?1, ?2, ?3)",
                    freeorbit_plugin_api::rusqlite::params![n, format!("Person {n:04}"), email],
                )?;
                tx.execute("INSERT INTO tell_pick (email) VALUES (?1)", [&email])?;
                if n % 2 == 0 {
                    tx.execute(
                        "INSERT INTO tell_result (email, name, state, message) VALUES (?1, '', 'sent', '')",
                        [&email],
                    )?;
                }
            }
            tx.commit()?;
            Ok(())
        })
        .unwrap();
        let start = std::time::Instant::now();
        let mut bytes = 0;
        for _ in 0..10 {
            let tell = state(&ctx, &[]).unwrap();
            bytes = serde_json::to_string(&tell).unwrap().len();
        }
        println!(
            "tell state at 5,000 contacts: {:?} each, {bytes} bytes",
            start.elapsed() / 10
        );
    }

    // GM-19.5, MOD-228: a card with my address second is my own, in the
    // list and in its counts alike.
    #[test]
    fn my_card_is_mine_whichever_address_it_lists_first() {
        let conn = freeorbit_plugin_api::rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE contact (n INTEGER PRIMARY KEY, name TEXT NOT NULL, emails TEXT NOT NULL);
             INSERT INTO contact (name, emails) VALUES
               ('Mara', 'mara.work@example.test' || char(10) || 'Mara@Gmail.test'),
               ('Theo', 'theo@example.test' || char(10) || 'theo.mara@gmail.test.example'),
               ('Ines', 'ines@example.test');",
        )
        .unwrap();
        let own = [Some("mara@gmail.test"), Some("mara@newmail.example.net")];
        assert!(is_own_card("mara.work@example.test\nMara@Gmail.test", own));
        assert!(!is_own_card(
            "theo@example.test\ntheo.mara@gmail.test.example",
            own
        ));
        let keys = own_card_keys(&conn, own).unwrap();
        assert_eq!(
            keys.into_iter().collect::<Vec<_>>(),
            ["mara.work@example.test"]
        );
        assert_eq!(
            pick_key("\nInes@Example.test").as_deref(),
            Some("ines@example.test")
        );
    }

    #[test]
    fn the_template_names_both_addresses() {
        let body = template(Some("mara@gmail.test"), Some("mara@newmail.example.net"));
        assert!(body.contains("from mara@gmail.test to mara@newmail.example.net"));
        assert!(template(None, None).contains("my Gmail address"));
    }
}
