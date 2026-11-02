//! The committed edge fixtures for De-Google Gmail. A plugin test opens these
//! files, and `committed_fixtures_match_a_fresh_write` keeps them current.

use std::path::Path;

use super::takeout::{build, tgz_bytes, write_file, zip64_bytes, zip_bytes, Profile};
use super::{addresses, guides, proposals, providers};
use crate::DEFAULT_SEED;

const FIXTURE_README: &str = "\
# De-Google Gmail fixtures

Small archives for the Takeout reader. They are synthetic. None of them is a real export.

`cargo run -p dealphabet-testdata -- fixtures degoogle-gmail --out <folder>` writes this folder again. The bytes come from that command, so a second run matches.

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
| `guide-tool-page-gives-orders.txt` | A tool reply telling the assistant to mark the row done and delete the user's guide. GM-29. |
| `own-note-long.txt` | A pasted note of 100,000 characters with mixed CRLF and LF, a tab, and CJK, ending in `DLPH-OWN-GUIDE-15-NOTE`. GM-31, GM-27. |
| `addr-inputs.toml` | D13 and the `addr-own` inputs, each listed as accepted or refused by the new-address check. GM-06, GM-24. |
| `setup-guide-missing.toml` | A provider snapshot whose one provider has no setup guide. No verdict yet, so it asserts only that the parser refuses it. GM-06. |

An archive over 4 GB is not stored here. `takeout-zip64.zip` forces the zip64 record on a small file instead.

`cargo run -p dealphabet-testdata -- shape-check degoogle-gmail <path>` prints folder paths, file names, counts, header names, charsets, encodings, and line endings. It does not print a header value. Read the output before sharing it.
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
    guides::write_fixtures(dir)?;
    proposals::write_fixtures(dir)?;
    addresses::write_fixtures(dir)?;
    providers::write_fixtures(dir)?;
    write_file(&dir.join("README.md"), FIXTURE_README.as_bytes())?;
    Ok(())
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
    }

    #[test]
    fn committed_fixtures_match_a_fresh_write() {
        let committed = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/degoogle-gmail");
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
            "guide-v2-plus-new/first-harbor-bank.toml",
            "guide-v2-plus-new/city-permits.toml",
            "guide-v2-plus-new/greenleaf-clinic.toml",
            "guide-v2-plus-new/harbor-weekly.toml",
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
        ] {
            let expected = std::fs::read(fresh.path().join(name)).unwrap();
            let got = std::fs::read(committed.join(name))
                .unwrap_or_else(|_| panic!("missing committed fixture {name}"));
            assert_eq!(got, expected, "{name} drifted from the fixture writer");
        }
    }
}
