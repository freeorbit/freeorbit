//! DS-GM-23's messages: each service's mail, seeded, and the mbox they are written
//! to (RFC 4155, RFC 5322, R-GM-48, R-GM-49).

use super::services::{Service, Style};
use super::{Stamp, MARA};
use crate::Rng;

/// One message before it is written. Fixtures change these and write again.
#[derive(Debug, Clone)]
pub(crate) struct Message {
    /// The S number of its service, or a fixture's own number.
    pub service: u32,
    /// Its place among the service's messages.
    pub index: u32,
    pub host: String,
    pub display: String,
    pub local: String,
    pub subject: String,
    pub date: Option<Stamp>,
    /// Whole header lines, folded lines included, after the standard ones.
    pub headers: Vec<String>,
    pub body: Vec<String>,
    pub labels: String,
}

/// Offsets in minutes east of UTC, from -1200 to +1400 (R-GM-49).
const OFFSETS: [i32; 10] = [0, 600, 660, -300, -480, 330, 60, 840, -720, 345];
const LOCALS: [&str; 4] = ["hello", "no-reply", "news", "info"];

/// A date between 2009 and `last_year`; 2026 stops at August, so S7's and
/// S1's planted dates stay the newest where the spec says so.
fn random_date(rng: &mut Rng, last_year: i64) -> Stamp {
    let year = 2009 + rng.below((last_year - 2009 + 1) as u64) as i64;
    let last_month = if year == 2026 { 8 } else { 12 };
    Stamp::new(
        year,
        rng.between(1, last_month) as u32,
        rng.between(1, 28) as u32,
        rng.below(24) as u32,
        rng.below(60) as u32,
        *rng.pick(&OFFSETS),
    )
}

/// The list id of a newsletter, so its rows take the list's name.
fn list_id(service: &Service, host: &str) -> String {
    let label = host.split('.').next().unwrap_or(host);
    format!("List-Id: \"{}\" <{label}.{host}>", service.name)
}

/// S7's five dated list mails (R-GM-68): the newest has no link, the
/// 2026-09-14 one has https, with the unsubscribe canary in its path, and
/// `mailto:`, the older ones other links.
fn link_dates(host: &str) -> Vec<(Stamp, Option<String>)> {
    let https = |day: &str| format!("<https://{host}/unsub/{day}>");
    let mailto = |day: &str| format!("<mailto:leave@{host}?subject={day}>");
    vec![
        (Stamp::new(2026, 10, 20, 8, 0, 660), None),
        (
            Stamp::new(2026, 9, 14, 7, 30, 600),
            // The one link that carries S7's unsubscribe canary (R-GM-21).
            Some(format!(
                "{}, {}",
                https("DLPH-D23-CANARY-UNSUBSCRIBE-7/2026-09-14"),
                mailto("2026-09-14")
            )),
        ),
        (
            Stamp::new(2026, 3, 2, 18, 0, -300),
            Some(https("2026-03-02")),
        ),
        (
            Stamp::new(2025, 7, 19, 12, 0, 0),
            Some(mailto("2025-07-19")),
        ),
        (
            Stamp::new(2024, 11, 5, 6, 15, 330),
            Some(format!(
                "<http://{host}/unsub/2024-11-05>, {}",
                https("2024-11-05")
            )),
        ),
    ]
}

