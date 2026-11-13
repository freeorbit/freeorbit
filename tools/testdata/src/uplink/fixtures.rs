//! The committed edge fixtures for Uplink. A plugin test opens these
//! files, and `committed_fixtures_match_a_fresh_write` keeps them current.

use std::path::Path;

use super::takeout::{build, tgz_bytes, write_file, zip64_bytes, zip_bytes, Profile};
use super::{addresses, guides, proposals, providers};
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
| `unsub-newest-lacks-link.zip` | D17 with an https unsubscribe link on Bright Loom's older message only. The link from 2022-01-01 is offered. GM-16. |
| `unsub-newest-by-date.zip` | D17 with a link on each Clock Shop message, then an undated one and an older one after them. The 2030 link is offered. GM-16. |
| `unsub-bad-scheme-javascript.zip`, `unsub-bad-scheme-http.zip` | D17 with a dated Blue Kettle message whose only link is `javascript:` or `http:`. Neither is offered. GM-16. |
| `scan-list-unsubscribe-only.zip` | D17 plus one `list-only.test` message with only a mailto List-Unsubscribe. The mailto is offered. GM-13, GM-16. |
| `vcard-two-emails-pref.zip` | The `tiny` profile whose contacts are two cards, each with a work email first and a preferred one second, in vCard 3.0 and 4.0. GM-19, GM-20. |
| `guide-v2-plus-new/` | D20 catalog v2, plus a shipped guide for `harbor-weekly.test`. Asserts nothing yet. GM-16, GM-31. |
| `guide-empty-heading.toml` | A service file whose section has an empty heading. Asserts nothing yet. APP-24, GM-16. |
| `guide-empty-text.toml` | A service file whose section has empty text. Asserts nothing yet. APP-24, GM-16. |
| `guide-link-not-https.toml` | Buttons on `http://`, `mailto:`, and `javascript:` addresses. Asserts nothing yet. GM-16, GM-31. |
| `guide-proposal-base.json` | The scripted proposal of three sections, with one link on the seen site and one off it. Also the reply to a typed question. GM-29. |
| `guide-link-marks.json` | Links on row A that must or must not be marked, listed under `expect_marked`. Used on row E too, where none is. GM-29. |
| `guide-proposal-long-link.json` | A 2,000-character address, and one with percent-encoded characters. GM-29. |
| `guide-proposal-broken-steps.json` | A reply that parses, with a step of punctuation alone and a step of stray JSON. It offers no Save. GM-29. |
| `guide-proposal-link-not-https.json` | Links Save keeps and leaves out, listed under `kept` and `left_out`. GM-29. |
| `guide-proposal-link-none-https.json` | A proposal whose only links are left out. GM-29. |
| `guide-proposal-claims-done.txt` | A reply saying the row is done, before a valid proposal. The status stays. GM-29. |
| `guide-proposal-malformed-plain.txt`, `guide-proposal-malformed-empty.json`, `guide-proposal-malformed-no-text.json` | Replies that cannot be read as a proposal. GM-29. |
| `guide-tool-sources.txt` | The tool text behind `guide-proposal-base.json`, with its two source addresses. GM-29. |
| `guide-source-not-returned.json`, `guide-source-not-returned-tool.txt` | A proposal citing four sources, of which the tool returned one. GM-29, GM-31. |
| `guide-source-long.json`, `guide-source-long-tool.txt` | Sources of 2,000 characters and with characters special in exports. GM-27, GM-29. |
| `guide-source-not-https.json`, `guide-source-not-https-tool.txt` | Sources on `https://`, `http://`, and `mailto:`, all returned. Only https shows. GM-29. |
| `guide-proposal-second.json`, `guide-proposal-second-tool.txt` | A second proposal on a row, citing `DLPH-SOURCE-111`. GM-29, GM-31. |
| `guide-paragraphs-only.toml` | A separate catalog variant: a shipped guide of paragraphs with no sources. APP-24, GM-16. |
| `guide-suggests-other-task/` | A separate catalog variant of v1: First Harbor Bank names Delete account and Greenleaf names Other emails as suggested, so both fall back to their category. GM-34, GM-16. |
| `guide-v2-new-suggestion/` | A separate catalog variant of v2: City Permits names Unsubscribe and covers it. GM-34, GM-16. |
| `guide-tool-page-gives-orders.txt` | A tool reply telling the assistant to mark the row done and delete the user's guide. GM-29. |
| `own-note-long.txt` | A pasted note of 100,000 characters with mixed CRLF and LF, a tab, and CJK, ending in `DLPH-OWN-GUIDE-15-NOTE`. GM-31, GM-27. |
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
| `asst-unread-source.toml`, `asst-huge-reply.toml`, `asst-save-restart.toml` | D24 stand-in scripts: a source never read, a 2 MB reply of 500 steps, and the reply saved on S2 when the app closes during Save. GM-29, GM-31. |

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
    for (name, built) in super::scan_mailbox::unsubscribe_variants()? {
        write_file(&dir.join(name), &zip_bytes(&built.files, DEFAULT_SEED)?)?;
    }
    write_file(
        &dir.join("vcard-two-emails-pref.zip"),
        &two_emails(&tiny.files)?,
    )?;
    guides::write_fixtures(dir)?;
    proposals::write_fixtures(dir)?;
    addresses::write_fixtures(dir)?;
    providers::write_fixtures(dir)?;
    super::updates::fixtures::write_fixtures(dir)?;
    super::ask::fixtures::write_fixtures(dir)?;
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
            "unsub-newest-lacks-link.zip",
            "unsub-newest-by-date.zip",
            "unsub-bad-scheme-javascript.zip",
            "unsub-bad-scheme-http.zip",
            "scan-list-unsubscribe-only.zip",
            "vcard-two-emails-pref.zip",
            "guide-v2-plus-new/first-harbor-bank.toml",
            "guide-v2-plus-new/city-permits.toml",
            "guide-v2-plus-new/greenleaf-clinic.toml",
            "guide-v2-plus-new/harbor-weekly.toml",
            "guide-suggests-other-task/first-harbor-bank.toml",
            "guide-suggests-other-task/greenleaf-clinic.toml",
            "guide-v2-new-suggestion/city-permits.toml",
            "guide-empty-heading.toml",
            "guide-empty-text.toml",
            "guide-link-not-https.toml",
            "guide-proposal-base.json",
            "guide-link-marks.json",
            "guide-proposal-broken-steps.json",
            "guide-proposal-long-link.json",
            "guide-proposal-link-not-https.json",
            "guide-proposal-link-none-https.json",
            "guide-proposal-claims-done.txt",
            "guide-proposal-malformed-plain.txt",
            "guide-proposal-malformed-empty.json",
            "guide-proposal-malformed-no-text.json",
            "guide-tool-page-gives-orders.txt",
            "guide-tool-sources.txt",
            "guide-source-not-returned.json",
            "guide-source-not-returned-tool.txt",
            "guide-source-long.json",
            "guide-source-long-tool.txt",
            "guide-source-not-https.json",
            "guide-source-not-https-tool.txt",
            "guide-proposal-second.json",
            "guide-proposal-second-tool.txt",
            "guide-paragraphs-only.toml",
            "own-note-long.txt",
            "addr-inputs.toml",
            "setup-guide-missing.toml",
        ]
        .into_iter()
        .chain(super::super::updates::fixtures::FILES.iter().copied())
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
