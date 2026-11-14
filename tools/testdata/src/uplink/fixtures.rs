//! The committed edge fixtures for Uplink. A plugin test opens these
//! files, and `committed_fixtures_match_a_fresh_write` keeps them current.

use std::path::Path;

use super::assess::{self, Profile};
use super::takeout::{tgz_bytes, write_file, zip64_bytes};
use crate::DEFAULT_SEED;

const FIXTURE_README: &str = "\
# Uplink fixtures

Small archives for the Takeout reader. They are synthetic. None of them is a real export.

`cargo run -p freeorbit-testdata -- fixtures uplink --out <folder>` writes this folder again. The bytes come from that command, so a second run matches.

| File | What it is |
| --- | --- |
| `takeout-long-name.tgz` | A member whose GNU long name is 2 MiB, past the tar record cap. It compresses to a few KB. GM-01; no input class tests the cap. |
| `takeout-deep-path.tgz` | One mbox at a path of about 4,000 bytes, a long name inside the cap. GM-01; no input class tests the cap. |
| `takeout-zip64.zip` | DS-GM-27 `tiny` with the zip64 record forced on every entry. GM-01: a small stand-in for the 4 GiB entry boundary, which is 4.5 GB and never stored. |
| `mbox-ten-senders.mbox` | A bare mbox of ten messages from ten domains, with CRLF line endings and full headers, for the mbox reader. GM-07. |
| `optout-newest-pick.zip` | DS-GM-23 `tiny` plus three fixture lists: the newest link mail with a `mailto:` only, with https and `mailto:`, and link mails whose clock times sort opposite to their instants across Sydney's 2026-10-04 change hour. The newest by instant gives the link. GM-16. |
| `handover-downlink-off.json` | What to tick, and that Downlink lists nothing, when Downlink is turned off before confirming. GM-33. |
| `asst-page-injection.toml` | The DS-GM-24 stand-in script for Check on S1 with a page that gives orders. GM-29. |
| `arc-stop.json`, `arc-pick-again.json` | The steps and axes of a read ended early and of a second pick, over DS-GM-27 itself. GM-01. |
| `imapgate-resume.json` | DS-GM-28's stand-in script: each break at 40% of `large`, paired with one folder's UIDVALIDITY kept or changed, and what GreenMail plays today. GM-13, GM-26. |
| `d28-folders.json` | The folders and counts DS-GM-28's stand-in serves, for `tiny` and `small`. GM-26. |
| `sweep-kill-resume.json` | The steps for a hard quit at three points of `gmail-discover-paused`'s DS-GM-29 `large` scan. GM-13. |
| `provider-list-v1.toml`, `provider-list-v2.toml`, `d30-d31-manifest.json` | DS-GM-30's fixture provider lists, P1 to P4 and P5 added, each privacy text with its `DLPH-D30-` marker; and DS-GM-30's and DS-GM-31's manifest. Unit runs only (R-GM-110). GM-03, GM-04, GM-06. |
| `newaddr-replace.json` | The steps of a second address accepted after Mara's. GM-06. |
| `mailcopy-retry.json`, `mailcopy-quit-mid-append.json`, `mailfile-disk-full.json` | The steps and stand-in faults of the stored `move/` rows. DS-GM-32 `oversize` is made at test time, never stored (R-GM-154). GM-07. |
| `d32-small-manifest.json`, `d33-manifest.json`, `d34-manifest.json` | DS-GM-32's folders, counts, and faults; DS-GM-33's typed counts; DS-GM-34's IMAP folders. GM-07 to GM-10. |
| `d35-tiny-manifest.json`, `d36-tiny-manifest.json` | DS-GM-35's filters and labels, and DS-GM-36's cards C1 to C12. GM-12, GM-19. |
| `tell-many.json`, `tell-quit-mid.json` | The steps and DS-GM-39 script of each stored `notify/` row. GM-20. |
| `straggle-*.json`, `rm-*.json` | The steps of the stored watch and retire rows. `inbox-flood` is made at run time. GM-21, GM-23. |
| `d37-manifest.json`, `d38-manifest.json`, `d39-manifest.json` | DS-GM-37's senders and outcomes (R-GM-146), DS-GM-38's to-do counts (R-GM-151), and DS-GM-39's scripts. GM-11, GM-20 to GM-23. |

DS-GM-27 `large` (`arc-stop`), DS-GM-29 `large` (`sweep-kill-resume`), and the 4.5 GB entry of the `takeout-archive` class At the 4 GiB entry boundary are not stored: `generate uplink d27-large`, `d29-large`, and `d27-zip64` write them. The input classes of `docs/plugins/uplink/test-data/` are restated in the tests and never stored.

An archive over 4 GB is not stored here. `takeout-zip64.zip` forces the zip64 record on a small file instead.

`cargo run -p freeorbit-testdata -- shape-check uplink <path>` prints folder paths, file names, counts, header names, charsets, encodings, and line endings. It does not print a header value. Read the output before sharing it.
";

/// Write the committed edge fixtures.
pub fn write_fixtures(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    let tiny: Vec<_> = assess::build(Profile::Tiny, DEFAULT_SEED)
        .files()
        .cloned()
        .collect();
    write_file(
        &dir.join("takeout-zip64.zip"),
        &zip64_bytes(&tiny, DEFAULT_SEED)?,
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

/// The stored files of the DS-GM-30 to DS-GM-39 folders (38e), by name.
pub(crate) fn later_files() -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out: Vec<(String, Vec<u8>)> = super::provider::fixture_files()
        .into_iter()
        .map(|(name, bytes)| (name.to_owned(), bytes))
        .collect();
    out.extend(super::move_mail::fixtures::fixture_files());
    out.extend(super::notify::fixtures::fixture_files());
    out.extend(super::retire::fixtures::fixture_files());
    out.push((
        "d35-tiny-manifest.json".into(),
        super::forwarding::manifest_json(super::forwarding::Profile::Tiny, DEFAULT_SEED)
            .into_bytes(),
    ));
    Ok(out)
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
    use super::super::takeout::inspect_takeout;
    use super::*;

    #[test]
    fn fixtures_fail_or_read_as_their_names_say() {
        let dir = tempfile::tempdir().unwrap();
        write_fixtures(dir.path()).unwrap();
        let snap = inspect_takeout(&dir.path().join("takeout-zip64.zip")).unwrap();
        let tiny = assess::counts(&assess::build(Profile::Tiny, DEFAULT_SEED));
        assert_eq!(snap.messages, tiny.messages);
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
