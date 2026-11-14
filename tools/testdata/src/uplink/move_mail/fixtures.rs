//! The stored edge fixtures of `move/mail-faults.md` and `move/file.md`
//! (GM-07, GM-10), each a state and a stand-in script, stored as its steps.
//! The input classes' values are restated in the tests, each body marked
//! `DLPH-D32-FIX-` (R-GM-107), and never stored. DS-GM-32 `oversize` and DS-GM-27
//! `large` are not stored either: `oversize` is made at test time (R-GM-154),
//! and `large` by `generate uplink d27-large`.

use serde_json::json;

#[cfg(test)]
use crate::uplink::assess::{self, Profile as D27};
use crate::DEFAULT_SEED;

/// The exact size of the largest message the copy keeps (R-GM-154).
#[cfg(test)]
pub const MIB_64: usize = 64 * 1024 * 1024;

/// One added message as mbox text: its fixture or class name, number, extra
/// headers, labels, and body lines. No Message-ID header when `id` is None.
#[cfg(test)]
pub(crate) fn message(
    fixture: &str,
    n: u32,
    id: Option<&str>,
    labels: &str,
    headers: &[String],
    body: &[&str],
) -> String {
    let mut out = format!(
        "From notes@fixture-mail.test Wed Oct 07 09:00:00 2026\n\
         From: Fixture Mail <notes@fixture-mail.test>\n\
         To: Mara Lindqvist <mara.lindqvist@gmail.test>\n\
         Subject: {fixture} {n}\n"
    );
    if !headers.iter().any(|h| h.starts_with("Date:")) {
        out.push_str("Date: Wed, 07 Oct 2026 09:00:00 +1100\n");
    }
    if let Some(id) = id {
        out.push_str(&format!("Message-ID: <{id}>\n"));
    }
    out.push_str(&format!("X-Gmail-Labels: {labels}\n"));
    for header in headers {
        out.push_str(header);
        out.push('\n');
    }
    if !headers.iter().any(|h| h.starts_with("Content-Type:")) {
        out.push_str("Content-Type: text/plain; charset=UTF-8\nContent-Transfer-Encoding: 8bit\n");
    }
    out.push('\n');
    out.push_str(&format!("DLPH-D32-FIX-{fixture}-{n}\n"));
    for line in body {
        out.push_str(line);
        out.push('\n');
    }
    out.push('\n');
    out
}

/// DS-GM-27 `tiny`'s files with `added` at the end of its mbox.
#[cfg(test)]
pub(crate) fn tiny_with(added: &[String]) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<_> = assess::build(D27::Tiny, DEFAULT_SEED)
        .files()
        .cloned()
        .collect();
    if let Some(mbox) = files.iter_mut().find(|(name, _)| name == assess::MBOX) {
        for text in added {
            mbox.1.extend_from_slice(text.as_bytes());
        }
    }
    files
}

/// DS-GM-32 `oversize`'s two Inbox messages: exactly 64 MiB, and one byte more,
/// measured on the bytes sent, as the copy sends them: each line after the
/// mbox `From ` line ending in CRLF, the closing blank line included. Made
/// at test time, never stored (R-GM-154).
#[cfg(test)]
pub fn oversize_messages() -> Vec<String> {
    [(1, MIB_64), (2, MIB_64 + 1)]
        .iter()
        .map(|(n, size)| {
            let id = format!("DLPH-D32-FIX-64mib-{n}@fixture-mail.test");
            let text = message("mailcopy-64mib", *n, Some(&id), "All Mail,Inbox", &[], &[]);
            let mut lines: Vec<String> = text.lines().skip(1).map(str::to_owned).collect();
            let closing = lines.pop().unwrap_or_default();
            let sent = |lines: &[String]| {
                lines.iter().map(|l| l.len() + 2).sum::<usize>() + closing.len() + 2
            };
            while sent(&lines) + 998 + 2 <= *size {
                lines.push("x".repeat(996));
            }
            let rest = size - sent(&lines);
            lines.push("y".repeat(rest - 2));
            assert_eq!(sent(&lines), *size);
            let from = text.lines().next().unwrap_or_default();
            format!("{from}\n{}\n{closing}\n", lines.join("\n"))
        })
        .collect()
}

fn steps(fixture: &str, state: &str, data: &str, steps: &[&str], expect: &str) -> Vec<u8> {
    let mut text = serde_json::to_string_pretty(&json!({
        "fixture": fixture,
        "state": state,
        "data": data,
        "steps": steps,
        "expect": expect,
    }))
    .unwrap_or_default();
    text.push('\n');
    text.into_bytes()
}

/// Every stored file of `move/`, by name.
pub(crate) fn fixture_files() -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let (label, drop_at) = super::fault_point(DEFAULT_SEED);
    let (_, refuse_one) = super::struck(super::Profile::Small, DEFAULT_SEED);
    let retry = format!(
        "DS-GM-32 small; the provider stand-in with drop on {label} after {drop_at} APPENDs, or with refuse-one on {refuse_one}; each pair of the two axes"
    );
    let rows: Vec<(&str, &str, String, Vec<&str>, &str)> = vec![
        ("mailcopy-retry", "gmail-move-label-dropped, or gmail-move-choosing copied with refuse-one", retry, vec!["After: drop; refuse-one", "Sign in again after drop", "Retry: pressed once; pressed twice fast"], "One retry runs; nothing twice in a folder; it APPENDs only what the stand-in lacks; after refuse-one it sends the turned-away message again, and the folder shows Copied with a turned-away note (R-GM-152, R-GM-153)"),
        ("mailcopy-quit-mid-append", "gmail-move-copy-paused", "DS-GM-32 large in 3 parts: generate uplink d32-large".into(), vec!["Resume", "Hard quit during an APPEND", "Restart and resume"], "Each message once per folder; the cut message kept once, whole, or not at all (R-GM-121, R-GM-153)"),
        ("mailfile-disk-full", "gmail-setup-file-address-set", "DS-GM-27 small; DS-GM-33 full: the scratch volume fills partway through the save (R-GM-188)".into(), vec!["Save mail"], "Says it could not save; not marked saved; the archive unchanged; the partial file removed (R-GM-119, R-GM-122)"),
    ];
    for (fixture, state, data, how, expect) in rows {
        out.push((
            format!("{fixture}.json"),
            steps(fixture, state, &data, &how, expect),
        ));
    }
    out.push((
        "d32-small-manifest.json".into(),
        super::manifest_json(super::Profile::Small, DEFAULT_SEED).into_bytes(),
    ));
    out.push((
        "d33-manifest.json".into(),
        super::d33_manifest_json(DEFAULT_SEED).into_bytes(),
    ));
    out.push((
        "d34-manifest.json".into(),
        super::d34_manifest_json(DEFAULT_SEED).into_bytes(),
    ));
    out
}
