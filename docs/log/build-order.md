# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress: 19j next, waiting on the update host |
| [Uplink](build-order/uplink.md) | Done 2026-11-13, with the Guides tab | Done 2026-11-13, with the Guides tab | Done 2026-11-13, with the Guides tab | Not started 2026-11-14: its test-data redo is done (38a to 38e3); 38j, its app fixes, comes after 38f and 38g, then 37a |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | In progress 2026-11-14: its test-data redo is done (38f, 38f2); 38h, its app fixes, is next |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions](decisions/) and the frames. Each group's meaning is in [Status](../workflow/build-order.md#status).

### In progress

None.

### Waiting

None.

### Not started

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 38j. Uplink: story-check answers | GM-01, GM-03, GM-04, GM-07, GM-12, GM-13, GM-15, GM-16, GM-19 to GM-21, GM-23, GM-26, GM-27 to GM-30, GM-33 | Uplink | The built stories' lines 38a and 38c added (D-GM-083, D-GM-087 to D-GM-089, D-GM-102): unsubscribe links by instant and marked off-site, CSV rows, hand-over, what the assistant sees, app passwords without white space, no partial mail file, future dates, and no blank Tell message (D-GM-104).<br>• Six gaps the prune's tests pin as they are today, to fix with their tests: an IDN and its A-label make two rows; List-Post alone is not a list header; Google's own mail is proposed; a shared Message-ID copies once; an off-site unsubscribe link is refused, not marked; the newest unsubscribe mail is picked by day, not instant | None | Not started | 38c's data shows two gaps: the scan compares unsubscribe dates by day, and never offers an off-site link. 38d adds: the summary names the parts read, and app passwords lose spaces (D-GM-093, D-GM-095). Its data also shows: mail to myself makes a row, years are read in UTC not my zone, added rows sort by name not last, List-Post and Cc are not read, and plaintext IMAP is allowed on loopback. 38e adds D-GM-096 to D-GM-098: re-pick notes, Takeout notes on the IMAP door, Tell's own card and blank refusal, no Google proposals, Delete warnings. Its data also shows: turned-away messages are not retried, two messages sharing a Message-ID lose one, a filter's size rule is not shown, and backup and retire days come from the clock. 38e2 adds: folder names with non-ASCII characters are not sent in modified UTF-7, so the copy counts 0 (troubleshooting). 38e3 adds: Move's Copied status should be the frame's green check, not blue text. |
| 38g. Test data: App (T7) | APP-01 to APP-44 | App | A first test-data folder for the app, with the Claude stand-in rules moved from Uplink's core.md. | None | Not started | Waits on 38a, done; before 37a. |
| 38h. Downlink: story-check answers | DR-01 to DR-20 | Downlink | The acceptance lines 38a and 38f added (D-DR-032 to D-DR-037, D-DR-039 to D-DR-048): late, extensions, statuses, matching, export, removal, what the assistant sees, and Reword's placeholders, and 38f's choices (D-DR-043 to D-DR-048) and the prune's (D-DR-052 to D-DR-054): company matching, the skip list, moves, proof, undo, reopen, pasted replies, bracket blanks, kept complaint edits, no partial export, masked rights questions, and refusing an email with an empty label such as privacy@mosspike..test.<br>• Plugin calls 38f's data lacks: load a test company list, undo, a second reminder, a drafted ID reply kept before sending<br>• Then the tests 38f left for these behaviours | None | Not started | Chunk start checks which lines the built code already meets; waits on 38f's data. |
| 38i. App: story-check answers | APP-01, APP-07, APP-11, APP-13, APP-14, APP-18, APP-21, APP-24, APP-37 | App | The built stories' lines 38a added (D-APP-043 to D-APP-045, D-APP-047): no call before a switch, resume, folder moves, backups, http on my network, downloads, links, and hand-overs. | None | Not started | Chunk start checks which lines already hold; waits on 38g. APP-40 and APP-44 lines go with chunks 36 and 37a. |
| 37a. Claude in core | APP-44 | App | Claude in core and Settings: the key, Connect, spend by month, and the fixed web task plugins call, with a stand-in Claude in `tools/testdata` (D-APP-042, D-GM-075). | None: plain HTTPS with reqwest | Not started | Starts with one real call to check the web tools, structured outputs, and the search fee. |
| 37b. Guides tab | GM-35 to GM-38, GM-40, GM-16, GM-29 | Uplink | The Guides tab: Find new, the confirmation, runs with a cap, found guides on their services with Mine, Ours, and Found, and Review with bulk actions and the editor. Find and Check use Claude's web tools when Claude is the model. | None | Not started | Waits on 37a. GM-29 gains GM-37's domain and drop rules with Claude (D-GM-083). |
| 37c. Check existing | GM-39 | Uplink | Check existing: stale and flagged guides, checks that keep a matching guide, and flags. | None | Not started | Waits on 37b. |
| 37d. Shipped catalog | GM-41 | Uplink | Add to shipped catalog behind the dev-catalog feature, the catalog tool's removal (D-GM-064), and the Reorder icon (D-GM-069). | None | Not started | Waits on 37b. |
| 36. Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over the themes and preferences, Breeze as the first look, community looks and themes as checked data in the catalog, and the theme author's format and check. | None | Not started | Waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43, added 2026-11-08. The analysis and conventions are done (theming.md); 36a and 36b come first. |
| 19j. Update host | APP-38 | App | Copies a published release to the update host, feed last, and sets the update address and public key. | None | Not started | Waits on the host and on the repo going public. Last in the build order, after chunk 33 (2026-11-04). |

## Area details

Each area's History, its "Why this order", and its map are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
