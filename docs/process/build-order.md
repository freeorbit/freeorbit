# Build order

The order Step 4 builds the stories in, chunk by chunk. Each chunk ends with every check passing, ships one or more whole stories, and leaves pieces the next chunks reuse. Story IDs are from [app stories](../app/user-stories.md) and [Gmail stories](../plugins/degoogle-gmail/user-stories.md). How to run the checks is in [development.md](development.md).

## How the order was chosen

- **Shared before specific.** The shell, the catalog, and the plugin lifecycle come first. Every plugin needs them, and they produce the first ui-kit pieces.
- **A service is built with its first user.** The job runner arrives with the first long job (reading a Takeout archive), not on its own. The same goes for the settings store, the dialog, and the list-detail split.
- **Fewest outside dependencies first.** Inside Gmail, a part that needs only local data comes before one that needs a network library or a new mailbox. The scan and checklist need only the archive. Moving mail also needs the new mailbox, IMAP, and TLS.
- **Appearance with the settings page.** Light, dark, and the accent are part of chunk 6. They do not get a later chunk, and they do not redraw every screen. Plugin screens keep using the shared color tokens. Importing a theme is not a chunk yet.
- **AI last.** Every story works with AI off, so the opt-in and the plugin AI tools come after the journey is complete.
- **A new library is asked about at the start of its chunk**, as the rules require. The chunk lists the ones it is likely to need.
- **Test data with the chunk.** Each chunk adds the synthetic data its stories need, in `tools/testdata`: scenarios for new journey points, generator support for the spec's datasets, and fixtures the generator writes for edge cases. Tests and the app use that output. The process is in [test-data.md](test-data.md). Real personal data is never used.

## Dependency map

```mermaid
flowchart TD
  c1[1 Skeleton] --> c2[2 Shell and first run]
  c2 --> c3[3 Catalog and install]
  c3 --> c4[4 Turn off, uninstall, delete data]
  c3 --> c5[5 Journey state and plugin overview]
  c5 --> c6[6 Settings basics]
  c5 --> c7[7 Gmail choose a provider]
  c5 --> c8[8 Gmail Takeout archive and jobs]
  c6 --> c8
  c8 --> c9[9 Gmail scan]
  c9 --> c10[10 Gmail categories and order]
  c10 --> c11[11 Gmail checklist status]
  c11 --> c12[12 Gmail service guide]
  c7 --> c13[13 Gmail new mailbox setup]
  c13 --> c14[14 Gmail move mail, contacts, calendar]
  c8 --> c14
  c14 --> c15[15 Gmail forwarding and filters]
  c11 --> c16[16 Gmail notify contacts]
  c13 --> c16
  c12 --> c17[17 Gmail monitor and retire]
  c14 --> c17
  c6 --> c18[18 Gmail advanced doors]
  c14 --> c18
  c4 --> c19[19 Backup, updates, storage move]
  c17 --> c20[20 AI opt-in and plugin tools]
```

## Chunks

