# Review findings

Last reviewed: 294027c7 on 2026-12-16, diff, plus uncommitted changes.
Deep reviewed: 294027c7 on 2026-12-16.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

None.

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
| [MOD-443](#mod-443) | Low | deferred | Uplink's generator has four *_states.rs files that could be one group | plugins/uplink/testdata/generator/src/app_states.rs:1 |
| [MOD-441](#mod-441) | Low | deferred | Crosslink adds a fourth YYYY-MM-DD check | plugins/crosslink/backend/src/day.rs:17 |
| [MOD-438](#mod-438) | Low | deferred | StepHelp is copied word for word into a third plugin | plugins/crosslink/ui/src/parts/StepHelp.tsx:1 |
| [PERF-112](#perf-112) | Low | deferred | Guides lists look up each key service's shipped entry twice | plugins/uplink/backend/src/services/guides/list.rs:347 |
| [SEC-133](#sec-133) | Low | accepted | The signing job installs the whole workspace and runs the root prepare script before the Sign step holds the key | .github/workflows/release.yml:52 |
| [PERF-099](#perf-099) | Low | accepted | Each web-task round builds a new runtime, HTTP client, and TLS connection | crates/core/src/ai/claude/client.rs:132 |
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
| [MOD-444](#mod-444) | Low | fixed | The Crosslink generator wraps an error conversion that ? already does | plugins/crosslink/testdata/generator/src/prepare/mod.rs:13 |
| [CMT-128](#cmt-128) | Low | fixed | In testdata-cli, spec_areas' comment sits on is_dataset_id, and two pub functions have none | tools/testdata-cli/src/areas.rs:40 |
| [MOD-442](#mod-442) | Low | fixed | kit-css.mjs lists each plugin's prefix by hand, though each manifest holds it | tools/design/kit-css.mjs:45 |
| [CMT-127](#cmt-127) | Low | fixed | Crosslink's architecture Shape names files the code does not have | docs/plugins/crosslink/architecture.md:17 |
| [TEST-091](#test-091) | Low | fixed | The typed manager name's limit has no test, and it repeats clean_name | plugins/crosslink/backend/src/choice/mod.rs:95 |
| [MOD-440](#mod-440) | Low | fixed | The crosslink crate makes items pub that no other crate uses | plugins/crosslink/backend/src/choice/mod.rs:13 |
| [MOD-439](#mod-439) | Low | fixed | Two Crosslink pieces nothing calls | plugins/crosslink/ui/src/text/lines.ts:19 |
| [UI-063](#ui-063) | Low | fixed | The overview's Strengthen figures and Move notes are placeholders with no chunk named | plugins/crosslink/backend/src/overview/mod.rs:261 |
| [ERR-111](#err-111) | Low | fixed | Prepare picks its opening step by copying state in an effect | plugins/crosslink/ui/src/pages/prepare/Prepare.tsx:101 |
| [MOD-437](#mod-437) | Low | fixed | Facts and snapshotLine are shared with Codes but live in Manager.tsx, and snapshotLine is untested | plugins/crosslink/ui/src/pages/prepare/Manager.tsx:23 |
| [MOD-436](#mod-436) | Low | fixed | Prepare's step lines and state tags are worked out twice in the UI, untested | plugins/crosslink/ui/src/pages/overview/Overview.tsx:17 |
| [MOD-435](#mod-435) | Low | fixed | The Prepare UI retypes rules the backend owns | plugins/crosslink/ui/src/pages/prepare/Codes.tsx:30 |
| [DATA-012](#data-012) | Low | fixed | source_step.status is free text and the data model does not say why | plugins/crosslink/backend/migrations/0001-schema.sql:47 |
| [DATA-011](#data-011) | Low | fixed | source.kind is stored but never read; the read works it out from product | plugins/crosslink/backend/src/sources/mod.rs:59 |
| [MOD-434](#mod-434) | Medium | fixed | A source's step names are typed as strings in four places | plugins/crosslink/backend/src/sources/mod.rs:42 |
| [STD-026](#std-026) | Low | fixed | The hot-paths doc's Crosslink overview row names files that do not exist | docs/app/hot-paths.md:66 |
| [PERF-111](#perf-111) | Low | fixed | Unticking a product removes each of its sources with its own call and transaction | plugins/crosslink/ui/src/pages/prepare/Sources.tsx:83 |
| [PERF-110](#perf-110) | Low | fixed | Reading the sources runs one steps query per source, twice per Prepare read | plugins/crosslink/backend/src/sources/mod.rs:68 |
| [PERF-109](#perf-109) | Medium | fixed | Crosslink Prepare re-reads itself about twice a second while idle | plugins/crosslink/ui/src/pages/prepare/Prepare.tsx:86 |
| [UI-044](#ui-044) | Low | fixed | On macOS the title bar row would always say a change waits for the next launch | apps/desktop/src/app/lookRules.ts:20 |

## Open

### MOD-443

**Uplink's generator has four *_states.rs files that could be one group**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FOLDER |
| Found | 2026-12-16 |
| Evidence | app_states.rs, live_states.rs, model_states.rs, shared_states.rs share a suffix and a job; the folder has 15 code files. |
| Why it matters | CS-FOLDER asks to group three or more that share a job. |
| Suggestion | Move them to states/ in a commit of their own. |
| Decision | Defer, outside CH-97, 2026-12-16. |

### MOD-441

**Crosslink adds a fourth YYYY-MM-DD check**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Found | 2026-12-16 |
| Evidence | day.rs is_day beside core lib.rs:118 (ranges), handover.rs:77 (shape, MOD-405), and Downlink dates.rs:129. |
| Why it matters | Four rules for a day, three strictnesses; each new plugin writes its own. |
| Suggestion | A Day type in plugin-api for both plugins and core, which would also settle MOD-405. |
| Decision | Defer, outside CH-97, 2026-12-16. |

### MOD-438

**StepHelp is copied word for word into a third plugin**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Found | 2026-12-16 |
| Evidence | Crosslink's, Uplink's, and Downlink's parts/StepHelp.tsx are identical but for PLUGIN. |
| Why it matters | A fix to how hidden help loads must be made three times. |
| Suggestion | One StepHelp taking the plugin id, in a package all three can use, or a usePluginHelp wrapper. |
| Decision | Defer, outside CH-97, 2026-12-16. |

### PERF-112

**Guides lists look up each key service's shipped entry twice**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | PERF-ALLOC |
| Found | 2026-12-16 |
| Evidence | list.rs:347-352 calls needs_guide then find_row on the same row; each runs shipped_for, which clones domains and addresses into two BTreeSets, and has_guide clones the organization per lookup. |
| Why it matters | Guides tab is a hot path over up to 600 rows; the allocations double per key row. |
| Suggestion | Work out the row's service once and return the key-gap answer with its Listing, or pass the shipped_for result into both. |
| Decision | Defer, outside CH-97, 2026-12-16. |

### SEC-133

**The signing job installs the whole workspace and runs the root prepare script before the Sign step holds the key**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-SUPPLY |
| Found | 2026-12-16 |
| Evidence | release.yml:52 runs pnpm install --frozen-lockfile for the whole workspace; package.json:17's prepare runs `wf hooks install` (kit code) in that job; Sign (release.yml:95-106) then puts TAURI_SIGNING_PRIVATE_KEY in the environment and runs the @tauri-apps/cli from that install. SEC-061's accepted risk rested on no kit code running in release.yml. |
| Why it matters | The signing key is the threat model's highest-impact asset: any package the install brings in shares the runner with the Sign step. |
| Suggestion | Sign in a job that installs only the signer: --ignore-scripts --filter @freeorbit/desktop, or @tauri-apps/cli alone at its locked integrity, or a signer pinned by hash. |
| Decision | Accept, a session of its own for the release job, 2026-12-16. |

### PERF-099

**Each web-task round builds a new runtime, HTTP client, and TLS connection**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | PERF-CONN |
| Note | Fixed in CH-76, 2026-12-02. 2026-12-05, deep review: the thread-local runtime dies with each Guides task thread (guides/run.rs:247), so a 600-row run still builds up to 600 runtimes and clients; client.rs:132-134's comment holds only for Suggest. 2026-12-16: client.rs keeps the runtime and client per thread, but guides/run.rs:247 still spawns a scoped thread per web task, so a run still builds one per task. |
| Found | 2026-12-02 |
| Evidence | send_until builds a current-thread runtime and calls no_redirect_async_client (net.rs:80) on every call; task.rs calls it once per round, up to 4 per task. net.rs:53's comment says Claude's rounds reuse a connection; only the blocking post path does. |
| Why it matters | A guide run over a 600-row checklist can make up to 2,400 client builds and handshakes; within budget, but against PERF-CONN and the comment. |
| Suggestion | Keep one async client per address and one runtime, reused across rounds and tasks; or correct the comment. |
| Decision | Accept, fix in its own session after CH-83, 2026-12-05. |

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

### MOD-444

**The Crosslink generator wraps an error conversion that ? already does**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-BOIL |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | fn plugin(err) -> CoreError { CoreError::from(err) } is used as .map_err(plugin)? six times. |
| Why it matters | A wrapper that does nothing. |
| Suggestion | Drop it and use a bare ?. |
| Decision | Accept, fix now, 2026-12-16. |

### CMT-128

**In testdata-cli, spec_areas' comment sits on is_dataset_id, and two pub functions have none**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | RS-CMT |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | areas.rs:40-43 runs spec_areas' line into is_dataset_id's comment; journeys.rs:76 parse and :175 scenarios_by_state have no ///. |
| Why it matters | is_dataset_id's hover text is wrong. |
| Suggestion | Move the line onto spec_areas; add one-line comments. |
| Decision | Accept, fix now, 2026-12-16. |

### MOD-442

**kit-css.mjs lists each plugin's prefix by hand, though each manifest holds it**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-LIST |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | AREAS lists uplink gm, downlink dr, crosslink pw; plugins/*/manifest.toml hold story_prefix. |
| Why it matters | Each new plugin edits a design tool as well as its own folder (CS-ADD). |
| Suggestion | Build the plugin rows from each manifest's story_prefix, lowercased. |
| Decision | Accept, fix now, 2026-12-16. |

### CMT-127

**Crosslink's architecture Shape names files the code does not have**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | Shape lists shell.rs, choice.rs, shipped.rs, overview.rs; the code has choice/, shipped/, overview/ folders and no shell.rs. |
| Why it matters | The next chunk follows either the doc or the code. |
| Suggestion | Update the Shape block to the folders and drop shell.rs. |
| Decision | Accept, fix now, 2026-12-16. |

### TEST-091

**The typed manager name's limit has no test, and it repeats clean_name**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | choice/mod.rs trims, refuses empty and over OWN_NAME_MAX, as sources clean_name does with NAME_MAX; only the source limit is tested. |
| Why it matters | A limit with no test; two copies can drift. |
| Suggestion | One clean_name(name, max, message) with one test over both. |
| Decision | Accept, fix now, 2026-12-16. |

### MOD-440

**The crosslink crate makes items pub that no other crate uses**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | RS-PUB |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | OWN, MANAGER_CODES, OWN_NAME_MAX, NAME_MAX, shipped::manager, guide, guides, and sources::find_product are pub with no outside user. |
| Why it matters | Hides the plugin's real surface (RS-PUB counts it as dead). |
| Suggestion | Make them pub(crate), unless MOD on the UI's retyped rules exports them. |
| Decision | Accept, fix now, 2026-12-16. |

### MOD-439

**Two Crosslink pieces nothing calls**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | lines.ts managerName has no importer; crosslink_choice is registered and in the bindings but no UI calls it. |
| Why it matters | Dead code that repeats a backend rule, and a command that widens the bindings. |
| Suggestion | Delete managerName; delete crosslink_choice or name the chunk that uses it. |
| Decision | Accept, fix now, 2026-12-16. |

### UI-063

**The overview's Strengthen figures and Move notes are placeholders with no chunk named**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-STATUS |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | overview() returns strengthen_state NotStarted and zero counts with no comment; Overview.tsx says 'Each source's steps come in the next version.' |
| Why it matters | Nothing ties the fixed values to the chunk that fills them. |
| Suggestion | A comment at each naming its chunk (CH-98, CH-102). |
| Decision | Accept, fix now, 2026-12-16. |

### ERR-111

**Prepare picks its opening step by copying state in an effect**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | REACT-EFFECT |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | useEffect sets step from view.overview.prepare.next once, behind a ref; the same shape as Uplink's Prepare.tsx:44-48. |
| Why it matters | The first render with data draws Sources for one frame, then switches. |
| Suggestion | Hold only the user's pick; work out shown = picked ?? next ?? sources while rendering. |
| Decision | Accept, fix now, 2026-12-16. |

### MOD-437

**Facts and snapshotLine are shared with Codes but live in Manager.tsx, and snapshotLine is untested**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | Codes.tsx imports Facts and snapshotLine from Manager.tsx; snapshotLine picks the earliest checked day with no test. |
| Why it matters | A shared piece inside one step's file; untested UI logic. |
| Suggestion | Move snapshotLine to text/lines.ts with a test, Facts to parts/. |
| Decision | Accept, fix now, 2026-12-16. |

### MOD-436

**Prepare's step lines and state tags are worked out twice in the UI, untested**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | Overview.tsx prepareSteps and Prepare.tsx steps decide the same done and waiting states; tag() and headerStatus() map the same states to labels; lines.test.ts tests neither. |
| Why it matters | A change to when a step reads done must be made twice (CS-TEST gap). |
| Suggestion | Put the rules and the label map in text/lines.ts with a table test. |
| Decision | Accept, fix now, 2026-12-16. |

### MOD-435

**The Prepare UI retypes rules the backend owns**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | Codes.tsx works out manager_holds_codes again; "own" and "manager" are literals in Codes.tsx and Manager.tsx; maxLength 80 and 60 retype NAME_MAX and OWN_NAME_MAX. |
| Why it matters | A rule change must be made in two languages, and nothing fails if one is missed. |
| Suggestion | Add manager_holds_codes to Prepare; export the ids and limits as specta constants. |
| Decision | Accept, fix now, 2026-12-16. |

### DATA-012

**source_step.status is free text and the data model does not say why**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | DATA-SET |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | status TEXT NOT NULL CHECK (status <> ''); data-model.md:86 lists a small fixed set per step. |
| Why it matters | A known set is not held in the database (DATA-CHECK). |
| Suggestion | A named check over (step, status), or a data-model line saying why it stays free; 0001 may still change before release. |
| Decision | Accept, fix now, 2026-12-16. |

### DATA-011

**source.kind is stored but never read; the read works it out from product**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | DATA-NORM |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | INSERT writes kind (sources/mod.rs:132); read_all selects id, product, name, added_on and derives kind from find_product with a Browser fallback. |
| Why it matters | One fact held twice; a dropped product id reads as a Browser. |
| Suggestion | Read kind from the column and refuse an unknown value, or drop the column and say kind comes from product. |
| Decision | Accept, fix now, 2026-12-16. |

### MOD-434

**A source's step names are typed as strings in four places**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | RS-TYPES |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | The eight step names are literal lists in 0001-schema.sql:46, STEP_ORDER (sources/mod.rs:42), and steps_for (overview/mod.rs:115-129); StepRow.step and SourceLine.waits_on are String. |
| Why it matters | CH-98 on writes steps; a misspelled step compiles and sorts or counts wrongly, caught only by the SQL check at write time. |
| Suggestion | A Step enum with as_str and kebab-case serde; derive STEP_ORDER and steps_for from it. |
| Decision | Accept, fix now, 2026-12-16. |

### STD-026

**The hot-paths doc's Crosslink overview row names files that do not exist**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | STD |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | Row names plugins/crosslink/backend/src/overview.rs and ui/src/pages/sites/**; the code is overview/mod.rs, sources/mod.rs, choice/mod.rs, pages/overview, pages/prepare. No data row gives the number of sources. |
| Why it matters | The scan's hot-paths list missed the Crosslink overview path. |
| Suggestion | Fix the Files cell to the folders; add a sources-per-user data row. |
| Decision | Accept, fix now, 2026-12-16. |

### PERF-111

**Unticking a product removes each of its sources with its own call and transaction**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-LOOP |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | Sources.tsx loops crosslinkRemoveSource per source, each one with_tx and one commit. |
| Why it matters | One round trip and change event per profile; a failure partway leaves some removed. |
| Suggestion | A command that removes a list of ids in one transaction. |
| Decision | Accept, fix now, 2026-12-16. |

### PERF-110

**Reading the sources runs one steps query per source, twice per Prepare read**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-LOOP |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | read_all runs SELECT ... FROM source_step WHERE source_id = ?1 once per source; Prepare calls it through both crosslinkOverview and crosslinkSources; `one` reads every source to return one. |
| Why it matters | Queries grow with sources and are doubled on each Prepare read. |
| Suggestion | One steps query grouped in memory; one command for Prepare's sources; read one source by id. |
| Decision | Accept, fix now, 2026-12-16. |

### PERF-109

**Crosslink Prepare re-reads itself about twice a second while idle**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | PERF-LIFECYCLE |
| Note | Fixed in CH-97, 2026-12-16. |
| Found | 2026-12-16 |
| Evidence | Prepare's useLiveLoad runs crosslinkStartJourney (an INSERT ... ON CONFLICT DO NOTHING, which commits) inside the live read; core records the no-op commit as table "*" (changes.rs:132), which matches pluginData, so live.ts asks for another read every ~650 ms. |
| Why it matters | Breaks hot-paths' 'An idle page reads nothing' (D-APP-081): 4 IPC calls and a write transaction every round while Prepare is open. |
| Suggestion | Start the journey once outside the live read (useJourneyLive's split); make journey::start skip a no-op INSERT; add a changes.rs test that a no-op write sends no batch. |
| Decision | Accept, fix now, 2026-12-16. |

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

