# Review findings

Last reviewed: 8d0e5bfd on 2026-12-06, diff, plus uncommitted changes.
Deep reviewed: 8d0e5bfd on 2026-12-06.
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
| [TEST-088](#test-088) | Low | fixed | moveNotes.test.ts tests the one-folder ready note twice | plugins/uplink/ui/src/pages/move/moveNotes.test.ts:74 |
| [TEST-087](#test-087) | Low | fixed | Parts of the trace that can drop screens have no test | tools/design/screen-trace.mjs:439 |
| [TEST-086](#test-086) | Low | fixed | screen-trace.test.mjs re-proves screen-scope's rules and asserts a constant | tools/design/screen-trace.test.mjs:108 |
| [CMT-120](#cmt-120) | Low | fixed | spread in screen-trace.mjs has no comment, and its name does not say what it returns | tools/design/screen-trace.mjs:168 |
| [MOD-412](#mod-412) | Low | fixed | screen-scope.mjs and screen-trace.mjs each read imports and declarations their own way | tools/design/screen-scope.mjs:196 |
| [MOD-411](#mod-411) | Low | fixed | screen-trace.mjs writes two of its loops twice | tools/design/screen-trace.mjs:154 |

## Open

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

### TEST-088

**moveNotes.test.ts tests the one-folder ready note twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | 2026-12-06: the repeat test is gone; the MOD-247 citation is on 'only a ready note names Gmail'. |
| Found | 2026-12-06 |
| Evidence | :74-76 asserts copyNote of one ready folder is 'Ready. 1 folder.', which :44 already asserts, since view defaults to ready (:11). |
| Why it matters | The second test adds only the MOD-247 citation; the rubric says cite first, then write. |
| Suggestion | Delete :73-76 and put the MOD-247 citation on the test at :41-45. |
| Decision | Accept, fix in CH-90, 2026-12-06. |

### TEST-087

**Parts of the trace that can drop screens have no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-TEST |
| Note | 2026-12-06: traced() takes before/old/now and frame docs; tests for a frame.css class, a line taken out of RowText, a property the body reads, and a script that names a property. |
| Found | 2026-12-06 |
| Evidence | traced() stubs frameDocs empty and sets before to after, so traceFrameStyles (:439-459), traceScript's old-side seeds (:463), followProperties returning ALL for a classless reader (:361), and scriptsReading (:410-413) never run in a test. |
| Why it matters | A wrong answer on any of these takes screens off the targeted list; the kit keeps them due, but a test would catch a regression after Q-169's runs. |
| Suggestion | Add traced() rows for a frame.css change with one frame doc, a declaration only in before, a property read by body, and a .tsx that names a changed property. |
| Decision | Accept, fix in CH-90, 2026-12-06. |

### TEST-086

**screen-trace.test.mjs re-proves screen-scope's rules and asserts a constant**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | 2026-12-06: the re-export case moved to screen-scope.test.mjs (with a single-quoted import); the deep-file test and the ALL assertion are gone. |
| Found | 2026-12-06 |
| Evidence | The re-export-and-declare case (:108-116) tests screen-scope.mjs's declares and origins from the trace's test file; :57-59 repeats screen-scope.test.mjs's 'a file shared by two places is deep'; :120 asserts ALL is '*'. |
| Why it matters | A rule is tested where it lives; someone changing screen-scope.mjs looks in its own test file. |
| Suggestion | Move :108-116 to screen-scope.test.mjs, drop :57-59 to a fixture comment, and drop :120 with the ALL import. |
| Decision | Accept, fix in CH-90, 2026-12-06. |

### CMT-120

**spread in screen-trace.mjs has no comment, and its name does not say what it returns**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | 2026-12-06: spread is exportsUsing, with a comment saying it returns the exported names or null. |
| Found | 2026-12-06 |
| Evidence | spread grows the changed names to a fixed point and returns the exported names, or null when a statement that is not a declaration uses one; screensOfClasses (:403) relies on the null. |
| Why it matters | A reader of screensOfClasses cannot tell why names ?? ALL is there without reading the loop. |
| Suggestion | Rename it, such as exportsUsing, or give it a one-line comment saying what it returns. |
| Decision | Accept, fix in CH-90, 2026-12-06. |

### MOD-412

**screen-scope.mjs and screen-trace.mjs each read imports and declarations their own way**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | 2026-12-06: screen-trace.mjs exports IMPORT_FROM and IMPORT_BARE, both quotes, and screen-scope's importGraph and importUses use them; declares reads statements with scriptStatements; re-exports accept both quotes. |
| Found | 2026-12-06 |
| Evidence | importGraph (:140) and importUses (:196) match double-quoted sources only, and declares (:132) its own declaration pattern; screen-trace's importParts (:116) accepts single quotes and DECLARATION (:61) also type, interface, and abstract. screensOfClasses walks the first reader's graph with the second's bindings. No UI file uses single-quoted imports today. |
| Why it matters | The graph and the trace can disagree about one file, and a fix to one reader must be found and repeated in the other. |
| Suggestion | Keep one statement reader and have importGraph, importUses, and declares use it, or share one pattern. |
| Decision | Accept, fix in CH-90, 2026-12-06. |

### MOD-411

**screen-trace.mjs writes two of its loops twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | 2026-12-06: exportsReached calls namesAt; both style traces call namedInChange. |
| Found | 2026-12-06 |
| Evidence | namesAt (:154-166) is the same owner loop as exportsReached (:143-150), filling a different set; the before/after cssNamed block in traceFrameStyles (:440-446) copies traceAppStyles' (:416-422). |
| Why it matters | A fix to what counts as a named thing in one copy misses the other, so the old and new sides of a change are traced by different rules. |
| Suggestion | Have exportsReached call namesAt and add the seeds; move the before/after cssNamed block into one helper both style traces call. |
| Decision | Accept, fix in CH-90, 2026-12-06. |

