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
