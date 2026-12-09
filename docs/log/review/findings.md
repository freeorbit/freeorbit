# Review findings

Last reviewed: 2b441eeb on 2026-12-09, diff, plus uncommitted changes.
Deep reviewed: 2b441eeb on 2026-12-09.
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
| [PERF-108](#perf-108) | Low | deferred | Choosing rights and Check again build a full request view for each other request to the company | plugins/downlink/backend/src/requests/mod.rs:383 |
| [PERF-107](#perf-107) | Low | deferred | Each Requests row copies every right's wording and sorts its events about seven times | plugins/downlink/backend/src/requests/rows.rs:121 |
| [ERR-109](#err-109) | Low | deferred | Test-data tools' public functions return bare String errors | tools/testdata/src/coverage.rs:157 |
| [MOD-426](#mod-426) | Low | deferred | WaitStep lays out four statuses in one 110-line component | plugins/downlink/ui/src/pages/requests/wait/WaitStep.tsx:101 |
| [MOD-425](#mod-425) | Low | deferred | requests/mod.rs holds 1,125 lines of tests | plugins/downlink/backend/src/requests/mod.rs:583 |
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
| [UI-044](#ui-044) | Low | deferred | On macOS the title bar row would always say a change waits for the next launch | apps/desktop/src/app/lookRules.ts:20 |
| [E2E-046](#e2e-046) | Info | deferred | A localized Takeout is read as having no mail | uplink-prepare |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [NAME-033](#name-033) | Low | fixed | faint is two different greys in two Requests stylesheets | plugins/downlink/ui/src/pages/requests/follow/Follow.module.css:60 |
| [ERR-108](#err-108) | Low | fixed | Install's job list read floats, so a failure reads as nothing running | apps/desktop/src/routes/settings/UpdatesGroup.tsx:117 |
| [TEST-089](#test-089) | Low | fixed | The UK's 30-day wait is checked again in two caller tests | plugins/downlink/backend/src/requests/mod.rs:960 |
| [MOD-427](#mod-427) | Low | fixed | The the-Netherlands form of a country name is built twice | plugins/downlink/backend/src/residence/mod.rs:117 |
| [MOD-424](#mod-424) | Low | fixed | Laws::parse is public, returns a bare String, and is used only inside the crate | plugins/downlink/backend/src/laws.rs:193 |
| [MOD-423](#mod-423) | Low | fixed | save_letter_file repeats save_follow_file's write | plugins/downlink/backend/src/requests/files.rs:13 |
| [MOD-420](#mod-420) | Low | fixed | By post it arrives post_days later is written in three places, and the due date in two | plugins/downlink/backend/src/requests/progress.rs:135 |
| [MOD-419](#mod-419) | Low | fixed | undo passes the taken-back kind as a letter that insert_event drops | plugins/downlink/backend/src/requests/mod.rs:359 |
| [CMT-124](#cmt-124) | Low | fixed | releaseNotes.ts's description of the reader sits on the NotesBlock type | packages/ui-kit/src/content/ReleaseNotes/releaseNotes.ts:1 |
| [CMT-123](#cmt-123) | Low | fixed | The data model still says a non-null request.letter is the user's own words | docs/plugins/downlink/data-model.md:140 |
| [CMT-122](#cmt-122) | Low | fixed | Comments still give the complaint wait as two weeks, and one is orphaned | plugins/downlink/backend/src/requests/follow.rs:18 |
| [CMT-121](#cmt-121) | Low | fixed | request()'s doc comment now sits on letter_for_post | plugins/downlink/backend/src/requests/view.rs:463 |
| [MOD-418](#mod-418) | Low | fixed | letter_for_post writes to the database from view.rs, which mod.rs keeps for reads | plugins/downlink/backend/src/requests/view.rs:469 |
| [UI-058](#ui-058) | Medium | fixed | Follow up says Two weeks have passed when a UK request waited 30 days | plugins/downlink/ui/src/pages/requests/wait/WaitStep.tsx:47 |
| [SEC-131](#sec-131) | Low | fixed | Downlink's storage line says Nothing is sent anywhere while the assistant sends the letter | plugins/downlink/manifest.toml:10 |
| [SEC-130](#sec-130) | Low | fixed | downlink_save_follow_letter writes text from the webview to a path from the webview | apps/desktop/src-tauri/src/commands/downlink/requests.rs:155 |
| [DEP-032](#dep-032) | Low | fixed | serde, serde_core and serde_derive 1.0.229 are yanked | Cargo.lock:431 |
| [DEP-031](#dep-031) | Medium | fixed | serde_json 1.0.154: undefined behaviour on a bool map key (RUSTSEC-2026-0659) | RUSTSEC-2026-0659 |
| [DEP-030](#dep-030) | Medium | fixed | serde_json 1.0.154: RawValue read from a Map skips JSON checks (RUSTSEC-2026-0649) | RUSTSEC-2026-0649 |
| [DEP-029](#dep-029) | High | fixed | serde_json 1.0.154: a crafted reply can overflow the stack (RUSTSEC-2026-0650) | RUSTSEC-2026-0650 |

## Open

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

### ERR-109

**Test-data tools' public functions return bare String errors**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | RS-ERR-TYPE |
| Found | 2026-12-09 |
| Evidence | Scan: assess/mod.rs:323,332,347,399; testdata-base stand_in/server.rs:189,196,206; tools/testdata coverage.rs:157,207. |
| Why it matters | The rule asks for the crate's error type. |
| Suggestion | One error type per tool crate, or a decision that tool crates may use String. |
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

### MOD-425

**requests/mod.rs holds 1,125 lines of tests**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-SIZE |
| Found | 2026-12-09 |
| Evidence | One mod tests of 28 tests, including chunk_38h; move_tests.rs is already split out. |
| Why it matters | Above the 1,000-line test file limit; tests are hard to find. |
| Suggestion | Split into follow_tests.rs, wait_tests.rs, and chunk_38h's own file. |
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

### UI-044

**On macOS the title bar row would always say a change waits for the next launch**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATUS |
| Note | 2026-11-30: the setup reads the same rule; on macOS its last step would always offer Finish and restart (Setup.tsx:52). |
| Found | 2026-11-29 |
| Evidence | window.rs:24 frames macOS always; lookRules.ts:20 reports waiting when framed differs from the saved choice, whose default is own (look.rs:117); AppearanceSection shows Restart now. |
| Why it matters | A Mac install would always show a waiting change and a Restart that changes nothing; the macOS rule lives only in window.rs. |
| Suggestion | Decide in one place whether the platform can draw its own title bar, read by open_main and titleBarNote; on macOS show the row as the system's frame with no Restart; add the row to lookRules.test.ts. |
| Decision | Defer to the macOS port, with Q-154, 2026-12-02. |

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

### NAME-033

**faint is two different greys in two Requests stylesheets**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-NAME |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | Follow's .faint uses --color-text-muted; Requests' .faint uses --color-text-faint, and its .muted equals Follow's .faint. |
| Why it matters | One word means one thing. |
| Suggestion | Use Requests' .muted in Follow and drop the copy. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### ERR-108

**Install's job list read floats, so a failure reads as nothing running**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | TS-ERR |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | void unwrap(commands.listJobs()).then(...) with no catch; running stays empty, so the dialog leaves out the pause line. |
| Why it matters | A failed read is unhandled and the dialog may be untrue (APP-20). |
| Suggestion | Catch and show the ErrorLine, or a line that does not claim nothing is running. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### TEST-089

**The UK's 30-day wait is checked again in two caller tests**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-TEST |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | laws.rs and follow.rs test 14 and 30; mod.rs:960-961 and :1028-1029 and the test-data test assert 2026-05-27 again. |
| Why it matters | A change to the wait breaks four tests for one fact. |
| Suggestion | Keep :1029 as the caller's check and drop :960-961. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### MOD-427

**The the-Netherlands form of a country name is built twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | in_sentence (:117-121) and country_in_sentence (:161-165) repeat the rule. |
| Why it matters | One rule about how a country is written. |
| Suggestion | Country::in_sentence() in laws.rs. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### MOD-424

**Laws::parse is public, returns a bare String, and is used only inside the crate**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | RS-PUB |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | pub fn parse -> Result<Self, String>, re-exported by lib.rs:43, called only in the crate. |
| Why it matters | It widens the crate API with an error type the rubric does not allow. |
| Suggestion | Make it pub(crate). |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### MOD-423

**save_letter_file repeats save_follow_file's write**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | Both write text then a newline through ctx.save_file(LETTER_FILE). |
| Why it matters | A change to how letter files are written is made twice. |
| Suggestion | save_letter_file calls save_follow_file, or one save_text_file. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### MOD-420

**By post it arrives post_days later is written in three places, and the due date in two**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | progress.rs:135 and :171-174 and letter.rs:92-95 each add post_days; view.rs due_for and letter.rs letter_due both compute due_date(arrival, months). |
| Why it matters | A change to the arrival rule must touch every copy, or the letter and the Wait screen disagree (D-DR-075). |
| Suggestion | One arrives(law, day, by) in progress.rs used by all three, and due_for uses letter_due. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### MOD-419

**undo passes the taken-back kind as a letter that insert_event drops**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-DEAD |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | undo passes Some(kind) as letter; store.rs:534-535 keeps letter only for reminder and complaint; the kind is read back through a join. |
| Why it matters | It reads as if the kind were stored on the undo row. |
| Suggestion | Pass None and drop kind. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### CMT-124

**releaseNotes.ts's description of the reader sits on the NotesBlock type**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | The reader's JSDoc is attached to NotesBlock; readReleaseNotes (:18) has none. |
| Why it matters | Hover and readers see the wrong doc. |
| Suggestion | Give NotesBlock its own line and move the block above readReleaseNotes. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### CMT-123

**The data model still says a non-null request.letter is the user's own words**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | keep_saved_letter stores a letter saved for post with is_edited 0 (D-DR-085); view.rs reads that as saved for post. |
| Why it matters | The data model hides a third state of the column. |
| Suggestion | Describe the three states: own words when edited, saved for post when not edited and not sent, as sent once sent_on is set. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### CMT-122

**Comments still give the complaint wait as two weeks, and one is orphaned**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | RS-CMT |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | follow.rs:18 described the removed COMPLAIN_AFTER_DAYS; follow.rs:125 and rows.rs:44 say two weeks after the reminder; also followLines.ts:16,24 and overviewParts.ts:18. |
| Why it matters | They contradict D-DR-079, two on the type the UI reads. |
| Suggestion | Delete follow.rs:18 and word the rest as the law's wait after the reminder. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### CMT-121

**request()'s doc comment now sits on letter_for_post**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | RS-CMT |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | The CMT-020 comment for request runs into letter_for_post's doc; pub fn request at :504 has none. |
| Why it matters | The crate's main read lost its doc. |
| Suggestion | Put lines 463-465 back above request. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### MOD-418

**letter_for_post writes to the database from view.rs, which mod.rs keeps for reads**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | letter_for_post calls keep_saved_letter, an UPDATE; mod.rs:2-3 says writes are in mod.rs. Its only caller is files.rs:15. |
| Why it matters | A reader looks for writes in mod.rs; a getter-like name changes stored data. |
| Suggestion | Move it beside save_letter_file in files.rs, pub(super), named for keeping the letter. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### UI-058

**Follow up says Two weeks have passed when a UK request waited 30 days**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-STATUS |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | ready is complainFrom <= today, and the text is always Two weeks have passed...; the UK wait is 30 days (uk-gdpr.toml, D-DR-079). |
| Why it matters | A UK user sees a false two-week claim on day 30. |
| Suggestion | Word it without a length, or from the law; fix the comment at :45 and test the UK case. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### SEC-131

**Downlink's storage line says Nothing is sent anywhere while the assistant sends the letter**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-CLAIM |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | The manifest's storage line, shown on the site (downlink.astro:75-76), says nothing is sent; assistant.rs:61-64 sends the masked letter to the chosen model for reword-letter. |
| Why it matters | A claim must hold in every state; with a cloud assistant on, it does not. |
| Suggestion | Narrow it: Downlink sends no letter itself, and there is no telemetry; the assistant, if on, gets only what each action lists. Check Uplink's manifest:11 too. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### SEC-130

**downlink_save_follow_letter writes text from the webview to a path from the webview**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-PATH |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | The command takes path and text; note_save_target (crates/core/src/plugin_host/files.rs:254-288) only checks the parent folder exists; save_follow_file writes the text. Only the UI calls the dialog first (FollowStep.tsx:71-77). |
| Why it matters | Beyond SEC-007: a UI script bug could write any text to any user-writable file, such as an autostart entry. |
| Suggestion | Open the save dialog in Rust for save targets, as SEC-007 suggests; until then refuse a letter-file target not ending in .txt. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### DEP-032

**serde, serde_core and serde_derive 1.0.229 are yanked**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | RS-DEP |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | cargo-audit warnings.yanked and deny-advisories list serde 1.0.229 (Cargo.lock:431,433,434); 1.0.230 is newest. |
| Why it matters | The lockfile pins a release its author withdrew. |
| Suggestion | cargo update -p serde to 1.0.230. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### DEP-031

**serde_json 1.0.154: undefined behaviour on a bool map key (RUSTSEC-2026-0659)**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium |
| Rule | RS-DEP |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | Same version and path. No map with bool keys in our code; dependencies not checked. |
| Why it matters | A known advisory on a shipped crate. |
| Suggestion | The same serde_json bump. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### DEP-030

**serde_json 1.0.154: RawValue read from a Map skips JSON checks (RUSTSEC-2026-0649)**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium |
| Rule | RS-DEP |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | Same version and path as the stack overflow advisory. No code of ours reads RawValue; the feature comes from tauri. |
| Why it matters | A known advisory on a shipped crate. |
| Suggestion | The same serde_json bump. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

### DEP-029

**serde_json 1.0.154: a crafted reply can overflow the stack (RUSTSEC-2026-0650)**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | High |
| Rule | RS-DEP |
| Note | Fixed in CH-89, 2026-12-09. |
| Found | 2026-12-09 |
| Evidence | cargo-audit, cargo deny and OSV report RUSTSEC-2026-0650 on serde_json 1.0.154 (Cargo.lock:436, fuzz/Cargo.lock). Tauri turns on raw_value, and the app reads server replies into Value (crates/core/src/ai/claude/client.rs:97,114-119; ai/tool_server.rs:9 through rmcp). |
| Why it matters | A tool server, model, or cloud service could crash the app; the threat model's Server to app boundary requires no crash. |
| Suggestion | cargo update -p serde_json to 1.0.157 or later, in Cargo.lock and fuzz/Cargo.lock; it also clears the next two. |
| Decision | Accept, fix in CH-89, 2026-12-09. |

