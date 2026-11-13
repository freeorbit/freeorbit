//! The committed edge fixtures for Uplink. A plugin test opens these
//! files, and `committed_fixtures_match_a_fresh_write` keeps them current.

use std::path::Path;

use super::takeout::{build, tgz_bytes, write_file, zip64_bytes, zip_bytes, Profile};
use super::{addresses, providers};
use crate::DEFAULT_SEED;

const FIXTURE_README: &str = "\
# Uplink fixtures

Small archives for the Takeout reader. They are synthetic. None of them is a real export.

`cargo run -p freeorbit-testdata -- fixtures uplink --out <folder>` writes this folder again. The bytes come from that command, so a second run matches.

| File | What it is |
| --- | --- |
| `takeout-long-name.tgz` | A member whose GNU long name is 2 MiB, past the tar record cap. It compresses to a few KB. GM-01; no `arc-` fixture tests the cap. |
| `takeout-deep-path.tgz` | One mbox at a path of about 4,000 bytes, a long name inside the cap. GM-01; no `arc-` fixture tests the cap. |
| `takeout-zip64.zip` | The `tiny` profile with the zip64 record forced on every entry. GM-01: the stored stand-in for `arc-zip64`, which is 4.5 GB and never stored. |
| `mbox-ten-senders.mbox` | A bare mbox of ten messages from ten domains, with CRLF line endings and full headers, for the mbox reader. GM-07. |
| `vcard-two-emails-pref.zip` | The `tiny` profile whose contacts are two cards, each with a work email first and a preferred one second, in vCard 3.0 and 4.0. GM-19, GM-20. |
| `addr-inputs.toml` | D13 and the `addr-own` inputs, each listed as accepted or refused by the new-address check. GM-06, GM-24. |
| `setup-guide-missing.toml` | A provider snapshot whose one provider has no setup guide. No verdict yet, so it asserts only that the parser refuses it. GM-06. |
| `optout-schemes.zip` | D23 `tiny` plus `fixture-list.test`, whose one link-bearing mail has only `javascript:`, `data:`, `ftp:`, and `file:` links. No link is offered. GM-16. |
| `optout-http-only.zip` | D23 `tiny` plus `fixture-list.test`, whose only link is `http://`. Not offered. GM-16. |
| `optout-mailto-newest.zip` | D23 `tiny` plus `fixture-list.test`: an https link in a 2025 mail, a `mailto:` alone in the newest. The `mailto:` and its date are offered. GM-16. |
| `optout-folded-encoded.zip` | D23 `tiny` plus a List-Unsubscribe folded over 3 lines with an RFC 2047 comment. The https link is offered whole. GM-16. |
| `optout-huge-header.zip` | D23 `tiny` plus a 64 KB List-Unsubscribe of 200 links; the first https is the third. GM-16. |
| `optout-other-host.zip` | D23 `tiny` with S7's 2026-09-14 link as `https://weekly-digest.test@evil.invalid/x`. Offered, marked as off-site. GM-16. |
| `optout-dst-dates.zip` | D23 `tiny` plus two link mails in Sydney's 2026-10-04 change hour and two at the same instants in other offsets. The newest by instant, dated in Sydney. GM-16. |
| `optout-canary-trail.zip` | D23 `tiny` with S7's unsubscribe canary in its offered link's path. Only the Unsubscribe tab shows it. GM-16. |
| `seen-idn-pair.zip` | D23 `tiny` plus mail from `bücher.test` and `xn--bcher-kva.test`. One service, the domain shown once. GM-16. |
| `seen-many-senders.zip` | D23 `tiny` with S6's mail from 120 sender addresses. Every seen address, and no catalog extra. GM-16. |
| `tabtext-markup/` | D23 catalog v1's S3 file with HTML, a script, Markdown, and U+202E in its text. Shown as plain text. GM-16. |
| `outfile-typical.json` | The 180 services of D23 `typical` that each export holds once. GM-27. |
| `handover-no-domains.json`, `handover-downlink-off.json` | What to tick and what Downlink lists after, for S12 with no domains and for Downlink turned off before confirming. GM-33. |
| `asst-seven-results.toml`, `asst-page-injection.toml`, `asst-no-domain-find.toml` | D24 stand-in scripts for Find and Check: 7 https results, a page that gives orders, and Find on S12 with no domains. GM-29. |
| `asst-userinfo-link.toml`, `asst-lookalike-link.toml`, `asst-subdomain-port.toml`, `asst-mixed-schemes.toml` | D24 stand-in scripts whose S4 proposal links have userinfo, a lookalike host, a subdomain and a port, or other schemes. GM-29. |
| `asst-unread-source.toml`, `asst-huge-reply.toml`, `asst-reply-at-limit.toml`, `asst-save-restart.toml` | D24 stand-in scripts: a source never read, a reply of 256 KB plus one byte and one of exactly 256 KB (R-92), each of 500 steps, and the reply saved on S2 when the app closes during Save. GM-29, GM-31. |
| `arc-two-exports/` | D27 `small` in 2 parts stamped 20261028T000000Z, and `tiny` in 3 parts stamped 20261113T000000Z, in one folder. Picking the first 001 joins only its own stamp's parts. GM-01, R-95. |
| `arc-truncated.zip` | D27 `small` cut at 60%, its central directory gone. Fails with a reason; nothing kept. GM-01. |
| `arc-crc-bad.zip` | D27 `small` with the mbox entry's CRC-32 flipped. Fails with a reason; nothing kept. GM-01. |
| `arc-empty-part/` | D27 `small` in 3 parts, part 002 of 0 bytes. Fails, naming that part. GM-01, R-95. |
| `arc-not-takeout.zip` | A zip of three photos, with no `Takeout/` folder. Fails with a reason. GM-01. |
| `arc-no-mail.zip` | A Takeout with Contacts and Drive, no Mail. A summary with zero mail that says mail is missing. GM-01, GM-02. |
| `arc-path-escape.zip` | D27 `small` plus `../../escape.mbox`, an absolute path, and a symlink out. Nothing written outside the app home. GM-01. |
| `arc-bomb.zip` | D27 `small` plus a mail entry of about 40 KB that inflates to 40 MB. One deflate stream cannot pass about 1,000 to 1, so the spec's 50 GB is not reached. GM-01. |
| `arc-foreign-names.zip` | D27 `small` with German folder and file names, placeholders until a shape check. Same summary as the English. GM-01, R-66. |
| `arc-from-lines.zip` | D27 `small` with `>From ` and `>>From ` lines in every tenth body. Count equals the manifest. GM-01, R-45. |
| `arc-charset-mix.zip` | D27 `tiny` with core.md's charset shares in the bodies, 1% mislabeled. Count equals the manifest. GM-01, R-46. |
| `arc-cancel-late.json`, `arc-pick-again.json`, `arc-read-only.json` | The steps over D27 `large`, `small` picked twice, and `small` in a read-only folder; the data is D27 itself. GM-01. |
| `imapgate-*.json` | D28 stand-in scripts: an untrusted certificate, plaintext only, a BYE at 40%, a changed UIDVALIDITY, modified UTF-7 and `[Google Mail]` names, and `NO [UNAVAILABLE]` with markup. Each says what GreenMail plays today. GM-26. |
| `d28-folders.json` | The folders and counts D28's stand-in serves, for `tiny` and `small`. GM-26. |
| `sweep-*.zip` | D29 `tiny` with the scan faults of `discover/scan-faults.md` added: encoded and foreign kind words, a display-name spoof, a confusable domain, a shared suffix, a platform alone, missing and obsolete headers, bad dates, the year edge in New York time, a duplicate Message-ID, 1 MB of headers, raw 8-bit headers, a truncated last message, Mara's own mail, a sent mail with Cc and Bcc, each list header alone, and a Promotions label alone. GM-13. |
| `sweep-kill-resume.json` | The steps for a hard quit at half of `gmail-discover-paused`. GM-13. |
| `sweep-catalog-address/` | Fixture catalog v1's S3 file listing `notices@govmail-shared.test`, read by a unit test. GM-13, GM-14. |
| `provider-list-v1.toml`, `provider-list-v2.toml`, `d30-d31-manifest.json` | D30's fixture provider lists, P1 to P4 and P5 added, each privacy text with its `DLPH-D30-` marker; and D30's and D31's manifest. Unit runs only (R-110). GM-03, GM-04, GM-06. |
| `newaddr-replace.json` | The steps of a second address accepted after Mara's. GM-06. |
| `mailcopy-two-folders.zip`, `mailcopy-no-message-id.zip`, `mailcopy-charset-mix.zip`, `mailcopy-date-edges.zip`, `mailfile-from-lines.zip` | D27 `tiny` plus the messages each row of `move/` adds, marked `DLPH-D32-FIX-`. GM-07. |
| `mailcopy-*.json`, `mailfile-*.json` | The steps and stand-in faults of the other `move/` rows. D32 `oversize` is made at test time, never stored (R-154). GM-07, GM-10. |
| `d32-small-manifest.json`, `d33-manifest.json`, `d34-manifest.json` | D32's folders, counts, and faults; D33's typed counts; D34's IMAP folders. GM-07 to GM-10. |
| `d35-tiny-manifest.json`, `d36-tiny-manifest.json` | D35's filters and labels, and D36's cards C1 to C12. GM-12, GM-19. |
| `tell-*.json` | The steps and D39 script of each stored `notify/` row. GM-20. |
| `straggle-*.mbox` | Each stored `retire/` row's INBOX, in `DLPH-D37-`. GM-21. |
| `straggle-*.json`, `rm-*.json`, `straggle-takeout-bad/` | The steps of the other watch and retire rows, and the two bad archives brought in. `inbox-flood` is made at run time. GM-21, GM-23. |
| `d37-manifest.json`, `d38-manifest.json`, `d39-manifest.json` | D37's senders and outcomes (R-146), D38's to-do counts (R-151), and D39's scripts. GM-11, GM-20 to GM-23. |

