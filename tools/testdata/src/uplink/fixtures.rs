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
| `takeout-truncated.zip` | A tiny archive cut off halfway through. |
| `takeout-not-takeout.zip` | A zip of unrelated files, with no Takeout folder. |
| `takeout-path-traversal.zip` | An entry whose path leaves the archive. |
| `takeout-no-mail.zip` | A Takeout folder with only a Drive-like file. |
| `takeout-localized.zip` | A Takeout folder whose mail folder is not named Mail. The names are placeholders until a shape check of a real export. |
| `takeout-long-name.tgz` | A member whose GNU long name is 2 MiB, past the tar record cap. It compresses to a few KB. |
| `takeout-deep-path.tgz` | One mbox at a path of about 4,000 bytes, a long name inside the cap. |
| `takeout-zip64.zip` | The `tiny` profile with the zip64 record forced on every entry. GM-25. |
| `mbox-empty.zip` | The `empty` profile: an empty mbox, an empty contacts file, and no calendar. |
| `mbox-ten-senders.mbox` | A bare mbox of ten messages from ten domains, with CRLF line endings and full headers, for the mbox reader. GM-07. |
| `takeout-split-missing-part/` | `takeout-001.zip` and `takeout-003.zip`, with part 2 absent. |
| `takeout-split-part-elsewhere/` | Parts 1 and 3 in `here/`, and part 2 in `elsewhere/`. Picking part 1 names part 2 as missing. GM-01. |
| `takeout-split-two-exports/` | Two 3-part exports of the `tiny` profile, told apart by their seeded timestamps. Each part reads on its own export. GM-01. |
| `takeout-split-last-missing/` | Parts 1 and 2 of 3. Asserts nothing until the shape check confirms Takeout's part names. GM-01. |
| `scan-year-edge-tz.zip` | The D17 mailbox with Amazon's message dated `Wed, 31 Dec 2025 23:30:00 -0500`, 2026 in UTC. One year shows. GM-13. |
| `scan-list-unsubscribe-only.zip` | D17 plus one `list-only.test` message with only a mailto List-Unsubscribe. The mailto is offered. GM-13, GM-16. |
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

D27 `large` (`arc-cancel-late`), D29 `large` (`sweep-big-org`), and the 4.5 GB `arc-zip64` are not stored: `generate uplink d27-large`, `d29-large`, and `d27-zip64` write them.

An archive over 4 GB is not stored here. `takeout-zip64.zip` forces the zip64 record on a small file instead.

`cargo run -p freeorbit-testdata -- shape-check uplink <path>` prints folder paths, file names, counts, header names, charsets, encodings, and line endings. It does not print a header value. Read the output before sharing it.
";

