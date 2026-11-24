# Review findings

Last reviewed: c577296a on 2026-11-24, diff, plus uncommitted changes.
Deep reviewed: db1356d9 on 2026-11-23.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `c577296a..` and uncommitted | 2026-11-24 | diff |
| `735f4abf..e6aecfa3` and uncommitted | 2026-11-24 | diff |

Rubric: [code-standards.md](../../workflow/code-standards.md). Process: the `code-review-ledger` skill.

Findings from the `code-reviewer` agent, with Ken's verdict on each one. Only the skill writes this file. A finding keeps its ID for good.

Three groups, by what is left to do:

- **Open**: still needs work. Statuses proposed, accepted, deferred.
- **Fixed, waiting for review**: the fix is in, and the next review checks it is gone. Status fixed. The review moves it to Closed as verified, or back to Open as accepted if it is still there.
- **Closed**: nothing left to do, kept so it is not raised again. Statuses verified, rejected, accepted-risk, superseded. Its row and its details are in [review-findings-closed.md](closed.md), so this file holds only what is left to do. Prefixes: `SEC-` code security, `DEP-` dependency advisory, `ARCH-` boundary or dependency rule, `MOD-` modularity and size, `NAME-` naming, `CMT-` comments, `STD-` a proposed standard.

## Summary