D27 `large` (`arc-cancel-late`), D29 `large` (`sweep-big-org`), and the 4.5 GB `arc-zip64` are not stored: `generate uplink d27-large`, `d29-large`, and `d27-zip64` write them.

An archive over 4 GB is not stored here. `takeout-zip64.zip` forces the zip64 record on a small file instead.

`cargo run -p freeorbit-testdata -- shape-check uplink <path>` prints folder paths, file names, counts, header names, charsets, encodings, and line endings. It does not print a header value. Read the output before sharing it.
";

/// Write the committed edge fixtures.
pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    let tiny = build(Profile::Tiny, DEFAULT_SEED);
    write_file(
        &dir.join("takeout-zip64.zip"),
        &zip64_bytes(&tiny.files, DEFAULT_SEED)?,
    )?;
    let long = format!("Takeout/{}end", "a/".repeat(1024 * 1024));
    write_file(
        &dir.join("takeout-long-name.tgz"),
        &tgz_bytes(&[(long, b"no".to_vec())], 1)?,
    )?;
    // The one message in the deep path, from the old localized-folder fixture.
    let mbox = b"\
From a@lane-and-co.test Mon Oct 28 00:00:00 2026\n\
From: Shop <a@lane-and-co.test>\n\
\n\
Hi\n"
        .to_vec();
    let deep = format!("Takeout/Mail/{}All.mbox", "deep/".repeat(800));
    write_file(
        &dir.join("takeout-deep-path.tgz"),
        &tgz_bytes(&[(deep, mbox)], 1)?,
    )?;
    write_file(&dir.join("mbox-ten-senders.mbox"), &ten_senders())?;
    write_file(
        &dir.join("vcard-two-emails-pref.zip"),
        &two_emails(&tiny.files)?,
    )?;
    addresses::write_fixtures(dir)?;
    providers::write_fixtures(dir)?;
    super::updates::fixtures::write_fixtures(dir)?;
    super::ask::fixtures::write_fixtures(dir)?;
    super::assess::fixtures::write_fixtures(dir)?;
    super::discover::fixtures::write_fixtures(dir)?;
    for (name, bytes) in later_files()? {
        write_file(&dir.join(name), &bytes)?;
    }
    write_file(&dir.join("README.md"), FIXTURE_README.as_bytes())?;
    Ok(())
}

