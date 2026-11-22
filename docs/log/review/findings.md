# Review findings

Last reviewed: d732f695 on 2026-11-22, diff, plus uncommitted changes.
Deep reviewed: f57a703f on 2026-11-22.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `d732f695..d732f695` and uncommitted (39a1) | 2026-11-22 | diff |
| `fff9be09..fff9be09` and uncommitted (38x) | 2026-11-22 | diff |
| `fff9be09..fff9be09` and uncommitted (38x) | 2026-11-22 | diff |
| `0a8b8071..0a8b8071` and uncommitted (38z2) | 2026-11-22 | diff |
| `42ccbb6b..a71735dd` and uncommitted (38z) | 2026-11-22 | diff |
| `55310517..42ccbb6b` and uncommitted (37s) | 2026-11-22 | diff |
| 55310517 plus uncommitted (38r) | 2026-11-22 | recorded, no passes: frames, docs, and one icon line in Ways.tsx (Ken) |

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
| [MOD-282](#mod-282) | Low | deferred | One address tip still uses the system's title beside the Tooltip piece | plugins/uplink/ui/src/pages/accounts/guide/GuideEditor.tsx:182 |
| [MOD-281](#mod-281) | Low | accepted | The same transition and rise-in blocks are copied across ui-kit pieces | packages/ui-kit/src/controls/Button/Button.module.css |
| [MOD-279](#mod-279) | Low | deferred | specta_builder is 201 lines | apps/desktop/src-tauri/src/lib.rs |
| [MOD-274](#mod-274) | Low | deferred | Resuming by UIDVALIDITY and last UID is written twice, and resumes differently | plugins/uplink/backend/src/gmail_imap/mod.rs:365 |
| [MOD-271](#mod-271) | Low | deferred | Uplink keeps one-line forwarders that only convert a store's error | plugins/uplink/backend/src/finish/watch/kept.rs:73 |
| [PERF-057](#perf-057) | Low | deferred | Each Claude round and chat question builds a new HTTP client and connection | crates/core/src/ai/claude/client.rs:61 |
| [MOD-266](#mod-266) | Low | deferred | mark_value is 89 lines and both refuses and builds the value | plugins/downlink/backend/src/requests/mod.rs:400 |
| [ERR-082](#err-082) | Low | deferred | Downlink's mark checks a read view, then writes in a separate lock | plugins/downlink/backend/src/requests/mod.rs:248 |
| [UI-022](#ui-022) | Low | deferred | Prepare's chosen-files list draws its own framed table and ! badge | plugins/uplink/ui/src/pages/prepare/ChosenFiles.module.css:2 |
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
| [TEST-055](#test-055) | Low | fixed | The kit styles check's compare is untested | tools/design/kit-css.test.mjs |
| [MOD-286](#mod-286) | Low | fixed | kit.css class names have no collision guard | tools/design/kit-css.mjs:33 |
| [MOD-285](#mod-285) | Low | fixed | The write-or-check routine is written twice | tools/design/kit-css.mjs:91 |
| [MOD-284](#mod-284) | Low | fixed | GuideEditor is 144 lines, over the 100-line limit | plugins/uplink/ui/src/pages/accounts/guide/GuideEditor.tsx:197 |
| [MOD-283](#mod-283) | Low | fixed | Whether a chosen file is missing is decided twice | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:326 |
| [CMT-075](#cmt-075) | Low | fixed | missingArchiveLine's comment sits over archiveAsideLine | plugins/uplink/ui/src/text/format.ts:228 |
| [PERF-061](#perf-061) | Low | fixed | The busy progress bar animates left forever | packages/ui-kit/src/feedback/Progress/Progress.module.css |
| [UI-024](#ui-024) | Medium | fixed | DateField remounts its input when the refusal tip appears, so focus is lost | packages/ui-kit/src/content/Tooltip/Tooltip.tsx:22 |
| [CMT-074](#cmt-074) | Info | fixed | Picked::source has no comment | plugins/uplink/backend/src/services/ship/pick.rs:60 |
| [MOD-280](#mod-280) | Low | fixed | A busy Button still submits a form | packages/ui-kit/src/controls/Button/Button.tsx |
| [DATA-001](#data-001) | Info | fixed | The model leaves out gmail_imap_message.is_read's check | docs/plugins/uplink/data-model/gmail-imap.md:25 |
| [UI-023](#ui-023) | Low | fixed | The empty checklist says it fills in as the scan goes, whatever the scan's state | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:180 |
| [NAME-022](#name-022) | Low | fixed | Place means two things in gmail_imap | plugins/uplink/backend/src/gmail_imap/pass.rs:32 |
| [CMT-072](#cmt-072) | Low | fixed | Comments that no longer hold after 38s | plugins/uplink/backend/src/gmail_imap/store.rs:1 |
| [MOD-273](#mod-273) | Low | fixed | services/store.rs is 608 lines | plugins/uplink/backend/src/services/store.rs:1 |
| [MOD-272](#mod-272) | Low | fixed | app::settings re-exports storage::settings, and the store calls itself through it | crates/core/src/app/mod.rs:5 |
| [MOD-270](#mod-270) | Low | fixed | The watch's newer-Takeout day uses SQLite's clock, not the app's today | plugins/uplink/backend/src/finish/store.rs:95 |
| [MOD-269](#mod-269) | Low | fixed | PluginContext::web_task is used only by core's tests | crates/plugin-api/src/context.rs:192 |
| [MOD-268](#mod-268) | Low | fixed | send_rounds writes count-the-rest-of-the-share three times | crates/core/src/ai/claude/task.rs:320 |
| [TEST-054](#test-054) | Low | fixed | No Uplink test shows a pause stops a Guides run's running web tasks | plugins/uplink/backend/src/services/guides/run.rs:238 |
| [TEST-053](#test-053) | Low | fixed | The Gmail read's resume fallbacks have no test, and a changed UIDVALIDITY counts the folder twice | plugins/uplink/backend/src/gmail_imap/mod.rs:351 |
| [PERF-059](#perf-059) | Low | fixed | Guides rebuilds every pick row each render, so FindNew's memos miss and rows with added tasks always redraw | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:118 |
| [PERF-058](#perf-058) | Low | fixed | A resumed Gmail read counts the rest of a folder by fetching every later UID | plugins/uplink/backend/src/imap.rs:462 |
| [PERF-056](#perf-056) | Low | fixed | A stopped Claude round keeps running for up to 300 s outside the three-at-once limit | crates/core/src/ai/claude/task.rs:233 |
| [ERR-083](#err-083) | Medium | fixed | Signing in to Gmail again resumes the old paused read, and a paused read cuts the labels the scan and copy read | plugins/uplink/backend/src/gmail_imap/mod.rs:135 |
| [PERF-055](#perf-055) | High | fixed | A paused Gmail read rewrites every message read so far, and a resume reads them all back before its first progress | plugins/uplink/backend/src/gmail_imap/mod.rs:317 |
| [SEC-110](#sec-110) | Low | fixed | A restored backup picks the SMTP server Tell's confirmation offers, and a Send gives it the new mailbox password | crates/core/src/data_folder/backup.rs:349 |
| [MOD-247](#mod-247) | Info | fixed | Counts are pluralised by hand across pages while the ui-kit has counted | packages/ui-kit/src/text/format.ts:7 |
| [PERF-011](#perf-011) | Low | fixed | The 600-row checklist re-renders whole on every poll and tick | plugins/uplink/ui/src/pages/accounts/Checklist.tsx:92 |
| [CMT-069](#cmt-069) | Info | fixed | switchOptions has no comment | plugins/uplink/ui/src/pages/accounts/guide/foundView.ts:17 |
| [CMT-068](#cmt-068) | Low | fixed | The checklist bar's comment says the active filter is bold, but Done never is | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.tsx:19 |
| [CMT-067](#cmt-067) | Low | fixed | ProposalAsk's doc names a field that does not exist | crates/plugin-api/src/assistant.rs:50 |
| [CMT-066](#cmt-066) | Low | fixed | A stray comment and a garbled reference in Uplink's format.ts | plugins/uplink/ui/src/text/format.ts:137 |
| [CMT-065](#cmt-065) | Low | fixed | Accounts' comment says three tabs | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:215 |
| [UI-021](#ui-021) | Low | fixed | The new-permission box says one more thing while it lists every new line | apps/desktop/src/routes/catalog/PluginDetail.tsx:251 |
| [UI-020](#ui-020) | Low | fixed | The finished scan still says the checklist fills in as the scan goes | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:110 |
| [TEST-050](#test-050) | Low | fixed | Downlink's today() is tested in companyLines.test.ts | plugins/downlink/ui/src/text/companyLines.test.ts:36 |
| [MOD-252](#mod-252) | Info | fixed | SelectableRow's flat style is declared in two places | packages/ui-kit/src/content/SelectableRow/SelectableRow.module.css:65 |
| [MOD-251](#mod-251) | Low | fixed | Move pages group numbers with the machine's locale, not the ui-kit's grouped | plugins/uplink/ui/src/pages/move/moveNotes.ts:23 |
| [MOD-250](#mod-250) | Low | fixed | The N fewer or more count sentence is written twice | plugins/uplink/ui/src/pages/move/MoveCheck.tsx:179 |
| [ERR-081](#err-081) | Low | fixed | The Guides search and category carry over between Find new and Check existing | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:95 |
| [SEC-109](#sec-109) | Low | fixed | The Guides confirmation and the manifest leave out that each service's category is sent | plugins/uplink/backend/src/services/guides/request.rs:34 |
| [SEC-108](#sec-108) | Low | fixed | A body the server does not return is copied as an empty message and counted as copied | plugins/uplink/backend/src/gmail_imap/pass.rs:167 |
| [SEC-107](#sec-107) | Low | fixed | A Claude reply whose usage cannot be read counts as free | crates/core/src/ai/claude/task.rs:292 |
| [SEC-106](#sec-106) | Low | fixed | A grouped Gmail body fetch holds up to 50 unchecked bodies before the size check | plugins/uplink/backend/src/gmail_imap/pass.rs fetch_bodies |
| [PERF-044](#perf-044) | Medium | fixed | Pausing a Guides run waits for every web task already running | plugins/uplink/backend/src/services/guides/run.rs:288 |
| [PERF-038](#perf-038) | High | fixed | A resumed Gmail read, scan, or copy fetches everything before its place again | plugins/uplink/backend/src/gmail_imap/pass.rs:70 |

## Open

### MOD-282

**One address tip still uses the system's title beside the Tooltip piece**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-22 |
| Evidence | GuideEditor shows a source's address with title=, the same case Guide.tsx now sends through Tooltip. ChosenFiles shows a cut-off file name the same way. |
| Why it matters | The same decision is made two ways, and a theme change reaches one and not the other. |
| Suggestion | Move both to Tooltip once their cut-off text is known to survive the wrapper; docs/design/gaps.md lists it as gap 41 for chunk 39a. |
| Decision | Defer to 39a, with gap 41, 2026-11-22. |

### MOD-281

**The same transition and rise-in blocks are copied across ui-kit pieces**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-22 |
| Evidence | The @keyframes rise-in block is defined in ConfirmDialog, Select, and DateField. The four-line state transition is repeated in about nine pieces: Button, Choice, Field, SearchField, Select, Switch, GuideTabs, SelectableRow, PageTabs. |
| Why it matters | Changing the motion spec means editing every copy. |
| Suggestion | Hold the state transition in one token that each piece reads. CSS modules scope keyframe names per file, so the shared rise-in waits for chunk 39a's one set of styles. |
| Decision | Accept: the transition is one token now; the shared rise-in waits for 39a's one set of styles, 2026-11-22. |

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

### TEST-055

**The kit styles check's compare is untested**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Note | Fixed at 39a1's end. |
| Found | 2026-11-22 |
| Evidence | The tests cover scopedName, withHeader, frameIcons, pretty, and page. Nothing tests that --check fails on a stale or missing file, and the check is the new gate in pnpm check. |
| Why it matters | A regression in the compare would not show until someone relied on the gate. |
| Suggestion | Test the shared compare helper for a stale, a missing, and a current file. |
| Decision | Accept, fix now, 2026-11-22. |

### MOD-286

**kit.css class names have no collision guard**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed at 39a1's end. |
| Found | 2026-11-22 |
| Evidence | scopedName keeps only the style file's basename, so fo-<File>-<class> drops the folder. Every style file has a unique basename today, and nothing enforces it. |
| Why it matters | Two style files with the same name would produce the same class names; the build would merge their rules silently and --check would still pass. |
| Suggestion | Fail the build when two style modules share a basename. |
| Decision | Accept, fix now, 2026-11-22. |

### MOD-285

**The write-or-check routine is written twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed at 39a1's end. |
| Found | 2026-11-22 |
| Evidence | kit-css.mjs and kit-pieces.mjs each have a main() that builds the text, reads the output file or an empty string, compares, prints and exits 1 when it differs, else writes. Only the path and the two messages differ. |
| Why it matters | Chunk 39b grows this pair, and a third generated file would make a third copy; a change to the check has to be made in each. |
| Suggestion | One writeOrCheck helper in a small shared module under tools/design, called from both. |
| Decision | Accept, fix now, 2026-11-22. |

### MOD-284

**GuideEditor is 144 lines, over the 100-line limit**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Note | Fixed at 38x's end: the footer, the sections body, and the mode row are their own components; GuideEditor is 92 lines. Fixed at 38x's end: the footer, the mode row, and the sections body are their own components, the first two in GuideEditorParts.tsx; GuideEditor is 92 lines. |
| Found | 2026-11-22 |
| Evidence | The chunk builds the footer inside the component and wraps the body in PinnedFoot without re-indenting it; the structure scan flags the function at 144 lines. |
| Why it matters | The component holds state, save and remove, the footer, the mode switch, and both bodies, and this change added to it. |
| Suggestion | Split the footer into its own component and re-indent the PinnedFoot children. |
| Decision | Accept, fix now, 2026-11-22. |

### MOD-283

**Whether a chosen file is missing is decided twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed at 38x's end. |
| Found | 2026-11-22 |
| Evidence | Prepare.tsx checks status.files.some(file => file.missing) for the button label, and archiveAsideLine in format.ts checks status.files.find(file => file.missing) for the line. |
| Why it matters | If what counts as moved changes, the line and the button can disagree. |
| Suggestion | Export one helper from format.ts that both use. |
| Decision | Accept, fix now, 2026-11-22. |

### CMT-075

**missingArchiveLine's comment sits over archiveAsideLine**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed at 38x's end. |
| Found | 2026-11-22 |
| Evidence | The old comment for missingArchiveLine stayed in place and the new archiveAsideLine block was inserted under it, so two doc blocks stack over archiveAsideLine and missingArchiveLine has none. |
| Why it matters | The old comment now describes the wrong function. |
| Suggestion | Move the old comment down to missingArchiveLine. |
| Decision | Accept, fix now, 2026-11-22. |

### PERF-061

**The busy progress bar animates left forever**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | PERF-LAYOUT |
| Note | Fixed at 38z2's end. |
| Found | 2026-11-22 |
| Evidence | The busy fill runs an endless animation whose keyframes change left from 0 to calc(100% - share). |
| Why it matters | PERF-LAYOUT says an animation moves only transform and opacity; animating left forces layout on every frame for as long as the bar shows. |
| Suggestion | Give the fill the bar's width and move it with transform: translateX and scaleX. |
| Decision | Accept, fix now, 2026-11-22. |

### UI-024

**DateField remounts its input when the refusal tip appears, so focus is lost**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | CS-UI |
| Note | Fixed at 38z2's end. |
| Found | 2026-11-22 |
| Evidence | Tooltip returns its child alone with no text and a span around it with text. DateField wraps its TextField in a Tooltip whose text is set only when the day is refused, so the same place in the tree changes from an input to a span when refused flips, and React remounts the input. |
| Why it matters | After Enter on a bad day the input loses focus and its caret, so a keyboard user has to tab back to correct it. The layout also differs between the two shapes. |
| Suggestion | Make Tooltip always render the same wrapper and only add or leave out the tip. |
| Decision | Accept, fix now, 2026-11-22. |

### CMT-074

**Picked::source has no comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed at 38z's end. |
| Found | 2026-11-22 |
| Evidence | `pub fn source(&self) -> Option<ShipSource>` has no doc line, while its sibling `newest` in the same impl has one. The structure scan flagged it. |
| Why it matters | It returns None with no picks and maps a run and panel mix to Both; a reader has to work that out from the match. |
| Suggestion | Add one line: where the picks came from, the run, the side panel, or both; None with no picks. |
| Decision | Accept, fix now, 2026-11-22. |

### MOD-280

**A busy Button still submits a form**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed at 38z's end. |
| Found | 2026-11-22 |
| Evidence | The busy branch drops onClick and sets aria-disabled, but the button stays enabled and keeps its type, so a type=submit button that is busy still submits its form on click or Enter. No caller passes busy yet. |
| Why it matters | The prop's doc says no clicks (D-DS-084); a second submit could run while the first is pending. The ui-kit has no component test that would catch it. |
| Suggestion | When busy, prevent the default in a click wrapper, so a submit button does not submit, and keep it focusable. |
| Decision | Accept, fix now, 2026-11-22. |

### DATA-001

**The model leaves out gmail_imap_message.is_read's check**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-DATA |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | 0002 has CHECK (is_read IN (0, 1)); the model lists only default 0, while size_bytes lists its check. |
| Why it matters | The model and the schema disagree on one constraint. |
| Suggestion | Add 'check in (0, 1)' to the row. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### UI-023

**The empty checklist says it fills in as the scan goes, whatever the scan's state**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATUS |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | services.length === 0 always shows 'The checklist fills in as the scan goes.', before any scan and after a finished scan that found nothing. |
| Why it matters | UI-020's sentence on the Checklist tab contradicts the state it shows in. |
| Suggestion | Choose the line from the scan's phase, as ScanTab now does. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### NAME-022

**Place means two things in gmail_imap**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | gmail_imap/mod.rs:291 Place is where a paused read got to; pass.rs:32 Place<'a> is the runtime, session, and folder a pass is on. |
| Why it matters | One word, two meanings; a reader of walk can take it for the saved place. |
| Suggestion | Rename the pass one OnFolder. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### CMT-072

**Comments that no longer hold after 38s**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | The store's header names three tables, not gmail_imap_progress; forget_account says the account and its folders go, but drops the progress row too. (The two doc comments stacked on uids_after and keeps were moved back during the review.) |
| Why it matters | The store's header misses a table it owns. |
| Suggestion | Name the progress table in both places. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### MOD-273

**services/store.rs is 608 lines**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SIZE |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | structure.txt: 608 lines; it holds scan facts and pruning, statuses and order, the watch's proposals, and own tasks and guides. |
| Why it matters | Past the 600-line flag; a change to own guides is looked for in a file mostly about the scan. |
| Suggestion | A services/store/ folder (scan, order, proposals, own) under one Checklist store. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### MOD-272

**app::settings re-exports storage::settings, and the store calls itself through it**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-BOIL |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | pub use crate::storage::settings; twelve modules import crate::app::settings, storage/mod.rs:50 among them. |
| Why it matters | Two paths to one store; MOD-263 dropped the same layer for jobs, and CS-FOLDER says a move adds no re-export. |
| Suggestion | Import crate::storage::settings directly and drop the re-export. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### MOD-270

**The watch's newer-Takeout day uses SQLite's clock, not the app's today**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | archive_read_on = strftime('%Y-%m-%d', 'now', 'localtime'), while backup and retire use Clock::today_text(ctx) so test states match the page's today; 38s gave checked_at the fixed day. |
| Why it matters | Today decided two ways; with a fixed app day the Watch screen still shows the machine's date. |
| Suggestion | Pass today_text(ctx) into save_archive_read, as save_retire takes it. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### MOD-269

**PluginContext::web_task is used only by core's tests**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | Guides calls web_task_until; web_task's callers are all in crates/core/tests/claude.rs; ClaudeTasks::run only calls run_until with a fresh flag. |
| Why it matters | A public contract method kept for tests, as MOD-261 was. |
| Suggestion | Make run_until the trait's one method and point the tests at it. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### MOD-268

**send_rounds writes count-the-rest-of-the-share three times**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | The same three lines at :320-322, :332-334, :343-345 (no reply, stop, unreadable usage); send_rounds is 83 lines. |
| Why it matters | The rule that the cap holds when a round's cost is unknown (SEC-104, SEC-107, PERF-044) is three copies that can drift. |
| Suggestion | One count_rest_of_share(task, cost) helper all three call. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### TEST-054

**No Uplink test shows a pause stops a Guides run's running web tasks**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | The loop polls pause every PAUSE_POLL and sets stop; stopped services become Failed and unticked; only core's side is tested (claude.rs). |
| Why it matters | PERF-044's fix (D-GM-173) lives in Uplink's loop, and the state a stopped service is left in has no test. |
| Suggestion | One guides_tab.rs test with a held stand-in that pauses and checks the job ends quickly and the service's state and tick. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### TEST-053

**The Gmail read's resume fallbacks have no test, and a changed UIDVALIDITY counts the folder twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | A place in a folder no longer listed starts over (:351-354); a changed UIDVALIDITY restarts the folder from 1 (:371) while done keeps place.done, which already counted it; the one resume test covers neither. |
| Why it matters | Limits a test should prove; progress can pass the total. |
| Suggestion | One table test of three cases (same validity, changed, folder gone); leave the paused folder's count out of done when it is read again. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### PERF-059

**Guides rebuilds every pick row each render, so FindNew's memos miss and rows with added tasks always redraw**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | lists.findNew.map(findRow) and check.map(checkRow) run every render; findRow spreads added, an array of new objects each read, and sameRow compares items with ===, so samePickItem fails for rows with added tasks. |
| Why it matters | Each keystroke, tick, and refetch maps and groups up to 600 rows and redraws those with added tasks, the work PERF-014's memos were for. |
| Suggestion | useMemo the mapped lists on lists.findNew and check; compare added by its ids or flatten it in findRow. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### PERF-058

**A resumed Gmail read counts the rest of a folder by fetching every later UID**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | low |
| Rule | PERF-IPC |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | uids_after sends UID FETCH last+1:* (UID) and counts lines; read_folders uses only the count to find the start. |
| Why it matters | Up to about 250,000 reply lines (about 6 MB) for a pause early in All Mail, before the first page and progress; not measured. |
| Suggestion | Keep the message number reached in Place and check it with one FETCH n (UID); fall back to uids_after only when it moved. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### PERF-056

**A stopped Claude round keeps running for up to 300 s outside the three-at-once limit**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | PERF-BOUND |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | send_or_stop runs each round on a detached thread; on stop the request is left to end on its own (TASK_LIMIT 300 s), and _running drops when run_until returns, so MAX_RUNNING = 3 no longer counts it. Also raised by the structure pass as a state finding. |
| Why it matters | Each pause and resume within 300 s can add three more live requests; spend stays capped since the full share is counted, but the running count no longer says what is in flight. |
| Suggestion | Hold the running place until the round's thread ends (move the guard into it), or make the request cancellable with the async client; count live requests after five pause-resume cycles. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### ERR-083

**Signing in to Gmail again resumes the old paused read, and a paused read cuts the labels the scan and copy read**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | connect with Gmail already the source clears nothing and restarts the read job, which finds the old gmail_imap_progress, loads the old rows, and skips folders before the place; a pause rewrites gmail_imap_message with only the rows read so far, which the scan and copy read (pass.rs:28), while the last full read's summary and folder sets stay. |
| Why it matters | A sign-in again, maybe as another address, mixes the old read with the new and never reads folders before the old place; between a pause and a resume the scan and copy see a partial label table. |
| Suggestion | Clear the place and rows in connect before restarting (or keep them only for the same username); keep partial rows apart from the table the scan and copy read until the read finishes; test a sign-in over a paused read. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### PERF-055

**A paused Gmail read rewrites every message read so far, and a resume reads them all back before its first progress**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | medium |
| Rule | PERF-HOLD |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | A pause runs store::save_messages on the whole seen map: DELETE then one insert per message with json_valid; the read writes nothing between pages; a resume loads every row with read_so_far before sign-in and the first report. At d27-huge a pause at 90% writes about 225,000 rows under the plugin lock. |
| Why it matters | A pause's cost grows with what was read, against the 1 s pause budget (the Takeout read's pause is 17 ms, PERF-002); not measured. |
| Suggestion | Checkpoint during the read: upsert each page's touched rows with the place, so a pause writes one page; serialize labels with serde_json::to_string. Time a pause at 90% of d27-huge. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### SEC-110

**A restored backup picks the SMTP server Tell's confirmation offers, and a Send gives it the new mailbox password**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-TRUST |
| Note | Fixed in 38s, 2026-11-22. |
| Found | 2026-11-22 |
| Evidence | distrust_restored_settings says a server off this computer has to be entered again, but keeps approved_host; tell/mod.rs:259-263 prefers the approved new-mailbox-smtp host over the provider's smtp_host; useTell.ts:117-120 sends tell.server back and tell.rs:104 approves it; send.rs:26-37 signs in with the copy's password, tied to the IMAP host only. |
| Why it matters | A crafted backup naming the real IMAP server and its own SMTP server gets the new mailbox password on one Send; the confirmation names the server, but its default comes from the backup. |
| Suggestion | Drop approved_host rows off this computer in distrust_restored_settings, as for the Ollama address, or prefer the provider's smtp_host until confirmed again; test a restored SMTP host. |
| Decision | Accept, fix now in 38s, 2026-11-22. |

### MOD-247

**Counts are pluralised by hand across pages while the ui-kit has counted**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 37y (2026-11-20, 37y): counted on every count-and-noun plural in the UI; number words (dueLines monthWords, followLines, removeLines) kept as words. 2026-11-20 deep review: hand-written counts remain: moveNotes.ts:26 'Ready. N folders', FindNew.tsx:130 'N services already have our guide', guides/view.rs:122 pluralises task and source by hand. Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | About 20 hand-written plurals, e.g. guidesText.ts:93, TellContacts.tsx:216, :343, Downlink rows.ts:111, dueLines.ts:13, progressLines.ts:22, assistantNotes.ts:17, and guides/view.rs:103. |
| Why it matters | 5,000 contacts show as 5000 people in one place and 5,000 where counted is used; each new count writes the rule again. |
| Suggestion | Use counted where the noun is regular, counted(n, "person", "people") otherwise. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### PERF-011

**The 600-row checklist re-renders whole on every poll and tick**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | low |
| Rule | PERF-RENDER |
| Note | Fixed in 37p, 2026-11-19: Accounts keeps the old scan, tell, and guides values when a read changed nothing (keepIfSame), so another job's progress no longer redraws the checklist. 2026-11-20 deep review: the poll redraw is gone, but each tick, open and search keystroke still re-sorts and redraws all rows; ServiceGroup and SelectableRow are not memoized (useChecklistView.ts:20-31, Checklist.tsx:162-178, :344-356). Fixed in 37y (2026-11-20, 37y): sort, filter and group in useMemo; ServiceGroup and ServiceRow memoized with stable handlers; selection passed only to its group. 2026-11-20 deep review: a tick still redraws every shown row, since each poll gives new row objects and ServiceRow is memo'd on identity (Checklist.tsx:389). Compare with sameRow, as FindNew does. 2026-11-21 deep review: partly addressed (unchanged reads keep status; rows memoized), but useChecklistActions.ts:25 sets a fresh ScanStatus after a tick, so the row memos miss and up to 600 rows redraw. Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-18 |
| Evidence | Accounts.tsx:106 replaces status on every poll; Checklist.tsx:92-108, 282-311 map every row with inline closures, no memo; every tick returns a full ScanStatus. |
| Why it matters | Up to 600 rows redraw for one change, against the 100 ms tick budget. |
| Suggestion | Memoize ServiceGroup and rows; skip setStatus when nothing changed. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### CMT-069

**switchOptions has no comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | Exported function with no one-line purpose; its neighbours have one. |
| Why it matters | CS-CMT asks every public function for a purpose line. |
| Suggestion | 'The guides a tab's switch offers, in order.' |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### CMT-068

**The checklist bar's comment says the active filter is bold, but Done never is**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-CMT |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | Done returns <Status> before the active check, so filtering by Done bolds nothing. |
| Why it matters | Either the comment or the Done case is wrong. |
| Suggestion | Say Done keeps its icon in place of bold, or bold it when active. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### CMT-067

**ProposalAsk's doc names a field that does not exist**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | 'The app calls the user's tool with `service`'; the struct's query field is `search`. |
| Why it matters | This is the plugin contract a plugin author reads first. |
| Suggestion | Say `search`. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### CMT-066

**A stray comment and a garbled reference in Uplink's format.ts**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | :137 'A list in words' sits above capitalize's own comment; :93 cites '(DS-GM-27 `ines`, DS-GM-28)'. |
| Why it matters | The first reads as capitalize's doc; the second cites nothing findable. |
| Suggestion | Delete :137 and fix the reference at :93. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### CMT-065

**Accounts' comment says three tabs**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | 'Three tabs: the scan, the checklist, and telling contacts'; TABS has four. |
| Why it matters | The component's lead comment describes the page before Guides. |
| Suggestion | Name the four tabs, and that Guides shows only with the assistant on. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### UI-021

**The new-permission box says one more thing while it lists every new line**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATUS |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | Heading 'This version asks for one more thing' above lines.map over a string[]. |
| Why it matters | An update that adds two lines is described as one. |
| Suggestion | Build the heading from lines.length. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### UI-020

**The finished scan still says the checklist fills in as the scan goes**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATUS |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | The done branch reads 'The checklist fills in as the scan goes.' |
| Why it matters | The line contradicts the state it shows in. |
| Suggestion | A done line that says the checklist is complete. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### TEST-050

**Downlink's today() is tested in companyLines.test.ts**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | The 'today is the local calendar day' test imports ./today.ts, which has no test file. |
| Why it matters | A change to today.ts gives no hint where its test lives. |
| Suggestion | Move it to text/today.test.ts. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### MOD-252

**SelectableRow's flat style is declared in two places**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | .flat at :33 and :65, .flat .text at :59 and :70, from D-DS-045 and D-DS-059. |
| Why it matters | A reader finds half the flat row's layout. |
| Suggestion | Merge each pair and keep both decision IDs in one comment. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### MOD-251

**Move pages group numbers with the machine's locale, not the ui-kit's grouped**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | Bare toLocaleString() in moveNotes.ts:23 and :87, MoveItemStep.tsx:256, MoveCheck.tsx:181, Copy.tsx (6 places), moveSteps.ts:96, MoveItems.tsx:59, overviewParts.ts:208. |
| Why it matters | On a German or French machine these show 1.234 or 1 234 beside counted lines that show 1,234. |
| Suggestion | Use grouped(), or counted() where a noun follows. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### MOD-250

**The N fewer or more count sentence is written twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | MoveCheck.tsx:179-198 difference() and result(); moveNotes.ts:82-89 copyResult builds the same sentence with 'at {site}'. |
| Why it matters | The two Move checks word one result differently, and only one copy can be tested. |
| Suggestion | One countDifference in moveNotes.ts with a test, called by both. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### ERR-081

**The Guides search and category carry over between Find new and Check existing**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | GuidesTab holds one search and one category for both lists; setView resets neither; each menu offers only its own list's categories. |
| Why it matters | A category picked in Find new that Check existing lacks leaves Check existing empty under a menu with no matching choice. |
| Suggestion | Clear the filter on a view switch, or hold it per view. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### SEC-109

**The Guides confirmation and the manifest leave out that each service's category is sent**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | SEC-CLAIM |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | request.rs:34 and :60 put category into every request (test :133 asserts it); FetchDialog.tsx:64-72 lists name, organization and tasks only; manifest.toml:71 says name, domains, task names. |
| Why it matters | The dialog is the run's one yes (D-GM-119) and the manifest line is what the Catalog shows; a category such as Health goes to Anthropic unshown. |
| Suggestion | Add the category to the dialog and the manifest sends line, or drop it from Request if the prompt does not need it. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### SEC-108

**A body the server does not return is copied as an empty message and counted as copied**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-FAIL |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | pass.rs:167-171: a UID missing from fetch_bodies' map gives within_limit(Vec::new()), so Copier::send (copy/run.rs:177-209) APPENDs empty bytes and counts it copied. fetch_bodies leaves a UID out when the server sends no item or no body, as when the message was deleted mid-copy. |
| Why it matters | The new mailbox gets a blank message and the GM-10 count calls it done; the user decides when to leave Gmail on these counts. |
| Suggestion | Count a UID the server did not return as turned away, or refetch it alone once; never append an empty body. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### SEC-107

**A Claude reply whose usage cannot be read counts as free**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-FAIL |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | task.rs:292 `read_usage(&reply).unwrap_or_default()`; read_usage (messages.rs:176-178) is None when usage is missing or a field is null, so the round counts 0 micros and no searches or fetches. |
| Why it matters | Each such task can pass the run's cap by up to its share (500,000 micros), and the next round sees the full search and fetch allowance again, which SEC-095 closed. |
| Suggestion | Treat a reply with no readable usage as the no-reply case: count the unspent share and stop the task; make the fields Option<u64> so a null reads as zero. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### SEC-106

**A grouped Gmail body fetch holds up to 50 unchecked bodies before the size check**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-PARSE |
| Note | Fixed in 37y, 2026-11-20: fetch_bodies keeps a body only within MAX_MESSAGE and notes one past it as None, so it is not refetched. 2026-11-20 deep review: the size check now runs per body, but a group is bounded only by stated sizes (50 x 64 MiB possible), and bodies for UIDs not asked for are kept (pass.rs:376-386). Stop once received bytes pass BODY_GROUP_BYTES and skip UIDs not in the list. Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | fetch_bodies inserts every body the server returns; within_limit (MAX_MESSAGE) runs later per message; the 8 MiB group cap uses the server's stated RFC822.SIZE, which the code says it does not trust. |
| Why it matters | Before PERF-039 one unchecked body was in memory at a time; a server that understates sizes can now put 50 in memory at once. The server is Gmail, so the risk is small. |
| Suggestion | Drop a body over MAX_MESSAGE as it is inserted, or stop reading the group once the bytes received pass BODY_GROUP_BYTES. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### PERF-044

**Pausing a Guides run waits for every web task already running**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | PERF-BOUND |
| Note | Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | pause() is checked only in start_next; send_all blocks in a thread scope until every web task returns, each up to TASK_LIMIT 300 s per round for 4 rounds; pause_all_jobs gives up after 30 s (jobs/control.rs:11), used before an update installs and a data-folder move. |
| Why it matters | A pause holds the job busy far past the 1 s budget, and an update or folder move during a run is refused with 'A job is still stopping'. No decision covers Pause. |
| Suggestion | Pass a cancel from pause into the web task and count the unspent share as SEC-104 does, or record the wait as a decision and a Known cost. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

### PERF-038

**A resumed Gmail read, scan, or copy fetches everything before its place again**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | medium |
| Rule | PERF-IPC |
| Note | Fixed in 37y (2026-11-20, 37y, e67cf447): a resumed pass skims UID and Message-ID only, 2,000 a round trip, then fetches in full; resumed scan at 90% of 60,000 messages with 10 ms added: 12.5 s to 7.2 s. 2026-11-20 deep review: fixed for the scan and the copy, not for the Gmail read, which starts every folder at message 1 on resume (gmail_imap/mod.rs:325, :354, :394-396). Fixed in 38s, 2026-11-22; deep review confirmed. |
| Found | 2026-11-20 |
| Evidence | walk fetches every batch from message 1 and only then drops the first skip messages; the scan fetch is full header blocks (pass.rs:247); the Gmail read keeps no place (gmail_imap/mod.rs:325, :394-396). |
| Why it matters | At d27-huge, a scan paused at 90% re-downloads about 225,000 header blocks (roughly 0.5-0.9 GB) before new work, on every launch while a job is under way (D-GM-141). |
| Suggestion | Keep each folder's place (folder index and last UID, as each_new_header does with ReadTo), or fetch only MESSAGE-ID during the skip. Settles: time a resumed Gmail scan at 90% of d27-huge against GreenMail. |
| Decision | Accept, fix in chunk 38s, 2026-11-20. |

