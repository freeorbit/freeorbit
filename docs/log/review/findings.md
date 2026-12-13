# Review findings

Last reviewed: 9a626ee3 on 2026-12-13, diff, plus uncommitted changes.
Deep reviewed: 0b74fbca on 2026-12-13.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `970a0d36..9a626ee3` and uncommitted | 2026-12-13 | diff |
| `0b74fbca..970a0d36` and uncommitted | 2026-12-13 | diff |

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
| [ERR-109](#err-109) | Low | deferred | Test-data tools' public functions return bare String errors | tools/testdata-cli/src/coverage.rs:160 |
| [MOD-433](#mod-433) | Low | deferred | FindNew is 103 lines, and the Other-services fold inverts a shared hook | plugins/uplink/ui/src/pages/accounts/guides/FindNew.tsx:31 |
| [NAME-034](#name-034) | Low | accepted | dueLines' canComplain means the deadline passed, not the backend's canComplain | plugins/downlink/ui/src/pages/requests/wait/dueLines.ts:128 |
| [UI-062](#ui-062) | Low | accepted | The timeline says the deadline started again after proof, under the GDPR too | plugins/downlink/ui/src/pages/requests/wait/progressLines.ts:58 |
| [UI-059](#ui-059) | Medium | accepted | After a reminder, a request answered in full is still offered a complaint | plugins/downlink/ui/src/pages/requests/wait/WaitStep.tsx:44 |
| [MOD-429](#mod-429) | Low | deferred | CloseDialog is 103 lines, and its check-again panel carries its own state | plugins/downlink/ui/src/pages/requests/follow/CloseDialog.tsx:17 |
| [MOD-428](#mod-428) | Low | deferred | The text of a letter saved for post is decided in two files | plugins/downlink/backend/src/requests/view.rs:291 |
| [MOD-425](#mod-425) | Low | deferred | requests/mod.rs holds 1,125 lines of tests | plugins/downlink/backend/src/requests/mod.rs:583 |
| [PERF-108](#perf-108) | Low | deferred | Choosing rights and Check again build a full request view for each other request to the company | plugins/downlink/backend/src/requests/mod.rs:383 |
| [PERF-107](#perf-107) | Low | deferred | Each Requests row copies every right's wording and sorts its events about seven times | plugins/downlink/backend/src/requests/rows.rs:121 |
| [MOD-426](#mod-426) | Low | deferred | WaitStep lays out four statuses in one 110-line component | plugins/downlink/ui/src/pages/requests/wait/WaitStep.tsx:101 |
| [MOD-422](#mod-422) | Low | deferred | The latest event of a kind is worked out six ways | plugins/downlink/backend/src/requests/follow.rs:54 |
| [MOD-421](#mod-421) | Low | deferred | compose_by and compose_plain are the same letter builder twice | plugins/downlink/backend/src/requests/letter.rs:116 |
| [MOD-414](#mod-414) | Low | deferred | The scope's import reader lives in the trace module | tools/design/screen-scope.mjs:24 |
| [UI-048](#ui-048) | Low | deferred | Plugin stylesheets read or set ui-kit pieces' own tokens | plugins/uplink/ui/src/pages/accounts/guide/ship/Ship.module.css:18 |
| [MOD-410](#mod-410) | Low | deferred | MarkForm reaches into the DOM from an effect and is over the function limit | plugins/downlink/ui/src/pages/requests/wait/MarkForm.tsx:22 |
| [ERR-106](#err-106) | Low | deferred | AppStateProvider writes ten root attributes while it renders | apps/desktop/src/app/appState.tsx:124 |
| [PERF-099](#perf-099) | Low | accepted | Each web-task round builds a new runtime, HTTP client, and TLS connection | crates/core/src/ai/claude/client.rs:132 |
| [MOD-271](#mod-271) | Low | accepted | Uplink keeps one-line forwarders that only convert a store's error | plugins/uplink/backend/src/finish/watch/kept.rs:73 |
| [MOD-288](#mod-288) | Low | accepted | A finished Gmail read adds Unread to the labels in two places | plugins/uplink/backend/src/gmail_imap/mod.rs:534 |
| [CMT-113](#cmt-113) | Info | accepted | RunTask::task has no doc comment | plugins/uplink/backend/src/services/guide_store/store.rs:262 |
| [ERR-105](#err-105) | Low | accepted | A failure to start the job thread panics in Core::open | crates/core/src/jobs/mod.rs:242 |
| [MOD-406](#mod-406) | Low | accepted | "I sent it" builds the whole Tell state twice | apps/desktop/src-tauri/src/commands/uplink/tell.rs:124 |
| [DATA-010](#data-010) | Low | accepted | Use this folder writes the chosen folder's keychain list on a connection without foreign keys | crates/core/src/data_folder/location.rs:114 |
| [MOD-405](#mod-405) | Low | accepted | Core has two is_day rules | crates/core/src/plugin_host/handover.rs:77 |
| [ERR-104](#err-104) | Low | accepted | An empty reply from Claude or a cloud service says to check that the model is running | crates/core/src/ai/chat.rs:141 |
| [ERR-103](#err-103) | Low | accepted | After Try again works, Updates still shows the failed read's error | apps/desktop/src/routes/settings/UpdatesGroup.tsx:48 |
| [PERF-104](#perf-104) | Low | accepted | Gate::wait_idle polls every 10 ms when the gate's condvar could wake it | crates/core/src/jobs/mod.rs:105 |
| [PERF-103](#perf-103) | Low | accepted | Live pages keep re-reading while the window is hidden | packages/plugin-client/src/live.ts:58 |
| [SEC-129](#sec-129) | Low | accepted | A friend's orange.fr or free.fr mail keys the shipped Orange or Free service | plugins/uplink/data/services/orange.toml:4 |
| [E2E-046](#e2e-046) | Info | deferred | A localized Takeout is read as having no mail | uplink-prepare |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [CMT-126](#cmt-126) | Low | fixed | coverage.rs' public functions lack doc comments | tools/testdata-cli/src/coverage.rs:18 |
| [SEC-132](#sec-132) | Low | fixed | The Mac disk image is not checked against the public key at stage or at publish | tools/release/feed.mjs:131 |
| [CMT-125](#cmt-125) | Low | fixed | useFrame's comment sits on the Frame type | apps/desktop/src/routes/settings/AppearanceSection.tsx:228 |
| [TEST-090](#test-090) | Low | fixed | Four default_ticks tests share one shape | plugins/uplink/backend/src/services/guides/list.rs:542 |
| [UI-061](#ui-061) | Low | fixed | The Guides for N line subtracts a UI count from a backend count | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:254 |
| [UI-060](#ui-060) | Low | fixed | The unsubscribe guide mark rereads links without merged parts | plugins/uplink/backend/src/services/guide/mod.rs:508 |
| [DEP-034](#dep-034) | Low | fixed | p521 0.14.0 is yanked and carries RUSTSEC-2026-0662 | Cargo.lock:3745 |
| [DEP-033](#dep-033) | Medium | fixed | lettre 0.11.24 carries five advisories, the body one reached | Cargo.lock:270 |
| [UI-044](#ui-044) | Low | fixed | On macOS the title bar row would always say a change waits for the next launch | apps/desktop/src/app/lookRules.ts:20 |

## Open

### ERR-109

**Test-data tools' public functions return bare String errors**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | RS-ERR-TYPE |
| Note | 2026-12-13: CH-96 moved the file from tools/testdata to tools/testdata-cli; the scan now counts 91 bare String errors across testdata/base, the plugin generators, and the tool. |
| Found | 2026-12-09 |
| Evidence | Scan: assess/mod.rs:323,332,347,399; testdata-base stand_in/server.rs:189,196,206; tools/testdata coverage.rs:157,207. |
| Why it matters | The rule asks for the crate's error type. |
| Suggestion | One error type per tool crate, or a decision that tool crates may use String. |
| Decision | Defer to a later chunk, 2026-12-09. |

### MOD-433

**FindNew is 103 lines, and the Other-services fold inverts a shared hook**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Found | 2026-12-13 |
| Evidence | The scan flags FindNew at 103 lines; CH-80 added the closed memo (lines 83-89) where a toggled OTHER means opened, inverting the set every other group reads as shut. |
| Why it matters | The function grew past the line with this change, and the next reader must learn that toggled means shut for every group but Other services; the fold rule has no home or test of its own. |
| Suggestion | Move the fold state into a small hook such as useFoldedGroups() beside foldedGroups and OTHER, and the tick handlers into another, bringing FindNew under 100. |
| Decision | Defer to the next chunk that touches the Guides tab, 2026-12-13. |

### NAME-034

**dueLines' canComplain means the deadline passed, not the backend's canComplain**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | CS-NAME |
| Found | 2026-12-13 |
| Evidence | It returns lateDays or lastAnswer.late, used only for The deadline has passed, so you can also complain; the backend's follow.canComplain is true for a part answer late or not. |
| Why it matters | One word names two rules in one view. |
| Suggestion | Rename it deadlinePassed, and its test. |
| Decision | Accept, fix in a Downlink fix chunk, 2026-12-13. |

### UI-062

**The timeline says the deadline started again after proof, under the GDPR too**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-STATUS |
| Found | 2026-12-13 |
| Evidence | Proof sent. The deadline started again. for every law; under IdRule::Pause (D-DR-074) the days left resume, only the UK restarts. proofLines words the two apart. The same words are in backend/tests/history-lines.txt for the export. |
| Why it matters | A GDPR request's history says a new period began while its due date is the old one plus the paused days. |
| Suggestion | Pass the law's idRule to eventLine, as proofLines does, and update history-lines.txt and the export together. |
| Decision | Accept, fix in a Downlink fix chunk, 2026-12-13. |

### UI-059

**After a reminder, a request answered in full is still offered a complaint**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Medium |
| Confidence | Medium |
| Rule | CS-STATUS |
| Found | 2026-12-13 |
| Evidence | FollowBox's remindedOn branch sets ready from complainFrom only, never follow.canComplain, so an answered-in-full request says nothing came in full and offers Write the complaint; progressLines.ts:132 does the same; followLines.ts:19 reads canComplain, so the list says nothing is due. Four places work out whether a complaint is due. |
| Why it matters | A late request, a reminder, then a full answer: the Wait panel and timeline point to a complaint the list does not. |
| Suggestion | One complaintDue(follow, today) helper in followLines.ts reading canComplain and complainFrom, used in all four places, with a test of a reminder then a full answer. |
| Decision | Accept, fix in a Downlink fix chunk, 2026-12-13. |

### MOD-429

**CloseDialog is 103 lines, and its check-again panel carries its own state**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Found | 2026-12-09 |
| Evidence | Lines 84-115 hold a self-contained panel with its own check, suggested, picked, and suggestError state and the downlinkDefaultCheck effect, apart from the closing outcome and note. |
| Why it matters | A reader must hold two concerns, how it ended and when to check again, in one function over the 100-line guideline. |
| Suggestion | Move the check-again panel and its state into a CheckAgain component that reports checkOn and waiting to the dialog. |
| Decision | Defer, with MOD-426, to a Downlink chunk, 2026-12-09. |

### MOD-428

**The text of a letter saved for post is decided in two files**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Found | 2026-12-09 |
| Evidence | view.rs:291-292 and :327 decide saved = letter && !edited && !sent; files.rs:742-764 decides it again with sent_on/law and match (&row.letter, row.edited). |
| Why it matters | A change to what saved for post means (D-DR-085) must be made in both places, and nothing ties them together. |
| Suggestion | One function beside letter_of says which text a request holds and whether it is saved; keep_letter_for_post calls it and writes only what it returns. |
| Decision | Defer to the next Downlink chunk, 2026-12-09. |

### MOD-425

**requests/mod.rs holds 1,125 lines of tests**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-SIZE |
| Note | 2026-12-09: CH-89 added about 100 more lines of tests; the non-test part is 571 lines, near the limit. |
| Found | 2026-12-09 |
| Evidence | One mod tests of 28 tests, including chunk_38h; move_tests.rs is already split out. |
| Why it matters | Above the 1,000-line test file limit; tests are hard to find. |
| Suggestion | Split into follow_tests.rs, wait_tests.rs, and chunk_38h's own file. |
| Decision | Defer to a later chunk, 2026-12-09. |

### PERF-108

**Choosing rights and Check again build a full request view for each other request to the company**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | PERF-LOOP |
| Found | 2026-12-09 |
| Evidence | The loop calls request() per other request, composing four letters each, to use only status and rights. |
| Why it matters | Grows with requests per company on each click. |
| Suggestion | Read the other rows and events in one with_db and use progress_of. |
| Decision | Defer to a later chunk, 2026-12-09. |

### PERF-107

**Each Requests row copies every right's wording and sorts its events about seven times**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | PERF-ALLOC |
| Found | 2026-12-09 |
| Evidence | asked calls choices(law), cloning 16 strings per row to keep 1 to 4 labels; ordered(&events) runs about seven times a row. |
| Why it matters | Work that grows with the data on the listed hot path (200 ms budget); probably within budget at 1,200 requests. |
| Suggestion | Build asked from law.rights' labels; sort a row's events once and pass the slice. |
| Decision | Defer to a later chunk, 2026-12-09. |

### MOD-426

**WaitStep lays out four statuses in one 110-line component**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | REACT-SIZE |
| Found | 2026-12-09 |
| Evidence | Four return branches, each its own layout. |
| Why it matters | A change to one status means reading all four. |
| Suggestion | One component per status, chosen by WaitStep. |
| Decision | Defer to a later chunk, 2026-12-09. |

### MOD-422

**The latest event of a kind is worked out six ways**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Found | 2026-12-09 |
| Evidence | ordered(events) then rfind(kind) at follow.rs:54,180,196, rows.rs:132,140, view.rs:229. |
| Why it matters | The list and the request derive reminded_on and complained_on separately. |
| Suggestion | last_of(events, kind) in progress.rs used by both. |
| Decision | Defer to a later chunk, 2026-12-09. |

### MOD-421

**compose_by and compose_plain are the same letter builder twice**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Found | 2026-12-09 |
| Evidence | letter.rs:116-170 and 174-223 build the same parts from Law or Plain. |
| Why it matters | A change to a letter's shape is made twice. |
| Suggestion | One builder over a small view of the parts, with an optional due date. |
| Decision | Defer to a later chunk, 2026-12-09. |

### MOD-414

**The scope's import reader lives in the trace module**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Found | 2026-12-06 |
| Evidence | screen-scope.mjs imports IMPORT_FROM, IMPORT_BARE, scriptStatements, cssParts, changeOf, ALL, traceLists from screen-trace.mjs; importGraph and declares depend on them. screen-scope.mjs in turn holds traceContext (:382-399), frameDocs (:367-379), importUses (:189-217), read only by the trace. |
| Why it matters | Each file holds part of the other's work, the shared piece kept inside one feature that CS-MOD names. |
| Suggestion | Move source reading (import and re-export patterns, scriptStatements, importParts, resolve, the re-export walk) into one module both import, such as tools/design/source-reader.mjs; keep traceContext, importUses, frameDocs with the trace. |
| Decision | Defer: a shared source-reader module is its own small change, 2026-12-06. |

### UI-048

**Plugin stylesheets read or set ui-kit pieces' own tokens**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-THEME |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). 2026-12-05, deep review: ServiceGuide.module.css:102-103 and :124-125 still read --guide-border and --guide-radius. 2026-12-06: TellContacts' message is now a Panel; TellContacts.module.css:17 now sets --placeholder-padding, which feedback.md:99 leaves to a look. |
| Found | 2026-12-02 |
| Evidence | Ship.module.css:18-20 draws the Inset well with --inset-* tokens; TellContacts.module.css:64,68 draws a Panel with --panel-border and --panel-shadow but a fixed radius; Finish.module.css:106-110 sets OptionCard's --card-* tokens. |
| Why it matters | theming.md says only a piece reads its component tokens; a look that sets --panel-radius leaves Tell's panel behind, and Finish's cards stop following the look. |
| Suggestion | Use insetClass on Ship's pre and Panel for Tell's message; give OptionCard the form Finish needs in the ui-kit, or use the standard card. |
| Decision | Defer: a UI style change needing a screen run, kept with the open UI-048 work, 2026-12-06. |

### MOD-410

**MarkForm reaches into the DOM from an effect and is over the function limit**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC, CS-MOD |
| Note | 2026-12-06: the scroll-clear moved to useScrollClearOfFoot.ts beside the form; MarkForm is back under 100 lines. 2026-12-06: the DOM reach moved to useScrollClearOfFoot.ts, but MarkForm is still 102 lines (structure scan, MarkForm.tsx:23); the field rows at :84-110 could become MarkFields. |
| Found | 2026-12-06 |
| Evidence | MarkForm is 111 lines (scan). CH-87's effect finds the panel's actions foot with closest and querySelector, reads getComputedStyle(foot).position, and sets form.style.scrollMarginBottom by hand. |
| Why it matters | The form depends on a sibling's class and sticky state, sets an inline style outside the CSS modules, and the function went over 100 lines; another form above a pinned foot would copy the block. |
| Suggestion | Move the scroll-clear into a small hook beside the form, such as useScrollClearOfFoot(ref, open), so MarkForm falls under 100 lines. |
| Decision | Defer: splitting MarkFields changes Downlink UI and needs a screen run; CH-89 rebuilds these pages, 2026-12-06. |

### ERR-106

**AppStateProvider writes ten root attributes while it renders**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | REACT-EFFECT |
| Found | 2026-12-06, CH-85 deep run |
| Evidence | appState.tsx:124-141 sets document.documentElement.dataset (look, appearance, accent, scheme, density, font, textSize, corners, motion, panels) in the render body; the provider is 85 lines. |
| Why it matters | Syncing with the DOM belongs in an effect; render stays pure, and each new look choice grows the provider (REACT-SIZE). |
| Suggestion | Move the root attributes into a useRootLook(state, systemReduced) hook with useLayoutEffect, so they are still set before paint. |
| Decision | Defer: a provider refactor beyond CH-85, 2026-12-06. |

### PERF-099

**Each web-task round builds a new runtime, HTTP client, and TLS connection**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | PERF-CONN |
| Note | Fixed in CH-76, 2026-12-02. 2026-12-05, deep review: the thread-local runtime dies with each Guides task thread (guides/run.rs:247), so a 600-row run still builds up to 600 runtimes and clients; client.rs:132-134's comment holds only for Suggest. |
| Found | 2026-12-02 |
| Evidence | send_until builds a current-thread runtime and calls no_redirect_async_client (net.rs:80) on every call; task.rs calls it once per round, up to 4 per task. net.rs:53's comment says Claude's rounds reuse a connection; only the blocking post path does. |
| Why it matters | A guide run over a 600-row checklist can make up to 2,400 client builds and handshakes; within budget, but against PERF-CONN and the comment. |
| Suggestion | Keep one async client per address and one runtime, reused across rounds and tasks; or correct the comment. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### MOD-271

**Uplink keeps one-line forwarders that only convert a store's error**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | medium |
| Rule | CS-BOIL |
| Note | Fixed in CH-76, 2026-12-02. 2026-12-05, deep review: forwarders remain: finish/watch/kept.rs:158-160 clear_problem; takeout/chosen.rs:268-275 refused and clear_refused, while chosen.rs:185 calls store::clear_refused directly. |
| Found | 2026-11-22 |
| Evidence | Eight functions in kept.rs are Ok(crate::<part>::store::x(conn, ..)?), as are gmail_imap/mod.rs:175, :191, :254 and takeout/mod.rs:152. |
| Why it matters | Each new store function gets a wrapper per caller, the pattern MOD-264 removed from core. |
| Suggestion | Call the store inside the caller's closure, or have Uplink's stores return PluginError as core's return CoreError. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### MOD-288

**A finished Gmail read adds Unread to the labels in two places**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-76, 2026-12-02. 2026-12-05, deep review: the word is shared (store::UNREAD), but the rule adding Unread is still written in Rust (gmail_imap/mod.rs:524-532) and SQL (gmail_imap/store.rs:104-111), with a test restating it. |
| Found | 2026-11-22 |
| Evidence | mod.rs:534-537 clones message.labels and inserts Unread when unread, for the folder sets. store.rs:100-103 in save_messages, called in the same transaction, does the same before writing gmail_imap_message. |
| Why it matters | The folder sets and the stored labels must agree on Unread. The rule is in two files, so a change to one splits the scan's folder sets from the labels the copy reads. |
| Suggestion | Build each message's final label set once in save_read and pass it to both, or give Seen one labels_with_unread(). |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### CMT-113

**RunTask::task has no doc comment**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Info |
| Confidence | High |
| Rule | RS-CMT |
| Found | 2026-12-05 |
| Evidence | store.rs:262 pub fn task(self) -> TaskId has no ///; its sibling of at :252 has one. |
| Why it matters | A public item on a public type. |
| Suggestion | Add a one-line comment. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### ERR-105

**A failure to start the job thread panics in Core::open**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | Medium |
| Rule | RS-ERR |
| Found | 2026-12-05 |
| Evidence | jobs/mod.rs:242 .expect("spawn the job thread"); Core::open (lib.rs:133) already returns Result<_, CoreError>. |
| Why it matters | A spawn can fail when the system is short of resources; the app aborts instead of saying what to do. |
| Suggestion | Return io::Result<JoinHandle> from spawn and map it into CoreError in open. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### MOD-406

**"I sent it" builds the whole Tell state twice**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ONCE |
| Found | 2026-12-05 |
| Evidence | tell.rs:124-125 calls tell_mark_told, which calls state(ctx, &[]) (tell/mod.rs:475), then answers with tell_view, which calls state again; state reads every contact, picks, results, and the copy's credentials (tell/mod.rs:296-302). |
| Why it matters | CS-ONCE: the same full read MOD-316 removed from the message commands. |
| Suggestion | Have mark_told read only the picked, untold addresses. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### DATA-010

**Use this folder writes the chosen folder's keychain list on a connection without foreign keys**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | SQLITE-FK |
| Found | 2026-12-05 |
| Evidence | location.rs:114 opens app.sqlite with Connection::open and passes it to backup::keep_secret_list, which inserts plugin and keychain_entry rows (backup.rs:439-442); keychain_entry.plugin_id has a foreign key (0001-schema.sql:90). Every other writer goes through storage/mod.rs:100-104 (foreign_keys on, busy timeout). |
| Why it matters | The link is not enforced on this path, and the write runs before that folder's migrations. |
| Suggestion | Open it through a storage helper with the same pragmas; move keep_secret_list out of backup.rs, which location.rs now shares. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### MOD-405

**Core has two is_day rules**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Found | 2026-12-05 |
| Evidence | lib.rs:116 is_day checks shape and ranges (ERR-072); handover.rs:77 is_day checks only the shape, used at :155. |
| Why it matters | A hand-over day with month 13 or day 40 gets through; MOD-397 meant one day rule. |
| Suggestion | Make lib.rs's is_day pub(crate) and call it from handover.rs. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### ERR-104

**An empty reply from Claude or a cloud service says to check that the model is running**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Found | 2026-12-05 |
| Evidence | chat.rs finish (:141), finish_proposal (:157), finish_draft (:181) use SILENT for every empty reply; only the failed-request paths (:273-278, :304-307) pick CLOUD_SILENT, and Claude (:255-256) returns an empty Ok into SILENT. |
| Why it matters | A cloud or Claude user is told to check a local model is running. |
| Suggestion | Keep the silent message with the request's target, as stream does, and pass it to the three finishers. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### ERR-103

**After Try again works, Updates still shows the failed read's error**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATUS |
| Found | 2026-12-05 |
| Evidence | UpdatesGroup.tsx:48-52 sets the error on failure and never clears it; :67-73 retries with TryAgainRow onRetry={load}; :103 still shows ErrorLine. TryAgainRow takes no busy state. |
| Why it matters | A status that names a read that has since worked (ERR-100's defect again). |
| Suggestion | Clear the error on success, or run load through act; give TryAgainRow a busy prop. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### PERF-104

**Gate::wait_idle polls every 10 ms when the gate's condvar could wake it**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | PERF-IPC |
| Found | 2026-12-05 |
| Evidence | jobs/mod.rs:105-114 loops on busy_plugin() with a 10 ms sleep; set_busy (:83-87) notifies no one though the Gate holds wake: Condvar. Callers: jobs/control.rs:96 (IDLE_WAIT 30 s), :136 (DELETE_WAIT 2 s). |
| Why it matters | A pause, uninstall, or backup waiting on a running job wakes 100 times a second for up to 30 s and adds up to 10 ms after the checkpoint. Within budget. |
| Suggestion | set_busy calls notify_all; wait_idle waits with wake.wait_timeout_while until its limit (or a second condvar). |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### PERF-103

**Live pages keep re-reading while the window is hidden**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | Medium |
| Rule | PERF-LIFECYCLE |
| Found | 2026-12-05 |
| Evidence | live.ts:58-60 wants a read on every data-changed event; live.ts:18 FALLBACK_MS 30 s, re-armed after each read (pace.ts:58). Nothing checks document.hidden or visibilitychange. |
| Why it matters | During an hours-long copy with the window minimized, every mounted live view still reads up to twice a second plus every 30 s; within budget, but against PERF-LIFECYCLE and hot-paths.md:14 (an idle page reads nothing). |
| Suggestion | While document.hidden, stop the fallback timer and collapse wants into one pending flag; read once on visibilitychange. First check whether WebKitGTK and WebView2 already suspend timers for a minimized window. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

### SEC-129

**A friend's orange.fr or free.fr mail keys the shipped Orange or Free service**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High for orange.fr and free.fr; medium for rogers.com and virginmedia.com |
| Rule | SEC-PARSE (SEC-112) |
| Found | 2026-12-05 |
| Evidence | orange.toml:4 domains orange.fr, free.toml:4 free.fr, rogers.toml:4 rogers.com, virgin-media.toml:4 virginmedia.com; none in PERSONAL or PERSONAL_BRANDS (scan/organizations/mod.rs:22-45), so org_key (mod.rs:443-459) keys any sender on them, sent mail too (mod.rs:348-358). Same defect as SEC-128 (web.de). No test that a shipped domain is not a personal mail host. |
| Why it matters | A stranger's mail keys a known service's row (SEC-112): a French user with friends on orange.fr gets an Orange row asking them to change an email they may not use there. |
| Suggestion | Add orange.fr, wanadoo.fr, free.fr (and rogers.com, virginmedia.com after checking) to PERSONAL; decide whether those services stay reachable by addresses or are dropped as gmx and web-de were; add a catalog test that no shipped domain is a personal host. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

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

### CMT-126

**coverage.rs' public functions lack doc comments**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | RS-CMT |
| Note | Fixed in CH-80, 2026-12-13. 2026-12-13: CH-96 moved the file to tools/testdata-cli. |
| Found | 2026-12-13 |
| Evidence | StoryId::new, StoryId::parse, write_covered, repo_root, stories_path, and coverage_path are pub with no ///. |
| Why it matters | stories_path's fallback and parse's prefix rule are not obvious from their names. |
| Suggestion | One-line /// comments, at least on parse, write_covered, and stories_path. |
| Decision | Accept, fix now, 2026-12-13. |

### SEC-132

**The Mac disk image is not checked against the public key at stage or at publish**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-045 |
| Note | 2026-12-13: stage and publish verify the .dmg against its .sig; publish.yml downloads both; tests cover a swapped disk image. |
| Found | 2026-12-13 |
| Evidence | stage counts the .dmg with downloadProblems but only installers() goes through verifyFile; publish.yml downloads no *.dmg or *.dmg.sig, so publish.mjs only checks a *.dmg name exists. Sign signs every staged file, so a .dmg.sig is uploaded and nothing reads it. |
| Why it matters | The .dmg is the file a new Mac user downloads (D-APP-179), and the one installer whose bytes the release tools never check; a swapped or empty .dmg in the draft would pass publish. |
| Suggestion | Verify the .dmg against its .sig in stage and in publish, and download both in publish.yml. |
| Decision | Accept, fix now, 2026-12-13. |

### CMT-125

**useFrame's comment sits on the Frame type**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in CH-80, 2026-12-13. |
| Found | 2026-12-13 |
| Evidence | The JSDoc documents type Frame; export function useFrame has none, though Setup imports it. |
| Why it matters | No hover text says it is two reads, or what a failed read falls back to. |
| Suggestion | A one-line comment on useFrame. |
| Decision | Accept, fix now, 2026-12-13. |

### TEST-090

**Four default_ticks tests share one shape**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | RS-TEST |
| Note | Fixed in CH-80, 2026-12-13. |
| Found | 2026-12-13 |
| Evidence | first_ticks_pass_over_other_services and three others each build rows, call default_ticks, and assert the ticks. |
| Why it matters | Cases of one shape are meant to be one table; D-GM-237 added a fourth copy. |
| Suggestion | One table of (rows, cap, expected ticks). |
| Decision | Accept, fix now, 2026-12-13. |

### UI-061

**The Guides for N line subtracts a UI count from a backend count**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-STATUS |
| Note | Fixed in CH-80, 2026-12-13. |
| Found | 2026-12-13 |
| Evidence | keyServices - toFind: keyServices from the backend (list.rs:340), toFind from the UI's filter of Find new. A key service whose missing tasks Ask for leaves out is NotPicked: not in Find new, so counted as covered. The rule is retyped in the test data (guides_tab.rs:795). |
| Why it matters | With Other emails unticked, a Finance service with no Other emails guide reads as covered; the figure is worked out in two layers and two languages. |
| Suggestion | The backend sends the key count to find beside key_services; the tab, the line, and the test read it. |
| Decision | Accept, fix now, 2026-12-13. |

### UI-060

**The unsubscribe guide mark rereads links without merged parts**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-STATUS |
| Note | Fixed in CH-80, 2026-12-13. |
| Found | 2026-12-13 |
| Evidence | mark_rows marks Unsubscribe from store::with_unsubscribe (store/own.rs:109), keyed on each organization with no fold of merged parts and no archive filter, while load_visible already holds each merged Org's unsubscribe and drops it. A second full pass over service_scan on each checklist and Guides read (PERF-BOUND). |
| Why it matters | A merged Shopping row whose link came from a part shows No guide yet while its Unsubscribe tab offers the link, so it counts as a gap; and the read is done twice. |
| Suggestion | Carry org.unsubscribe.is_some() from load_visible into mark_rows, drop with_unsubscribe, and add a merged-row case to the test. |
| Decision | Accept, fix now, 2026-12-13. |

### DEP-034

**p521 0.14.0 is yanked and carries RUSTSEC-2026-0662**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | SEC-DEP |
| Note | Fixed in CH-80, 2026-12-13. |
| Found | 2026-12-13 |
| Evidence | p521 0.14.0 <- hpke 0.15.2 <- age 0.13.0 <- freeorbit-core; nonce reuse in prehash ECDSA signing, fixed in 0.14.1. No ecdsa package in the lock: age uses the curve for key agreement only. |
| Why it matters | The backup encryption does not reach the signing path, but the version is yanked and advised against. |
| Suggestion | cargo update -p p521 to 0.14.1. |
| Decision | Accept, fix now, 2026-12-13. |

### DEP-033

**lettre 0.11.24 carries five advisories, the body one reached**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-DEP |
| Note | Fixed in CH-80, 2026-12-13. |
| Found | 2026-12-13 |
| Evidence | RUSTSEC-2026-0665 to 0669 on lettre 0.11.24 (Cargo.lock and fuzz/Cargo.lock), fixed in 0.11.26. Tell's send passes a String body (tell/send.rs:130), the quadratic line-ending path; the other four are not reached (no file transport, no custom headers or SMTP arguments, not wasm32). |
| Why it matters | The body is the user's text or a capped model draft on a job thread, so no listed attacker controls it, but the advisory is reached. |
| Suggestion | cargo update -p lettre to 0.11.26 in both lockfiles. |
| Decision | Accept, fix now, 2026-12-13. |

### UI-044

**On macOS the title bar row would always say a change waits for the next launch**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATUS |
| Note | 2026-11-30: the setup reads the same rule; on macOS its last step would always offer Finish and restart (Setup.tsx:52). Gone in CH-93: title_bar_fixed hides the row on macOS and nothing waits (D-DS-220); seen by CH-80's deep review, 2026-12-13. |
| Found | 2026-11-29 |
| Evidence | window.rs:24 frames macOS always; lookRules.ts:20 reports waiting when framed differs from the saved choice, whose default is own (look.rs:117); AppearanceSection shows Restart now. |
| Why it matters | A Mac install would always show a waiting change and a Restart that changes nothing; the macOS rule lives only in window.rs. |
| Suggestion | Decide in one place whether the platform can draw its own title bar, read by open_main and titleBarNote; on macOS show the row as the system's frame with no Restart; add the row to lookRules.test.ts. |
| Decision | Defer to the macOS port, with Q-154, 2026-12-02. |

