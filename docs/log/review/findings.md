# Review findings

Last reviewed: e67cf447 on 2026-11-20, diff, plus uncommitted changes.
Deep reviewed: 1e865405 on 2026-11-20.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `1e865405..e67cf447` and uncommitted | 2026-11-20 | diff |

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
| [CMT-024](#cmt-024) | Low | accepted | Two comments describe the wrong thing | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.module.css:11 |
| [NAME-012](#name-012) | Low | accepted | The index's decisions rows gave the closed folder as a repo path | kit lib/index.mjs logRows |
| [MOD-237](#mod-237) | Low | deferred | Three Uplink test-data tests run past 100 lines, checking many states in turn | plugins/uplink/tools/testdata/src/move_mail/tests.rs:388 |
| [E2E-046](#e2e-046) | Info | deferred | A localized Takeout is read as having no mail | uplink-prepare |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [PERF-043](#perf-043) | Low | fixed | The scan clones each message's date before filtering it | plugins/uplink/backend/src/services/scan/organizations/mod.rs:85 |
| [CMT-064](#cmt-064) | Info | fixed | saved_tool_servers has no comment | crates/core/src/ai/tool_server.rs:214 |
| [SEC-106](#sec-106) | Low | fixed | A grouped Gmail body fetch holds up to 50 unchecked bodies before the size check | plugins/uplink/backend/src/gmail_imap/pass.rs fetch_bodies |
| [PERF-011](#perf-011) | Low | fixed | The 600-row checklist re-renders whole on every poll and tick | plugins/uplink/ui/src/pages/accounts/Checklist.tsx:92 |
| [MOD-203](#mod-203) | Low | fixed | Find and Check repeat the same start, queue, and tick code | plugins/uplink/backend/src/services/guides/run.rs:36 |
| [MOD-232](#mod-232) | Low | fixed | Select all builds the whole Move view in the command just to get folder names | apps/desktop/src-tauri/src/commands/uplink/moving.rs:48 |
| [ARCH-008](#arch-008) | Medium | fixed | The shell and core carry the Gmail plugin's guide wording | `ProposalCard.tsx:29` |
| [UI-018](#ui-018) | Low | fixed | The assistant's question box draws its own framed field and shows no keyboard focus | apps/desktop/src/shell/assistant/AssistantPanel.tsx:333 |
| [UI-019](#ui-019) | Low | fixed | The replace-with-found-guide dialog always says our guide brings yours back | plugins/uplink/ui/src/pages/accounts/guide/useReplaceFound.tsx:50 |
| [NAME-019](#name-019) | Low | fixed | Task means both a guide's tab and a Claude web task in the same code | plugins/uplink/backend/src/services/guides/run.rs:29 |
| [MOD-247](#mod-247) | Info | fixed | Counts are pluralised by hand across pages while the ui-kit has counted | packages/ui-kit/src/text/format.ts:7 |
| [MOD-246](#mod-246) | Low | fixed | guides::run::send_all is over 100 lines again | plugins/uplink/backend/src/services/guides/run.rs:213 |
| [MOD-245](#mod-245) | Low | fixed | Companies regrew to 126 lines and writes its list refetch twice | plugins/downlink/ui/src/pages/prepare/Companies.tsx:19 |
| [MOD-244](#mod-244) | Info | fixed | The registrable-domain rule lives in guide_proposal.rs and is used by the scan | plugins/uplink/backend/src/services/guide_proposal.rs:293 |
| [TEST-049](#test-049) | Low | fixed | Uplink's lib.rs holds the tests for provider choice, the Takeout read, Tell, and a migration | plugins/uplink/backend/src/lib.rs:333 |
| [CMT-063](#cmt-063) | Low | fixed | The model data limit's comment says per request, but a proposal sends several blocks each cut on its own | crates/core/src/ai/marked.rs:5 |
| [ERR-080](#err-080) | Low | fixed | The download slot is given back by hand in three places beside the guard written for it | crates/core/src/ai/local/models.rs:240 |
| [SEC-104](#sec-104) | Low | fixed | A task with no reply is counted without the pages it may have read | crates/core/src/ai/claude/task.rs:282 |
| [SEC-105](#sec-105) | Low | fixed | A web task with no share set runs with no cap in core | crates/plugin-api/src/web_task.rs:25 |
| [PERF-042](#perf-042) | Low | fixed | The Guides view looks up and clones each row's shipped guide per task, and a tick builds the lists twice | plugins/uplink/backend/src/services/guides/list.rs:117 |
| [PERF-041](#perf-041) | Low | fixed | Per-row statements on the IMAP paths are not prepared once | plugins/uplink/backend/src/gmail_imap/mod.rs:438 |
| [PERF-040](#perf-040) | Medium | fixed | A copy pass reads every Message-ID of every destination folder with no paging or pause | plugins/uplink/backend/src/moving/copy/run.rs:291 |
| [PERF-039](#perf-039) | High | fixed | The Gmail copy fetches each message body in its own round trip | plugins/uplink/backend/src/gmail_imap/pass.rs:127 |
| [PERF-038](#perf-038) | High | fixed | A resumed Gmail read, scan, or copy fetches everything before its place again | plugins/uplink/backend/src/gmail_imap/pass.rs:70 |

## Open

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

### PERF-043

**The scan clones each message's date before filtering it**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | PERF-ALLOC |
| Note | Fixed in 37y, 2026-11-20: only the kept day is copied. |
| Found | 2026-11-20 |
| Evidence | let year_date = date.clone().filter(...); clippy redundant_clone fires (perf-clippy.txt). The rest of PERF-007 is fixed. |
| Why it matters | About 250,000 small allocations on the largest Takeout, well inside the scan's budget. |
| Suggestion | Use date.as_deref() and clone only the one kept, or move date after its last use. |
| Decision | Accept, fix now, 2026-11-20. |

### CMT-064

**saved_tool_servers has no comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 37y, 2026-11-20: one-line comment added. |
| Found | 2026-11-20 |
| Evidence | The only Core method in its block without a one-line purpose (structure scan). |
| Why it matters | A reader cannot tell saved from listed servers. |
| Suggestion | One line: the addresses kept in settings, not the ones listed live. |
| Decision | Accept, fix now, 2026-11-20. |

### SEC-106

**A grouped Gmail body fetch holds up to 50 unchecked bodies before the size check**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-PARSE |
| Note | Fixed in 37y, 2026-11-20: fetch_bodies keeps a body only within MAX_MESSAGE and notes one past it as None, so it is not refetched. |
| Found | 2026-11-20 |
| Evidence | fetch_bodies inserts every body the server returns; within_limit (MAX_MESSAGE) runs later per message; the 8 MiB group cap uses the server's stated RFC822.SIZE, which the code says it does not trust. |
| Why it matters | Before PERF-039 one unchecked body was in memory at a time; a server that understates sizes can now put 50 in memory at once. The server is Gmail, so the risk is small. |
| Suggestion | Drop a body over MAX_MESSAGE as it is inserted, or stop reading the group once the bytes received pass BODY_GROUP_BYTES. |
| Decision | Accept, fix now, 2026-11-20. |

### PERF-011

**The 600-row checklist re-renders whole on every poll and tick**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | low |
| Rule | PERF-RENDER |
| Note | Fixed in 37p, 2026-11-19: Accounts keeps the old scan, tell, and guides values when a read changed nothing (keepIfSame), so another job's progress no longer redraws the checklist. 2026-11-20 deep review: the poll redraw is gone, but each tick, open and search keystroke still re-sorts and redraws all rows; ServiceGroup and SelectableRow are not memoized (useChecklistView.ts:20-31, Checklist.tsx:162-178, :344-356). Fixed in 37y (2026-11-20, 37y): sort, filter and group in useMemo; ServiceGroup and ServiceRow memoized with stable handlers; selection passed only to its group. |
| Found | 2026-11-18 |
| Evidence | Accounts.tsx:106 replaces status on every poll; Checklist.tsx:92-108, 282-311 map every row with inline closures, no memo; every tick returns a full ScanStatus. |
| Why it matters | Up to 600 rows redraw for one change, against the 100 ms tick budget. |
| Suggestion | Memoize ServiceGroup and rows; skip setStatus when nothing changed. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### MOD-203

**Find and Check repeat the same start, queue, and tick code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 37c, 2026-11-17. 2026-11-19, 37f deep review: start and start_check share begin, but queue and check_queue (run.rs:133-220) still repeat the same walk. 2026-11-19, 37t: one start(ctx, kind, cap) and one queue with a per-kind step (guides/run.rs); one set_ticks(ctx, kind) in view.rs; the shell shares start_run and set_ticks by GuidesRunKind; one tick store by RunKind already. 2026-11-20 deep review: start, queue and set_ticks are one function each, but the per-kind read of ticked rows is still written three times (run.rs:50-62, :132-182, view.rs:155-170), and Check's cap comes from two places. Fixed in 37y (2026-11-20, 37y): one ticked() and apply_ticks() over the Pick trait for both kinds, one next_cap() for the cap; the Tauri commands are thin wrappers over shared start_run and set_ticks. |
| Found | 2026-11-17 |
| Evidence | start/start_check, queue/check_queue, the two Tauri start and tick commands, the two tick stores, and the two tick restores repeat each other; ticks are cleared two ways. |
| Why it matters | Each Guides change touches both halves, and they have drifted. |
| Suggestion | One start(ctx, kind, cap), one queue with a per-kind step, one tick store by RunKind, one apply_ticks, one shell helper. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### MOD-232

**Select all builds the whole Move view in the command just to get folder names**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 37n: choose_all_folders reads the folder names itself; the command only calls it, 2026-11-19. 2026-11-20 deep review: Select all fixed; Connect still builds the whole Move view twice (commands/uplink/moving.rs:152, :155). Fixed in 37y (2026-11-20, 37y): view::folder_names; copy connect reads folder names itself; copy_folders removed. |
| Found | 2026-11-19 |
| Evidence | uplink_move_choose_all calls move_view for the names, then move_view again; the junk rule lives in the plugin's choose_all_folders. |
| Why it matters | Plugin logic sits in the command, and each Select all builds the view twice. |
| Suggestion | choose_all_folders(ctx, included) reads the folder names itself; the command only calls it and returns the view. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### ARCH-008

**The shell and core carry the Gmail plugin's guide wording**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | project-structure.md, apps/desktop and crates/core |
| Note | Reviewed 2026-11-03 at 14fa2e9, deep: evidence moved to panelNotes.ts:5 and ProposalCard.tsx:70-71. 2026-11-20, 37x: AssistantProposal.wording carries Uplink's Save label, note, and replace dialog; ProposalCard.tsx, panelNotes.ts, AssistantPanel.tsx and proposal.rs carry no plugin words, with plain fallbacks before a reply (D-APP-082). DEFAULT_TOOL_TEXT and ToolServerRows' example were already gone. 2026-11-20 deep review: Save, note and replace wording now come from the plugin, but ProposalCard.tsx:156 (Not a domain from your mail) and :74-75 (nothing else from your mail) still carry mail wording. Fixed in 37y (2026-11-20, 37y): ProposalWording.marked and ProposalAsk.data_from carry the plugin's words; ProposalCard and its comment name no plugin. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `ProposalCard.tsx:29` names `gm-accounts-ai` and GM-29, and the file has fixed plugin text at `:40`, `:87`, `:95`, `:105`, and `:113-114`. `proposal.rs:164` says "Confirm that this replaces your guide." `tool_server.rs:22` has `DEFAULT_TOOL_TEXT` about changing the email address. `AssistantPanel.tsx:264` falls back to "Ask about this move". `ToolServerRows.tsx:88` says "such as Find a guide". |
| Why it matters | A second plugin that uses proposals would show "Save as my guide", or the shell and core would need per-plugin branches. The rest of the panel already takes its words from the plugin. |
| Suggestion | Have the plugin supply the proposal's wording in `AssistantProposal`, the default tool text from the plugin or manifest, and a generic panel fallback. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### UI-018

**The assistant's question box draws its own framed field and shows no keyboard focus**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SHARE |
| Note | Fixed in 37y (2026-11-20, 37y): .ask:focus-within shows focus on the frame, as SearchField does; the framed field is kept to match its frame. |
| Found | 2026-11-20 |
| Evidence | AskForm renders a bare input inside a framed .ask form (AssistantPanel.module.css:120-128); .input sets outline: none (:130-140) with no :focus-within rule; ui-kit SearchField and Field draw the same shape with a focus state. |
| Why it matters | A field belongs to the ui-kit, and a keyboard user tabbing into the assistant's input sees no change (CS-UI). |
| Suggestion | Use the ui-kit TextField or an inline-button field variant; at least add .ask:focus-within as SearchField does. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### UI-019

**The replace-with-found-guide dialog always says our guide brings yours back**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATUS |
| Note | Fixed in 37y (2026-11-20, 37y): replaceKeptLine(tab) promises our guide back only when ours covers the tab, with a test. |
| Found | 2026-11-20 |
| Evidence | It always shows 'Our guide stays, and Use our guide still brings it back.' (used by FoundGuide.tsx:59, Review.tsx:103); the assistant's dialog branches on has_ours (guide_proposal.rs:394-397). |
| Why it matters | On a service with no guide of ours it promises a way back that does not exist, just before deleting what the user wrote. |
| Suggestion | Send the replace wording or a hasOurs flag with the tab, and take the line from it. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### NAME-019

**Task means both a guide's tab and a Claude web task in the same code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-NAME |
| Note | Fixed in 37y (2026-11-20, 37y): Web task row in the word list; web_task, WEB_TASK_LIMIT_MICROS, Started.web_tasks. |
| Found | 2026-11-20 |
| Evidence | The word list says Task is a tab of a service's guide (project-structure.md:305); run.rs uses Next.asked: Vec<TaskId> for guide tasks beside TASK_LIMIT_MICROS, Started.tasks and request.task() for Claude web tasks. |
| Why it matters | One word, one meaning; the cap is checked against these counts. |
| Suggestion | Add a Web task row to the word list and name the plugin-side values web_task, WEB_TASK_LIMIT_MICROS, Started.web_tasks. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### MOD-247

**Counts are pluralised by hand across pages while the ui-kit has counted**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 37y (2026-11-20, 37y): counted on every count-and-noun plural in the UI; number words (dueLines monthWords, followLines, removeLines) kept as words. |
| Found | 2026-11-20 |
| Evidence | About 20 hand-written plurals, e.g. guidesText.ts:93, TellContacts.tsx:216, :343, Downlink rows.ts:111, dueLines.ts:13, progressLines.ts:22, assistantNotes.ts:17, and guides/view.rs:103. |
| Why it matters | 5,000 contacts show as 5000 people in one place and 5,000 where counted is used; each new count writes the rule again. |
| Suggestion | Use counted where the noun is regular, counted(n, "person", "people") otherwise. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### MOD-246

**guides::run::send_all is over 100 lines again**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | Fixed in 37y (2026-11-20, 37y): send_all split into Sending::start_next and Sending::answered. |
| Found | 2026-11-20 |
| Evidence | run.rs:213-318 is 105 lines after SEC-098's held limits and OverShare branch; MOD-199 had brought it under 100. |
| Why it matters | The cap rule (D-GM-068, SEC-098) is the logic most likely to change, and it sits in one long body of closures. |
| Suggestion | Split out start_next(...) -> Option<Ending> and answered(...). |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### MOD-245

**Companies regrew to 126 lines and writes its list refetch twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | Fixed in 37y (2026-11-20, 37y): one reload(), savedNote and addLabel in companyLines.ts with tests, CompaniesHead, CompanyActions, addAndOpen; Companies is 97 lines. |
| Found | 2026-11-20 |
| Evidence | structure.txt: 126 lines; the downlinkMyCompanies refetch is written at :57-59 and :137-139; a nested ternary builds the note inline (:61-67). |
| Why it matters | Pick-and-add, edit hand-off, remove dialog and notes sit in one body. |
| Suggestion | A reload() helper, the note sentence in companyLines.ts, and the edit and remove hand-offs in small components or a useCompanyEdits hook. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### MOD-244

**The registrable-domain rule lives in guide_proposal.rs and is used by the scan**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 37y (2026-11-20, 37y): site is in web_address.rs with a test, which found and fixed an IP host read as 2.7. |
| Found | 2026-11-20 |
| Evidence | pub(crate) fn site(host) is called by scan/organizations/mod.rs:330; web_address.rs says it holds the site checks, but site is not in it. |
| Why it matters | A shared piece sits inside one feature's file, so the scan depends on the assistant's proposal module. |
| Suggestion | Move site into web_address.rs with a test. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### TEST-049

**Uplink's lib.rs holds the tests for provider choice, the Takeout read, Tell, and a migration**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in 37y (2026-11-20, 37y): tests moved to provider/choice.rs, takeout/mod.rs, tell/mod.rs, migrations.rs; lib.rs keeps manifest, journey and tick. |
| Found | 2026-11-20 |
| Evidence | lib.rs:333-379 tests provider_choice, :519-560 takeout status and read, :425-517 tell::state, :562-586 MIGRATIONS[2]; provider/choice.rs has no test module. |
| Why it matters | A rule is tested where it lives; lib.rs is the most-changed file (13 of the last 40 commits). |
| Suggestion | Move each test beside what it tests; keep only manifest_is_valid and job-dispatch checks in lib.rs. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### CMT-063

**The model data limit's comment says per request, but a proposal sends several blocks each cut on its own**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 37y (2026-11-20, 37y): marked.rs says per block, proposal.rs states its total, MAX_RESULT_CHARS is the transport limit. |
| Found | 2026-11-20 |
| Evidence | MAX_DATA_CHARS = 8,000 is documented as most outside text per request, but proposal.rs:151-155 adds a marked_data block per search and page; MAX_RESULT_CHARS (tool_server.rs:28-30) is re-cut to 2,000 or 3,000 by its only caller. |
| Why it matters | A reader checking SEC-PROMPT trusts a per-request cap that does not hold; three layered limits have no comment tying them together. |
| Suggestion | Say the limit is per block in marked.rs, state the proposal's total in proposal.rs, and reword MAX_RESULT_CHARS as the transport limit. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### ERR-080

**The download slot is given back by hand in three places beside the guard written for it**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-STATE |
| Note | Fixed in 37y (2026-11-20, 37y): claim() returns the NotRunning guard the run holds; the catalog is read before the job row; a failed spawn clears the row only if it can claim the slot again, and returns the spawn's error (the structure pass's follow-up). |
| Found | 2026-11-20 |
| Evidence | NotRunning clears running on drop (ERR-023), but begin_download clears it by hand at :421 and :439 and remove_model at :491; a failed spawn (:435-441) leaves the job row running and DOWNLOADING_MODEL set. |
| Why it matters | One state reset in four places; a failed spawn leaves a Download row that looks under way until Cancel. |
| Suggestion | Have claim() return the NotRunning guard and hand it to the thread; on a failed spawn call finish(db). |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### SEC-104

**A task with no reply is counted without the pages it may have read**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-FAIL |
| Note | Fixed in 37y (2026-11-20, 37y): a no-reply round counts the task's whole unspent share (task.rs); test a_task_with_no_reply_counts_its_whole_share. |
| Found | 2026-11-20 |
| Evidence | On Failure::NoReply (including the 300 s TASK_LIMIT) the cost is estimate_micros(sent, max_searches, MAX_TOKENS), leaving out page_chars(fetches), which fit_to_budget (task.rs:244-248) counts. Up to about $0.032 per task goes uncounted. |
| Why it matters | send_all adds only this estimate to spent (run.rs:271, :294-298), so each timeout lets a run pass its cap by about three cents more than shown; the threat model and FetchDialog.tsx:100-101 promise otherwise. |
| Suggestion | On NoReply with a limit, count the unspent share (max_cost_micros - cost); otherwise add page_chars(fetches left) and the round's fitted max_tokens. Settles: whether Anthropic bills a request the client timed out. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### SEC-105

**A web task with no share set runs with no cap in core**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-FAIL |
| Note | Fixed in 37y (2026-11-20, 37y): WebTask.max_cost_micros is NonZeroU64; Request::web_task takes the share; fit_to_budget has no no-limit branch. |
| Found | 2026-11-20 |
| Evidence | Zero means no limit; task.rs:235-237 returns early on max_cost_micros == 0, and Request::task() builds every task with 0 (request.rs:103); only run.rs:257 sets a share. |
| Why it matters | The threat model says core holds each round to the share, but only when the plugin remembers to set it; a second caller would run uncapped. |
| Suggestion | Refuse max_cost_micros == 0 in ClaudeTasks::run, or make the share a required non-zero type; keep no-limit for tests only. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### PERF-042

**The Guides view looks up and clones each row's shipped guide per task, and a tick builds the lists twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-ALLOC |
| Note | Fixed in 37y (2026-11-20, 37y): covers and our_checked test ours without cloning, shipped_for once per row, sections cloned only for listed rows, set_ticks builds the lists once, queue keyed by BTreeMap. |
| Found | 2026-11-20 |
| Evidence | has_guide calls shipped_for (two BTreeSets per call, guide/mod.rs:198-199) and our_guide (clones sections, :245-249) up to 5 times per row; check.rs:153-161 likewise; set_ticks builds lists then guides_from builds them again (view.rs:154-177); queue does a linear find per waiting service (run.rs:136). |
| Why it matters | About 5,400 lookups, set builds and clones per open on a 600-row checklist, against 200 ms open and 100 ms tick budgets. Not measured. |
| Suggestion | Resolve shipped_for once per row, test coverage without cloning, clone only stale rows, reuse lists in set_ticks, and key queue by a map. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### PERF-041

**Per-row statements on the IMAP paths are not prepared once**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | PERF-LOOP |
| Note | Fixed in 37y (2026-11-20, 37y, e67cf447): prepare_cached in save_read and the copy checkpoint. |
| Found | 2026-11-20 |
| Evidence | save_read runs tx.execute per message (250,000 prepares at d27-huge); copy checkpoint (run.rs:226-230) runs an uncached UPDATE per folder at each 32-message checkpoint. |
| Why it matters | Within budget (about 1 s at the end of the read, about 1 ms per checkpoint), but PERF-031 and PERF-032 fixed the same pattern elsewhere. |
| Suggestion | Use prepare_cached once per transaction, as save_destinations (run.rs:307) does. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### PERF-040

**A copy pass reads every Message-ID of every destination folder with no paging or pause**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | PERF-BOUND |
| Note | Fixed in 37y (2026-11-20, 37y, e67cf447): message_ids pages 500 at a time with a pause check per page; prepare_folders takes pause. |
| Found | 2026-11-20 |
| Evidence | prepare_folders calls imap::message_ids per destination inside rt.block_on before any pause() check; imap.rs:432-441 sends one FETCH 1:* per folder. |
| Why it matters | On a resume after most of 250,000 messages, this can run tens of seconds with no pause check, against the 1 s pause budget. |
| Suggestion | Page message_ids by HEADER_BATCH with a pause check between pages, and pass pause into prepare_folders. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### PERF-039

**The Gmail copy fetches each message body in its own round trip**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | medium |
| Rule | PERF-LOOP |
| Note | Fixed in 37y (2026-11-20, 37y, e67cf447): bodies fetched up to 50 at a time or 8 MiB of stated size; copy of 60,000 messages with 10 ms added: 1,289 s to 45 s. |
| Found | 2026-11-20 |
| Evidence | fetch_body is called once per message with a single-UID BODY.PEEK[] fetch (pass.rs:263-264), while heads are fetched 200 at a time (BATCH, :17). |
| Why it matters | At 250,000 messages and a 30-100 ms round trip, that is about 2-7 hours of waiting on top of the appends. Not measured. |
| Suggestion | Fetch bodies in groups capped by RFC822.SIZE; keep the per-message pause check between appends. Settles: time a 10,000-message copy with 50 ms delay added. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

### PERF-038

**A resumed Gmail read, scan, or copy fetches everything before its place again**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | medium |
| Rule | PERF-IPC |
| Note | Fixed in 37y (2026-11-20, 37y, e67cf447): a resumed pass skims UID and Message-ID only, 2,000 a round trip, then fetches in full; resumed scan at 90% of 60,000 messages with 10 ms added: 12.5 s to 7.2 s. |
| Found | 2026-11-20 |
| Evidence | walk fetches every batch from message 1 and only then drops the first skip messages; the scan fetch is full header blocks (pass.rs:247); the Gmail read keeps no place (gmail_imap/mod.rs:325, :394-396). |
| Why it matters | At d27-huge, a scan paused at 90% re-downloads about 225,000 header blocks (roughly 0.5-0.9 GB) before new work, on every launch while a job is under way (D-GM-141). |
| Suggestion | Keep each folder's place (folder index and last UID, as each_new_header does with ReadTo), or fetch only MESSAGE-ID during the skip. Settles: time a resumed Gmail scan at 90% of d27-huge against GreenMail. |
| Decision | Accept, fix in chunk 37y, Ken's deep-review triage, 2026-11-20. |

