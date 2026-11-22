# Review findings

Last reviewed: 152d4952 on 2026-11-23, diff, plus uncommitted changes.
Deep reviewed: 37a1781d on 2026-11-22.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `b9085e13..152d4952` and uncommitted | 2026-11-23 | diff |
| `37a1781d..a7a64bb3` and uncommitted | 2026-11-22 | diff |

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
| [MOD-301](#mod-301) | Info | deferred | The inside focus ring is the same calc in five styles | packages/ui-kit/src/content/ListGroup/ListGroup.module.css:49 |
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
| [MOD-262](#mod-262) | Low | deferred | Uplink's Prepare is 114 lines and wires the archive actions twice | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:45 |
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
| [TEST-056](#test-056) | Low | fixed | The spec reminder's generated-file branch is untested for the gallery | tools/design/spec-reminder.mjs:32 |
| [MOD-299](#mod-299) | Low | fixed | The still page's motion rules are written twice | apps/desktop/src/gallery/GalleryScreen.tsx:13 |
| [ARCH-013](#arch-013) | Info | fixed | NoPlugin is shared from inside a route's file | apps/desktop/src/routes/plugin/PluginPart.tsx:6 |
| [MOD-298](#mod-298) | Low | fixed | The failed load with Try again is hand-written on six screens | plugins/uplink/ui/src/pages/move/Move.tsx:73 |
| [UI-029](#ui-029) | Medium | fixed | A failed company search keeps its loading bar moving beside the error | plugins/downlink/ui/src/pages/prepare/CompanyLists.tsx:78 |
| [UI-028](#ui-028) | Medium | fixed | Scan shows Nothing to scan yet as a Placeholder above a list that has rows | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:45 |
| [MOD-294](#mod-294) | Medium | fixed | The ! refused mark is drawn in six page stylesheets, and the ui-kit has no piece for it | plugins/uplink/ui/src/pages/prepare/ChosenFiles.module.css:74 |
| [CMT-078](#cmt-078) | Low | fixed | InfoRow's comment calls it a label and value | packages/ui-kit/src/content/InfoList/InfoList.tsx:26 |
| [CMT-077](#cmt-077) | Low | fixed | GuideTabs says its class only places the text Buttons, but it changes their padding and gap | packages/ui-kit/src/content/GuideTabs/GuideTabs.module.css:52 |
| [CMT-079](#cmt-079) | Low | fixed | theme-audit still says frame.css's sizes wait for chunk 39a | tools/design/theme-audit.mjs:19 |
| [MOD-296](#mod-296) | Low | fixed | The frame check's falling-count machinery is spent: every count is zero | tools/design/frame-check.mjs:98 |
| [UI-027](#ui-027) | Low | fixed | GuideTabs' task-name field is a bare input, not the ui-kit's TextField | packages/ui-kit/src/content/GuideTabs/GuideTabs.tsx:65 |
| [UI-026](#ui-026) | Low | fixed | Table's framed form and Reply set Table's own look tokens, so a look's values never reach them | packages/ui-kit/src/content/Table/Table.module.css:46 |

## Open

### MOD-301

**The inside focus ring is the same calc in five styles**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Info |
| Confidence | medium |
| Rule | CS-MOD |
| Found | 2026-11-23 |
| Evidence | `calc(-1 * var(--focus-ring-width))` in ListGroup, ListDetail, and PartLayout (D-DS-124), and before them in Guide and Choice. |
| Why it matters | D-DS-124 is one rule, and each piece holds its own copy of it. |
| Suggestion | Add a `--focus-ring-inset` token to tokens.css and theming.md. |
| Decision | Defer to 39b2's token work, 2026-11-23. |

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

### MOD-262

**Uplink's Prepare is 114 lines and wires the archive actions twice**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Found | 2026-11-21 |
| Evidence | Lines 104-126 pass onChoose, onRead and onForget to BringMail and again as `actions` to Bring; lines 103-154 are a four-step switch. |
| Why it matters | A new archive action is wired in two places, and one body holds header, aside and four steps. |
| Suggestion | Pass `archive` once; move the step switch into a PrepareStep component. |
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

### TEST-056

**The spec reminder's generated-file branch is untested for the gallery**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in 39b1: two asserts in spec-reminder.test.mjs. |
| Found | 2026-11-23 |
| Evidence | The branch now also matches pages.css and frames/app/gallery/, and `spec-reminder.test.mjs` checks only kit.css. |
| Why it matters | The next branch matches those paths too, so a regression would tell an agent to edit a generated frame by hand. |
| Suggestion | Add two asserts to the existing test. |
| Decision | Accept, fix in 39b1, 2026-11-23. |

### MOD-299

**The still page's motion rules are written twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 39b1: STILL is in gallery/shown.ts, and kit-css.test.mjs fails when it differs from frame.css. |
| Found | 2026-11-23 |
| Evidence | `STILL` zeroes four motion tokens and pauses animations, as `docs/design/frames/shared/frame.css:11-27` does. |
| Why it matters | The gallery screen and the static page must draw alike. A motion token added to one and not the other makes them drift, and nothing compares them. |
| Suggestion | Export the rules from `gallery/shown.ts`, which Node reads as it is, and add a test that fails when they differ from frame.css. |
| Decision | Accept, fix in 39b1, 2026-11-23. |

### ARCH-013

**NoPlugin is shared from inside a route's file**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-22: NoPlugin is its own file in routes/plugin. |
| Found | 2026-11-22 |
| Evidence | PluginPart imports NoPlugin from PluginOverview.tsx, which exports it only so that the other route can draw it. |
| Why it matters | One route depends on another route's file for a shared component. |
| Suggestion | Move NoPlugin to its own file in routes/plugin. |
| Decision | Accept, fix now, 2026-11-22. |

### MOD-298

**The failed load with Try again is hand-written on six screens**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-22: LoadFailed in the ui-kit draws the six, and useLive returns reload for Move, Finish, and Tell. |
| Found | 2026-11-22 |
| Evidence | Move, Finish, Tell, the ship list, the hand-over dialog, and launch each write their own read again and a failed Placeholder with Try again. Move and Finish also split their useLive handler by hand. |
| Why it matters | A change to how a failed load recovers must be made in six places. |
| Suggestion | Return a reload from useLive, or add a small load-failed helper over Placeholder, when a seventh screen needs it. |
| Decision | Accept, fix now, 2026-11-22. |

### UI-029

**A failed company search keeps its loading bar moving beside the error**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-ERR |
| Note | Found by the main session; the stuck Searching line predates 39c, which turned it into a moving bar. 2026-11-22: useListSearch keeps its own failure, which ends the loading state and clears when a search works. Re-tested in the app. |
| Found | 2026-11-22 |
| Evidence | useListSearch reports a failed search through onError and leaves found null, so Results draws the loading Placeholder for good. A later search that works does not clear the error either. Both reproduced in the app with a stubbed search. |
| Why it matters | The screen says it is still searching when it has stopped, and after it recovers it still shows the failure. |
| Suggestion | End the loading state when the search fails, leaving the error line, and clear that error when a search succeeds. |
| Decision | Accept, fix now, 2026-11-22. |

### UI-028

**Scan shows Nothing to scan yet as a Placeholder above a list that has rows**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-UI |
| Note | Found by the main session while checking the passes' drafts; no pass raised it. 2026-11-22: with rows, Scan draws the small start box; the Placeholder only with none. Reproduced and re-tested in the app. |
| Found | 2026-11-22 |
| Evidence | With no archive, add a service on the empty checklist (D-DS-106) and open Scan: the need-archive Placeholder fills the upper pane and Found so far lists the added service under it. Reproduced in the app on gmail-fresh. The need-archive branch does not look at the rows. |
| Why it matters | The spec says a Placeholder never sits beside a list that has rows (D-DS-100). 39c makes the state reachable before any scan, and the big empty message contradicts the list under it. |
| Suggestion | With rows, draw need-archive as the small start box with its line and button, as before 39c and as the idle state does. Keep the Placeholder for no rows. |
| Decision | Accept, fix now, 2026-11-22. |

### MOD-294

**The ! refused mark is drawn in six page stylesheets, and the ui-kit has no piece for it**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-SHARE |
| Note | 2026-11-22, 39c: the six copies are gone; the pages draw the ui-kit's RefusedLine, and the structure pass found no copy left. |
| Found | 2026-11-22 |
| Evidence | The same 16px round mark and its row are written in ChosenFiles, MoveSteps, Setup, ConnectForm, TellContacts, and Downlink's Companies styles, and MoveItemStep.tsx inlines the markup twice. The copies differ in alignment, margins, and text color. |
| Why it matters | Both plugins draw one design-system element six ways, so a change to the badge, or a look that restyles it, must find every copy, and they already disagree. |
| Suggestion | Add a refused-line piece to the ui-kit, holding the mark and its text, and replace the six copies. UI-022 closes with it. |
| Decision | Accept, fix in 39c (D-DS-102), 2026-11-22. |

### CMT-078

**InfoRow's comment calls it a label and value**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-22: fixed in 39a6. |
| Found | 2026-11-22 |
| Evidence | The comment says one label and value in an info list. InfoRow takes title, detail, and trailing. |
| Why it matters | A reader looking for a key and value row would pick this piece for the wrong job. |
| Suggestion | One row of an info list: its title, a supporting line, and a trailing status or action. |
| Decision | Accept, fix now, 2026-11-22. |

### CMT-077

**GuideTabs says its class only places the text Buttons, but it changes their padding and gap**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-22: fixed in 39a6. |
| Found | 2026-11-22 |
| Evidence | The comment says this is only their place in the row. The rule below sets gap and padding, overriding the Button's own. |
| Why it matters | The comment says the Button is untouched when its size is changed. |
| Suggestion | Say in the comment that the row sets their padding and why, or keep only the place here. |
| Decision | Accept, fix now, 2026-11-22. |

### CMT-079

**theme-audit still says frame.css's sizes wait for chunk 39a**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-CMT |
| Note | 2026-11-22: fixed in 39a6. |
| Found | 2026-11-22 |
| Evidence | The header says frame.css's sizes wait for chunk 39a, and checkSizes skips the frames area. frame.css still holds 11 raw width and height values nothing checks. |
| Why it matters | The exemption has no end anyone can check, and the chunk it names is done. |
| Suggestion | Bring frame.css under the page-size count with its number in theme-allow.json. |
| Decision | Accept, fix now, 2026-11-22. |

### MOD-296

**The frame check's falling-count machinery is spent: every count is zero**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Note | 2026-11-22: fixed in 39a6. |
| Found | 2026-11-22 |
| Evidence | frame-allow.json holds an empty styleBlocks. The --update path, raised, the under-the-allowed branch of countLine, and their tests can only write the empty list again. |
| Why it matters | The tool, its JSON file, its flag, and two tests carry an allow-list that can never hold anything. The rule is now only that a style block holds no look value. |
| Suggestion | Fail when a block holds a look value, and remove frame-allow.json, --update, raised, and the count tests. Note it against D-DS-094. |
| Decision | Accept, fix now, 2026-11-22. |

### UI-027

**GuideTabs' task-name field is a bare input, not the ui-kit's TextField**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-UI |
| Note | 2026-11-22: fixed in 39a6. |
| Found | 2026-11-22 |
| Evidence | GuideTabs renders <input className={styles.field}>, and .field sets only width and max-width. No global input rule exists. |
| Why it matters | The field shows the browser's default border, padding, and focus outline, and a look's --field-* values do not reach it. |
| Suggestion | Use TextField size small with .field for its width only. |
| Decision | Accept, fix now, 2026-11-22. |

### UI-026

**Table's framed form and Reply set Table's own look tokens, so a look's values never reach them**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-THEME |
| Note | 2026-11-22: fixed in 39a6. |
| Found | 2026-11-22 |
| Evidence | Table.module.css sets --table-head-padding and --table-cell-padding on .framed, the table itself, and Reply.module.css sets --table-font-size on .reply. A look sets those tokens on :root, and the nearer value wins. |
| Why it matters | A look that sets table padding changes plain tables and not framed ones, and one that sets the table's font size never reaches a reply. |
| Suggestion | Give the framed form its own knobs read with fallbacks, and have Reply pass a size to Table instead of writing its token. List the knobs in content.md. |
| Decision | Accept, fix now, 2026-11-22. |