/// The stored files of the D30 to D39 folders (38e), by name.
pub(crate) fn later_files() -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out: Vec<(String, Vec<u8>)> = super::provider::fixture_files()
        .into_iter()
        .map(|(name, bytes)| (name.to_owned(), bytes))
        .collect();
    out.extend(super::move_mail::fixtures::fixture_files()?);
    out.extend(super::notify::fixtures::fixture_files());
    out.extend(super::retire::fixtures::fixture_files()?);
    out.push((
        "d35-tiny-manifest.json".into(),
        super::forwarding::manifest_json(super::forwarding::Profile::Tiny, DEFAULT_SEED)
            .into_bytes(),
    ));
    Ok(out)
}

/// The `tiny` archive with its contacts swapped for two cards that each
/// mark their second email preferred, one per vCard version (GM-19, GM-20).
fn two_emails(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    const CARDS: &str = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Person Pref Three\r\n\
EMAIL;TYPE=INTERNET:person-pref-3.work@example.org\r\n\
EMAIL;TYPE=INTERNET,pref:person-pref-3@example.org\r\nEND:VCARD\r\n\
BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Person Pref Four\r\n\
EMAIL;PREF=2:person-pref-4.work@example.net\r\n\
EMAIL;PREF=1:person-pref-4@example.net\r\nEND:VCARD\r\n";
    let mut files = files.to_vec();
    let contacts = files
        .iter_mut()
        .find(|(name, _)| name.ends_with(".vcf"))
        .ok_or("the tiny profile has a contacts file")?;
    contacts.1 = CARDS.as_bytes().to_vec();
    zip_bytes(&files, DEFAULT_SEED)
}