/// Write the committed edge fixtures.
pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    let tiny = build(Profile::Tiny, DEFAULT_SEED);
    let full = zip_bytes(&tiny.files, DEFAULT_SEED)?;
    let cut = &full[..full.len() / 2];
    write_file(&dir.join("takeout-truncated.zip"), cut)?;
    write_file(
        &dir.join("takeout-not-takeout.zip"),
        &zip_bytes(&[("notes/hello.txt".into(), b"placeholder".to_vec())], 1)?,
    )?;
    write_file(
        &dir.join("takeout-path-traversal.zip"),
        &zip_bytes(&[("../../outside.txt".into(), b"no".to_vec())], 1)?,
    )?;
    write_file(
        &dir.join("takeout-no-mail.zip"),
        &zip_bytes(
            &[("Takeout/Drive/notes.txt".into(), b"placeholder".to_vec())],
            1,
        )?,
    )?;
    let mbox = b"\
From a@lane-and-co.test Mon Oct 28 00:00:00 2026\n\
From: Shop <a@lane-and-co.test>\n\
\n\
Hi\n"
        .to_vec();
    write_file(
        &dir.join("takeout-localized.zip"),
        &zip_bytes(&[("Takeout/Courrier/Boite.mbox".into(), mbox.clone())], 1)?,
    )?;
    write_file(
        &dir.join("takeout-zip64.zip"),
        &zip64_bytes(&tiny.files, DEFAULT_SEED)?,
    )?;
    let long = format!("Takeout/{}end", "a/".repeat(1024 * 1024));
    write_file(
        &dir.join("takeout-long-name.tgz"),
        &tgz_bytes(&[(long, b"no".to_vec())], 1)?,
    )?;
    let deep = format!("Takeout/Mail/{}All.mbox", "deep/".repeat(800));
    write_file(
        &dir.join("takeout-deep-path.tgz"),
        &tgz_bytes(&[(deep, mbox)], 1)?,
    )?;
    write_file(&dir.join("mbox-ten-senders.mbox"), &ten_senders())?;
    let empty = build(Profile::Empty, DEFAULT_SEED);
    write_file(
        &dir.join("mbox-empty.zip"),
        &zip_bytes(&empty.files, DEFAULT_SEED)?,
    )?;
    let split = dir.join("takeout-split-missing-part");
    std::fs::create_dir_all(&split).map_err(|err| err.to_string())?;
    let one = zip_bytes(&tiny.files, DEFAULT_SEED)?;
    write_file(&split.join("takeout-001.zip"), &one)?;
    write_file(&split.join("takeout-003.zip"), &one)?;
    write_split_variants(dir, &one)?;
    write_file(&dir.join("scan-year-edge-tz.zip"), &year_edge()?)?;
    let list_only = super::scan_mailbox::list_unsubscribe_only()?;
    write_file(
        &dir.join("scan-list-unsubscribe-only.zip"),
        &zip_bytes(&list_only.files, DEFAULT_SEED)?,
    )?;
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
    write_file(&dir.join("README.md"), FIXTURE_README.as_bytes())?;
    Ok(())
}

/// The split-archive fixtures beyond the missing middle part (GM-01). Each
/// part is the same small zip, since only the names and folders matter here.
fn write_split_variants(dir: &Path, part: &[u8]) -> Result<(), String> {
    let mkdir = |path: &Path| std::fs::create_dir_all(path).map_err(|err| err.to_string());
    let elsewhere = dir.join("takeout-split-part-elsewhere");
    mkdir(&elsewhere.join("here"))?;
    mkdir(&elsewhere.join("elsewhere"))?;
    write_file(&elsewhere.join("here/takeout-001.zip"), part)?;
    write_file(&elsewhere.join("here/takeout-003.zip"), part)?;
    write_file(&elsewhere.join("elsewhere/takeout-002.zip"), part)?;
    let two = dir.join("takeout-split-two-exports");
    mkdir(&two)?;
    for stamp in ["20261028T000000Z", "20261127T000000Z"] {
        for n in 1..=3 {
            write_file(&two.join(format!("takeout-{stamp}-00{n}.zip")), part)?;
        }
    }
    let last = dir.join("takeout-split-last-missing");
    mkdir(&last)?;
    write_file(&last.join("takeout-001.zip"), part)?;
    write_file(&last.join("takeout-002.zip"), part)?;
    Ok(())
}

