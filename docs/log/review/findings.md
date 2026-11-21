# Review findings

Last reviewed: f82caaec on 2026-11-21, diff, plus uncommitted changes.
Deep reviewed: ae0109bd on 2026-11-21.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `411084b7..f82caaec` and uncommitted | 2026-11-21 | diff |
| `ae0109bd..411084b7` and uncommitted | 2026-11-21 | diff |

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
| [MOD-266](#mod-266) | Low | deferred | mark_value is 89 lines and both refuses and builds the value | plugins/downlink/backend/src/requests/mod.rs:400 |
| [ERR-082](#err-082) | Low | deferred | Downlink's mark checks a read view, then writes in a separate lock | plugins/downlink/backend/src/requests/mod.rs:248 |
| [UI-022](#ui-022) | Low | deferred | Prepare's chosen-files list draws its own framed table and ! badge | plugins/uplink/ui/src/pages/prepare/ChosenFiles.module.css:2 |
| [MOD-262](#mod-262) | Low | deferred | Uplink's Prepare is 114 lines and wires the archive actions twice | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:45 |
| [PERF-011](#perf-011) | Low | accepted | The 600-row checklist re-renders whole on every poll and tick | plugins/uplink/ui/src/pages/accounts/Checklist.tsx:92 |
| [PERF-046](#perf-046) | Low | deferred | Gmail sign-in and the copy's count send one STATUS per folder | plugins/uplink/backend/src/gmail_imap/mod.rs:260 |
| [PERF-045](#perf-045) | Low | deferred | The scan works out every seen host's organization again for each key a message counts toward | plugins/uplink/backend/src/services/scan/organizations/mod.rs:100 |
| [NAME-020](#name-020) | Low | deferred | Core and the shell still call a web task a task | crates/core/src/ai/claude/task.rs:37 |
| [MOD-249](#mod-249) | Low | deferred | Ten more changed components are over 100 lines | apps/desktop/src/shell/assistant/AssistantPanel.tsx:124 |
| [PERF-038](#perf-038) | High | accepted | A resumed Gmail read, scan, or copy fetches everything before its place again | plugins/uplink/backend/src/gmail_imap/pass.rs:70 |
| [MOD-247](#mod-247) | Info | accepted | Counts are pluralised by hand across pages while the ui-kit has counted | packages/ui-kit/src/text/format.ts:7 |
| [SEC-106](#sec-106) | Low | accepted | A grouped Gmail body fetch holds up to 50 unchecked bodies before the size check | plugins/uplink/backend/src/gmail_imap/pass.rs fetch_bodies |
| [PERF-044](#perf-044) | Medium | accepted | Pausing a Guides run waits for every web task already running | plugins/uplink/backend/src/services/guides/run.rs:288 |
| [CMT-069](#cmt-069) | Info | accepted | switchOptions has no comment | plugins/uplink/ui/src/pages/accounts/guide/foundView.ts:17 |
| [MOD-252](#mod-252) | Info | accepted | SelectableRow's flat style is declared in two places | packages/ui-kit/src/content/SelectableRow/SelectableRow.module.css:65 |
| [TEST-050](#test-050) | Low | accepted | Downlink's today() is tested in companyLines.test.ts | plugins/downlink/ui/src/text/companyLines.test.ts:36 |
| [CMT-068](#cmt-068) | Low | accepted | The checklist bar's comment says the active filter is bold, but Done never is | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.tsx:19 |
| [CMT-067](#cmt-067) | Low | accepted | ProposalAsk's doc names a field that does not exist | crates/plugin-api/src/assistant.rs:50 |
| [CMT-066](#cmt-066) | Low | accepted | A stray comment and a garbled reference in Uplink's format.ts | plugins/uplink/ui/src/text/format.ts:137 |
| [CMT-065](#cmt-065) | Low | accepted | Accounts' comment says three tabs | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:215 |
| [UI-021](#ui-021) | Low | accepted | The new-permission box says one more thing while it lists every new line | apps/desktop/src/routes/catalog/PluginDetail.tsx:251 |
| [UI-020](#ui-020) | Low | accepted | The finished scan still says the checklist fills in as the scan goes | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:110 |
| [MOD-251](#mod-251) | Low | accepted | Move pages group numbers with the machine's locale, not the ui-kit's grouped | plugins/uplink/ui/src/pages/move/moveNotes.ts:23 |
| [MOD-250](#mod-250) | Low | accepted | The N fewer or more count sentence is written twice | plugins/uplink/ui/src/pages/move/MoveCheck.tsx:179 |
| [ERR-081](#err-081) | Low | accepted | The Guides search and category carry over between Find new and Check existing | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:95 |
| [MOD-248](#mod-248) | Low | accepted | GuidesTab is past 100 lines again and makes the same run check four times | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:83 |
| [SEC-109](#sec-109) | Low | accepted | The Guides confirmation and the manifest leave out that each service's category is sent | plugins/uplink/backend/src/services/guides/request.rs:34 |
| [SEC-108](#sec-108) | Low | accepted | A body the server does not return is copied as an empty message and counted as copied | plugins/uplink/backend/src/gmail_imap/pass.rs:167 |
| [SEC-107](#sec-107) | Low | accepted | A Claude reply whose usage cannot be read counts as free | crates/core/src/ai/claude/task.rs:292 |
| [CMT-024](#cmt-024) | Low | accepted | Two comments describe the wrong thing | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.module.css:11 |
| [NAME-012](#name-012) | Low | accepted | The index's decisions rows gave the closed folder as a repo path | kit lib/index.mjs logRows |
| [MOD-237](#mod-237) | Low | deferred | Three Uplink test-data tests run past 100 lines, checking many states in turn | plugins/uplink/tools/testdata/src/move_mail/tests.rs:388 |
| [E2E-046](#e2e-046) | Info | deferred | A localized Takeout is read as having no mail | uplink-prepare |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [MOD-267](#mod-267) | Low | fixed | guide_store/store.rs is 639 lines and holds the runs and the guide rows | plugins/uplink/backend/src/services/guide_store/store.rs:405 |
| [PERF-047](#perf-047) | Low | fixed | The end of the Takeout read and 'I sent it' prepare a statement per row | plugins/uplink/backend/src/takeout/mod.rs:300 |
| [MOD-258](#mod-258) | Low | fixed | Takeout filter and contact keys are MAX(n) + 1 from a table name passed in | plugins/uplink/backend/src/takeout/read.rs:297 |
| [MOD-256](#mod-256) | Low | fixed | takeout_file.state has five values in code, three in the model | plugins/uplink/backend/src/takeout/chosen.rs:231 |
| [TEST-052](#test-052) | Low | fixed | The all-or-none commit of chosen files has no test | crates/core/src/plugin_host/chosen.rs:216 |
| [MOD-265](#mod-265) | Low | fixed | The app's own owner being null is decided in four places | crates/core/src/storage/plugins.rs:159 |
| [MOD-264](#mod-264) | Low | fixed | The five stores return two error types, so callers wrap each result | crates/core/src/storage/files.rs:11 |
| [MOD-263](#mod-263) | Low | fixed | The jobs, files and journeys stores depend on the code that calls them | crates/core/src/storage/jobs.rs:9 |
| [MOD-261](#mod-261) | Low | fixed | PluginContext::open_file is used only by a core test | crates/plugin-api/src/context.rs:106 |
| [PERF-054](#perf-054) | Low | fixed | SQLite connections open with no busy timeout | crates/core/src/storage/mod.rs:84 |
| [TEST-051](#test-051) | Low | fixed | The interrupted-removal test no longer makes a partial removal | plugins/downlink/backend/src/remove.rs:233 |
| [CMT-070](#cmt-070) | Low | fixed | Company comments no longer hold after the store move | plugins/downlink/backend/src/companies/mine.rs:58 |
| [NAME-021](#name-021) | Low | fixed | right_id and law_id end in _id but refer to no table | plugins/downlink/backend/migrations/0001-schema.sql:103 |
| [MOD-260](#mod-260) | Low | fixed | A received day after the sent day is held only by the app | plugins/downlink/backend/migrations/0001-schema.sql:84 |
| [MOD-259](#mod-259) | Low | fixed | Column checks in the new schemas have no names | plugins/downlink/backend/migrations/0001-schema.sql:9 |
| [MOD-257](#mod-257) | Low | fixed | The Requests store's edge leaks both ways | plugins/downlink/backend/src/requests/rows.rs:80 |
| [MOD-255](#mod-255) | Low | fixed | Downlink's Sensitive data leaves out the correction text and references | docs/plugins/downlink/data-model.md:208 |
| [MOD-254](#mod-254) | Low | fixed | Downlink's data model and schema disagree in places | docs/plugins/downlink/data-model.md:8 |
| [PERF-053](#perf-053) | Low | fixed | Company search calls the backend on each keystroke and reads every company's domains | plugins/downlink/ui/src/pages/prepare/CompanyLists.tsx:12 |
| [PERF-051](#perf-051) | Low | fixed | Downlink's hand-over and move prepare a statement per row | plugins/downlink/backend/src/companies/store.rs:99 |

## Open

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

### UI-022

**Prepare's chosen-files list draws its own framed table and ! badge**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-SHARE |
| Found | 2026-11-21 |
| Evidence | Lines 2-30 draw a bordered table with a tinted header and dividers; lines 82-94 a round '!' mark. The design system lists a Table and a refused-value badge; ui-kit has neither. |
| Why it matters | The next table, in either plugin, draws its own frame again. |
| Suggestion | Add Table and the badge to ui-kit and use them here. |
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

### PERF-011

**The 600-row checklist re-renders whole on every poll and tick**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | low |
| Rule | PERF-RENDER |
| Note | Fixed in 37p, 2026-11-19: Accounts keeps the old scan, tell, and guides values when a read changed nothing (keepIfSame), so another job's progress no longer redraws the checklist. 2026-11-20 deep review: the poll redraw is gone, but each tick, open and search keystroke still re-sorts and redraws all rows; ServiceGroup and SelectableRow are not memoized (useChecklistView.ts:20-31, Checklist.tsx:162-178, :344-356). Fixed in 37y (2026-11-20, 37y): sort, filter and group in useMemo; ServiceGroup and ServiceRow memoized with stable handlers; selection passed only to its group. 2026-11-20 deep review: a tick still redraws every shown row, since each poll gives new row objects and ServiceRow is memo'd on identity (Checklist.tsx:389). Compare with sameRow, as FindNew does. 2026-11-21 deep review: partly addressed (unchanged reads keep status; rows memoized), but useChecklistActions.ts:25 sets a fresh ScanStatus after a tick, so the row memos miss and up to 600 rows redraw. |
| Found | 2026-11-18 |
| Evidence | Accounts.tsx:106 replaces status on every poll; Checklist.tsx:92-108, 282-311 map every row with inline closures, no memo; every tick returns a full ScanStatus. |
| Why it matters | Up to 600 rows redraw for one change, against the 100 ms tick budget. |
| Suggestion | Memoize ServiceGroup and rows; skip setStatus when nothing changed. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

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

### PERF-038

**A resumed Gmail read, scan, or copy fetches everything before its place again**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | High |
| Confidence | medium |
| Rule | PERF-IPC |
| Note | Fixed in 37y (2026-11-20, 37y, e67cf447): a resumed pass skims UID and Message-ID only, 2,000 a round trip, then fetches in full; resumed scan at 90% of 60,000 messages with 10 ms added: 12.5 s to 7.2 s. 2026-11-20 deep review: fixed for the scan and the copy, not for the Gmail read, which starts every folder at message 1 on resume (gmail_imap/mod.rs:325, :354, :394-396). |
| Found | 2026-11-20 |
| Evidence | walk fetches every batch from message 1 and only then drops the first skip messages; the scan fetch is full header blocks (pass.rs:247); the Gmail read keeps no place (gmail_imap/mod.rs:325, :394-396). |
| Why it matters | At d27-huge, a scan paused at 90% re-downloads about 225,000 header blocks (roughly 0.5-0.9 GB) before new work, on every launch while a job is under way (D-GM-141). |
| Suggestion | Keep each folder's place (folder index and last UID, as each_new_header does with ReadTo), or fetch only MESSAGE-ID during the skip. Settles: time a resumed Gmail scan at 90% of d27-huge against GreenMail. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### MOD-247

**Counts are pluralised by hand across pages while the ui-kit has counted**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 37y (2026-11-20, 37y): counted on every count-and-noun plural in the UI; number words (dueLines monthWords, followLines, removeLines) kept as words. 2026-11-20 deep review: hand-written counts remain: moveNotes.ts:26 'Ready. N folders', FindNew.tsx:130 'N services already have our guide', guides/view.rs:122 pluralises task and source by hand. |
| Found | 2026-11-20 |
| Evidence | About 20 hand-written plurals, e.g. guidesText.ts:93, TellContacts.tsx:216, :343, Downlink rows.ts:111, dueLines.ts:13, progressLines.ts:22, assistantNotes.ts:17, and guides/view.rs:103. |
| Why it matters | 5,000 contacts show as 5000 people in one place and 5,000 where counted is used; each new count writes the rule again. |
| Suggestion | Use counted where the noun is regular, counted(n, "person", "people") otherwise. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### SEC-106

**A grouped Gmail body fetch holds up to 50 unchecked bodies before the size check**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-PARSE |
| Note | Fixed in 37y, 2026-11-20: fetch_bodies keeps a body only within MAX_MESSAGE and notes one past it as None, so it is not refetched. 2026-11-20 deep review: the size check now runs per body, but a group is bounded only by stated sizes (50 x 64 MiB possible), and bodies for UIDs not asked for are kept (pass.rs:376-386). Stop once received bytes pass BODY_GROUP_BYTES and skip UIDs not in the list. |
| Found | 2026-11-20 |
| Evidence | fetch_bodies inserts every body the server returns; within_limit (MAX_MESSAGE) runs later per message; the 8 MiB group cap uses the server's stated RFC822.SIZE, which the code says it does not trust. |
| Why it matters | Before PERF-039 one unchecked body was in memory at a time; a server that understates sizes can now put 50 in memory at once. The server is Gmail, so the risk is small. |
| Suggestion | Drop a body over MAX_MESSAGE as it is inserted, or stop reading the group once the bytes received pass BODY_GROUP_BYTES. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### PERF-044

**Pausing a Guides run waits for every web task already running**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Medium |
| Confidence | medium |
| Rule | PERF-BOUND |
| Found | 2026-11-20 |
| Evidence | pause() is checked only in start_next; send_all blocks in a thread scope until every web task returns, each up to TASK_LIMIT 300 s per round for 4 rounds; pause_all_jobs gives up after 30 s (jobs/control.rs:11), used before an update installs and a data-folder move. |
| Why it matters | A pause holds the job busy far past the 1 s budget, and an update or folder move during a run is refused with 'A job is still stopping'. No decision covers Pause. |
| Suggestion | Pass a cancel from pause into the web task and count the unspent share as SEC-104 does, or record the wait as a decision and a Known cost. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### CMT-069

**switchOptions has no comment**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Info |
| Confidence | high |
| Rule | CS-CMT |
| Found | 2026-11-20 |
| Evidence | Exported function with no one-line purpose; its neighbours have one. |
| Why it matters | CS-CMT asks every public function for a purpose line. |
| Suggestion | 'The guides a tab's switch offers, in order.' |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### MOD-252

**SelectableRow's flat style is declared in two places**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-20 |
| Evidence | .flat at :33 and :65, .flat .text at :59 and :70, from D-DS-045 and D-DS-059. |
| Why it matters | A reader finds half the flat row's layout. |
| Suggestion | Merge each pair and keep both decision IDs in one comment. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### TEST-050

**Downlink's today() is tested in companyLines.test.ts**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Found | 2026-11-20 |
| Evidence | The 'today is the local calendar day' test imports ./today.ts, which has no test file. |
| Why it matters | A change to today.ts gives no hint where its test lives. |
| Suggestion | Move it to text/today.test.ts. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### CMT-068

**The checklist bar's comment says the active filter is bold, but Done never is**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | medium |
| Rule | CS-CMT |
| Found | 2026-11-20 |
| Evidence | Done returns <Status> before the active check, so filtering by Done bolds nothing. |
| Why it matters | Either the comment or the Done case is wrong. |
| Suggestion | Say Done keeps its icon in place of bold, or bold it when active. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### CMT-067

**ProposalAsk's doc names a field that does not exist**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Found | 2026-11-20 |
| Evidence | 'The app calls the user's tool with `service`'; the struct's query field is `search`. |
| Why it matters | This is the plugin contract a plugin author reads first. |
| Suggestion | Say `search`. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### CMT-066

**A stray comment and a garbled reference in Uplink's format.ts**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Found | 2026-11-20 |
| Evidence | :137 'A list in words' sits above capitalize's own comment; :93 cites '(DS-GM-27 `ines`, DS-GM-28)'. |
| Why it matters | The first reads as capitalize's doc; the second cites nothing findable. |
| Suggestion | Delete :137 and fix the reference at :93. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### CMT-065

**Accounts' comment says three tabs**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Found | 2026-11-20 |
| Evidence | 'Three tabs: the scan, the checklist, and telling contacts'; TABS has four. |
| Why it matters | The component's lead comment describes the page before Guides. |
| Suggestion | Name the four tabs, and that Guides shows only with the assistant on. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### UI-021

**The new-permission box says one more thing while it lists every new line**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATUS |
| Found | 2026-11-20 |
| Evidence | Heading 'This version asks for one more thing' above lines.map over a string[]. |
| Why it matters | An update that adds two lines is described as one. |
| Suggestion | Build the heading from lines.length. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### UI-020

**The finished scan still says the checklist fills in as the scan goes**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATUS |
| Found | 2026-11-20 |
| Evidence | The done branch reads 'The checklist fills in as the scan goes.' |
| Why it matters | The line contradicts the state it shows in. |
| Suggestion | A done line that says the checklist is complete. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### MOD-251

**Move pages group numbers with the machine's locale, not the ui-kit's grouped**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-20 |
| Evidence | Bare toLocaleString() in moveNotes.ts:23 and :87, MoveItemStep.tsx:256, MoveCheck.tsx:181, Copy.tsx (6 places), moveSteps.ts:96, MoveItems.tsx:59, overviewParts.ts:208. |
| Why it matters | On a German or French machine these show 1.234 or 1 234 beside counted lines that show 1,234. |
| Suggestion | Use grouped(), or counted() where a noun follows. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### MOD-250

**The N fewer or more count sentence is written twice**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-20 |
| Evidence | MoveCheck.tsx:179-198 difference() and result(); moveNotes.ts:82-89 copyResult builds the same sentence with 'at {site}'. |
| Why it matters | The two Move checks word one result differently, and only one copy can be tested. |
| Suggestion | One countDifference in moveNotes.ts with a test, called by both. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### ERR-081

**The Guides search and category carry over between Find new and Check existing**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Found | 2026-11-20 |
| Evidence | GuidesTab holds one search and one category for both lists; setView resets neither; each menu offers only its own list's categories. |
| Why it matters | A category picked in Find new that Check existing lacks leaves Check existing empty under a menu with no matching choice. |
| Suggestion | Clear the filter on a view switch, or hold it per view. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### MOD-248

**GuidesTab is past 100 lines again and makes the same run check four times**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Found | 2026-11-20 |
| Evidence | 111 lines (MOD-205 cut it to 91). The view-row filters (D-DS-053) added state and a filters block; `runsOn === view && (going \|\| ended)` is written four ways at :109, :131, :141, :155. |
| Why it matters | One rule decides whether the filters, the run panel and each list show, and a change has to be made in four places that already read differently. |
| Suggestion | Compute runShown once and move the filters into a useGuidesFilters hook. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### SEC-109

**The Guides confirmation and the manifest leave out that each service's category is sent**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | SEC-CLAIM |
| Found | 2026-11-20 |
| Evidence | request.rs:34 and :60 put category into every request (test :133 asserts it); FetchDialog.tsx:64-72 lists name, organization and tasks only; manifest.toml:71 says name, domains, task names. |
| Why it matters | The dialog is the run's one yes (D-GM-119) and the manifest line is what the Catalog shows; a category such as Health goes to Anthropic unshown. |
| Suggestion | Add the category to the dialog and the manifest sends line, or drop it from Request if the prompt does not need it. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### SEC-108

**A body the server does not return is copied as an empty message and counted as copied**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-FAIL |
| Found | 2026-11-20 |
| Evidence | pass.rs:167-171: a UID missing from fetch_bodies' map gives within_limit(Vec::new()), so Copier::send (copy/run.rs:177-209) APPENDs empty bytes and counts it copied. fetch_bodies leaves a UID out when the server sends no item or no body, as when the message was deleted mid-copy. |
| Why it matters | The new mailbox gets a blank message and the GM-10 count calls it done; the user decides when to leave Gmail on these counts. |
| Suggestion | Count a UID the server did not return as turned away, or refetch it alone once; never append an empty body. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### SEC-107

**A Claude reply whose usage cannot be read counts as free**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-FAIL |
| Found | 2026-11-20 |
| Evidence | task.rs:292 `read_usage(&reply).unwrap_or_default()`; read_usage (messages.rs:176-178) is None when usage is missing or a field is null, so the round counts 0 micros and no searches or fetches. |
| Why it matters | Each such task can pass the run's cap by up to its share (500,000 micros), and the next round sees the full search and fetch allowance again, which SEC-095 closed. |
| Suggestion | Treat a reply with no readable usage as the no-reply case: count the unspent share and stop the task; make the fields Option<u64> so a null reads as zero. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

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

### MOD-267

**guide_store/store.rs is 639 lines and holds the runs and the guide rows**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SIZE |
| Note | Fixed in 38v, 2026-11-21: the run types moved to guide_store/runs.rs; every Guides SQL statement stays in store.rs (FREE-STORE), now 518 lines. |
| Found | 2026-11-21 |
| Evidence | Lines 1-403 hold the run types and SQL (ServiceState, RunState, RunKind, Run, start_run, end_run, ticks, delete_asked); 405-638 the found-guide, flag, and checked-guide SQL. structure.txt: 639 lines, over 600. |
| Why it matters | Past the 600-line flag line; a change to a found guide is looked for in a file mostly about runs. |
| Suggestion | Split at line 405: the run types and functions into guide_store/runs.rs, the found, flag, and checked SQL kept in store.rs as the Guides part's store. |
| Decision | Accept, fix now, 2026-11-21. |

### PERF-047

**The end of the Takeout read and 'I sent it' prepare a statement per row**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | PERF-LOOP |
| Note | 2026-11-21 deep review: still per-row execute at takeout/read.rs:306, 318, 324, 395 and 172, and the new takeout/chosen.rs:224 and 270 (files_added). Fixed in 38v, 2026-11-21: the Takeout read, files_added, Gmail folders, and I sent it each run one prepare_cached statement per loop, in the store modules. |
| Found | 2026-11-20 |
| Evidence | conn.execute in loops at takeout/mod.rs:300, :307, :323, :382, :502; tell/mod.rs:535; gmail_imap/mod.rs:283. |
| Why it matters | Within budget (17 ms at d27-huge), but PERF-031, -032 and -041 fixed the same pattern elsewhere. |
| Suggestion | prepare_cached once per loop. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### MOD-258

**Takeout filter and contact keys are MAX(n) + 1 from a table name passed in**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | DATA-KEY |
| Note | Fixed in 38v, 2026-11-21: takeout_filter and contact ids are assigned by the database; next() and its format! are gone. |
| Found | 2026-11-21 |
| Evidence | `next(table)` runs `format!("SELECT COALESCE(MAX(n) + 1, 0) FROM {table}")` for takeout_filter and contact, whose `n` is the key; the name is a closure argument, not a module constant. |
| Why it matters | DATA-KEY forbids max(id) + 1; FREE-SQL allows format! only from constants; the sql schema check skips it. |
| Suggestion | In 38v, let the database assign `n` or add a position column. |
| Decision | Accept, fix in 38v (Uplink reset), 2026-11-21. |

### MOD-256

**takeout_file.state has five values in code, three in the model**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-DATA |
| Note | Fixed in 38v, 2026-11-21: one FileState enum with is_waiting and is_in_use (takeout/store.rs), and a check on takeout_file.state; the five states are in the model. |
| Found | 2026-11-21 |
| Evidence | The model and 0027 say chosen, read, replace; code also writes `replacing` (`chosen.rs:495`) and `retired` (`read.rs:156`); bare strings compared in three files, and the waiting test written three times. |
| Why it matters | The model misses two states, and a new state has to be found by string search. |
| Suggestion | In 38v, hold the states with a column check and one enum with `is_waiting()`; add them to the model. |
| Decision | Accept, fix in 38v (Uplink reset), 2026-11-21. |

### TEST-052

**The all-or-none commit of chosen files has no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Note | Fixed in 38w, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | add_rows and repoint_moved commit in one transaction (PERF-052); no test fails a pick midway. |
| Why it matters | A later edit to the loop could drop the all-or-none rule unnoticed. |
| Suggestion | One test that fails the second insert and asserts no row stays. |
| Decision | Accept, fix now in 38w, 2026-11-21. |

### MOD-265

**The app's own owner being null is decided in four places**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 38w, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | storage/jobs.rs owner() maps APP_JOBS to None; app/secrets.rs entry_owner maps RESERVED_ID; backup.rs repeats the test; plugins.rs writes the literal 'app' in SQL. |
| Why it matters | A change to the reserved id misses the SQL literal. |
| Suggestion | One owner helper in storage/mod.rs, and bind RESERVED_ID as a parameter. |
| Decision | Accept, fix now in 38w, 2026-11-21. |

### MOD-264

**The five stores return two error types, so callers wrap each result**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-BOIL |
| Note | Fixed in 38w, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | files.rs and plugins.rs return rusqlite::Result; jobs, journeys and settings return CoreError; about 15 callers add Ok(store::...?), and plugin_host/files.rs keeps forwarders that only call the store. |
| Why it matters | Each new store function adds a wrapper at each caller. |
| Suggestion | Return CoreError from every store and call it directly where a forwarder adds nothing. |
| Decision | Accept, fix now in 38w, 2026-11-21. |

### MOD-263

**The jobs, files and journeys stores depend on the code that calls them**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 38w, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | storage/jobs.rs imports crate::jobs::{job_id, parse_state, APP_JOBS}; storage/files.rs imports plugin_host::chosen::Row; storage/journeys.rs imports plugin_host::journey::JourneyPlace; jobs/mod.rs re-exports storage::jobs, so the two import each other and each function has two paths; parse_state became pub(crate) only for the store. |
| Why it matters | The job row mapping is split across two modules in a cycle, against one store per part (D-APP-091). |
| Suggestion | Move job_id, APP_JOBS, parse_state, Row and JourneyPlace into their stores; callers import from storage; drop the re-export. |
| Decision | Accept, fix now in 38w, 2026-11-21. |

### MOD-261

**PluginContext::open_file is used only by a core test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Note | Fixed in 38w, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | `open_file` and `ApprovedFiles::open` (`files.rs:56`) have one caller, `crates/core/tests/core.rs:520`; Uplink reads through `open_entries`. |
| Why it matters | A trait method and its implementation stay alive for one test since D-APP-083. |
| Suggestion | Remove both and point the test at `open_entries`. |
| Decision | Accept, fix in 38w (core store modules), 2026-11-21. |

### PERF-054

**SQLite connections open with no busy timeout**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-CONN |
| Note | Fixed in 38w, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | `open_with` sets WAL, foreign_keys and secure_delete, never `busy_timeout`; writes share one `Mutex<Connection>` per file. |
| Why it matters | A second connection, or `wal_checkpoint(TRUNCATE)` in Downlink's `remove.rs:96`, fails at once on a lock instead of waiting; one connection per file today, so the risk is small. |
| Suggestion | Call `conn.busy_timeout(...)` in `open_with`, its value a budget in hot-paths.md. |
| Decision | Accept, fix in 38w (core store modules), 2026-11-21. |

### TEST-051

**The interrupted-removal test no longer makes a partial removal**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in 38u, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | The test says requests are deleted before the company row fails; since the reset they go by cascade, and its BEFORE DELETE trigger aborts before any cascade. The skip-list insert before it is not checked. |
| Why it matters | It describes a state the code cannot reach, and leaves the one partial write unchecked. |
| Suggestion | Abort from an AFTER DELETE ON request trigger, assert skipped_company is unchanged, and fix the comment. |
| Decision | Accept, fix now in 38u, 2026-11-21. |

### CMT-070

**Company comments no longer hold after the store move**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 38u, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | `mine.rs:85-86` says the SQL in `save_own` holds the rule (now `store::update_own`); `checked` says 'for a company from the list' and `domains` 'from Uplink, empty for others', but matched own companies have both. |
| Why it matters | They send a reader to the wrong function and describe two fields the UI reads wrongly. |
| Suggestion | Point at `store::update_own`; reword `checked` and `domains`. |
| Decision | Accept, fix now in 38u, 2026-11-21. |

### NAME-021

**right_id and law_id end in _id but refer to no table**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | DATA-NAME |
| Note | Fixed in 38u, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | `request_right.right_id` is one of four fixed values; `request.law_id` is an id in the shipped laws file. |
| Why it matters | A reader expects a foreign key behind each `_id`. |
| Suggestion | Rename to `request_right.kind` and `request.law_code`, or list them under Exceptions. |
| Decision | Accept, fix now in 38u, 2026-11-21. |

### MOD-260

**A received day after the sent day is held only by the app**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | DATA-CHECK |
| Note | Fixed in 38u, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | `requests/mod.rs:502-510` refuses received before sent, and dates on an unsent request; the schema checks only each day's format. |
| Why it matters | A restore or later import could store a received day with no send, or one before it. |
| Suggestion | Add `check_request_received`: received_on is null, or sent_on is set and received_on >= sent_on; add it to the model. |
| Decision | Accept, fix now in 38u, 2026-11-21. |

### MOD-259

**Column checks in the new schemas have no names**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | FREE-NAME |
| Note | Fixed in 38u, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | Table-level checks are named (`check_request_sent`); column checks, such as `origin`, `status`, every LIKE day check, and core's `appearance` and flag checks, are not. |
| Why it matters | The two schemas hold FREE-NAME only in part. |
| Suggestion | Name each column check, or say in FREE-NAME that it covers table-level constraints only. |
| Decision | Accept, fix now in 38u, 2026-11-21. |

### MOD-257

**The Requests store's edge leaks both ways**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | FREE-STORE |
| Note | Fixed in 38u, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | `rows.rs:80` builds `format!("{SELECT} ORDER BY id")` from the store's constant, outside the store; `law_of`, a laws lookup with no SQL, sits in `requests/store.rs:444`. |
| Why it matters | A reviewer reading store.rs misses the rows.rs query, and looks for a laws lookup in the wrong module. |
| Suggestion | Add `store::all_requests`; move `law_of` beside the laws. |
| Decision | Accept, fix now in 38u, 2026-11-21. |

### MOD-255

**Downlink's Sensitive data leaves out the correction text and references**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-DATA |
| Note | Fixed in 38u, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | The user's own data lists residence, company_detail, letters, drafts, and event notes and letters, but not `request.correction` (the user's words, a canary in `remove.rs:144`), `company.reference`, or `request_event.reference`. |
| Why it matters | A field missing from Sensitive data is one a later export, log or assistant feature may treat as public. |
| Suggestion | Add request.correction to the user's own; list company.reference and request_event.reference as identifiers for the user. |
| Decision | Accept, fix now in 38u, 2026-11-21. |

### MOD-254

**Downlink's data model and schema disagree in places**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-DATA |
| Note | Fixed in 38u, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | The model says 12 tables in 4 parts; the schema has 11. `list_checked_on` says null when not from the list, yet own and Uplink matches have it (`store.rs:110`). Three `<> ''` checks (skipped_company.value, request.country_code, residence.country_code) are missing from the model. `docs/app/data-model.md:3` still says Downlink's comes from 38u. |
| Why it matters | CS-DATA keeps model and schema in step; a reader trusting the count or the null note is misled. |
| Suggestion | Make it 11; null note 'matched no list entry'; add the three checks; link Downlink's model from the app's. |
| Decision | Accept, fix now in 38u, 2026-11-21. |

### PERF-053

**Company search calls the backend on each keystroke and reads every company's domains**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-INPUT |
| Note | Fixed in 38u, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | `useListSearch` calls `downlinkSearchCompanies` on each query change with no pause; `search.rs:44-52` runs `store::match_keys`, which adds a correlated `group_concat` of domains the search never uses, then folds every name. |
| Why it matters | Up to 500 companies read and folded before scanning 5,000 entries, per keystroke, unmeasured against the 100 ms budget. |
| Suggestion | Wait for a pause of about 150 ms before calling, and give search a store query of `list_slug` and `name` only. |
| Decision | Accept, fix now in 38u, 2026-11-21. |

### PERF-051

**Downlink's hand-over and move prepare a statement per row**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | PERF-LOOP |
| Note | Fixed in 38u, 2026-11-21. |
| Found | 2026-11-21 |
| Evidence | `handover.rs:87-111` calls `store::insert` per service; `insert` and `add_domains` use `conn.execute`/`prepare` per call; `moves.rs:24-42` calls `move_unsent` per unsent request. Both run inside one transaction. |
| Why it matters | Up to 600 services (about 1,200 preparations) or 1,200 requests per run; within budget but against the rule, as PERF-031 and PERF-047. |
| Suggestion | Use `prepare_cached` in `insert`, `add_domains` and `move_unsent`. |
| Decision | Accept, fix now in 38u, 2026-11-21. |