/// A bare mbox of ten messages, one sender and one domain each.
fn ten_senders() -> Vec<u8> {
    let mut mbox = String::new();
    for n in 1..=10 {
        mbox.push_str(&format!(
            "From sender{n}@s{n}.example.test Mon Oct 28 00:00:00 2026\r\n\
             From: Sender {n} <sender{n}@s{n}.example.test>\r\n\
             Subject: A note\r\n\
             Content-Type: text/plain; charset=\"UTF-8\"\r\n\
             Content-Transfer-Encoding: 7bit\r\n\
             \r\n\
             DLPH-CANARY-BODY {n}\r\n\
             \r\n"
        ));
    }
    mbox.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::super::takeout::{counts, inspect_takeout};
    use super::*;

    #[test]
    fn fixtures_fail_or_read_as_their_names_say() {
        let dir = tempfile::tempdir().unwrap();
        write_fixtures(dir.path()).unwrap();
        let snap = inspect_takeout(&dir.path().join("takeout-zip64.zip")).unwrap();
        assert_eq!(snap.messages, counts(Profile::Tiny).messages);
        let cards = inspect_takeout(&dir.path().join("vcard-two-emails-pref.zip")).unwrap();
        assert_eq!(cards.contacts, 2, "each card is one contact");
    }

    #[test]
    fn committed_fixtures_match_a_fresh_write() {
        let committed = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/uplink");
        let fresh = tempfile::tempdir().unwrap();
        write_fixtures(fresh.path()).unwrap();
        for name in [
            "README.md",
            "takeout-zip64.zip",
            "takeout-long-name.tgz",
            "takeout-deep-path.tgz",
            "mbox-ten-senders.mbox",
            "vcard-two-emails-pref.zip",
            "addr-inputs.toml",
            "setup-guide-missing.toml",
        ]
        .into_iter()
        .chain(super::super::updates::fixtures::FILES.iter().copied())
        .chain(super::super::assess::fixtures::FILES.iter().copied())
        .chain(super::super::discover::fixtures::FILES.iter().copied())
        .chain(
            super::super::ask::fixtures::scripts()
                .into_iter()
                .map(|(name, _)| name),
        )
        .map(str::to_owned)
        .chain(later_files().unwrap().into_iter().map(|(name, _)| name))
        {
            let name = name.as_str();
            let expected = std::fs::read(fresh.path().join(name)).unwrap();
            let got = std::fs::read(committed.join(name))
                .unwrap_or_else(|_| panic!("missing committed fixture {name}"));
            assert_eq!(got, expected, "{name} drifted from the fixture writer");
        }
    }
}