### Open

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [PERF-073](#perf-073) | Low | deferred | WindowedRows measures the page after every render | packages/ui-kit/src/layout/WindowedRows/WindowedRows.tsx:49 |
| [MOD-262](#mod-262) | Low | deferred | Uplink's Prepare is 114 lines and wires the archive actions twice | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:45 |
| [NAME-024](#name-024) | Low | deferred | Choices names both a ui-kit piece and Move's table of ticks | plugins/uplink/ui/src/pages/move/MoveItemStep.tsx:214 |
| [MOD-307](#mod-307) | Low | deferred | Downlink copies a labelled form row between two pages, beside FormRow | plugins/downlink/ui/src/pages/prepare/Companies.module.css:122 |
| [MOD-306](#mod-306) | Low | deferred | The numbered step row is written in three files and two stylesheets | plugins/uplink/ui/src/pages/move/MoveItemStep.tsx:188 |
| [UI-033](#ui-033) | Low | deferred | Four panes are blank while loading or cannot retry a failed load | plugins/downlink/ui/src/pages/requests/Requests.tsx:143 |
| [PERF-072](#perf-072) | Low | deferred | Add a company calls the backend on every keystroke | plugins/downlink/ui/src/pages/prepare/AddCompany.tsx:40 |
| [PERF-071](#perf-071) | Low | deferred | A tick in the hand-over dialog redraws every item | apps/desktop/src/shell/HandoverDialog.tsx:61 |
| [PERF-070](#perf-070) | Low | deferred | A change to one request redraws all Requests rows | plugins/downlink/ui/src/pages/requests/Requests.tsx:92 |
| [PERF-068](#perf-068) | Low | deferred | Review redraws and regroups every found guide on one tick | plugins/uplink/ui/src/pages/accounts/guides/Review.tsx:197 |
| [PERF-067](#perf-067) | Low | deferred | Scan's found list redraws every service for each progress report | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:131 |
| [UI-022](#ui-022) | Low | deferred | Prepare's chosen-files list draws its own framed table and ! badge | plugins/uplink/ui/src/pages/prepare/ChosenFiles.module.css:2 |
| [MOD-295](#mod-295) | Low | deferred | ChosenFiles' stylesheet holds BringTakeout's and Prepare's styles, exported as chosenStyles | plugins/uplink/ui/src/pages/prepare/ChosenFiles.tsx:86 |
| [MOD-293](#mod-293) | Low | deferred | styles.input is named in two forms and no rule defines it | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.tsx |
| [UI-025](#ui-025) | Low | deferred | Tell results: the failed count sits mid-row, not beside the sent count | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.module.css |
| [NAME-023](#name-023) | Low | deferred | Progress names three different things in Uplink's UI | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.tsx:21 |
| [MOD-290](#mod-290) | Low | deferred | Downlink's Ways is 114 lines and changed since MOD-206 left it for its next change | plugins/downlink/ui/src/pages/requests/send/Ways.tsx:33 |
| [MOD-289](#mod-289) | Low | deferred | Two request builders for Claude's /v1/messages | crates/core/src/ai/claude/client.rs:55 |
| [MOD-288](#mod-288) | Low | deferred | A finished Gmail read adds Unread to the labels in two places | plugins/uplink/backend/src/gmail_imap/mod.rs:534 |
| [MOD-287](#mod-287) | Low | deferred | read_folders is 134 lines | plugins/uplink/backend/src/gmail_imap/mod.rs:374 |
| [PERF-062](#perf-062) | Low | deferred | A finished Gmail read writes every message a second time, one insert each, under the plugin's lock | plugins/uplink/backend/src/gmail_imap/mod.rs:532 |
| [MOD-279](#mod-279) | Low | deferred | specta_builder is 201 lines | apps/desktop/src-tauri/src/lib.rs |
| [MOD-274](#mod-274) | Low | deferred | Resuming by UIDVALIDITY and last UID is written twice, and resumes differently | plugins/uplink/backend/src/gmail_imap/mod.rs:365 |
| [MOD-271](#mod-271) | Low | deferred | Uplink keeps one-line forwarders that only convert a store's error | plugins/uplink/backend/src/finish/watch/kept.rs:73 |
| [PERF-057](#perf-057) | Low | deferred | Each Claude round and chat question builds a new HTTP client and connection | crates/core/src/ai/claude/client.rs:61 |
| [MOD-266](#mod-266) | Low | deferred | mark_value is 89 lines and both refuses and builds the value | plugins/downlink/backend/src/requests/mod.rs:400 |
| [ERR-082](#err-082) | Low | deferred | Downlink's mark checks a read view, then writes in a separate lock | plugins/downlink/backend/src/requests/mod.rs:248 |
| [PERF-046](#perf-046) | Low | deferred | Gmail sign-in and the copy's count send one STATUS per folder | plugins/uplink/backend/src/gmail_imap/mod.rs:260 |
| [PERF-045](#perf-045) | Low | deferred | The scan works out every seen host's organization again for each key a message counts toward | plugins/uplink/backend/src/services/scan/organizations/mod.rs:100 |
| [NAME-020](#name-020) | Low | deferred | Core and the shell still call a web task a task | crates/core/src/ai/claude/task.rs:37 |
| [MOD-249](#mod-249) | Low | deferred | Ten more changed components are over 100 lines | apps/desktop/src/shell/assistant/AssistantPanel.tsx:124 |
| [CMT-024](#cmt-024) | Low | accepted | Two comments describe the wrong thing | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.module.css:11 |
| [NAME-012](#name-012) | Low | accepted | The index's decisions rows gave the closed folder as a repo path | kit lib/index.mjs logRows |
| [MOD-237](#mod-237) | Low | deferred | Three Uplink test-data tests run past 100 lines, checking many states in turn | plugins/uplink/tools/testdata/src/move_mail/tests.rs:388 |
| [E2E-046](#e2e-046) | Info | deferred | A localized Takeout is read as having no mail | uplink-prepare |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [ERR-089](#err-089) | Low | fixed | A failed tick's undo is wired by a ref set during render | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:89 |
| [PERF-064](#perf-064) | High | fixed | Searching contacts remounts the rows, whose keys hold the filtered position | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.tsx:217 |
| [PERF-063](#perf-063) | High | fixed | One tick redraws every row of Tell's contacts and Find new | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.tsx:473 |
| [MOD-308](#mod-308) | Low | fixed | Tell's Pick all is decided twice, by withPicks and by pick_all | plugins/uplink/ui/src/pages/accounts/tell/tellParts.ts:30 |
| [ERR-088](#err-088) | Low | fixed | A read that started before a tick's write can undo the tick for up to half a second | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:83 |
| [PERF-069](#perf-069) | Low | fixed | The checklist sets up its scroll fade again on every render | plugins/uplink/ui/src/pages/accounts/checklist/Checklist.tsx:157 |
| [PERF-066](#perf-066) | Low | fixed | One contact pick reads and sends the whole Tell state twice | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:32 |
| [PERF-065](#perf-065) | Low | fixed | Typing the message or subject walks every contact | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:58 |
| [DEP-026](#dep-026) | Low | fixed | cookie 0.18.2 has a nonce-reuse advisory, fixed in 0.18.3 | RUSTSEC-2026-0594 |
| [MOD-305](#mod-305) | Low | fixed | Move and useTell are over 100 lines | plugins/uplink/ui/src/pages/move/Move.tsx:31 |
| [UI-032](#ui-032) | Medium | fixed | Accounts shows an unknown scan state as Nothing to scan yet | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:36 |
| [ERR-086](#err-086) | Medium | fixed | A page's read error and action error share one slot | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:251 |
| [ERR-085](#err-085) | Medium | fixed | A failed Send shows no error | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:120 |
| [ERR-084](#err-084) | Medium | fixed | Tell more people is undone by the next read while anyone has failed | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:72 |
| [UI-031](#ui-031) | Medium | fixed | Retry confirms only the failed count and emails everyone still to tell | plugins/uplink/ui/src/pages/accounts/tell/TellResults.tsx:135 |
| [MOD-304](#mod-304) | Low | fixed | Native checkbox styles are left on three pages that use the ui-kit's Checkbox | plugins/uplink/ui/src/pages/move/MoveSteps.module.css:88 |
| [CMT-080](#cmt-080) | Low | fixed | project-structure's ui-kit and design-tool lists lack pieces and tools | docs/app/project-structure.md:148 |
| [MOD-303](#mod-303) | Low | fixed | The stale-frame check walks the frames folder itself | tools/design/frame-markup.mjs:133 |
| [TEST-057](#test-057) | Low | fixed | The gallery's fit-the-window limit is not in pnpm check | tools/design/kit-pieces.mjs:167 |
| [ERR-087](#err-087) | Low | fixed | design:snapshots --show can pair a change with an older run's picture | tools/design/snapshots.mjs:173 |
| [MOD-302](#mod-302) | Medium | fixed | A style change puts every screen on the deep list through the generated stylesheets | tools/design/screen-scope.mjs:28 |
| [MOD-301](#mod-301) | Info | fixed | The inside focus ring is the same calc in five styles | packages/ui-kit/src/content/ListGroup/ListGroup.module.css:49 |

## Open

### PERF-073

**WindowedRows measures the page after every render**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-LAYOUT |
| Found | 2026-11-24 |
| Evidence | useRowWindow's layout effect has no dependency list: each render reads getComputedStyle up the tree, getBoundingClientRect twice, and scrollTop, forcing a layout. |
| Why it matters | One forced layout a render of each long list; at 5,000 contacts a tick still shows in 5 to 20 ms, but every future list pays it. |
| Suggestion | Measure again only when the count changes or a ResizeObserver on the scroll box fires. |
| Decision | Defer to 39e2, where the piece is reworked, 2026-11-24. |

### MOD-262

**Uplink's Prepare is 114 lines and wires the archive actions twice**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-23: still holds, now 121 lines (Prepare.tsx:45). 2026-11-24, 39d light review: Prepare is now 120 lines (structure.txt, Prepare.tsx:44); 39d's change made it 3 lines shorter, the growth came before. |
| Found | 2026-11-21 |
| Evidence | Lines 104-126 pass onChoose, onRead and onForget to BringMail and again as `actions` to Bring; lines 103-154 are a four-step switch. |
| Why it matters | A new archive action is wired in two places, and one body holds header, aside and four steps. |
| Suggestion | Pass `archive` once; move the step switch into a PrepareStep component. |
| Decision | Keep deferred, 2026-11-24. |

### NAME-024

**Choices names both a ui-kit piece and Move's table of ticks**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Found | 2026-11-23 |
| Evidence | Move exports Choices, as the ui-kit does. |
| Why it matters | An import of Choices in Uplink means one of two things. |
| Suggestion | Rename Move's to IncludeTable. |
| Decision | Defer to the next chunk that changes its page, 2026-11-23. |

### MOD-307

**Downlink copies a labelled form row between two pages, beside FormRow**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-SHARE |
| Found | 2026-11-23 |
| Evidence | formRow, formLabel, and formField here and in Requests.module.css:225, with other widths. |
| Why it matters | The copies do not follow a change to the piece. |
| Suggestion | Give FormRow htmlFor and the width it lacks. |
| Decision | Defer to the next chunk that changes its page, 2026-11-23. |

### MOD-306

**The numbered step row is written in three files and two stylesheets**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Found | 2026-11-23 |
| Evidence | NumberedStep, Setup.tsx:57, and Followup.tsx:73, with `.step` and `.body` copied. |
| Why it matters | A change to a numbered step is made in each copy. |
| Suggestion | One piece, in Uplink's parts or the ui-kit. |
| Decision | Defer to the next chunk that changes its page, 2026-11-23. |

### UI-033

**Four panes are blank while loading or cannot retry a failed load**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-UI |
| Found | 2026-11-23 |
| Evidence | Requests, Finish, Prepare's providers, and the assistant panel. Gap 45 left the blank ones out of 39c (Ken, 2026-11-22); the retry half is new. |
| Why it matters | Requests and the providers can be left only by leaving the page. |
| Suggestion | Use the loading Placeholder, and LoadFailed where the load can run again. |
| Decision | Defer to the next chunk that changes its page, 2026-11-23. |

### PERF-072

**Add a company calls the backend on every keystroke**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | PERF-INPUT |
| Found | 2026-11-23 |
| Evidence | downlinkCheckOwn runs on each character with no pause, each reading flags from the app database. |
| Why it matters | A 200-character address is 200 calls and queries. |
| Suggestion | Wait for a pause, as useListSearch does. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### PERF-071

**A tick in the hand-over dialog redraws every item**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Found | 2026-11-23 |
| Evidence | Every offered item is mapped with a new onChange, up to 600. |
| Why it matters | One tick's cost grows with the checklist. |
| Suggestion | A memoized row with a stable toggle. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### PERF-070

**A change to one request redraws all Requests rows**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Found | 2026-11-23 |
| Evidence | A reload makes new row objects, so each shallow memo fails, up to 1,200; the header line is worked out each render. |
| Why it matters | One mark redraws the whole list. |
| Suggestion | Compare what a row shows, and memoize the header line. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### PERF-068

**Review redraws and regroups every found guide on one tick**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Found | 2026-11-23 |
| Evidence | Each tick filters, groups, and redraws all rows, none memoized. |
| Why it matters | A tick costs the whole list against 100 ms. |
| Suggestion | Memoize the groups and the rows. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### PERF-067

**Scan's found list redraws every service for each progress report**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Found | 2026-11-23 |
| Evidence | ServiceList has no memo and a new status comes up to twice a second: 1,200 row renders a second at 600 rows. |
| Why it matters | The main thread repeats work that grows with the checklist. |
| Suggestion | Memoize the rows with sameRow. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### UI-022

**Prepare's chosen-files list draws its own framed table and ! badge**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-SHARE |
| Note | 2026-11-22, 39c: the ! badge half is done by RefusedLine (MOD-294). The framed table is still the page's own. |
| Found | 2026-11-21 |
| Evidence | Lines 2-30 draw a bordered table with a tinted header and dividers; lines 82-94 a round '!' mark. The design system lists a Table and a refused-value badge; ui-kit has neither. |
| Why it matters | The next table, in either plugin, draws its own frame again. |
| Suggestion | Add Table and the badge to ui-kit and use them here. |
| Decision | Defer, 2026-11-21. |

### MOD-295

**ChosenFiles' stylesheet holds BringTakeout's and Prepare's styles, exported as chosenStyles**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-22 |
| Evidence | ChosenFiles.tsx exports its styles as chosenStyles. It never uses .buttons, .foot, or .asideActions itself; BringTakeout uses .buttons and .foot eight times, and Prepare uses .asideActions. |
| Why it matters | Three components share one component's stylesheet, so a file name does not say where Prepare's aside layout lives. |
| Suggestion | Move .buttons, .foot, and .asideActions into Prepare.module.css and drop the re-export. |
| Decision | Defer, 2026-11-22. |

### MOD-293

**styles.input is named in two forms and no rule defines it**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Found | 2026-11-22 |
| Evidence | TellContacts passes styles.input to its search and subject fields, and ConnectForm passes styles.input to its fields. Neither module.css has an .input rule, so pages.css has no gm-TellContacts-input or gm-ConnectForm-input and the class is undefined at run time. |
| Why it matters | A reader expects a rule behind the name, and the fields' width comes from elsewhere. |
| Suggestion | Remove the class from both, or add the rule each was meant to have. |
| Decision | Defer, 2026-11-22. |

### UI-025

**Tell results: the failed count sits mid-row, not beside the sent count**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-UI |
| Found | 2026-11-22 |
| Evidence | In the results head, .listHead > :nth-child(2) and .push both take margin-left: auto, so the '2 failed' status floats to the middle of the row between '10 of 12 sent' and the button. The app's screen gm-accounts-tell-sent shows it there. |
| Why it matters | The count reads as detached from the result it qualifies. The frame before 39a5 drew it beside the sent count. |
| Suggestion | Give the status no auto margin, so it sits after the title, and keep the button pushed to the end. |
| Decision | Defer, 2026-11-22. |

### NAME-023

**Progress names three different things in Uplink's UI**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Found | 2026-11-22 |
| Evidence | The ui-kit's Progress is the bar. ChecklistControls.tsx:21 exports its own Progress, the counts panel, and imports the bar as ProgressBar. Copy.tsx:200 has a third Progress, the copy's running state. |
| Why it matters | One word means one thing. A search for Progress lands on three pieces, and each file renames the ui-kit import to avoid a clash. |
| Suggestion | Name them ChecklistCounts and CopyRunning, and import the ui-kit's Progress under its own name. |
| Decision | Defer, 2026-11-22. |

### MOD-290

**Downlink's Ways is 114 lines and changed since MOD-206 left it for its next change**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Found | 2026-11-22 |
| Evidence | structure.txt measures 114 lines: copy (39-48), draft (50-66), save (68-80), the copy-button rule (82-90), and the render. 38r changed an icon line in it. |
| Why it matters | Each action's wording and the render sit in one body, and the blanks check is computed twice (98, 100). |
| Suggestion | Move copy, draft, and save, with note, into a useWays(view, onUsed) hook beside it. |
| Decision | Defer, 2026-11-22. |

### MOD-289

**Two request builders for Claude's /v1/messages**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Found | 2026-11-22 |
| Evidence | post (:55-83, blocking) and send_async (:148-175) each set the same headers and each handle the reply size their own way: take(MAX_REPLY_BYTES) in one, a chunk loop in the other. |
| Why it matters | A header, beta flag, or reply-limit change is made twice. They already differ: the async one always sends FALLBACK_BETA, and an oversized reply is cut in one and refused in the other. |
| Suggestion | One helper for the headers and one reply-size rule, used by both, or move chat and the key check to the async path. PERF-057's kept client could land there. |
| Decision | Defer, 2026-11-22. |

### MOD-288

**A finished Gmail read adds Unread to the labels in two places**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-22 |
| Evidence | mod.rs:534-537 clones message.labels and inserts Unread when unread, for the folder sets. store.rs:100-103 in save_messages, called in the same transaction, does the same before writing gmail_imap_message. |
| Why it matters | The folder sets and the stored labels must agree on Unread. The rule is in two files, so a change to one splits the scan's folder sets from the labels the copy reads. |
| Suggestion | Build each message's final label set once in save_read and pass it to both, or give Seen one labels_with_unread(). |
| Decision | Defer, 2026-11-22. |

### MOD-287

**read_folders is 134 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Found | 2026-11-22 |
| Evidence | structure.txt measures 134 lines. It signs in and totals (383-395), filters the place (396-401), works out a resumed folder's start (422-441), merges each header into seen (465-484), and saves each page (487-503). |
| Why it matters | It is the Gmail read's hot loop, grown by the PERF-055 and PERF-058 fixes. A reader holds the resume rules and the page checkpoint at once. |
| Suggestion | Split out resume_start for 422-441 and merge_header for 467-480, leaving the folder loop and the checkpoint. |
| Decision | Defer, 2026-11-22. |

### PERF-062

**A finished Gmail read writes every message a second time, one insert each, under the plugin's lock**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | low |
| Rule | PERF-LOOP |
| Found | 2026-11-22 |
| Evidence | save_read runs in one with_tx, which holds the plugin's database mutex (context.rs:222). It clones each label set (:534), then store::save_messages (store.rs:95-106) deletes gmail_imap_message, inserts one row a message, and clear_read deletes every gmail_imap_read row. Since 38s the rows are already in gmail_imap_read. |
| Why it matters | On d27-huge the finish inserts 250,000 rows one statement at a time and deletes 250,000 more while every Uplink command waits on the lock. Not measured against the 1 s lock budget. |
| Suggestion | Build gmail_imap_message from gmail_imap_read in SQL, adding Unread with json_insert, and count folder sets without cloning. Then time the finish on d27-huge. |
| Decision | Defer, 2026-11-22. |

### MOD-279

**specta_builder is 201 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | low |
| Rule | CS-FUNC |
| Found | 2026-11-22 |
| Evidence | lib.rs:30, 193 lines when last noted; never its own finding; the file is 479 lines. |
| Why it matters | It grows with each command. |
| Suggestion | Each area exports its command list and specta_builder joins them; settles whether a flat list is fine. |
| Decision | Defer, 2026-11-22. |

### MOD-274

**Resuming by UIDVALIDITY and last UID is written twice, and resumes differently**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Found | 2026-11-22 |
| Evidence | imap::each_new_header resumes with ReadTo and one UID FETCH n:*; read_folders resumes with its own Place, counting uids_after then paging by number. |
| Why it matters | When a saved place still holds lives in two types and two loops that already differ. |
| Suggestion | One imap helper turning a ReadTo into the first message number to page from, used by both, with Place holding a ReadTo. |
| Decision | Defer, 2026-11-22: not this chunk's; see its reason on the 38s review page. |

### MOD-271

**Uplink keeps one-line forwarders that only convert a store's error**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-BOIL |
| Found | 2026-11-22 |
| Evidence | Eight functions in kept.rs are Ok(crate::<part>::store::x(conn, ..)?), as are gmail_imap/mod.rs:175, :191, :254 and takeout/mod.rs:152. |
| Why it matters | Each new store function gets a wrapper per caller, the pattern MOD-264 removed from core. |
| Suggestion | Call the store inside the caller's closure, or have Uplink's stores return PluginError as core's return CoreError. |
| Decision | Defer, 2026-11-22: not this chunk's; see its reason on the 38s review page. |

### PERF-057

**Each Claude round and chat question builds a new HTTP client and connection**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-CONN |
| Found | 2026-11-22 |
| Evidence | post builds no_redirect_client per call (new reqwest blocking client and rustls config), per round from task.rs and per question from chat.rs:113. |
| Why it matters | Each call pays DNS, TCP, and TLS again; small against long rounds, but may eat into the chat's 100 ms first-token budget; not measured. |
| Suggestion | Keep one client per base address (OnceLock or on ClaudeTasks), with the timeout per request; time a chat's first byte with a kept client. |
| Decision | Defer, 2026-11-22: not this chunk's; see its reason on the 38s review page. |

### MOD-266

**mark_value is 89 lines and both refuses and builds the value**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Found | 2026-11-21 |
| Evidence | Eight arms only refuse; three build the stored value. |
| Why it matters | A reader holds the refusals and the value rules together. |
| Suggestion | Split into refuse() and value_of(). |
| Decision | Defer, 2026-11-21. |

### ERR-082

**Downlink's mark checks a read view, then writes in a separate lock**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Found | 2026-11-21 |
| Evidence | mark reads the view, runs its refusals (complaint or ID reply already sent), then inserts in a later with_tx; mark_sent guards in the write too (ERR-009), mark does not. |
| Why it matters | Two overlapping marks could both pass the check and write two events. |
| Suggestion | Check and insert in one transaction, or guard the insert. |
| Decision | Defer, 2026-11-21. |

### PERF-046

**Gmail sign-in and the copy's count send one STATUS per folder**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | low |
| Rule | PERF-LOOP |
| Found | 2026-11-20 |
| Evidence | count_folders awaits imap::count per folder on Connect and Recount; copy/mod.rs:289-295 per copied folder. |
| Why it matters | About 130 round trips with 120 labels, 4-13 s at 30-100 ms, while the person waits. Not measured. |
| Suggestion | Use LIST-STATUS (RFC 5819) when advertised, with the loop as fallback. |
| Decision | Defer, 2026-11-20. |

### PERF-045

**The scan works out every seen host's organization again for each key a message counts toward**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-LIST |
| Found | 2026-11-20 |
| Evidence | Inside `for key in keys`, `for (address, host) in &seen` calls org_key(host) (:113), which parses, runs the suffix lookup and the catalog; R recipients make R² calls. |
| Why it matters | Runs once per message on the scan path (250,000 at d27-huge), meant to be disk-bound. |
| Suggestion | Work out org_key once per host per message and match on it. |
| Decision | Defer, 2026-11-20. |

### NAME-020

**Core and the shell still call a web task a task**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-NAME |
| Found | 2026-11-20 |
| Evidence | ClaudeTasks, TASK_LIMIT, MAX_RUNNING tasks, allow_claude_tasks (called from commands/uplink/guides.rs:98); the word list says Task is a guide's tab. |
| Why it matters | One word, one meaning, and the cap is counted in these units. |
| Suggestion | web_task naming in core: WebTaskRunner, allow_web_tasks, WEB_TASK_LIMIT. |
| Decision | Defer, 2026-11-20. |

### MOD-249

**Ten more changed components are over 100 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Found | 2026-11-20 |
| Evidence | structure.txt: AssistantPanel 115, WaitStep 112, CloudGroup 115, Followup ForwardMail 134, MoveItemStep 134, BringMail 121, BringTakeout Bring 113, PluginDetail 102, RequestPanel 102, ScanTab 102. MOD-206 deferred AssistantPanel and WaitStep to their next change. |
| Why it matters | Each body holds several screens or states at once. |
| Suggestion | One split per component along the states it branches on (the review lists each). |
| Decision | Defer, 2026-11-20. |

### CMT-024

**Two comments describe the wrong thing**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in chunk 35j, 2026-11-08. 2026-11-20 check at 1e865405: the HELD_MODEL half is fixed (stand_in/files.rs:14-17); Overview.module.css:54 still says a framed bar on .track, which draws no bar. |
| Found | 2026-11-08 |
| Evidence | The comment describes a framed bar the .bar rule no longer draws; in stand_in.rs one doc comment covers LOCAL_MODEL and HELD_MODEL, so HELD_MODEL has none. |
| Why it matters | A reader trusts a comment that is wrong. |
| Suggestion | Cut the first to the layout it sets, and give each constant its own line. |
| Decision | Accept, fix now, 2026-11-08. |

### NAME-012

**The index's decisions rows gave the closed folder as a repo path**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | CS-NAME |
| Note | Fixed in kit core/k7a1-docs before its commit. 2026-11-20 check at 1e865405: docs/README.md:85-87 still give log/decisions-closed/ as a repo path; the index rows may come from the kit. |
| Found | 2026-11-09 |
| Evidence | Rows said docs/log/decisions-closed/ inside docs/README.md. |
| Why it matters | The path read wrong from the file it sits in. |
| Suggestion | Write it relative to the index. |
| Decision | accepted 2026-11-09 (Ken) |

### MOD-237

**Three Uplink test-data tests run past 100 lines, checking many states in turn**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Found | 2026-11-19 |
| Evidence | `each_move_message_class_is_copied_as_its_expect` (move_mail/tests.rs:388, 144 lines), `the_assess_states_hold_what_they_say_and_leave_the_archive_alone` (assess/tests.rs:217, 110 lines), `the_watch_and_retire_states_hold_what_they_say` (retire/tests.rs:95, 112 lines). |
| Why it matters | A failure in one block hides the later blocks, and the name no longer says which state broke. |
| Suggestion | Split along the states, one test per build_state call, unless the blocks share setup. |
| Decision | Defer, 2026-11-19: the tests were only renamed in 37w. |

### E2E-046

**A localized Takeout is read as having no mail**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Info |
| Confidence | Low |
| Rule | GM-01, GM-02; takeout-localized |
| Note | Question for Ken, kept without a replay. |
| Found | 2026-11-06 |
| Evidence | takeout-localized.zip reads as 0 messages, no contacts, no calendars. The fixture's names are placeholders until a shape check of a real export. |
| Why it matters | A real non-English export might read as empty. |
| Suggestion | Settle when the shape check is done. |
| Decision | Stays deferred: Needs a real localized Takeout to know the folder names; nothing to fix without it. Ken's triage, 2026-11-19. |

## Fixed, waiting for review

### ERR-089

**A failed tick's undo is wired by a ref set during render**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | 2026-11-24, 39e1: useTell sets picks.retry in an effect; a refused tick in the app shows its error and the row goes back. |
| Found | 2026-11-24 |
| Evidence | useTellPicks starts retry as a no-op ref, and useTell writes picks.retry.current = retry in render, after useLiveLoad. |
| Why it matters | A caller who forgets the line gets a row that stays ticked after a refused tick; the write is a side effect in render. |
| Suggestion | Set it in an effect, or let useTellPicks take a getter, so the wiring is not a render side effect. |
| Decision |  |

### PERF-064

**Searching contacts remounts the rows, whose keys hold the filtered position**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | medium |
| Rule | PERF-RENDER |
| Note | 2026-11-24, 39e: searchPeople keys each row by its place in the whole list (tellParts.test.ts). A filtering keystroke at 1,000 contacts: about 40 ms, was about 58 ms; clearing the search still mounts the rows it hid, about 190 ms. 2026-11-24, 39e1: windowed, a search keystroke and clearing it take 9 to 19 ms at 5,000 contacts. |
| Found | 2026-11-23 |
| Evidence | The key ends in the index within the filtered list, so each keystroke can remount up to 5,000 rows. Read, not timed. |
| Why it matters | Typing does mount work that grows with the contacts. |
| Suggestion | Key by an identity fixed before filtering. |
| Decision | Accept, in chunk 39e, 2026-11-23. |

### PERF-063

**One tick redraws every row of Tell's contacts and Find new**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | medium |
| Rule | PERF-RENDER |
| Note | 2026-11-24, 39e: Tell's PersonRow and Find new's PickItem take no busy flag. At 1,000 made-up contacts (dev build) a Tell tick shows in about 12 ms, was about 250 ms. 2026-11-24, 39e1: with the windowed list, at 5,000 contacts a tick shows in 5 to 20 ms and the web process holds about 440 MB, was about 1.4 GB. |
| Found | 2026-11-23 |
| Evidence | The row memo compares busy, which useAction sets and clears around each tick: up to 10,000 renders at 5,000 contacts, and FindNew.tsx:296 the same. Read, not timed. |
| Why it matters | A tick has 100 ms, and this grows with the list. |
| Suggestion | Keep busy out of each row's props. |
| Decision | Accept, in chunk 39e, 2026-11-23. |

### MOD-308

**Tell's Pick all is decided twice, by withPicks and by pick_all**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-24, 39e1: withPicks says it mirrors tell::pick_all, which picks the first address that Person.email holds. |
| Found | 2026-11-24 |
| Evidence | withPicks with emails null flips every person with an email; tell::pick_all (plugins/uplink/backend/src/tell/mod.rs:389) picks each card's first non-empty address, lowercased. |
| Why it matters | If the backend's rule changes, the row shown at once and the read after it disagree, and the row flips back. |
| Suggestion | Say in withPicks that it mirrors pick_all, or send explicit addresses for Pick all. |
| Decision | Accept, a comment in withPicks, in 39e, 2026-11-24. |

### ERR-088

**A read that started before a tick's write can undo the tick for up to half a second**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | 2026-11-24, 39e1: useTellPicks lays ticks no read has shown over each read and retires one once a read that began after its write lands (settleRead, tellParts.test.ts). |
| Found | 2026-11-24 |
| Evidence | pick sets the row at once; a read already in flight (from the tick before) lands after it with the old pick, and the read that has it waits for the 500 ms gap (GAP_MS, changes.ts:50). |
| Why it matters | Ticking two rows quickly can show the second untick itself, then tick again. |
| Suggestion | Keep the ticks not yet in a read and lay them over each read, dropping a tick once a read that began after its write lands. |
| Decision | Accept, fix in 39e, 2026-11-24. |

### PERF-069

**The checklist sets up its scroll fade again on every render**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | PERF-RENDER |
| Note | 2026-11-24, 39e: the checklist panel's ref is one useCallback, so the scroll fade is set up once. |
| Found | 2026-11-23 |
| Evidence | A new callback ref each render, so useScrollFade makes new observers and reads the layout each commit. |
| Why it matters | Each small update forces a layout read of the list. |
| Suggestion | One ref with useCallback. |
| Decision | Accept, in chunk 39e, 2026-11-23. |

### PERF-066

**One contact pick reads and sends the whole Tell state twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-IPC |
| Note | 2026-11-24, 39e: uplink_tell_pick answers with nothing and the row flips at once (withPicks, D-GM-182); a tick now sends the 99 KB state once (1,000 contacts), and Accounts' extra summary call is gone. |
| Found | 2026-11-23 |
| Evidence | The command returns the state and its write triggers a second read, with a summary call beside it: about 1 MB a tick at 5,000 contacts. |
| Why it matters | The second read repeats the first and crowds the tick's 100 ms. |
| Suggestion | Return an acknowledgement, or skip the read after the page's own write. |
| Decision | Accept, in chunk 39e, 2026-11-23. |

### PERF-065

**Typing the message or subject walks every contact**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Note | 2026-11-24, 39e: tellPeople is memoized per read and PickList is memo with steady props, so a message keystroke does not redraw the list: about 20 ms at 1,000 contacts. |
| Found | 2026-11-23 |
| Evidence | Each character redraws TellContacts: tellPeople's four filters and up to 5,000 elements. |
| Why it matters | An edit costs work for contacts it does not change. |
| Suggestion | Memoize the people and PickList, or keep the draft in MessageBox. |
| Decision | Accept, in chunk 39e, 2026-11-23. |

### DEP-026

**cookie 0.18.2 has a nonce-reuse advisory, fixed in 0.18.3**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEP |
| Note | 2026-11-24: the rule is SEC-DEP; CS-DEP was a slip at add. 2026-11-24: cargo update -p cookie, 0.18.2 to 0.18.3, in 39d. |
| Found | 2026-11-24 |
| Evidence | cargo-audit: RUSTSEC-2026-0594 (GHSA-8wcq-xq25-7fhm), published 2026-11-23, on cookie 0.18.2 through tauri 2.12.7, tauri-runtime 2.12.4, and wry 0.57.3 (Cargo.lock). `cargo update -p cookie --dry-run` takes it to 0.18.3 alone. |
| Why it matters | It needs fork() and then PrivateJar::add in several processes; the app does not fork and no private cookie jar was found, so it is likely not reachable here, but the scan keeps flagging it. |
| Suggestion | cargo update -p cookie to 0.18.3, a semver-compatible lockfile bump, in this chunk. |
| Decision | Accept, bump in 39d, 2026-11-24. |

### MOD-305

**Move and useTell are over 100 lines**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-24, 39d: useTellSend out of useTell (90 lines), MoveStep and MoveUnready out of Move (64 lines). |
| Found | 2026-11-23 |
| Evidence | 104 and 102 lines (structure scan); MOD-249 lists neither. |
| Why it matters | The two Tell state bugs sit among nine other concerns in one body. |
| Suggestion | A MoveStep component and a useTellSend hook. |
| Decision | Accept, in chunk 39d, 2026-11-23. |

### UI-032

**Accounts shows an unknown scan state as Nothing to scan yet**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-STATUS |
| Note | 2026-11-24, 39d: with no scan state Accounts draws loading or Could not read the scan with Try again, and no pill; seen in the app. |
| Found | 2026-11-23 |
| Evidence | `status?.phase ?? "need-archive"`, and the Checklist's empty text reads the same null (Accounts.tsx:180). It lasts while reads load or fail. |
| Why it matters | A user with a finished scan is told there is no mail and sent to import it. |
| Suggestion | With no status, draw the loading Placeholder or LoadFailed. |
| Decision | Accept, in chunk 39d, 2026-11-23. |

### ERR-086

**A page's read error and action error share one slot**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-STATE |
| Note | 2026-11-24, 39d: useLiveLoad keeps a read's error apart (withLoadError, loadError.test.ts) on Accounts, Move, Finish, Prepare, Tell; Requests keeps its own loadError; seen in the app on each. |
| Found | 2026-11-23 |
| Evidence | A successful read clears the slot that action failures use here. In Move, Finish, Prepare, useTell, and Downlink's Requests a failed read sets it and a good read never clears it. |
| Why it matters | A failed Export's message can vanish within half a second, and a recovered page keeps a red line. |
| Suggestion | Keep a load error apart from the action's, perhaps in useLive. |
| Decision | Accept, in chunk 39d, 2026-11-23. |

### ERR-085

**A failed Send shows no error**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-ERR |
| Note | 2026-11-24, 39d: Results opens only once the backend takes a send; Results draws the action's error and the main tab draws tell.problem; seen in the app with a refused send. |
| Found | 2026-11-23 |
| Evidence | send sets showResults before the command runs; a rejection goes to the action's error, which Results never draws (TellContacts.tsx:43). The main tab never draws tell.problem. |
| Why it matters | A confirmed send shows 0 of N sent, with no reason and no Retry. |
| Suggestion | Give Results the action's error, and show tell.problem on the main tab. |
| Decision | Accept, in chunk 39d, 2026-11-23. |

### ERR-084

**Tell more people is undone by the next read while anyone has failed**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-STATE |
| Note | 2026-11-24, 39d: only the tab's first read opens Results (resultsAfterRead in useTellSend); tellStatus.test.ts; seen in the app past a pick and a 30 s read. |
| Found | 2026-11-23 |
| Evidence | Every read sets showResults when anyone picked has failed, and reads follow each pick, each message save, and 30 s. |
| Why it matters | After one failure the user cannot stay where the button takes them. |
| Suggestion | Open Results only on the first read or when sending ends, with a test. |
| Decision | Accept, in chunk 39d, 2026-11-23. |

### UI-031

**Retry confirms only the failed count and emails everyone still to tell**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-STATUS |
| Note | 2026-11-24, 39d: Results counts and names everyone left, as to_send does (tellResults, retryLabel; D-GM-180); tellStatus.test.ts; seen in the app. |
| Found | 2026-11-23 |
| Evidence | `count={failed.length}`, while the dialog lists `stillToTell` (26) and the job sends `to_send`, the same still-to-tell set (tell/mod.rs:467, send.rs:31). Checked in the code. |
| Why it matters | With someone picked after a failure, or left by a paused send, "Send to 2 people?" sends three messages, which cannot be taken back. |
| Suggestion | Count from stillToTell, as the main tab does, with a test against what is sent. |
| Decision | Accept, in chunk 39d, 2026-11-23. |

### MOD-304

**Native checkbox styles are left on three pages that use the ui-kit's Checkbox**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Note | Fixed in 39b2, 2026-11-23. |
| Found | 2026-11-23 |
| Evidence | `.choice input`, TellContacts `.person input`, and Downlink Requests' checkbox rule style the hidden native input. |
| Why it matters | They draw nothing and their comment says they do. |
| Suggestion | Delete the three rules. |
| Decision | Accept, fix in 39b2, 2026-11-23. |

### CMT-080

**project-structure's ui-kit and design-tool lists lack pieces and tools**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 39b2, 2026-11-23. |
| Found | 2026-11-23 |
| Evidence | No Placeholder, RefusedLine, Link, Table, Tooltip, Menu, or SearchField, and no kit-css, frame-check, or spec-reminder. |
| Why it matters | The doc that says where a piece lives says these do not exist, which invites a second copy. |
| Suggestion | Point the list at docs/design/pieces and name the tools. |
| Decision | Accept, fix in 39b2, 2026-11-23. |

### MOD-303

**The stale-frame check walks the frames folder itself**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 39b2, 2026-11-23. |
| Found | 2026-11-23 |
| Evidence | Its own frameFiles, as frame-check.mjs:54 has another, where controls.mjs uses the kit's (MOD-119). |
| Why it matters | What counts as a frame is known in several places. |
| Suggestion | Use the kit's reader and leave out the gallery. |
| Decision | Accept, fix in 39b2, 2026-11-23. |

### TEST-057

**The gallery's fit-the-window limit is not in pnpm check**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in 39b2, 2026-11-23. |
| Found | 2026-11-23 |
| Evidence | tooTall runs only without --check, and the check runs --check. |
| Why it matters | A spacing change can leave samples below the fold, where the screen review does not see them. |
| Suggestion | Run it in both modes. |
| Decision | Accept, fix in 39b2, 2026-11-23. |

### ERR-087

**design:snapshots --show can pair a change with an older run's picture**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-STATE |
| Note | Fixed in 39b2, 2026-11-23. |
| Found | 2026-11-23 |
| Evidence | Pictures are named by position in a folder never cleared, and the only guard is that the before file exists. |
| Why it matters | The designer could approve a change beside another sample's picture. |
| Suggestion | Clear the pictures before shooting. |
| Decision | Accept, fix in 39b2, 2026-11-23. |

### MOD-302

**A style change puts every screen on the deep list through the generated stylesheets**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-ADD |
| Note | Fixed in 39b2, 2026-11-23. |
| Found | 2026-11-23 |
| Evidence | EVERY matches frames/shared/, and kit.css and pages.css are rebuilt with any style. 39b1's scope listed 378 screens as reached through them. |
| Why it matters | A one-line page style asks for a deep screen review of every screen. |
| Suggestion | Leave the two generated files out of the reach, since their sources carry it, with a test. |
| Decision | Accept, fix in 39b2, 2026-11-23. |

### MOD-301

**The inside focus ring is the same calc in five styles**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in 39b2: breeze.css defines --focus-ring-inset and the five styles read it (D-DS-132). |
| Found | 2026-11-23 |
| Evidence | `calc(-1 * var(--focus-ring-width))` in ListGroup, ListDetail, and PartLayout (D-DS-124), and before them in Guide and Choice. |
| Why it matters | D-DS-124 is one rule, and each piece holds its own copy of it. |
| Suggestion | Add a `--focus-ring-inset` token to tokens.css and theming.md. |
| Decision | Defer to 39b2's token work, 2026-11-23. |