/// D17 with Amazon's one message at 23:30 on 31 December in the sender's
/// zone, which is already the next year in UTC (GM-13).
fn year_edge() -> Result<Vec<u8>, String> {
    const AMAZON: &str = "Thu, 01 Jun 2023 00:00:00 +0000";
    const EDGE: &str = "Wed, 31 Dec 2025 23:30:00 -0500";
    let mut d17 = super::scan_mailbox::build();
    for (_, bytes) in &mut d17.files {
        let text = String::from_utf8(std::mem::take(bytes)).map_err(|err| err.to_string())?;
        if text.matches(AMAZON).count() > 1 {
            return Err("the D17 Amazon date is no longer unique".into());
        }
        *bytes = text.replace(AMAZON, EDGE).into_bytes();
    }
    zip_bytes(&d17.files, DEFAULT_SEED)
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
        let err = inspect_takeout(&dir.path().join("takeout-truncated.zip")).unwrap_err();
        assert!(err.contains("incomplete"), "{err}");
        let err = inspect_takeout(&dir.path().join("takeout-not-takeout.zip")).unwrap_err();
        assert!(err.contains("does not look like"), "{err}");
        let err = inspect_takeout(&dir.path().join("takeout-path-traversal.zip")).unwrap_err();
        assert!(err.contains("leaves its folder"), "{err}");
        let snap = inspect_takeout(&dir.path().join("takeout-no-mail.zip")).unwrap();
        assert_eq!(snap.messages, 0);
        assert_eq!(snap.missing, vec!["mail", "contacts", "calendars"]);
        let snap = inspect_takeout(&dir.path().join("takeout-localized.zip")).unwrap();
        assert_eq!(snap.messages, 0);
        assert!(snap.missing.iter().any(|item| item == "mail"));
        let snap = inspect_takeout(&dir.path().join("mbox-empty.zip")).unwrap();
        assert_eq!(snap.messages, 0);
        assert_eq!(snap.contacts, 0);
        assert!(snap.missing.iter().any(|item| item == "calendars"));
        let snap = inspect_takeout(&dir.path().join("takeout-zip64.zip")).unwrap();
        assert_eq!(snap.messages, counts(Profile::Tiny).messages);
        let split = dir
            .path()
            .join("takeout-split-missing-part/takeout-001.zip");
        let err = inspect_takeout(&split).unwrap_err();
        assert!(err.contains("Part 2 of 3 is missing"), "{err}");
        let elsewhere = dir
            .path()
            .join("takeout-split-part-elsewhere/here/takeout-001.zip");
        let err = inspect_takeout(&elsewhere).unwrap_err();
        assert!(err.contains("Part 2 of 3 is missing"), "{err}");
        let tiny = counts(Profile::Tiny).messages;
        let two = dir.path().join("takeout-split-two-exports");
        let one_part = inspect_takeout(&two.join("takeout-20261028T000000Z-001.zip"))
            .unwrap()
            .messages;
        let first = inspect_takeout(&two.join("takeout-20261028T000000Z-002.zip")).unwrap();
        assert_eq!(first.messages, one_part, "the second export is not read");
        assert_eq!(first.messages % tiny, 0);
        let edge = inspect_takeout(&dir.path().join("scan-year-edge-tz.zip")).unwrap();
        assert_eq!(edge.messages, 35);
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
            "takeout-truncated.zip",
            "takeout-not-takeout.zip",
            "takeout-path-traversal.zip",
            "takeout-no-mail.zip",
            "takeout-localized.zip",
            "takeout-zip64.zip",
            "takeout-long-name.tgz",
            "takeout-deep-path.tgz",
            "mbox-ten-senders.mbox",
            "mbox-empty.zip",
            "takeout-split-missing-part/takeout-001.zip",
            "takeout-split-missing-part/takeout-003.zip",
            "takeout-split-part-elsewhere/here/takeout-001.zip",
            "takeout-split-part-elsewhere/here/takeout-003.zip",
            "takeout-split-part-elsewhere/elsewhere/takeout-002.zip",
            "takeout-split-two-exports/takeout-20261028T000000Z-001.zip",
            "takeout-split-two-exports/takeout-20261127T000000Z-003.zip",
            "takeout-split-last-missing/takeout-001.zip",
            "takeout-split-last-missing/takeout-002.zip",
            "scan-year-edge-tz.zip",
            "scan-list-unsubscribe-only.zip",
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
        ) {
            let expected = std::fs::read(fresh.path().join(name)).unwrap();
            let got = std::fs::read(committed.join(name))
                .unwrap_or_else(|_| panic!("missing committed fixture {name}"));
            assert_eq!(got, expected, "{name} drifted from the fixture writer");
        }
    }
}