/// One service's messages, with its four canaries (R-GM-21). `count` sets how
/// many, for `large` and `huge`; otherwise the seed picks 3 to 30.
pub(crate) fn for_service(service: &Service, rng: &mut Rng, count: Option<u32>) -> Vec<Message> {
    let n = service.number;
    let seeded = count.is_none();
    let count = match (count, service.style) {
        (Some(count), _) => count,
        (None, Style::LinkDates) => 5 + rng.below(10) as u32,
        (None, _) => rng.between(3, 30) as u32,
    };
    let many = service.number == super::services::MANY_SENDERS;
    let count = if many && seeded {
        super::services::MANY_SENDER_ADDRESSES
    } else {
        count
    };
    let planted = match service.style {
        Style::LinkDates => link_dates(&service.hosts[0]),
        _ => Vec::new(),
    };
    let slug = service.hosts[0]
        .split('.')
        .next()
        .unwrap_or("d23")
        .to_owned();
    let mut out = Vec::with_capacity(count as usize);
    for m in 0..count {
        let host = service.hosts[m as usize % service.hosts.len()].clone();
        let last_year = if matches!(service.style, Style::LinkDates) {
            2023
        } else {
            2026
        };
        let mut date = random_date(rng, last_year);
        let mut headers = Vec::new();
        let mut subject = match service.style {
            Style::Plain(subjects) | Style::OneClick(subjects) => {
                subjects[m as usize % subjects.len()].to_owned()
            }
            _ => format!("{} issue {}", service.name, m + 1),
        };
        match service.style {
            Style::LinkDates | Style::MailtoOnly | Style::Newsletter => {
                headers.push(list_id(service, &host));
            }
            _ => {}
        }
        if let Some((stamp, link)) = planted.get(m as usize) {
            date = *stamp;
            if let Some(link) = link {
                headers.push(format!("List-Unsubscribe: {link}"));
            }
        }
        if matches!(service.style, Style::MailtoOnly) {
            headers.push(format!(
                "List-Unsubscribe: <mailto:leave@{host}?subject=unsubscribe-DLPH-D23-LINK-{n}>"
            ));
        }
        let mut host = host;
        if matches!(service.style, Style::OneClick(_)) && m + 1 == count {
            host = service.hosts.last().cloned().unwrap_or(host);
            date = Stamp::new(2026, 6, 12, 9, 0, 0);
            headers.push(format!(
                "List-Unsubscribe: <https://{host}/DLPH-D23-LINK-{n}/one-click>"
            ));
            headers.push("List-Unsubscribe-Post: List-Unsubscribe=One-Click".to_owned());
        }
        if n == 2 && m == 0 {
            date = Stamp::new(2009, 2, 3, 10, 0, 660);
        }
        if m == 0 {
            subject.push_str(&format!(" DLPH-D23-CANARY-SUBJECT-{n}"));
        }
        let local = if m == 1 {
            format!("DLPH-D23-CANARY-ADDRESS-{n}")
        } else if many {
            format!("sender-{m:03}")
        } else {
            LOCALS[m as usize % LOCALS.len()].to_owned()
        };
        let mut body = vec![
            format!("DLPH-D23-MSG-{n}-{m}"),
            format!("DLPH-D23-CANARY-BODY-{n}"),
        ];
        if m == 2 {
            body.push(format!(
                "Unsubscribe: https://unsubscribe.invalid/{slug}/DLPH-D23-CANARY-UNSUBSCRIBE-{n}"
            ));
        }
        let labels = match service.style {
            Style::LinkDates | Style::MailtoOnly | Style::Newsletter => {
                "All Mail,Inbox,Category Promotions"
            }
            _ => "All Mail,Inbox,Category Updates",
        };
        out.push(Message {
            service: n,
            index: m,
            host,
            display: service.name.clone(),
            local,
            subject,
            date: Some(date),
            headers,
            body,
            labels: labels.to_owned(),
        });
    }
    out
}

/// Write messages as one mbox. A message with no date gets the epoch on its
/// `From ` line and no `Date` header.
pub(crate) fn render(messages: &[Message]) -> Vec<u8> {
    let mut out = String::new();
    for message in messages {
        let address = format!("{}@{}", message.local, message.host);
        let when = message.date.map_or_else(
            || "Thu Jan  1 00:00:00 1970".to_owned(),
            |date| date.asctime(),
        );
        out.push_str(&format!("From {address} {when}\n"));
        out.push_str(&format!("From: {} <{address}>\n", message.display));
        out.push_str(&format!("To: {MARA}\n"));
        out.push_str(&format!("Subject: {}\n", message.subject));
        if let Some(date) = message.date {
            out.push_str(&format!("Date: {}\n", date.header()));
        }
        out.push_str(&format!(
            "Message-ID: <DLPH-D23-{}-{}@{}>\n",
            message.service, message.index, message.host
        ));
        out.push_str(&format!("X-Gmail-Labels: {}\n", message.labels));
        for header in &message.headers {
            out.push_str(header);
            out.push('\n');
        }
        let ascii = message.body.iter().all(|line| line.is_ascii());
        out.push_str("Content-Type: text/plain; charset=UTF-8\n");
        out.push_str(&format!(
            "Content-Transfer-Encoding: {}\n\n",
            if ascii { "7bit" } else { "8bit" }
        ));
        for line in &message.body {
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    out.into_bytes()
}
