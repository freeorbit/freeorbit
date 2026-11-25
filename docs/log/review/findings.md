# Review findings

Last reviewed: 9d26ebff on 2026-11-25, diff, plus uncommitted changes.
Deep reviewed: 3a884b6d on 2026-11-24.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `08c8c843..9d26ebff` and uncommitted | 2026-11-25 | diff |
| `48769f7c..` and uncommitted | 2026-11-24 | diff |
| `3a884b6d..` and uncommitted | 2026-11-24 | diff |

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
| [UI-033](#ui-033) | Low | deferred | Four panes are blank while loading or cannot retry a failed load | plugins/downlink/ui/src/pages/requests/Requests.tsx:143 |
| [ERR-090](#err-090) | Low | deferred | A kit:bump that fails after pinning leaves a state a re-run cannot leave | tools/workflow/kit-bump.mjs:129 |
| [MOD-311](#mod-311) | Low | deferred | Call-the-latest-callback is written three ways, two writing a ref in render | plugins/uplink/ui/src/pages/accounts/guides/FindNew.tsx:58 |
| [PERF-070](#perf-070) | Low | deferred | A change to one request redraws all Requests rows | plugins/downlink/ui/src/pages/requests/Requests.tsx:92 |
| [MOD-249](#mod-249) | Low | deferred | Ten more changed components are over 100 lines | apps/desktop/src/shell/assistant/AssistantPanel.tsx:124 |
| [MOD-262](#mod-262) | Low | deferred | Uplink's Prepare is 114 lines and wires the archive actions twice | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:45 |
| [NAME-024](#name-024) | Low | deferred | Choices names both a ui-kit piece and Move's table of ticks | plugins/uplink/ui/src/pages/move/MoveItemStep.tsx:214 |
| [MOD-307](#mod-307) | Low | deferred | Downlink copies a labelled form row between two pages, beside FormRow | plugins/downlink/ui/src/pages/prepare/Companies.module.css:122 |
| [MOD-306](#mod-306) | Low | deferred | The numbered step row is written in three files and two stylesheets | plugins/uplink/ui/src/pages/move/MoveItemStep.tsx:188 |
| [PERF-072](#perf-072) | Low | deferred | Add a company calls the backend on every keystroke | plugins/downlink/ui/src/pages/prepare/AddCompany.tsx:40 |
| [PERF-071](#perf-071) | Low | deferred | A tick in the hand-over dialog redraws every item | apps/desktop/src/shell/HandoverDialog.tsx:61 |
| [PERF-068](#perf-068) | Low | deferred | Review redraws and regroups every found guide on one tick | plugins/uplink/ui/src/pages/accounts/guides/Review.tsx:197 |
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
| [CMT-024](#cmt-024) | Low | accepted | Two comments describe the wrong thing | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.module.css:11 |
| [NAME-012](#name-012) | Low | accepted | The index's decisions rows gave the closed folder as a repo path | kit lib/index.mjs logRows |
| [MOD-237](#mod-237) | Low | deferred | Three Uplink test-data tests run past 100 lines, checking many states in turn | plugins/uplink/tools/testdata/src/move_mail/tests.rs:388 |
| [E2E-046](#e2e-046) | Info | deferred | A localized Takeout is read as having no mail | uplink-prepare |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [MOD-314](#mod-314) | Low | fixed | The journey place to route step is written twice | apps/desktop/src/router.tsx:49 |
| [CMT-081](#cmt-081) | Low | fixed | The capped-box comment in Gallery.module.css sits above the wrong rule | apps/desktop/src/gallery/Gallery.module.css:45 |
| [PERF-067](#perf-067) | Low | fixed | Scan's found list redraws every service for each progress report | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:131 |
| [PERF-076](#perf-076) | Low | fixed | Saving the Tell message sends the whole contact state twice | apps/desktop/src-tauri/src/commands/uplink/tell.rs:60 |
| [PERF-075](#perf-075) | High | fixed | Find new and Check existing build every service row, up to 600 | plugins/uplink/ui/src/pages/accounts/guides/FindNew.tsx:84 |
| [PERF-074](#perf-074) | High | fixed | Scan's found list builds every service, up to 600 | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:132 |
| [TEST-059](#test-059) | Low | fixed | tellPeople's test sits in tellStatus.test.ts and casts a partial object to Tell | plugins/uplink/ui/src/pages/accounts/tell/tellStatus.test.ts:49 |
| [UI-034](#ui-034) | Low | fixed | Two gallery samples set a height inline, and WindowedRows takes style for them | apps/desktop/src/gallery/samples/content.tsx:134 |
| [NAME-025](#name-025) | Low | fixed | reveal names three things around the checklist | plugins/uplink/ui/src/pages/accounts/checklist/useChecklistView.ts:75 |
| [TEST-058](#test-058) | Low | fixed | WindowedRows' choice of scroll box has no test | packages/ui-kit/src/layout/WindowedRows/WindowedRows.tsx:22 |
| [MOD-313](#mod-313) | Low | fixed | useRowWindow, shared by two pieces, lives inside WindowedRows | packages/ui-kit/src/layout/WindowedRows/WindowedRows.tsx:67 |
| [MOD-312](#mod-312) | Low | fixed | ListGroup's corner rules are written twice | packages/ui-kit/src/content/ListGroup/ListGroup.module.css:58 |
| [MOD-310](#mod-310) | Low | fixed | Who a Tell send goes to is worked out by tellPeople and tellResults | plugins/uplink/ui/src/pages/accounts/tell/tellParts.ts:45 |
| [MOD-309](#mod-309) | Low | fixed | The selected checklist row is scrolled into view twice | plugins/uplink/ui/src/pages/accounts/checklist/useChecklistView.ts:44 |
| [PERF-077](#perf-077) | Low | fixed | Tell's windowed Results table can shift its columns as rows scroll in | plugins/uplink/ui/src/pages/accounts/tell/TellResults.tsx:113 |

## Open

### UI-033

**Four panes are blank while loading or cannot retry a failed load**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-UI |
| Note | 2026-11-24, 39e2a: Requests fixed: loading Placeholder, and LoadFailed with Try again (Requests.tsx). Finish, Prepare's providers, and the assistant panel are left. |
| Found | 2026-11-23 |
| Evidence | Requests, Finish, Prepare's providers, and the assistant panel. Gap 45 left the blank ones out of 39c (Ken, 2026-11-22); the retry half is new. |
| Why it matters | Requests and the providers can be left only by leaving the page. |
| Suggestion | Use the loading Placeholder, and LoadFailed where the load can run again. |
| Decision | Accept, fix Requests' loading state in 39e2a (its revisit trigger held), 2026-11-24. |

### ERR-090

**A kit:bump that fails after pinning leaves a state a re-run cannot leave**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-ERR |
| Found | 2026-11-24 |
| Evidence | It writes the new tag into package.json and settings, then a failed install throws with only '<cmd> failed'; a re-run reads the new tag and says nothing to do. |
| Why it matters | After a failed install the sync and checks never run, and nothing says to restore the files. |
| Suggestion | Pin after install succeeds, or print the steps left and how to restore. |
| Decision | Defer, 2026-11-24: MOD-311 until a page next needs a shared latest-callback helper; ERR-090 to the next kit bump. |

### MOD-311

**Call-the-latest-callback is written three ways, two writing a ref in render**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Found | 2026-11-24 |
| Evidence | Checklist's useStable sets its ref in a layout effect; FindNew, live.ts and WindowedRows assign refs in the render body. |
| Why it matters | The pattern ERR-089 fixed stays elsewhere, and the safe helper is private to Checklist. |
| Suggestion | A shared useLatest in the ui-kit's hooks, used by the others. |
| Decision | Defer, 2026-11-24: MOD-311 until a page next needs a shared latest-callback helper; ERR-090 to the next kit bump. |

### PERF-070

**A change to one request redraws all Requests rows**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Note | 2026-11-24, 39e2a deep review: Requests' groups are windowed, so a reload redraws only the rows built; headerLine and the companies Set still run over every row on each render (Requests.tsx:59, 147). |
| Found | 2026-11-23 |
| Evidence | A reload makes new row objects, so each shallow memo fails, up to 1,200; the header line is worked out each render. |
| Why it matters | One mark redraws the whole list. |
| Suggestion | Compare what a row shows, and memoize the header line. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### MOD-249

**Ten more changed components are over 100 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-24, 39e2a deep review: ScanTab grew from 102 to 111 lines (ScanTab.tsx:18). |
| Found | 2026-11-20 |
| Evidence | structure.txt: AssistantPanel 115, WaitStep 112, CloudGroup 115, Followup ForwardMail 134, MoveItemStep 134, BringMail 121, BringTakeout Bring 113, PluginDetail 102, RequestPanel 102, ScanTab 102. MOD-206 deferred AssistantPanel and WaitStep to their next change. |
| Why it matters | Each body holds several screens or states at once. |
| Suggestion | One split per component along the states it branches on (the review lists each). |
| Decision | Defer, 2026-11-20. |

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

### MOD-314

**The journey place to route step is written twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-25: fixed in 39f: journeyRoute in resumeOffer.ts serves the router and Resume; the router comment says the offer is shown again. |
| Found | 2026-11-25 |
| Evidence | apps/desktop/src/router.tsx:49-53 and apps/desktop/src/routes/resume/Resume.tsx:31-42 both call commands.resumeJobs(pluginId), then pick /plugins/$pluginId/$part when place.part is set, else /plugins/$pluginId. The router's comment says the offer 'shows why' a resume failed, but the offer shows no reason for a plugin that is on. |
| Why it matters | A new journey destination must change in two places, and the two already differ in how a failed resume is reported. |
| Suggestion | One helper beside launchTarget in resumeOffer.ts gives the route for a JourneyPlace; both callers use it. Fix the router comment to say the offer is shown again. |
| Decision | Accept, fix now, 2026-11-25. |

### CMT-081

**The capped-box comment in Gallery.module.css sits above the wrong rule**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-24, 39e2b: the comment is back above .capped. |
| Found | 2026-11-24 |
| Evidence | The .bareList block went in between the capped box's comment and .capped. |
| Why it matters | A reader takes the comment to describe .bareList. |
| Suggestion | Put the comment back above .capped. |
| Decision | Accept, fix now, 2026-11-24. |

### PERF-067

**Scan's found list redraws every service for each progress report**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Note | 2026-11-24, 39e2b: the Scan list builds only the rows in view, so a progress report redraws a screenful (PERF-074). |
| Found | 2026-11-23 |
| Evidence | ServiceList has no memo and a new status comes up to twice a second: 1,200 row renders a second at 600 rows. |
| Why it matters | The main thread repeats work that grows with the checklist. |
| Suggestion | Memoize the rows with sameRow. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### PERF-076

**Saving the Tell message sends the whole contact state twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-IPC |
| Note | 2026-11-24, 39e2b: uplink_tell_message, use_draft and use_template answer with TellMessage (subject, body, drafted); a save sends a few bytes and one 99 KB read follows at 1,000 contacts, was two. told and finish_without, one-off clicks, keep the whole state. |
| Found | 2026-11-24 |
| Evidence | uplink_tell_message answers with tell_view (every person), and its write to tell_message sets off the tab's read too; use_draft, use_template, told and finish_without do the same. |
| Why it matters | About 500 KB twice a save at 5,000 contacts; PERF-066 removed this from a tick. |
| Suggestion | Answer with nothing or only the message fields, and let the read bring the state. |
| Decision | Accept, in chunk 39e2b, 2026-11-24. |

### PERF-075

**Find new and Check existing build every service row, up to 600**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | medium |
| Rule | PERF-WINDOW |
| Note | 2026-11-24, 39e2b: each Find new group is a WindowedList; opening Guides with 600 services 108-132 -> 20-27 ms, 6,951 -> 689 elements; clearing the search 105 -> 28 ms. |
| Found | 2026-11-24 |
| Evidence | shownGroups.map then group.rows.map build a PickItem per row inside styles.scroll, unwindowed. |
| Why it matters | Opening the tab and clearing a filter mount every row, against the 200 ms page budget. |
| Suggestion | Each group's rows in WindowedRows inside the existing scroll box, GroupHead kept. |
| Decision | Accept, in chunk 39e2b, 2026-11-24. |

### PERF-074

**Scan's found list builds every service, up to 600**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | medium |
| Rule | PERF-WINDOW |
| Note | 2026-11-24, 39e2b: ServiceList is a WindowedList ul; opening Scan with 600 services 74 -> 22 ms, 3,290 -> 291 elements. |
| Found | 2026-11-24 |
| Evidence | ServiceList maps every row of status.services, unmemoized; during a scan a status lands up to twice a second, so up to 1,200 row renders a second at 600. |
| Why it matters | Breaks PERF-WINDOW; the main thread redraws the whole list per progress report. |
| Suggestion | Draw it with WindowedRows keyed by organization; settles PERF-067 too. |
| Decision | Accept, in chunk 39e2b, 2026-11-24. |

### TEST-059

**tellPeople's test sits in tellStatus.test.ts and casts a partial object to Tell**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Note | 2026-11-24, 39e2a: the UI-031 test is in tellParts.test.ts and tellPeople takes Pick<Tell, "people">. |
| Found | 2026-11-24 |
| Evidence | The UI-031 test calls tellPeople({ people } as unknown as Tell), imported from tellParts.ts, in the file named for tellStatus. |
| Why it matters | A reader looks for tellPeople's test beside tellParts.ts, and the cast hides that it needs only people. |
| Suggestion | Move the test to tellParts.test.ts and let tellPeople take Pick<Tell, "people">. |
| Decision | Accept, fix in 39e2a, 2026-11-24. |

### UI-034

**Two gallery samples set a height inline, and WindowedRows takes style for them**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-UI |
| Note | 2026-11-24, fixed in 39e2a. |
| Found | 2026-11-24 |
| Evidence | content.tsx:134 and layout.tsx:69 set maxHeight inline; WindowedRows gained a style prop only for a sample. |
| Why it matters | An inline style is for a computed value only, and the piece's props grew for the debug app. |
| Suggestion | A capped-box class in Gallery.module.css, and drop the style prop. |
| Decision | Accept, fix in 39e2a, 2026-11-24. |

### NAME-025

**reveal names three things around the checklist**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Note | 2026-11-24, fixed in 39e2a. |
| Found | 2026-11-24 |
| Evidence | useChecklistView's reveal(row) clears filters for an added row; ListGroup rows' reveal is a key to scroll to; RowWindow.reveal scrolls by index. |
| Why it matters | One word, one meaning. |
| Suggestion | Rename the view's function, such as showAdded. |
| Decision | Accept, fix in 39e2a, 2026-11-24. |

### TEST-058

**WindowedRows' choice of scroll box has no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Note | 2026-11-24, fixed in 39e2a. |
| Found | 2026-11-24 |
| Evidence | scrollsDown and scrollBox decide whether rows show at all, including passing over a table's sideways box, with no test. |
| Why it matters | A change there can leave a list empty or fully built, caught only by a screen check. |
| Suggestion | Lift the decision into a pure function and test it as one table, the table case included. |
| Decision | Accept, fix in 39e2a, 2026-11-24. |

### MOD-313

**useRowWindow, shared by two pieces, lives inside WindowedRows**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FOLDER-UI |
| Note | 2026-11-24, fixed in 39e2a. |
| Found | 2026-11-24 |
| Evidence | Table's TableGap is written for useRowWindow, and project-structure.md's hooks row does not list it. |
| Why it matters | Logic two pieces share goes in hooks/. |
| Suggestion | Move useRowWindow and scrollBox to hooks/useRowWindow.ts and list it. |
| Decision | Accept, fix in 39e2a, 2026-11-24. |

### MOD-312

**ListGroup's corner rules are written twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-24, fixed in 39e2a. |
| Found | 2026-11-24 |
| Evidence | The first and last corner rules appear for direct rows and again for windowed rows; the children form is used only by gallery samples. |
| Why it matters | A corner change must be made in two places. |
| Suggestion | One selector list per corner with the calc in one custom property; say the children form is for short lists. |
| Decision | Accept, fix in 39e2a, 2026-11-24. |

### MOD-310

**Who a Tell send goes to is worked out by tellPeople and tellResults**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-24, fixed in 39e2a. |
| Found | 2026-11-24 |
| Evidence | tellPeople's picked and pending and tellResults' picked and left are the same sets; ConfirmSend takes its names from one and its count from the other. |
| Why it matters | The UI-031 rule (D-GM-180) has two front-end copies. |
| Suggestion | Keep one function and let ConfirmSend count the list it names. |
| Decision | Accept, fix in 39e2a, 2026-11-24. |

### MOD-309

**The selected checklist row is scrolled into view twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-24, fixed in 39e2a. |
| Found | 2026-11-24 |
| Evidence | useChecklistView's effect scrollIntoViews the selected option, and the windowed ListGroup's reveal scrolls to it too. |
| Why it matters | Two owners for one decision; the old one finds nothing when the row is not built. |
| Suggestion | Drop the old effect and let reveal own it; check next, a collapsed group, and an added service in the app. |
| Decision | Accept, fix in 39e2a, 2026-11-24. |

### PERF-077

**Tell's windowed Results table can shift its columns as rows scroll in**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-LAYOUT |
| Note | 2026-11-24, fixed in 39e2a. |
| Found | 2026-11-24 |
| Evidence | Only rows in view are built, and the table uses auto layout with no column widths (Table.module.css:12), so widths follow the cells in the DOM. |
| Why it matters | Scrolling 5,000 results can move the columns and rows' heights, making the scroll jump. |
| Suggestion | Fixed column widths on the head cells, as the Table spec lets a page set. |
| Decision | Accept, fix in 39e2a, 2026-11-24. |