| Chunk | Stories | Reusable pieces it leaves | Likely new libraries |
| --- | --- | --- | --- |
| 1. Skeleton | none | Workspaces, plugin API, core storage and permissions, empty Gmail plugin, generated bindings. Done 2026-10-27. | Done |
| 2. Shell and first run | APP-01, APP-02 | Core settings store and an app-state command. ui-kit: Button, Pill, PageHeader, InfoRow, Shell sidebar with the Activity box and the "Assistant off" note. Launch routing: first run, or the catalog. | None |
| 3. Catalog and install | APP-03, APP-04 | ui-kit: list-detail split, selectable list row. The "what it will use" lines built from any manifest. Install records which optional AI tools were declined. Installed plugins appear in the sidebar. | None |
| 4. Turn off, uninstall, delete data | APP-06, APP-07, APP-08 | ui-kit: confirm dialog with the consequence on it. Core: delete a plugin's folder and its keychain entries, which means core keeps a list of the keys a plugin set. | None |
| 5. Journey state and plugin overview | APP-09, APP-10, APP-11 | Core: where each journey is (plugin, part, item), saved as the user moves. The resume offer at launch. ui-kit: overview block with status pill and "Suggested next". The Gmail overview with four blocks, all not started. | None |
| 6. Settings basics | APP-18 (show the folder only), APP-19, APP-22 | The settings page layout. Advanced mode as an app-state flag that plugin UIs read. "Read again" for the privacy promise. Appearance: Light or Dark, and one built-in accent, applied by swapping the shared color tokens so the shell and plugin UI follow. | None |
| 7. Gmail: choose a provider | GM-03, GM-04 | The Prepare part page with its step list. The provider list as data in `plugins/degoogle-gmail/data/`, with its snapshot date. A plugin row in SQLite for the pick. A scenario for the picked state. | None |
| 8. Gmail: Takeout archive and jobs | GM-01 and GM-02, reworded for Takeout, with GM-25 merged in | Core job runner with checkpoints, pause on quit, and resume. Activity box and block progress fed by jobs. Header-only reading of the mbox. Synthetic Takeout generator (mbox with labels, vCard, iCal, folder layout, zip and tgz) with size profiles, the first fixtures, and the shape-check script. | Archive reading (zip, tgz) and mail header parsing |
| 9. Gmail: scan | GM-13, APP-23 | Accounts part page with the scan tab. ui-kit: the step help strip from APP-23. Core: which steps the user hid, per plugin, kept across restarts. The strip is also added to the overview and the Prepare steps already built in chunks 5, 7, and 8. A second job type on the same runner. One row per organization from headers: known subjects, list headers, mail the user sent, and repeated senders. | None |
| 10. Gmail: categories and order | GM-14, GM-15 | Read the service files in `data/services/`. A hit on a domain or address names the service and sets its category. On a miss, one clear kind suggests Finance, Shopping, Subscriptions, or Newsletters, and otherwise the row stays Unsorted. The suggested order ranks Finance, Government, and Health ahead of Newsletters and Shopping. The user can move a service and reorder. The move is kept in SQLite and survives a plugin update. | None |
| 11. Gmail: checklist status | GM-17, GM-18, GM-27, GM-32 | Status rows, counts, and filters. Export to a file the user picks. A row can be marked with no guide. Whether a shipped guide existed stays no until chunk 12. The user can add a service by name, with no mail and no domains behind it, and remove one they added. The export says they added it. | The dialog plugin is already in the app from chunk 8. This chunk adds the save permission. |
| 12. Gmail: service guide | GM-16, GM-31, APP-24 | The open service shows the sections from its file, a paragraph or numbered steps, with any link buttons, the scan facts, and the domains and addresses seen in this archive. The user's own guide is those sections or one pasted note, kept in SQLite, with "Use our guide" to revert. A plugin update brings a newer file, keeps the status and the user's guide, and shows a note. The export gains the user's sections or note, marked as theirs, and does not add the address list. | `tauri-plugin-opener`, for http and https links only |
| 13. Gmail: new mailbox setup | GM-06, GM-24 | The setup step on Prepare. The guide for the picked provider, and the new address saved in the plugin database. | None |
| 14. Gmail: guided move and the check | GM-07, GM-08, GM-09, GM-10 | Move part page. The guided import for providers the plugin cannot write to (Proton, Tuta): the mail file from the archive with folders left out, the vCard file, and one iCal file per calendar, each saved where the user picks, with skip and exclude. The check step with a count the user types for the new side. | None |
| 14b. Gmail: IMAP copy | GM-07, GM-10 | The IMAP copy job per folder, with retry. The new mailbox password in the keychain, and the user-entered host approval. A fake IMAP and SMTP server for tests, and the keychain rule for test runs. The check step reads the new side over IMAP. | IMAP client, TLS, and a fake mail server for tests |
| 15. Gmail: forwarding and filters | GM-11, GM-12 | Guided-step pattern with a recorded choice. Labels from the mbox, filters from the archive settings. | None |
| 15b. App: every window size | APP-25 | Next, before chunk 16. The window can shrink to 800 by 560. One breakpoint in the ui-kit and `frame.css`: a narrower sidebar, part-page steps as a row above the open step, the overview in one column, list over detail, dialogs and the assistant panel inside the window, and no fixed width past the window. Applied to every app and Gmail screen built so far, and every frame rendered at both sizes. | None |
| 16. Gmail: notify contacts | GM-19, GM-20 | Recipient picker, editable template, send confirmation, per-recipient retry. | SMTP client |
| 17. Gmail: monitor and retire | GM-21, GM-22, GM-23 | Finish part page. Proposals from forwarded mail headers. The retire dialog. The journey marked finished. A proposed row can show a guide or a gap. | None beyond chunk 14 |
| 17b. App: Breeze restyle | None (a restyle, no story changes) | Next, before chunk 18. The look agreed on 2026-10-30, set out in [conventions.md](../design/conventions.md): classic KDE Breeze, Lucide icons, Noto Sans bundled, the sage palette retuned, one layer of cards. Tokens, `frame.css`, and `shell.js` first, with four sample frames for Ken. Then every frame re-rendered, then the ui-kit and the app. No backend change, no new function. | `lucide-react` |
| 18. Gmail: advanced doors | GM-26 | Gmail over IMAP with an app password, read-only, using the chunk 14 client. | None beyond chunk 14 |
| 19. Backup, updates, storage move | APP-05, APP-18 (move), APP-20, APP-21 | Encrypted backup archive and restore with migrations. Signed updates. Moving the data folder with jobs paused. | Archive encryption, Tauri updater |
| 20. AI opt-in and plugin tools | APP-12 to APP-17, GM-05, GM-28, GM-29, GM-30 | Assistant panel, runner detection and download, cloud confirm, plugin tool registration. GM-29 asks with the service name and its domains, returns a proposal of sections, and stores it only when the user saves it as their guide. The proposal does not mark the row done. | HTTP client for the local runner and cloud |

