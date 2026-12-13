//! The mbox writer for DS-GM-29's own messages: each message as Takeout's
//! mbox writes it, with its marker, canaries, labels, and list headers
//! (R-GM-21, R-GM-101). The rows themselves are in `mail.rs`.

use crate::checklist_mailbox::{Stamp, MARA};

/// Mara's address, which the scan must know as her own.
pub const MARA_ADDRESS: &str = "mara.lindqvist@gmail.test";

/// One message, written as Takeout's mbox writes it.
#[derive(Debug, Clone)]
pub struct Mail {
    /// `F1-3`, `S5-1`, or `N-ada-1`: the marker is `DLPH-D29-<tag>`.
    pub tag: String,
    /// The row it belongs to, such as `F1` or `S5`; none for the not-rows.
    pub row: Option<String>,
    /// The organization's host, or the personal host for a not-row.
    pub host: String,
    /// The address on the mbox `From ` line.
    pub envelope: String,
    pub date: Option<Stamp>,
    /// The subject as the user reads it, for the manifest's kinds.
    pub subject: String,
    pub list: bool,
    pub sent: bool,
    /// Header lines, in order, without line ends.
    pub headers: Vec<Vec<u8>>,
    pub body: Vec<Vec<u8>>,
}

impl Mail {
    /// The marker the manifest cites.
    pub fn marker(&self) -> String {
        format!("DLPH-D29-{}", self.tag)
    }

    pub fn header(&mut self, line: impl Into<Vec<u8>>) {
        self.headers.push(line.into());
    }
}

/// An address with the address canary in its local part.
pub fn canary_address(local: &str, host: &str, tag: &str) -> String {
    format!("{local}+DLPH-D29-CANARY-ADDRESS-{tag}@{host}")
}

/// A message from an organization to Mara, with the standard headers.
#[allow(clippy::too_many_arguments)]
pub fn from_org(
    row: &str,
    n: usize,
    display: &str,
    local: &str,
    host: &str,
    subject: &str,
    date: Stamp,
    labels: &str,
) -> Mail {
    let tag = format!("{row}-{n}");
    let address = canary_address(local, host, &tag);
    let mut mail = base(&tag, Some(row), host, &address, subject, Some(date));
    mail.headers = vec![
        format!("From: {display} <{address}>").into_bytes(),
        format!("To: {MARA}").into_bytes(),
    ];
    finish(&mut mail, labels);
    mail
}

/// A message Mara sent, to `to` (a whole header value).
pub fn sent(
    row: Option<&str>,
    tag: &str,
    host: &str,
    to: &str,
    subject: &str,
    date: Stamp,
    labels: &str,
) -> Mail {
    let mut mail = base(tag, row, host, MARA_ADDRESS, subject, Some(date));
    mail.sent = true;
    mail.headers = vec![
        format!("From: {MARA}").into_bytes(),
        format!("To: {to}").into_bytes(),
    ];
    finish(&mut mail, labels);
    mail
}

pub(super) fn base(
    tag: &str,
    row: Option<&str>,
    host: &str,
    envelope: &str,
    subject: &str,
    date: Option<Stamp>,
) -> Mail {
    Mail {
        tag: tag.to_owned(),
        row: row.map(str::to_owned),
        host: host.to_owned(),
        envelope: envelope.to_owned(),
        date,
        subject: subject.to_owned(),
        list: false,
        sent: false,
        headers: Vec::new(),
        body: vec![
            format!("DLPH-D29-MSG-{tag}").into_bytes(),
            format!("DLPH-D29-CANARY-BODY-{tag}").into_bytes(),
        ],
    }
}

/// Subject, Date, Message-ID, and labels after From and To.
pub(super) fn finish(mail: &mut Mail, labels: &str) {
    let tag = mail.tag.clone();
    mail.header(format!(
        "Subject: {} DLPH-D29-CANARY-SUBJECT-{tag}",
        mail.subject
    ));
    if let Some(date) = mail.date {
        mail.header(format!("Date: {}", date.header()));
    }
    mail.header(format!("Message-ID: <DLPH-D29-{tag}@{}>", mail.host));
    mail.header(format!("X-Gmail-Labels: {labels}"));
}

/// Add list headers (RFC 2369, RFC 2919).
pub fn listed(mail: &mut Mail, list_id: &str, unsubscribe: &str) {
    mail.list = true;
    mail.header(format!("List-Id: {list_id}"));
    mail.header(format!("List-Unsubscribe: {unsubscribe}"));
}

/// Add the platform's Return-Path, DKIM `d=`, and Received.
pub fn via(mail: &mut Mail, platform: &str) {
    let tag = mail.tag.clone();
    let when = mail.date.map(|d| d.header()).unwrap_or_default();
    mail.header(format!(
        "Return-Path: <bounces-{}@mta.{platform}>",
        tag.to_lowercase()
    ));
    mail.header(format!(
        "DKIM-Signature: v=1; a=rsa-sha256; d={platform}; s=s1; h=from:to:subject; bh=DLPH-D29-{tag}; b=DLPH-D29-{tag}"
    ));
    mail.header(format!(
        "Received: from mta.{platform} (mta.{platform} [192.0.2.25]) by mx.gmail.test; {when}"
    ));
}

/// Write messages as one mbox (RFC 4155). A message with no date gets the
/// epoch on its `From ` line.
pub fn render(mails: &[Mail]) -> Vec<u8> {
    let mut out = Vec::new();
    for mail in mails {
        let when = mail.date.map_or_else(
            || "Thu Jan  1 00:00:00 1970".to_owned(),
            |date| date.asctime(),
        );
        out.extend_from_slice(format!("From {} {when}\n", mail.envelope).as_bytes());
        for line in &mail.headers {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
        let ascii = mail.body.iter().all(|line| line.is_ascii());
        out.extend_from_slice(b"Content-Type: text/plain; charset=UTF-8\n");
        out.extend_from_slice(if ascii {
            b"Content-Transfer-Encoding: 7bit\n\n"
        } else {
            b"Content-Transfer-Encoding: 8bit\n\n"
        });
        for line in &mail.body {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
        out.push(b'\n');
    }
    out
}
