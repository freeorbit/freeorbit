# Review findings

Last reviewed: 59cd0514 on 2026-12-07, diff, plus uncommitted changes.
Deep reviewed: 8d0e5bfd on 2026-12-06.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `b5c4729a..59cd0514` and uncommitted | 2026-12-07 | diff |
| `8d0e5bfd..b5c4729a` and uncommitted | 2026-12-06 | diff |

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
| [MOD-417](#mod-417) | Low | fixed | New test-data items are wider than their use | plugins/uplink/tools/testdata/src/guides_tab.rs:54 |
| [MOD-416](#mod-416) | Low | fixed | gt21_mail hand-writes Mara's sent mail, with each date typed twice | plugins/uplink/tools/testdata/src/guides_tab.rs:61 |
| [MOD-415](#mod-415) | Low | fixed | guides_tab's base() repeats suggest::run's job steps | plugins/uplink/tools/testdata/src/guides_tab.rs:115 |
| [ERR-107](#err-107) | Low | fixed | A failed git diff traces a changed file to no screen instead of leaving it untraced | tools/design/screen-trace.mjs:63 |
| [MOD-413](#mod-413) | Low | fixed | screen-scope.mjs reads each import and re-export twice, and the two walks disagree on a renamed re-export | tools/design/screen-scope.mjs:115 |

## Open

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

### MOD-417

**New test-data items are wider than their use**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | RS-PUB |
| Note | Fixed in CH-88, 2026-12-06, uncommitted. |
| Found | 2026-12-06 |
| Evidence | pub const GT21_PERSON, GT21_TEAM, GT21_ASKED (:54-56) and pub fn gt21_mail (:60) are used only in guides_tab.rs, exported through pub mod guides_tab; pub(crate) fn flags_of (assess/mod.rs:163) is called only at :217. |
| Why it matters | RS-PUB: an item is as private as it can be; an unused pub item is dead code the compiler cannot flag. |
| Suggestion | Make gt21_mail, the three GT21 constants, and assess::flags_of private. |
| Decision | Accept, fix in CH-88, 2026-12-06. |

### MOD-416

**gt21_mail hand-writes Mara's sent mail, with each date typed twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in CH-88, 2026-12-06, uncommitted. |
| Found | 2026-12-06 |
| Evidence | Each message gives its Date header and mbox From date as two literals (:61-86); :90 hard-codes mara.lindqvist@gmail.test, which discover::mbox::MARA_ADDRESS holds. discover/mbox.rs sent() and render() write the same Takeout shape from a Stamp, whose header() and asctime() give both forms. |
| Why it matters | Nothing checks the two dates agree, so an edit to one is silently wrong; it adds a third hand-built mbox writer for the same kind of message. |
| Suggestion | At least build each date from one Stamp and use MARA_ADDRESS. Better, let discover::mbox's writer take the dataset's marker prefix and build GT21 with sent() and render(). |
| Decision | Accept, fix in CH-88, 2026-12-06. |

### MOD-415

**guides_tab's base() repeats suggest::run's job steps**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in CH-88, 2026-12-06, uncommitted. |
| Found | 2026-12-06 |
| Evidence | base runs suggest_preview, start_suggest, allow_web_tasks(SUGGEST_TOOL_LINE), Uplink.run_job(SUGGEST_JOB_KIND) (:115-125); suggest.rs:58-65 run is the same sequence without the one-service filter. |
| Why it matters | A change to how a Suggest run starts, such as a new allowance or a cap, must be found and repeated in both places. |
| Suggestion | Have suggest::run take the services to send, or a filter, and call it from base with organization == GT21_ASKED. |
| Decision | Accept, fix in CH-88, 2026-12-06. |

### ERR-107

**A failed git diff traces a changed file to no screen instead of leaving it untraced**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High on the mechanism; Medium on how often git diff fails after git show succeeds |
| Rule | TS-ERR |
| Note | Fixed in CH-88, 2026-12-06, uncommitted. |
| Found | 2026-12-06 |
| Evidence | git() wraps every call in catch { return null; } (:53-58); diffLines(git("diff", ...) ?? "") turns a failed diff into no changed lines (:63). traceScript then gets empty seeds and screensOfNames returns only the file's own folder's screens; namedInChange returns empty sets and traceAppStyles []. traceLists does not list the file as untraced. |
| Why it matters | The header (:11-13) says unsure means untraced; a git failure silently becomes 'reaches nothing' and shortens the targeted list without saying why. |
| Suggestion | Separate the expected git show miss (a new file) from a failed diff: when the diff returns null, changeOf marks the change unknown and traceFile returns null, so the file is listed as untraced. |
| Decision | Accept, fix in CH-88, 2026-12-06. |

### MOD-413

**screen-scope.mjs reads each import and re-export twice, and the two walks disagree on a renamed re-export**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High on the duplication; Medium on impact, since no renamed re-export exists yet |
| Rule | CS-MOD |
| Note | Fixed in CH-88, 2026-12-06, uncommitted. |
| Found | 2026-12-06 |
| Evidence | importGraph (:143-155) and importUses (:199-210) each loop IMPORT_FROM, resolve, and parse the brace clause alike. Re-exports are walked by behind (:115-128, via reExports :94-112) and origins (:166-182), each with its own export-from and export-star patterns (:98/:170, :107/:179). On a renamed re-export, behind recurses with the outer name (:123) and origins with the inner (:176). |
| Why it matters | A renamed re-export through a nested barrel would give the graph no edge to the declaring file while importUses finds the name, so the light/deep lists and the trace would disagree. Any fix to clause or re-export reading must be made twice. |
| Suggestion | Keep one re-export walk: behind becomes origins(...).map(([file]) => file). Parse each import's clause once for both the graph and the uses. |
| Decision | Accept, fix in CH-88, 2026-12-06. |

