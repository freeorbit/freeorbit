//! D09: mail the Takeout snapshot missed (GM-21). The straggler mix arrives
//! at the new mailbox forwarded from Gmail, and the same mix sits in a newer
//! Takeout as mail received at Gmail. Dates fall after the Prepare archive's
//! 28 October 2026.

use super::takeout::{self, Built, Profile};

const OLD: &str = "mara.lindqvist@gmail.test";

/// One straggler: who sent it, the subject, and the day in November 2026.
pub struct Straggler {
    pub from: String,
    pub subject: &'static str,
    pub day: u32,
}

/// The mix: a service already on the checklist, two new services (one real
/// and one `.test`), a service the user will dismiss, and personal mail.
pub fn mix() -> Vec<Straggler> {
    vec![
        Straggler {
            from: format!("Service 0 <notes@{}>", takeout::service_host(0)),
            subject: "Your statement",
            day: 3,
        },
        Straggler {
            from: "Lumen Energy <billing@lumen-energy.test>".into(),
            subject: "Your statement is ready",
            day: 4,
        },
        Straggler {
            from: "Lumen Energy <billing@lumen-energy.test>".into(),
            subject: "Your statement is ready",
            day: 6,
        },
        Straggler {
            from: "Lumen Energy <billing@lumen-energy.test>".into(),
            subject: "Your statement is ready",
            day: 8,
        },
        Straggler {
            from: "Strava <no-reply@strava.com>".into(),
            subject: "Welcome to Strava",
            day: 5,
        },
        Straggler {
            from: "Quill Mark <hello@quill-mark.test>".into(),
            subject: "Welcome aboard",
            day: 5,
        },
        Straggler {
            from: "Ana Ito <ana.ito@example.com>".into(),
            subject: "Lunch on Friday?",
            day: 6,
        },
    ]
}

/// A second message from the service the user dismissed.
pub fn dismissed_again() -> Straggler {
    Straggler {
        from: "Quill Mark <hello@quill-mark.test>".into(),
        subject: "Your receipt",
        day: 12,
    }
}

/// The late batch: one after the journey is finished, one after watching stops.
pub fn after_finished() -> Straggler {
    Straggler {
        from: "Orbitline <team@orbitline.test>".into(),
        subject: "Your order has shipped",
        day: 20,
    }
}

pub fn after_stopped() -> Straggler {
    Straggler {
        from: "Pebblecart <shop@pebblecart.test>".into(),
        subject: "Your receipt",
        day: 22,
    }
}

/// What `greenmail start` leaves in D09's new mailbox: the mix and the late
/// batch. A state built before the late batch has checked only the mix.
pub fn watch_mailbox() -> Vec<Straggler> {
    let mut all = mix();
    all.push(after_finished());
    all.push(after_stopped());
    all
}

/// The message as Gmail forwards it to `new`: Gmail's delivery and forwarding
/// headers name the old address.
pub fn forwarded(mail: &Straggler, n: usize, new: &str) -> String {
    format!(
        "Delivered-To: {OLD}\n\
         X-Forwarded-To: {new}\n\
         X-Forwarded-For: {OLD} {new}\n\
         {}",
        message(mail, n)
    )
}

/// A newer Takeout (D09): the same seed's mailbox, with the straggler mix
/// added as mail received at Gmail, so it has no forwarding headers.
pub fn newer_takeout(profile: Profile, seed: u64) -> Built {
    let mut built = takeout::build(profile, seed);
    let mbox = built
        .files
        .iter_mut()
        .find(|(name, _)| name.ends_with(".mbox"))
        .expect("every profile has an mbox");
    for (n, mail) in mix().iter().enumerate() {
        let address = mail
            .from
            .rsplit('<')
            .next()
            .unwrap_or("")
            .trim_end_matches('>');
        mbox.1.extend_from_slice(
            format!(
                "From {address} Mon Nov {:02} 09:00:00 2026\nX-Gmail-Labels: All Mail,Inbox\n{}\n",
                mail.day,
                message(mail, n)
            )
            .as_bytes(),
        );
    }
    built
}

fn message(mail: &Straggler, n: usize) -> String {
    let host = mail
        .from
        .rsplit('@')
        .next()
        .unwrap_or("freeorbit.test")
        .trim_end_matches('>');
    format!(
        "From: {}\n\
         To: {OLD}\n\
         Subject: {}\n\
         Date: Mon, {:02} Nov 2026 09:00:00 +0000\n\
         Message-ID: <straggler-{n}-{}@{host}>\n\
         X-Dlph-Synthetic: seed={}\n\
         Content-Type: text/plain; charset=UTF-8\n\
         \n\
         DLPH-CANARY-BODY-STRAGGLER-{n}\n",
        mail.from,
        mail.subject,
        mail.day,
        mail.day,
        crate::DEFAULT_SEED,
    )
}