## Waiting on a decision

- **Chunk 7** was first built as a questionnaire. GM-03, GM-04, and GM-05 were revised the same day to a list of offerings and an explicit pick, and the page was rebuilt to match. It waits on review of that wording and the redrawn frames. See [Gmail open questions](../plugins/degoogle-gmail/open-questions.md). Chunk 8's Takeout wording was accepted on 2026-10-28.
- **Chunk 6.** The settings frame still describes advanced mode as showing "Takeout files". The page says each plugin defines its own technical options. The frame sentence changes with the story rewrite.
- **Chunk 6, appearance (APP-22).** The switch is in. The light values and the Blue, Violet, and Amber values are a draft in `packages/ui-kit/src/tokens.css`, for correction. See [app open questions](../app/open-questions.md).
- **The scan.** Accepted 2026-10-28. GM-13 finds an organization from headers, and GM-32 adds a service by name. The scan was built in chunk 9 on 2026-10-29. Adding a service by name was built in chunk 11 on 2026-10-29. Ken accepted `gm-accounts-scan` on 2026-10-29.
- **Accounts help.** Accepted 2026-10-28. GM-13, GM-14, GM-15, GM-16, GM-27, GM-28, GM-29, and GM-31 were revised, and the Accounts frames were drawn and accepted. Step help then became an app piece (APP-23) used on every Gmail step. Ken accepted that wording and the redrawn overview, Prepare, Move, and Finish frames the same day.
- **Categorization and guides.** Ken accepted the Step 1 wording on 2026-10-29. Ken accepted the redrawn Accounts frames the same day. The architecture and the chunk 10, 11, 12, and 20 rows were brought in line with that wording the same day. Ken accepted the test-data refresh's proposed rules the same day. Chunk 10 and chunk 11 were built the same day. Chunk 12 is the next build.
- **Reorder and change category.** GM-14 and GM-15 let the user move a service and reorder, but no frame showed how. Ken chose a reorder mode from the list toolbar and a category menu from the "Change category" link on 2026-10-29. Ken accepted `gm-accounts-reorder` the same day, and chunk 10 was built to it.
- **Chunk 11.** Built 2026-10-29. Ken answered GM-32 and GM-27 that day ([decisions](../decisions.md)) and accepted the bordered groups, the add link, `gm-accounts-added`, and `gm-confirm-remove-service`. The other Accounts lists were redrawn to match. An added service shows "You added this. There is no mail behind it." where the scan facts go. The facts box and the guide for scanned services are chunk 12.
- **Chunk 12.** Ken answered the guide drift on 2026-10-29 ([decisions](../decisions.md)): steps in a section, a count on a collapsed section, View in place, the kinds on the facts line, the opener, and the storage and export choices. `gm-accounts-edit-guide` was drawn that day, and Ken accepted it the same day. He also chose a line under the user's own sections that says the guide is theirs, and `gm-accounts-own-guide` was redrawn with it.
- **Chunk 13.** Ken chose to draw the setup frames before building, and to save the guide and the address only ([decisions](../decisions.md)). The password, the user-entered host approval, the fake mail server, and the keychain rule wait until chunk 14. `gm-prepare-setup`, `gm-prepare-setup-refused`, and `gm-prepare-own-domain` were redrawn, and Ken accepted them on 2026-10-29.
- **Chunk 14.** The chunk-start check found that `gm-move` showed an IMAP copy to Proton, which the architecture guides to Proton's own import, and that the folder choice, the guided import, contacts, calendar, and the check had no frame. Ken split the chunk on 2026-10-29: 14 is the guided path and the check, with no new libraries, and 14b is the IMAP copy. The frames are drawn first. For a provider the plugin cannot read, the user types the new-side count ([decisions](../decisions.md)).
- **Real provider testing.** Deferred on 2026-10-30 until the other Gmail stories are built. Chunks 13, 14, and 14b pass on synthetic data and GreenMail. The checklist is in the Gmail [open questions](../plugins/degoogle-gmail/open-questions.md#testing-with-real-providers-deferred).

## Status

| Chunk | Status |
| --- | --- |
| 1. Skeleton | Done (2026-10-27) |
| 2. Shell and first run | Done (2026-10-28) |
| 3. Catalog and install | Done (2026-10-28) |
| 4. Turn off, uninstall, delete data | Done (2026-10-28) |
| 5. Journey state and plugin overview | Done (2026-10-28) |
| 6. Settings basics | Done (2026-10-28) |
| Test data process | Done (2026-10-28). [test-data.md](test-data.md), `tools/testdata` with the first scenarios. The Gmail rules are reviewed. The Gmail spec awaits review. On 2026-10-29 the tool became the only writer, and each spec carries a date and a fingerprint the generator must match. |
| 7. Gmail: choose a provider | Built 2026-10-28 as the provider list and pick, after the stories were revised. Awaits review. |
| 8. Gmail: Takeout archive and jobs | Built 2026-10-28. |
| 9. Gmail: scan | Built 2026-10-29. Header scan and step help. |
| 10. Gmail: categories and order | Built 2026-10-29. Catalog hits, kind suggestions, and a suggested order the user can change. The checklist was brought in line with `gm-accounts` the same day. Reordering and the category menu were not drawn, so `gm-accounts-reorder` was drawn, Ken accepted it, and reorder mode and the category menu were built to it the same day. A group move skips groups with no services, since those are not on screen. |
| 11. Gmail: checklist status | Done (2026-10-29). Status, counts, and filters from `gm-accounts`, with bordered groups that collapse. A row with no guide can still be marked. Adding a service by name and removing one, from `gm-accounts-added` and `gm-confirm-remove-service`. Export to Markdown or CSV in advanced mode. The export's shipped-guide column reads the catalog. |
| 12. Gmail: service guide | Built 2026-10-29. Sections with paragraphs or steps, link buttons that open in the browser, the facts line, the user's own sections or note, "Our guide was updated" with View and Use our guide, the export of the user's guides, and the editor from `gm-accounts-edit-guide`. |
| 13. Gmail: new mailbox setup | Built 2026-10-29. The setup step on Prepare from `gm-prepare-setup`, `gm-prepare-setup-refused`, and `gm-prepare-own-domain`: the provider's signup page, the address check, the kept address with Change, the note after a re-pick, and the overview line. Scenarios `gmail-setup-paused` and `gmail-advanced-own-domain`, the `addr-inputs` and `setup-guide-missing` fixtures, and the D12 Base providers with setup markers. |
| 14. Gmail: guided move and the check | Frames drawn 2026-10-29: `gm-move-guided`, `gm-move-contacts`, `gm-move-calendar`, and `gm-move-check`. `gm-move` and the running and waiting overviews were repointed to Fastmail for 14b, and `gm-overview-guided` was added. Accepted 2026-10-30. Built 2026-10-30: the Move page with Mail, Contacts, Calendar, and the check, save targets in core, the folder sets and calendars from the archive read, three save jobs with pause and resume, the typed count with accept, and the overview Move block. Scenario `gmail-move-ready`. |
| 14b. Gmail: IMAP copy | Built 2026-10-30 to `gm-move-connect`, `gm-move-connect-refused`, `gm-move-imap-ready`, `gm-move`, and `gm-move-check-imap`. Approved hosts and test-folder keychain names in core. The IMAP client on async-imap and rustls, the copy job with pause, resume, failed folders, and a retry that adds only what is missing, and the check read from the server. GreenMail in Podman for tests, with a proxy for a dropped connection. Scenario `gmail-move-imap-ready`. |
| 15. Gmail: forwarding and filters | Built 2026-10-30 to `gm-move-forward`, `gm-move-forward-on` (redrawn so the choice reads as recorded), `gm-move-filters`, and `gm-move-filters-none`. Forwarding records each step the user says they did in Gmail, the copy choice, and turning it off. Filters are read from the archive's Gmail filter file with quick-xml, labels from the mail, and each row is marked recreate or ignore. The generator writes the D05 filters into every archive with mail. |
| 15b. App: every window size | Built 2026-10-30. Ken accepted APP-25 the same day. The window shrinks to 800 by 560. One breakpoint at 1100 wide in the ui-kit tokens and `frame.css`. New ui-kit pieces `PartLayout` (Prepare and Move) and `BlockGrid` (the overview), and list-detail stacks. Every frame renders at both sizes, and `tools/design/check.mjs` finds nothing past the window or cut off in any of them. The app was checked at 800 by 560 on the overview, Prepare, Move, Accounts, Settings, and the catalog. |
| 16. Gmail: notify contacts | Built 2026-10-30 to `gm-accounts-tell`, `gm-accounts-tell-confirm`, `gm-accounts-tell-sent`, and `gm-accounts-tell-guided`, with the narrow layout fixed. Contacts and the user's own Gmail address come from the archive read. Picks and the edited message are kept. Sending is one message each over SMTP with lettre, with per-person results and a retry of the failed. Proton and Tuta get copy buttons and "I sent it". The test data was refreshed for the changed GM-20. |
| 17. Gmail: monitor and retire | Built 2026-10-30 to `gm-finish`, `gm-finish-watch`, `gm-finish-watch-takeout`, `gm-finish-backup`, `gm-confirm-skip-backup`, `gm-finish-retire-waiting`, `gm-confirm-retire`, and `gm-finish-done`. The watch reads the headers of mail Gmail forwards to the new mailbox over the Move copy's sign-in, at launch and every 15 minutes while the app is open. Where that mailbox cannot be read, a newer Takeout is read for senders newer than the Prepare archive, under its own file key, and the Prepare archive and the move are untouched. An accepted proposal is a To do row with its domains, so the catalog still names it. The backup is marked or skipped, Retire waits for it, and either choice finishes the journey. The test data was refreshed for the changed GM-21 and GM-23. |
| 17b. App: Breeze restyle | In progress. Started 2026-10-30. The frames are done: Ken accepted the four samples, and all 53 frames are on the Breeze pieces, rendered at both sizes, and pass `check.mjs`. The app is restyled too: the ui-kit has `Icon` (one Lucide icon per concept), `Status`, `GroupBox`, and `FormRow`; `PageHeader` is the toolbar strip with the path; the shell has the Places sidebar and the job status bar; Settings uses the form layout; part steps and overview blocks carry a state and an icon. Noto Sans is bundled with `@fontsource/noto-sans`, and Blue is the fresh-install accent. Checked in the app at 1280 by 800 and 800 by 560. Next: the chunk-end review and the commit. |
| 18 to 20 | Not started |
