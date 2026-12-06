# Review findings

Last reviewed: cf9c4ec2 on 2026-12-05, diff, plus uncommitted changes.
Deep reviewed: cf9c4ec2 on 2026-12-05, plus uncommitted changes.
Deferred: 1 times, last at 18e98c97 on 2026-12-06.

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
| [PERF-099](#perf-099) | Low | accepted | Each web-task round builds a new runtime, HTTP client, and TLS connection | crates/core/src/ai/claude/client.rs:132 |
| [UI-048](#ui-048) | Low | accepted | Plugin stylesheets read or set ui-kit pieces' own tokens | plugins/uplink/ui/src/pages/accounts/guide/ship/Ship.module.css:18 |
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
| [DEP-028](#dep-028) | Low | fixed | pin-project-lite 0.2.17 is yanked, in both lockfiles | Cargo.lock:3959 |
| [CMT-112](#cmt-112) | Info | fixed | D-DS-209 names migration 0002 for Amber; the migration is 0010 | docs/log/decisions/design.md:8 |
| [CMT-111](#cmt-111) | Low | fixed | Under Sage, Nebula's sea-green info and progress give way to tokens.css's blue, though the comment says every accent keeps them | packages/ui-kit/src/looks/freeorbit.css:46 |
| [TEST-084](#test-084) | Low | fixed | In light, a new install's accent is tokens.css's amber, while palette.test and accent-less frames hold Deep orbit's blue | site/src/styles/palette.test.ts:69 |
| [TEST-083](#test-083) | Low | fixed | The reset test no longer proves that Reset puts the accent back | crates/core/tests/core.rs:331 |
| [TEST-082](#test-082) | Low | fixed | a_new_install_is_amber repeats a_fresh_install_has_everything_off | crates/core/src/storage/mod.rs:183 |
| [MOD-404](#mod-404) | Low | fixed | The accent's default is still Blue in four places after D-DS-203 | crates/core/src/storage/settings.rs:278 |

## Open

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

### UI-048

**Plugin stylesheets read or set ui-kit pieces' own tokens**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | CS-THEME |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). 2026-12-05, deep review: ServiceGuide.module.css:102-103 and :124-125 still read --guide-border and --guide-radius. |
| Found | 2026-12-02 |
| Evidence | Ship.module.css:18-20 draws the Inset well with --inset-* tokens; TellContacts.module.css:64,68 draws a Panel with --panel-border and --panel-shadow but a fixed radius; Finish.module.css:106-110 sets OptionCard's --card-* tokens. |
| Why it matters | theming.md says only a piece reads its component tokens; a look that sets --panel-radius leaves Tell's panel behind, and Finish's cards stop following the look. |
| Suggestion | Use insetClass on Ship's pre and Panel for Tell's message; give OptionCard the form Finish needs in the ui-kit, or use the standard card. |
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

### DEP-028

**pin-project-lite 0.2.17 is yanked, in both lockfiles**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | SEC-DEP |
| Note | 2026-12-05: pin-project-lite 0.2.19 in Cargo.lock and fuzz/Cargo.lock; cargo deny check advisories says ok. |
| Found | 2026-12-05 |
| Evidence | deny-advisories.txt:1-7 warning[yanked] pin-project-lite 0.2.17; cargo-audit.json lists it yanked; fuzz/Cargo.lock:885 the same. 0.2.15 to 0.2.18 are yanked; 0.2.19 (2026-12-02) fixes the macro accepting project_replace with PinnedDrop. No RustSec advisory. |
| Why it matters | A yanked version stays in every build until updated; its bugs matter only where a dependency writes those patterns. |
| Suggestion | cargo update -p pin-project-lite to 0.2.19 in Cargo.lock and fuzz/Cargo.lock, then cargo deny check advisories. |
| Decision | Accept, fix in CH-83, 2026-12-05. |

### CMT-112

**D-DS-209 names migration 0002 for Amber; the migration is 0010**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | 2026-12-05: D-DS-209 names migration 0010. |
| Found | 2026-12-05 |
| Evidence | design.md:8 says migration 0002 makes Amber the stored default; the file is crates/core/migrations/0010-accent-amber.sql. 0002 is launch_when_paused. |
| Why it matters | A reader following the decision lands on the wrong file. |
| Suggestion | Correct the number. |
| Decision | Accept, fix in CH-83, 2026-12-05. |

### CMT-111

**Under Sage, Nebula's sea-green info and progress give way to tokens.css's blue, though the comment says every accent keeps them**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-CMT |
| Note | 2026-12-05: freeorbit.css's comment says Sage keeps tokens.css's blue for info and progress. |
| Found | 2026-12-05 |
| Evidence | freeorbit.css:46-48, 54 say sea-green is info and progress for every accent; tokens.css:106-113 [data-accent=sage] (0,2,0, later) sets both to #8fb4e0; freeorbit's Sage rule sets only accent-soft. |
| Why it matters | Either the comment is wrong or Nebula with Sage draws info and progress in Breeze's blue by accident. |
| Suggestion | Set info and progress in freeorbit.css's Sage rule, or say in the comment that Sage keeps its own blue. |
| Decision | Accept, fix in CH-83, 2026-12-05. |

### TEST-084

**In light, a new install's accent is tokens.css's amber, while palette.test and accent-less frames hold Deep orbit's blue**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-TEST |
| Note | 2026-12-05: palette.test.ts leaves accent and on-accent out of the light comparison until Q-163, saying why. |
| Found | 2026-12-05 |
| Evidence | appState.tsx:129 always sets data-accent, so a light new install takes tokens.css:145-150 (#7a5418), which beats freeorbit.css's light rule (#1a6fb3). palette.test.ts:69-74 holds the site's light accent to #1a6fb3; accent-less frames in light would draw blue. |
| Why it matters | For a light new install the site, frames, and app show three accents; the test passes against a value only someone who picked Blue sees. |
| Suggestion | Decide the interim light accent under Q-163, then point the test at what the app applies, or leave accent and on-accent out of the light comparison until light is drawn. |
| Decision | Accept, fix in CH-83, 2026-12-05. |

### TEST-083

**The reset test no longer proves that Reset puts the accent back**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | 2026-12-05: the reset test sets Violet, not a default. |
| Found | 2026-12-05 |
| Evidence | core.rs:331 sets Accent::Amber, then :340-341 asserts reset equals fresh; fresh is now Amber, so dropping ACCENT from lib.rs:246 would still pass. |
| Why it matters | APP-22's Reset lost its proof for the accent; CH-83 changed the default under an unchanged test. |
| Suggestion | Set a non-default accent at core.rs:331, such as Accent::Violet. |
| Decision | Accept, fix in CH-83, 2026-12-05. |

### TEST-082

**a_new_install_is_amber repeats a_fresh_install_has_everything_off**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | RS-TEST |
| Note | 2026-12-05: a_new_install_is_amber removed. |
| Found | 2026-12-05 |
| Evidence | storage/mod.rs:183-188 asserts the fresh accent column is amber; tests/core.rs:193-218 already asserts Accent::Amber on a fresh install through app_state(). |
| Why it matters | CS-TEST: keep the test closest to the behavior. |
| Suggestion | Delete a_new_install_is_amber; keep an_install_from_before_amber_keeps_its_accent. |
| Decision | Accept, fix in CH-83, 2026-12-05. |

### MOD-404

**The accent's default is still Blue in four places after D-DS-203**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | 2026-12-05: Amber first in Accent, its doc and the bindings, tokens.css's comment, and the TS and capture fallbacks. |
| Found | 2026-12-05 |
| Evidence | choice! reads unknown words as ALL[0] (settings.rs:226-228) and Accent lists Blue first (:274-282), while 0010 and ACCENT say amber. settings.rs:344 documents Blue on a fresh install, copied into bindings.ts:629, :647. ui-kit tokens.css:14 says Blue is the default. AppearanceSection.tsx:158 ?? "Blue"; tools/capture/capture.mjs:125 ?? 'blue'. |
| Why it matters | The default is decided in five places and CH-83 changed two; the macro's rule now differs from the schema. |
| Suggestion | Put Amber first in Accent, fix the doc and regenerate bindings, fix tokens.css:14, and make the TypeScript fallbacks Amber or remove them. |
| Decision | Accept, fix in CH-83, 2026-12-05. |

