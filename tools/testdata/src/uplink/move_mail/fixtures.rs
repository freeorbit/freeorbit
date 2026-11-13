//! The stored edge fixtures of `move/mail-faults.md` and `move/file.md`
//! (GM-07, GM-10). The archives are D27 `tiny` with a few messages added,
//! each body naming its fixture with a `DLPH-D32-FIX-` marker (R-107).
//! Where the data is a state and a stand-in script, the file holds the
//! steps. D32 `oversize` and D27 `large` are never stored: `oversize` is
//! made at test time (R-154), and `large` by `generate uplink d27-large`.

use serde_json::json;

use crate::uplink::assess::{self, Profile as D27};
use crate::uplink::takeout::zip_bytes;
use crate::DEFAULT_SEED;

/// The exact size of the largest message the copy keeps (R-154).
#[cfg(test)]
pub const MIB_64: usize = 64 * 1024 * 1024;

/// One added message as mbox text: its fixture name, number, extra headers,
/// labels, and body lines. No Message-ID header when `id` is None.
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

/// D27 `tiny`'s files with `added` at the end of its mbox.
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

/// The added messages of each stored archive fixture.
pub(crate) fn added(fixture: &str) -> Vec<String> {
    let id = |n: u32| format!("DLPH-D32-FIX-{fixture}-{n}@fixture-mail.test");
    match fixture {
        "mailcopy-two-folders" => vec![message(
            fixture,
            1,
            Some(&id(1)),
            "All Mail,Inbox,Travel",
            &[],
            &[],
        )],
        "mailcopy-no-message-id" => vec![
            message(fixture, 1, None, "All Mail,Inbox", &[], &[]),
            message(
                fixture,
                2,
                Some("DLPH-D32-FIX-shared@fixture-mail.test"),
                "All Mail,Inbox",
                &[],
                &["The first of two."],
            ),
            message(
                fixture,
                3,
                Some("DLPH-D32-FIX-shared@fixture-mail.test"),
                "All Mail,Inbox",
                &[],
                &["The second of two."],
            ),
        ],
        "mailcopy-charset-mix" => {
            let mixed = [
                (
                    "text/plain; charset=ISO-8859-1",
                    "quoted-printable",
                    "Gr=FC=DFe aus K=F6ln",
                ),
                (
                    "text/plain; charset=windows-1252",
                    "8bit",
                    "Caf\u{e9} au lait",
                ),
                (
                    "text/plain; charset=UTF-8",
                    "base64",
                    "8J+Mj+KAiyBEb2Jyw70gZGVu",
                ),
                ("text/plain; charset=KOI8-R", "8bit", "Privet"),
                (
                    "text/plain; charset=ISO-2022-JP",
                    "7bit",
                    "\u{1b}$B$3$s$K$A$O\u{1b}(B",
                ),
                (
                    "text/plain; charset=UTF-8",
                    "quoted-printable",
                    "Mislabeled: Gr\u{fc}\u{df}e",
                ),
            ];
            mixed
                .iter()
                .enumerate()
                .map(|(i, (kind, encoding, text))| {
                    let headers = [
                        format!("Content-Type: {kind}"),
                        format!("Content-Transfer-Encoding: {encoding}"),
                    ];
                    message(
                        fixture,
                        i as u32 + 1,
                        Some(&id(i as u32 + 1)),
                        "All Mail,Inbox",
                        &headers,
                        &[text, ">From the archive, a quoted line"],
                    )
                })
                .collect()
        }
        "mailcopy-date-edges" => [
            "Date: Thu, 01 Jan 1970 00:00:00 +0000",
            "Date: Wed, 01 Jan 2031 12:00:00 +1100",
            "Date: Sat, 31 Oct 2026 12:00:00 -0000",
            "Date: Sun, 05 Apr 2026 02:30:00 +1100",
            "Date: Sun, 04 Oct 2026 02:30:00 +1000",
        ]
        .iter()
        .enumerate()
        .map(|(i, date)| {
            message(
                fixture,
                i as u32 + 1,
                Some(&id(i as u32 + 1)),
                "All Mail,Inbox",
                &[(*date).to_owned()],
                &[],
            )
        })
        .collect(),
        "mailfile-from-lines" => (1..=3)
            .map(|n| {
                message(
                    fixture,
                    n,
                    Some(&id(n)),
                    "All Mail,Inbox",
                    &[],
                    &[
                        "From the start of a line",
                        ">From an escaped one",
                        ">>From twice",
                    ],
                )
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// D32 `oversize`'s two Inbox messages: exactly 64 MiB, and one byte more,
/// measured on the bytes sent, as the copy sends them: each line after the
/// mbox `From ` line ending in CRLF, the closing blank line included. Made
/// at test time, never stored (R-154).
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

/// The stored archive fixtures, as zips.
pub const ARCHIVES: [&str; 5] = [
    "mailcopy-two-folders",
    "mailcopy-no-message-id",
    "mailcopy-charset-mix",
    "mailcopy-date-edges",
    "mailfile-from-lines",
];

/// Every stored file of `move/`, by name.
pub(crate) fn fixture_files() -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out = Vec::new();
    for name in ARCHIVES {
        out.push((
            format!("{name}.zip"),
            zip_bytes(&tiny_with(&added(name)), DEFAULT_SEED)?,
        ));
    }
    let (label, drop_at, _) = super::fault_point(DEFAULT_SEED);
    let (_, refuse_one) = super::struck(super::Profile::Small, DEFAULT_SEED);
    let drop =
        format!("D32 small; the provider stand-in with drop on {label} after {drop_at} APPENDs");
    let refuse = format!("D32 small; the provider stand-in with refuse-one on {refuse_one}");
    let rows: Vec<(&str, &str, String, Vec<&str>, &str)> = vec![
        ("mailcopy-retry-missing", "gmail-move-label-dropped", drop.clone(), vec!["Sign in again", "Retry the failed folder"], "Retry APPENDs only what the stand-in lacks; nothing twice in a folder (R-152, R-153)"),
        ("mailcopy-retry-twice", "gmail-move-label-dropped", drop, vec!["Sign in again", "Press Retry twice fast"], "One retry runs; each message once per folder (R-153)"),
        ("mailcopy-quit-mid-append", "gmail-move-copy-paused", "D32 large in 3 parts: generate uplink d32-large".into(), vec!["Resume", "Hard quit during an APPEND", "Restart and resume"], "Each message once per folder; the cut message kept once, whole, or not at all (R-121, R-153)"),
        ("mailcopy-64mib-exact", "gmail-move-choosing", "D32 oversize: small plus an Inbox message of exactly 67,108,864 bytes, made at test time".into(), vec!["Copy"], "Copied (R-154)"),
        ("mailcopy-64mib-over", "gmail-move-choosing", "D32 oversize: small plus an Inbox message of 67,108,865 bytes, made at test time".into(), vec!["Copy"], "Counted as turned away; no APPEND logged for it; the rest of Inbox copied (R-154)"),
        ("mailcopy-refuse-one", "gmail-move-choosing", refuse.clone(), vec!["Copy"], "Counted as turned away; the rest of Inbox copied (R-152)"),
        ("mailcopy-refuse-retry", "gmail-move-choosing", refuse, vec!["Copy", "Retry"], "The turned-away message is tried again; the folder shows Copied with a turned-away note; nothing kept is sent again (R-152, R-153)"),
        ("mailcopy-zoho", "gmail-setup-address-set", "D32 small; the provider stand-in plays Zoho".into(), vec!["Pick Zoho in place of Fastmail", "Copy"], "IMAP copy to the provider stand-in; no file saved (R-108, R-155)"),
        ("mailcopy-mailfence", "gmail-setup-address-set", "D32 small; the provider stand-in plays Mailfence".into(), vec!["Pick Mailfence in place of Fastmail", "Copy"], "IMAP copy to the provider stand-in; no file saved (R-108, R-155)"),
        ("mailfile-split", "gmail-setup-file-address-set", "D27 large in 3 parts: generate uplink d27-large".into(), vec!["Pick part 001", "Save mail"], "One file holding every selected message from all parts, once (R-60, R-118, R-122)"),
        ("mailfile-tuta", "gmail-setup-file-address-set", "D27 small".into(), vec!["Pick Tuta in place of Proton", "Save mail"], "One file, as for Proton; no stand-in started (R-122, R-155)"),
        ("mailfile-unwritable", "gmail-setup-file-address-set", "D27 small; the save folder made read-only (mode 0555) at run time, then a full scratch volume".into(), vec!["Save mail"], "Says it could not save; not marked saved; archive unchanged (R-119, R-122)"),
        ("mailfile-oversize", "gmail-setup-file-address-set", "D32 oversize, made at test time".into(), vec!["Save mail"], "Both kept in the file, which has no size limit, and it still parses (R-60, R-154)"),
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
    Ok(out)
}
