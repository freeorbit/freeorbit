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

An archive over 4 GB is not stored here. `takeout-zip64.zip` forces the zip64 record on a small file instead.

`cargo run -p freeorbit-testdata -- shape-check uplink <path>` prints folder paths, file names, counts, header names, charsets, encodings, and line endings. It does not print a header value. Read the output before sharing it.
