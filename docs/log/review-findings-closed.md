# Closed review findings

The full record of each closed finding, newest first. Statuses verified, rejected, accepted-risk, superseded. Only the `code-review-ledger` skill writes this file.

Nothing reads this file in full. The Summary has one row per closed finding, newest first, with the same columns as [review-findings.md](review-findings.md). Search it for a path or a few title words, then read that ID's details.

## Summary

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [DEP-018](#dep-018) | Low | accepted-risk | picomatch 4.0.7 has a regex denial-of-service advisory, build-time only | pnpm-lock.yaml:780 |
| [PERF-022](#perf-022) | High | verified | Guides ticks, a run's start, Mark checked, and Discard commit one row at a time | plugins/uplink/backend/src/services/guides/view.rs:158 |
| [PERF-018](#perf-018) | High | verified | Update check writes to the app database on the async runtime | apps/desktop/src-tauri/src/commands/update.rs:83 |
| [PERF-017](#perf-017) | Medium | verified | Moving a checklist row, and each watch proposal, commits one row at a time | plugins/uplink/backend/src/services/placement.rs:411 |
| [PERF-016](#perf-016) | Medium | verified | A model download writes progress to the app database on every network read | crates/core/src/ai/fetch.rs:116 |
| [PERF-003](#perf-003) | High | verified | A Gmail-source scan writes progress to the app database once per message | plugins/uplink/backend/src/gmail_imap/pass.rs:181 |
| [PERF-002](#perf-002) | High | verified | Job saves and checkpoints commit one row at a time | plugins/uplink/backend/src/takeout/mod.rs:376 |
| [PERF-001](#perf-001) | High | verified | Synchronous Tauri commands run on the main thread and wait on the plugin DB lock jobs hold | apps/desktop/src-tauri/src/commands/uplink/accounts.rs:23 |
| [TEST-044](#test-044) | Medium | verified | The async-command check passes async commands that read storage off the blocking pool | tools/check/commands-async.test.mjs:17 |
| [SEC-101](#sec-101) | Low | verified | Delete data and uninstall can run alongside other plugin commands | crates/core/src/plugin_host/lifecycle.rs:119 |
| [SEC-102](#sec-102) | Low | verified | Two model downloads can start at once and share one .part file | crates/core/src/ai/models.rs:372 |
| [ERR-074](#err-074) | Low | verified | The end of a Takeout read is written in several commits, the finished marker first | plugins/uplink/backend/src/takeout/mod.rs:284 |
| [ERR-075](#err-075) | Low | verified | Bare spawn_blocking calls show the user a raw task error | apps/desktop/src-tauri/src/commands/app.rs:133 |
| [MOD-222](#mod-222) | Low | verified | 157 of 158 command bodies start with the same line | apps/desktop/src-tauri/src/commands/uplink/accounts.rs:25 |
| [MOD-223](#mod-223) | Low | verified | An unused import in the developer-only ship commands | apps/desktop/src-tauri/src/commands/uplink/ship.rs:16 |
| [CMT-055](#cmt-055) | Low | verified | Six public commands and core functions have no comment | apps/desktop/src-tauri/src/commands/app.rs:39 |
| [SEC-100](#sec-100) | Low | verified | Removing a service leaves its found guides and its Delete account ask in the database | plugins/uplink/backend/src/services/checklist.rs:179 |
| [DEP-017](#dep-017) | Low | accepted-risk | chrono is unmaintained, through async-imap and rmcp | Cargo.lock:711 |
| [MOD-111](#mod-111) | Low | verified | models.rs is over 600 lines | crates/core/src/ai/models.rs:25 |
| [SEC-099](#sec-099) | Low | verified | The manifest's Claude line says what Find sends, not what Check sends | plugins/uplink/manifest.toml:71 |
| [TEST-039](#test-039) | Low | verified | The rule for which guide opens has no test, and a caller re-tests GM-39.3 with a retyped value | plugins/uplink/ui/src/pages/accounts/guide/FoundGuide.tsx:27 |
| [CMT-053](#cmt-053) | Low | verified | Comments that no longer hold, and a shared function with none | plugins/uplink/backend/src/services/guides/flags.rs:19 |
| [MOD-208](#mod-208) | Info | verified | recheck_found reads every found guide to update one | plugins/uplink/backend/src/services/guides/store.rs:423 |
| [ERR-071](#err-071) | Medium | verified | Removing an added task leaves its found guide, and a new task can inherit it | plugins/uplink/backend/src/services/guide/tasks.rs:93 |
| [CMT-054](#cmt-054) | Low | verified | Comments that no longer hold after found guides moved to tab ids | plugins/uplink/ui/src/pages/accounts/guide/FoundGuide.tsx:52 |
| [UI-015](#ui-015) | Info | verified | Delete account asked is read from the task list, not from the backend | plugins/uplink/ui/src/pages/accounts/guides/guidesText.ts:84 |
| [MOD-210](#mod-210) | Low | verified | The app's today as text is built the same way in two places | plugins/uplink/backend/src/finish/mod.rs:166 |
| [ERR-072](#err-072) | Low | verified | A mistyped fixed day falls back to the real clock without a word | crates/core/src/lib.rs:84 |
| [NAME-017](#name-017) | Info | verified | One type has two names in core: AppDay and FixedDay | crates/core/src/lib.rs:88 |
| [TEST-042](#test-042) | Low | verified | The pacing test sleeps 1.5 s and asserts on wall-clock time | tools/testdata/src/stand_in/claude.rs |
| [MOD-211](#mod-211) | Low | verified | Cached scenario folders are never deleted | tools/testdata/src/scenario_cache.rs |
| [ERR-073](#err-073) | Low | verified | Cache check ignores read failures, so it can pass on blind data | tools/testdata/src/scenario_cache.rs |
| [MOD-212](#mod-212) | Low | verified | Each plugin's testkit.rs is the same 38 lines, copied | plugins/uplink/tools/testdata/src/testkit.rs |
| [MOD-213](#mod-213) | Info | verified | Small helpers written again across the test-data crates | plugins/uplink/tools/testdata/src/updates/fixtures.rs |
| [MOD-215](#mod-215) | Low | verified | rust-changed.mjs and rust-tests.mjs import each other | tools/check/rust-tests.mjs:16 |
| [MOD-216](#mod-216) | Info | verified | Launching a test binary and its label are written in two files | tools/check/test-times.mjs:55 |
| [TEST-043](#test-043) | Info | verified | lastTimes and the runner's spawn-error path have no test | tools/check/rust-tests.mjs:42 |
| [MOD-217](#mod-217) | Low | verified | The services folder path is retyped in the ship dialog | plugins/uplink/ui/src/pages/accounts/guide/ship/ShipButton.tsx:41 |
| [MOD-219](#mod-219) | Low | verified | Three hand-written copies of the link mapping in ship/file.rs | plugins/uplink/backend/src/services/ship/file.rs:92 |
| [MOD-220](#mod-220) | Info | verified | matches repeats the full GuideBody path | plugins/uplink/backend/src/services/ship/mod.rs:269 |
| [MOD-043](#mod-043) | Low | superseded | tools/catalog/src has 20 files of three kinds | tools/catalog/src/check.rs:1 |
| [ERR-070](#err-070) | Low | verified | Guides test data keeps today in a process-wide setting, written outside its lock | tools/testdata/src/uplink/guides_tab.rs:47 |
| [STD-017](#std-017) | Low | verified | A task name over 80 characters is cut in the request, then fails the reply match, so the paid run is wasted | plugins/uplink/backend/src/services/guides/request.rs:62 |
| [SEC-087](#sec-087) | Low | verified | A save target's .part opens an existing file or link, skipping the private mode | crates/core/src/plugin_host/files.rs:63 |
| [SEC-088](#sec-088) | Low | verified | Default save names are built from company names that keep / and .. | plugins/downlink/ui/src/parts/exportRequests.ts:9 |
| [SEC-089](#sec-089) | Info | verified | The GreenMail test image is pinned by tag, not digest | tools/testdata/src/greenmail.rs:16 |
| [SEC-090](#sec-090) | Info | verified | The fast Rust test step treats a failed git diff as nothing changed | tools/check/rust-changed.mjs:69 |
| [ARCH-011](#arch-011) | Medium | verified | The App's launch states install both plugins, yet are listed as "The app, no plugin" | tools/testdata/src/scenarios.rs:44 |
| [ERR-062](#err-062) | Low | verified | A paused journey whose plugin this build does not ship stops the app from opening | crates/core/src/plugin_host/journey.rs:115 |
| [TEST-034](#test-034) | Low | verified | The scroll fade's more-below rule has no test | packages/ui-kit/src/hooks/useScrollFade.ts:15 |
| [CMT-047](#cmt-047) | Info | verified | project-structure.md lists only one ui-kit hook | docs/app/project-structure.md:150 |
| [CMT-046](#cmt-046) | Low | verified | A comment left on the wrong function, and functions with no comment | plugins/downlink/backend/src/requests/view.rs:335 |
| [MOD-184](#mod-184) | Low | verified | Check again skips the one-open-request-per-kind rule | plugins/downlink/backend/src/requests/follow.rs:341 |
| [CMT-048](#cmt-048) | Low | verified | scrub_key's comment took service_problem's line, which now has none | crates/core/src/ai/cloud.rs:86 |
| [TEST-035](#test-035) | Info | verified | scrub_key's test is a second test module with a duplicate case | crates/core/src/ai/cloud.rs:353 |
| [MOD-187](#mod-187) | Info | verified | Memory and disk are read again on every model_status poll | crates/core/src/ai/models.rs:305 |
| [MOD-188](#mod-188) | Low | verified | The backup passphrase rule is written in Rust and again in TypeScript | apps/desktop/src/parts/passphrase.ts:10 |
| [MOD-189](#mod-189) | Low | verified | take_restored reads plugin_secret outside the secrets module, and mixes four jobs | crates/core/src/data_folder/backup.rs:146 |
| [CMT-049](#cmt-049) | Info | verified | medium in the App test data has no comment | tools/testdata/src/app/models.rs:121 |
| [MOD-191](#mod-191) | Low | verified | Stripping rule IDs left a broken comment and empty assert tails | tools/testdata/src/downlink/manifest.rs:3 |
| [SEC-093](#sec-093) | Medium | verified | Chat on a rewriting topic sends the letter's details unmasked | crates/core/src/ai/chat.rs:438 |
| [ERR-065](#err-065) | Low | verified | send_chat checks the assistant is on before the lock that marks the reply | crates/core/src/ai/chat.rs:432 |
| [CMT-051](#cmt-051) | Info | verified | Two crate-visible functions have no comment | crates/core/src/ai/types.rs:33 |
| [NAME-015](#name-015) | Low | verified | Stale dataset IDs left in names and prose after the dataset merge | tools/testdata/src/downlink/optional_ai/mod.rs:99 |
| [SEC-094](#sec-094) | Medium | verified | An empty fetch-domain list lets Claude read any page | crates/core/src/ai/claude/messages.rs:31 |
| [SEC-095](#sec-095) | Medium | verified | A paused task may reset its search and fetch caps each round | crates/core/src/ai/claude/task.rs |
| [SEC-096](#sec-096) | Info | verified | gitleaks flags the stand-in's synthetic test key header | tools/testdata/src/stand_in/claude.rs:83 |
| [MOD-192](#mod-192) | Low | verified | ModelRequest::stream dispatches Claude by an early return and an unreachable arm | crates/core/src/ai/chat.rs:236 |
| [MOD-193](#mod-193) | Low | verified | Claude's chat reader repeats chat.rs's stream reader with different limits | crates/core/src/ai/claude/chat.rs:59 |
| [ARCH-012](#arch-012) | Low | verified | ai::chat and ai::claude import each other, and chat holds the web-task type to count spend | crates/core/src/ai/types.rs:174 |
| [TEST-038](#test-038) | Low | verified | Claude chat's reply cap and streamed error event have no test | crates/core/src/ai/claude/chat.rs:95 |
| [ERR-067](#err-067) | Low | verified | A task's yes is spent before the key and running-place checks | crates/core/src/ai/claude/task.rs:146 |
| [CMT-052](#cmt-052) | Info | verified | Public functions in changed files have no comment | plugins/uplink/backend/src/services/catalog/types.rs:46 |
| [MOD-197](#mod-197) | Low | verified | The replace-your-guide flow for a found guide is written twice | plugins/uplink/ui/src/pages/accounts/guide/FoundGuide.tsx:84 |
| [MOD-198](#mod-198) | Info | verified | The plural helper is written three times in the Guides UI | plugins/uplink/ui/src/pages/accounts/guides/guidesText.ts:37 |
| [MOD-199](#mod-199) | Low | verified | guides::run::send_all is 109 lines | plugins/uplink/backend/src/services/guides/run.rs:143 |
| [MOD-195](#mod-195) | Low | verified | guides::run::run is 157 lines and writes the left-out update twice | plugins/uplink/backend/src/services/guides/run.rs:79 |
| [SEC-097](#sec-097) | Medium | verified | A failed Claude task's cost never reaches the run, so the cap undercounts it | plugins/uplink/backend/src/services/guides/run.rs:189 |
| [ERR-066](#err-066) | Low | verified | The Guides view can mark a just-started run stopped, and two Fetches can race | apps/desktop/src-tauri/src/commands/uplink/guides.rs:16 |
| [MOD-196](#mod-196) | Info | verified | The Guides module builds today's date in two places | plugins/uplink/backend/src/services/guides/view.rs:130 |
| [TEST-037](#test-037) | Info | rejected | Merged datasets' marker blocks are hand-kept and unchecked | tools/testdata/src/downlink/optional_ai/mod.rs:23 |
| [TEST-036](#test-036) | Low | rejected | The ERR-065 turn-off guard in send_chat has no test | crates/core/src/ai/chat.rs:434 |
| [ERR-064](#err-064) | Low | verified | A request can take a turn already raised by turning the assistant off | crates/core/src/ai/chat.rs:516 |
| [TEST-033](#test-033) | Low | verified | EventKind's stored names are listed twice with no round-trip test; a missed kind vanishes | plugins/downlink/backend/src/requests/progress.rs:41 |
| [CMT-050](#cmt-050) | Info | verified | Two Downlink AI states now shared with the plugin tests have no comment | tools/testdata/src/downlink/optional_ai/states.rs:131 |
| [SEC-092](#sec-092) | Low | verified | A topic's masks are made at its first question and never re-read | crates/core/src/ai/chat.rs:478 |
| [SEC-091](#sec-091) | Medium | verified | Masking matches the exact text only, so other spellings of a detail reach the model | crates/core/src/ai/mask.rs:120 |
| [ERR-063](#err-063) | Low | verified | The draft's masks and sent text live beside the draft and are reset in four places | crates/core/src/ai/types.rs:95 |
| [SEC-086](#sec-086) | Medium | verified | Reword sends the user's name, account, and reference to the model | plugins/downlink/backend/src/assistant.rs:63 |
| [STD-016](#std-016) | Low | verified | Changing one tool-use line asks every saved tool server twice | crates/core/src/ai/tool_uses.rs:275 |
| [ARCH-010](#arch-010) | Medium | verified | Shell scenarios are built on Uplink, yet listed as "The app, no plugin" | tools/testdata/src/scenarios.rs:49 |
| [MOD-164](#mod-164) | Low | verified | Archive-and-manifest writing is written five times in Uplink's test data | tools/testdata/src/uplink/mod.rs:293 |
| [MOD-165](#mod-165) | Low | verified | The Overview words a moved item's status in its own copy of the Move page's logic | plugins/uplink/ui/src/pages/overview/overviewParts.ts:177 |
| [MOD-167](#mod-167) | Low | verified | Core waits for a job to stop in three different loops | crates/core/src/jobs/control.rs:136 |
| [CMT-041](#cmt-041) | Low | verified | GENERATOR_UPDATED's comment is a 25-line chunk history | tools/testdata/src/uplink/mod.rs:11 |
| [MOD-168](#mod-168) | Low | verified | overallStatus is used only by its test | plugins/uplink/ui/src/pages/overview/overviewParts.ts:32 |
| [NAME-010](#name-010) | Info | verified | The Uplink plugin id is held in a variable named gmail | tools/testdata/src/uplink/takeout.rs:58 |
| [MOD-170](#mod-170) | Low | verified | The moved-from state is an empty string for "was kept by hand" | plugins/downlink/backend/src/requests/mod.rs:124 |
| [MOD-171](#mod-171) | Low | verified | Plain::parse repeats the rights-order check from Laws::parse | plugins/downlink/backend/src/laws.rs:287 |
| [MOD-059](#mod-059) | Low | verified | requests/mod.rs is 783 lines, with types, storage, views, and the save file | plugins/downlink/backend/src/requests/mod.rs:1 |
| [MOD-070](#mod-070) | Low | verified | view::request and mark are over the function limit | plugins/downlink/backend/src/requests/view.rs:343 |
| [MOD-175](#mod-175) | Info | verified | SOON_SHOWN is exported but used only in its own file | plugins/downlink/ui/src/pages/overview/overviewParts.ts:70 |
| [CMT-042](#cmt-042) | Info | verified | The focusVisible cast in Select.close has no comment | packages/ui-kit/src/controls/Select/Select.tsx:78 |
| [MOD-176](#mod-176) | Low | verified | The message-refused rule is written in Rust and again in TypeScript, and the UI never reads the backend's | plugins/uplink/backend/src/tell.rs:115 |
| [MOD-177](#mod-177) | Low | verified | tell.rs is 617 lines before its tests | plugins/uplink/backend/src/tell/mod.rs:1 |
| [MOD-178](#mod-178) | Low | verified | moving/view.rs state grew to 110 lines with the re-pick block inline | plugins/uplink/backend/src/moving/view.rs:68 |
| [CMT-043](#cmt-043) | Low | verified | Public functions with no comment above them | plugins/uplink/backend/src/imap.rs:369 |
| [MOD-172](#mod-172) | Low | verified | ConnectForm is a 122-line component that writes the same field three times | plugins/uplink/ui/src/parts/ConnectForm.tsx:15 |
| [MOD-182](#mod-182) | Low | verified | Two queries decide the same launch journey | crates/core/src/plugin_host/journey.rs:75 |
| [CMT-044](#cmt-044) | Info | verified | Two public scenario `all` functions have no comment | tools/testdata/src/scenarios.rs:50 |
| [CMT-045](#cmt-045) | Info | verified | seed_uplink's comment says it installs nothing it does | tools/testdata/src/app/states.rs:87 |
| [MOD-183](#mod-183) | Info | verified | Resume resolves a plugin's name in two places | apps/desktop/src/routes/resume/Resume.tsx:44 |
| [TEST-032](#test-032) | Info | verified | The unchecked-Move warning has no test on its true branch | tools/testdata/src/uplink/plugin_tests/finish.rs:348 |
| [MOD-181](#mod-181) | Info | verified | Migration 0022's second statement is indented | plugins/uplink/backend/migrations/0022-unsubscribe-instant.sql:2 |
| [MOD-180](#mod-180) | Low | verified | Finish's view builds the whole Move state to read one flag | plugins/uplink/backend/src/finish/mod.rs:59 |
| [TEST-031](#test-031) | Info | rejected | A scan-class test restates the spec's values in the test | plugins/uplink/backend/src/services/scan/organizations/tests.rs:89 |
| [MOD-166](#mod-166) | Low | verified | Downlink's export helper sits in the Requests page folder while a shared part imports it | plugins/downlink/ui/src/parts/RemoveDialog.tsx:6 |
| [MOD-169](#mod-169) | Info | verified | The file name of a picked path is worked out twice | apps/desktop/src/parts/DataDialogs.tsx:144 |
| [ERR-060](#err-060) | Low | verified | The app database lock is held across a folder listing when a picked file is read or noted | crates/core/src/plugin_host/files.rs:31 |
| [ERR-061](#err-061) | Low | verified | FileSecrets reads without the lock its writes take | crates/core/src/app/secrets.rs:146 |
| [SEC-085](#sec-085) | Info | verified | gitleaks reports the synthetic stand-in passwords in eight records, with no allowlist | tools/testdata/src/stand_in/mailbox/tests.rs:151 |
| [MOD-098](#mod-098) | Medium | verified | Text buttons are drawn in nine page stylesheets beside the ui-kit's text Button | plugins/uplink/ui/src/pages/accounts/Checklist.module.css:192 |
| [CMT-036](#cmt-036) | Low | verified | project-structure.md lists tools/ai and tools/git, which are gone | docs/app/project-structure.md:50 |
| [CMT-027](#cmt-027) | Low | verified | Both e2e-tester agents point at the deleted app-testing skill | .claude/agents/e2e-tester.md:24, .opencode/agents/e2e-tester.md:48 |
| [MOD-132](#mod-132) | Info | verified | release.commands repeat the paths the pnpm release scripts hold | .workflow/config.json:217-220, package.json:29-30 |
| [MOD-123](#mod-123) | Info | verified | Freeorbit's config lists the deleted code-reviewer agent as a loose doc | .workflow/config.json:29 |
| [MOD-112](#mod-112) | Low | verified | stand_in.rs is 630 lines above its tests, and the scanner does not list tools/ | tools/testdata/src/stand_in.rs:1 |
| [MOD-117](#mod-117) | Low | verified | stand_in.rs repeats its own file names and its CLI check | tools/testdata/src/stand_in.rs:75 |
| [MOD-118](#mod-118) | Low | verified | The scenario test helper is copied into eight test modules | tools/testdata/src/scenarios.rs:158 |
| [MOD-163](#mod-163) | Low | verified | A narrow-width rule in Requests.module.css can never match | plugins/downlink/ui/src/pages/requests/send/Send.module.css:21 |
| [MOD-150](#mod-150) | Low | verified | lib.rs still holds the picked-file, hidden-help, and job methods | crates/core/src/jobs/control.rs:13 |
| [TEST-029](#test-029) | Medium | verified | The screen review's overview entry still points at the old flat path | tools/design/screen-scope.mjs:164 |
| [MOD-152](#mod-152) | Low | verified | Dead classes in five page stylesheets | plugins/uplink/ui/src/pages/move/MoveSteps.module.css:228 |
| [MOD-151](#mod-151) | Low | verified | Pieces several pages share sit in one page's folder | apps/desktop/src/shell/Shell.tsx:9 |
| [CMT-037](#cmt-037) | Low | verified | Two public constructors and a public method in core have no comment | crates/core/src/app/secrets.rs:107 |
| [ERR-057](#err-057) | Low | verified | Reading a picked file's siblings can show raw OS error text | crates/core/src/plugin_host/files.rs:322 |
| [ERR-056](#err-056) | Info | verified | check_migration_order is public and returns a bare String | crates/build-lists/src/lib.rs:42 |
| [CMT-035](#cmt-035) | Low | verified | Three public constructors and one id have no comment | plugins/uplink/backend/src/mail/mbox/mod.rs:33 |
| [SEC-018](#sec-018) | Low | verified | A tool server's JSON reply has no size limit | `tool_server.rs:126` |
| [DEP-016](#dep-016) | Low | verified | rmcp 3.8.0 buffers an unbounded JSON reply (RUSTSEC-2026-0462); 3.9.0 fixes it | Cargo.toml:60, crates/core/src/ai/tool_server.rs:29 |
| [DEP-015](#dep-015) | Low | verified | libsqlite3-sys 0.38.2 bundles SQLite before 3.54.0 (RUSTSEC-2026-0459) | Cargo.toml:42, crates/core/src/data_folder/copy.rs:28 |
| [MOD-145](#mod-145) | Low | rejected | An area id that prefixes another could mix their frames | kit lib/design/docchecks.mjs |
| [STD-013](#std-013) | Info | rejected | The question-pictures port is fixed at 8765 with no conflict handling | kit lib/design/view.mjs |
| [DEP-014](#dep-014) | Info | rejected | workflow-init runs the kit from a tag, which can move | kit plugins/core/skills/workflow-init/SKILL.md |
| [MOD-140](#mod-140) | Medium | rejected | The kit's AGENTS.md data slot has no closing marker | kit docs/root/AGENTS.md |
| [DEP-013](#dep-013) | Medium | rejected | Freeorbit still pinned kit v0.19.0 while its scripts call v0.20.0's commands | package.json |
| [ERR-031](#err-031) | Low | rejected | The threat-model check reads Done as stepWords[0] | kit lib/docs/check.mjs checkThreatModel |
| [MOD-127](#mod-127) | Low | verified | Freeorbit's config lists the moved design-test-data skill as a loose doc | .workflow/config.json:31 |
| [MOD-130](#mod-130) | Low | verified | docs.loose still lists the deleted app-testing SKILL.md | .workflow/config.json:29 |
| [STD-012](#std-012) | Info | accepted-risk | No boundary row for the test driver's inspector and /tmp state | kit lib/app/driver.mjs:35,52,91,232-235,540; docs/app/threat-model.md:24,45 |
| [SEC-061](#sec-061) | Low | accepted-risk | The release job installs the kit it never uses, and keeps the deploy key through signing | .github/workflows/release.yml:54 |
| [SEC-062](#sec-062) | Info | accepted-risk | The Claude plugin pin is a tag, while the lockfile pins a commit | .claude/settings.json:10 |
| [MOD-097](#mod-097) | Low | verified | The controls check can no longer see a framed control | tools/design/controls.mjs:78 |
| [MOD-109](#mod-109) | Info | verified | Copy to the clipboard is written twice | plugins/downlink/ui/src/pages/requests/copy.ts:5 |
| [NAME-009](#name-009) | Info | verified | GmailServiceAdded names an Uplink checklist result after Gmail | apps/desktop/src-tauri/src/commands/uplink/accounts.rs:98 |
| [CMT-023](#cmt-023) | Low | verified | Two comments sit on the wrong piece | plugins/uplink/ui/src/pages/move/moveNotes.ts:78 |
| [TEST-009](#test-009) | Low | verified | Two Downlink UI rules have no test | plugins/downlink/ui/src/pages/requests/RequestPanel.tsx:48 |
| [UI-012](#ui-012) | Low | verified | The Catalog's Coming later rows name no chunk | apps/desktop/src/routes/Catalog.tsx:15 |
| [MOD-099](#mod-099) | Medium | verified | The progress bar is drawn five ways, with no ui-kit piece | apps/desktop/src/shell/Shell.module.css:181 |
| [MOD-100](#mod-100) | Medium | verified | Requests draws its own list rows and group heads | plugins/downlink/ui/src/pages/requests/Requests.tsx:106 |
| [SEC-059](#sec-059) | Info | verified | The debug bindings export drafts in the shared temp folder under a guessable name | apps/desktop/src-tauri/src/lib.rs:205 |
| [MOD-104](#mod-104) | Low | verified | Requests is 150 lines and RequestPanel 140 | plugins/downlink/ui/src/pages/requests/RequestPanel.tsx:93 |
| [MOD-103](#mod-103) | Low | verified | Checklist is 158 lines | plugins/uplink/ui/src/pages/accounts/Checklist.tsx:14 |
| [MOD-102](#mod-102) | Low | verified | Catalog is 174 lines, and five handlers repeat one shape | apps/desktop/src/routes/Catalog.tsx:34 |
| [MOD-101](#mod-101) | Low | verified | LetterStep is 188 lines and holds the letter-keeping logic | plugins/downlink/ui/src/pages/requests/LetterStep.tsx:25 |
| [MOD-108](#mod-108) | Low | verified | Uplink accounts/ has 14 code files in two groups | plugins/uplink/ui/src/pages/accounts/Checklist.tsx:1 |
| [MOD-107](#mod-107) | Low | verified | The letter step's files sit loose in requests/ | plugins/downlink/ui/src/pages/requests/LetterStep.tsx:1 |
| [MOD-106](#mod-106) | Low | verified | Requests.module.css is 696 lines for 21 components in four folders | plugins/downlink/ui/src/pages/requests/Requests.module.css:1 |
| [MOD-105](#mod-105) | Low | verified | moving::view::state is 132 lines and queries Takeout's table itself | plugins/uplink/backend/src/moving/view.rs:41 |
| [SEC-058](#sec-058) | Info | verified | The model and runner download follows redirects to any https host | crates/core/src/ai/fetch.rs:36 |
| [SEC-057](#sec-057) | Low | verified | Uninstall with delete and Delete data go ahead while a job is still running | crates/core/src/lib.rs:482 |
| [DEP-003](#dep-003) | High | accepted-risk | block-buffer 0.10.4 can corrupt its cursor after a caught panic, with no fix on Tauri 2 | `GHSA-qwgh-2vcv-g2f7` |
| [NAME-008](#name-008) | Low | verified | Task has no line in the word list | docs/app/project-structure.md:228 |
| [MOD-060](#mod-060) | Low | verified | The UI works out a request's status rules again, and picks the last answer in a different order from Rust | plugins/downlink/ui/src/pages/requests/DueBox.tsx:59 |
| [MOD-071](#mod-071) | Low | verified | FollowStep holds two screens, and RequestPanel holds the path | plugins/downlink/ui/src/pages/requests/follow/FollowStep.tsx:35 |
| [MOD-081](#mod-081) | Low | verified | Date and list wording helpers are rewritten per package | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:31 |
| [MOD-093](#mod-093) | Low | verified | The five status names are written three times | plugins/uplink/ui/src/pages/accounts/Checklist.tsx:13 |
| [MOD-091](#mod-091) | Low | verified | Org is built field by field in four places | plugins/uplink/backend/src/services/scan.rs:319 |
| [MOD-092](#mod-092) | Low | verified | The guide reads the scan's table and repeats its link-and-date pairing | plugins/uplink/backend/src/services/guide/mod.rs:131 |
| [CMT-021](#cmt-021) | Low | verified | PERSONAL's comment sits on MAX_NAME | plugins/uplink/backend/src/services/scan/organizations.rs:14 |
| [CMT-022](#cmt-022) | Low | verified | The hand-over dialog says only to and kind come from the page, but it also uses from | apps/desktop/src/shell/HandoverDialog.tsx:23 |
| [MOD-090](#mod-090) | Low | verified | HandoverRequest.toName is set by the page and never read | packages/plugin-client/src/handover.ts:13 |
| [ERR-021](#err-021) | Low | verified | Switching plugin resets panel and chat but not draft or question | apps/desktop/src/shell/AssistantPanel.tsx:142 |
| [ERR-022](#err-022) | Low | verified | A failed Clear or Add a task hides every tab's guide until the user leaves | plugins/uplink/ui/src/pages/accounts/ServiceGuide.tsx:181 |
| [UI-011](#ui-011) | Low | verified | The Unsubscribe tab calls a mail the newest when an older one gave the link | plugins/uplink/ui/src/pages/accounts/ServiceGuide.tsx:57 |
| [TEST-008](#test-008) | Low | verified | The unsubscribe link's length limit and its tab rules have no test | plugins/uplink/backend/src/mail/headers.rs:24 |
| [MOD-095](#mod-095) | Low | verified | AssistantPanel is 156 lines with three pollers | apps/desktop/src/shell/AssistantPanel.tsx:127 |
| [MOD-094](#mod-094) | Low | verified | GuideEditor grew to 204 lines | plugins/uplink/ui/src/pages/accounts/GuideEditor.tsx:96 |
| [MOD-096](#mod-096) | Low | verified | SectionEditor runs three parts in one 186-line component | plugins/uplink/ui/src/pages/accounts/GuideEditor.tsx:335 |
| [MOD-044](#mod-044) | Low | verified | The catalog TUI's app.rs is 898 lines and holds four jobs | tools/catalog/src/tui/app.rs:1 |
| [SEC-056](#sec-056) | Low | verified | A mailto's local part may carry percent-encoded extra recipients | plugins/uplink/backend/src/mail/headers.rs:92 |
| [SEC-055](#sec-055) | Medium | verified | A backslash in an unsubscribe link's host passes the own-site check | plugins/uplink/backend/src/mail/headers.rs:66 |
| [SEC-054](#sec-054) | Low | verified | A failed read of lines_recorded lets a plugin turn on without its new lines | crates/core/src/updates.rs:82 |
| [SEC-053](#sec-053) | Low | verified | A header's mailto link opens with the query the sender wrote | plugins/uplink/backend/src/mail/headers.rs:57 |
| [SEC-052](#sec-052) | Medium | verified | A stranger's List-Unsubscribe link is offered as the service's own | plugins/uplink/backend/src/mail/headers.rs:45 |
| [MOD-078](#mod-078) | Low | verified | Downlink accepts a hand-over only from Uplink, while its manifest and core offer it to any sender | plugins/downlink/backend/src/companies/handover.rs:25 |
| [MOD-079](#mod-079) | Low | verified | handover_targets offers a target that handover_offer then refuses | crates/core/src/handover.rs:91 |
| [ERR-016](#err-016) | Low | verified | The hand-over dialog mixes the page's request with an offer that may be stale | apps/desktop/src/shell/HandoverDialog.tsx:45 |
| [UI-010](#ui-010) | Low | verified | The hand-over dialog shows no loading state | apps/desktop/src/shell/HandoverDialog.tsx:102 |
| [MOD-080](#mod-080) | Low | verified | The shell copies Downlink's tested today() without its test | apps/desktop/src/shell/HandoverDialog.tsx:19 |
| [MOD-082](#mod-082) | Low | verified | Whether an Uplink company can be edited is decided in SQL and again in the UI | plugins/downlink/backend/src/companies/mine.rs:219 |
| [MOD-083](#mod-083) | Low | verified | The already-on-the-list sets are built twice in Downlink | plugins/downlink/backend/src/companies/handover.rs:85 |
| [MOD-084](#mod-084) | Low | verified | Companies and Accounts grew past 100 lines with the hand-over | plugins/downlink/ui/src/pages/prepare/Companies.tsx:24 |
| [NAME-007](#name-007) | Low | verified | sends means two things in the manifest | crates/plugin-api/src/manifest.rs:39 |
| [MOD-085](#mod-085) | Low | verified | LetterStep holds the reword flow beside the letter form | plugins/downlink/ui/src/pages/requests/LetterStep.tsx:35 |
| [CMT-020](#cmt-020) | Low | verified | `requests::view::request` has no comment | plugins/downlink/backend/src/requests/view.rs:479 |
| [ERR-017](#err-017) | Low | verified | The assistant reads every `PluginError::Other` from `request()` as gone | plugins/downlink/backend/src/assistant.rs:94 |
| [MOD-086](#mod-086) | Low | verified | The row's suggested task and the tab a service opens on come from two category rules | plugins/uplink/backend/src/services/guide.rs:659 |
| [MOD-087](#mod-087) | Low | verified | guide.rs holds six jobs in 718 lines | plugins/uplink/backend/src/services/guide.rs:1 |
| [ERR-018](#err-018) | Low | verified | The guide loads twice, and a late answer can blank the open service | plugins/uplink/ui/src/pages/accounts/ServiceGuide.tsx:138 |
| [ERR-019](#err-019) | Low | verified | A refused task rename looks like success, and a failed save leaves the rename done | plugins/uplink/ui/src/pages/accounts/GuideEditor.tsx:166 |
| [ERR-020](#err-020) | Info | verified | Every tab mounts its own Find and Check, so leaving a service clears the topic once per tab | plugins/uplink/ui/src/pages/accounts/ServiceGuide.tsx:335 |
| [MOD-089](#mod-089) | Info | verified | The task names are copied into the checklist tag | plugins/uplink/ui/src/pages/accounts/suggestedTag.ts:3 |
| [SEC-051](#sec-051) | Low | verified | A plugin update that adds sends or receives is never shown to an existing install | crates/core/src/updates.rs:15 |
| [SEC-050](#sec-050) | Low | verified | The hand-over dialog names the receiver from the page's event, not from core | apps/desktop/src/shell/HandoverDialog.tsx:80 |
| [SEC-049](#sec-049) | Low | verified | Send re-reads the items, so the copy can hold fields the user never saw | crates/core/src/handover.rs:143 |
| [MOD-088](#mod-088) | Info | rejected | Every guide command has a one-line twin that only passes the shipped catalog | plugins/uplink/backend/src/services/guide.rs:176 |
| [STD-011](#std-011) | Low | verified | SEC-PROMPT does not say a prompt never holds a secret | docs/workflow/code-standards.md:71 |
| [STD-010](#std-010) | Low | verified | No rule covers how the webview shows untrusted text or where it can go | docs/workflow/code-standards.md:74 |
| [STD-009](#std-009) | Low | verified | No rule asks that a check which fails refuses | docs/workflow/code-standards.md:74 |
| [STD-008](#std-008) | Low | verified | No rule asks that a model or cloud service gets the least data a task needs | docs/workflow/code-standards.md:77 |
| [DEP-012](#dep-012) | Low | accepted-risk | pin-utils is unmaintained, through async-imap | RUSTSEC-2026-0441 |
| [MOD-065](#mod-065) | Low | verified | requests/ has 18 code files, and the Wait pieces form a group | plugins/downlink/ui/src/pages/requests |
| [UI-009](#ui-009) | Medium | verified | An answer marked on a request kept by hand always reads "Answered in part" | plugins/downlink/backend/src/requests/view.rs:229 |
| [MOD-069](#mod-069) | Low | verified | The list and overview work out the reminder and complaint rules again, and disagree with Rust | plugins/downlink/ui/src/pages/requests/follow/followLines.ts:17 |
| [ERR-013](#err-013) | Low | verified | The close dialog's default check has no error path, and its label repeats the six months | plugins/downlink/ui/src/pages/requests/follow/CloseDialog.tsx:36 |
| [TEST-007](#test-007) | Low | verified | Where a sent request opens, and the path's statuses, have no test | plugins/downlink/ui/src/pages/requests/RequestPanel.tsx:28 |
| [CMT-017](#cmt-017) | Low | verified | Store helpers and the downlink Overview lack their comment | plugins/downlink/backend/src/requests/store.rs:32 |
| [ERR-015](#err-015) | Medium | verified | A failed letter save is marked as kept, so the next Back or Next skips the retry | plugins/downlink/ui/src/pages/requests/LetterStep.tsx:43 |
| [MOD-076](#mod-076) | Low | verified | The regulator's reference line is built by replacing "with you" in a law-file string | plugins/downlink/backend/src/requests/follow.rs:392 |
| [MOD-077](#mod-077) | Info | verified | owes_answer and days_late now decide "owes an answer" in two places | plugins/downlink/backend/src/requests/progress.rs:266 |
| [CMT-019](#cmt-019) | Info | verified | removeLines has no comment | plugins/downlink/ui/src/pages/records/removeLines.ts:18 |
| [MOD-075](#mod-075) | Low | verified | follow.rs is over the 600-line limit and holds both the follow-up letters and the close writes | plugins/downlink/backend/src/requests/follow.rs |
| [ARCH-009](#arch-009) | Info | rejected | Target lives in export.rs though removal also uses it | plugins/downlink/backend/src/export.rs:26 |
| [E2E-018](#e2e-018) | Low | verified | Nothing is ticked on Ask, though the frame ticks A copy | dr-requests-ask |
| [E2E-017](#e2e-017) | Low | verified | A company already on the list cannot be opened from the search | dr-prepare-companies |
| [E2E-016](#e2e-016) | Low | verified | A 500-character name runs under Edit and Remove, and the Saved line runs past the card | dr-prepare-companies-list |
| [E2E-015](#e2e-015) | Low | verified | A quoted local-part email is refused | dr-prepare-add |
| [E2E-014](#e2e-014) | Low | verified | An http:// form address is accepted though the message says a web address starts with https:// | dr-prepare-add |
| [E2E-011](#e2e-011) | Low | verified | No way to record a second ID request while paused | dr-requests-id |
| [E2E-010](#e2e-010) | Low | verified | The letter does not carry today's date | dr-requests-letter |
| [E2E-009](#e2e-009) | Low | verified | The complaint leaves out the refusal reason, and says "you hold" to the regulator | dr-requests-complaint |
| [E2E-008](#e2e-008) | Low | verified | The reminder has no date when marked sent, and its letter omits the due date | dr-requests-reminder |
| [E2E-007](#e2e-007) | Medium | verified | A noted reference is not carried into the reminder | dr-requests-reminder |
| [E2E-006](#e2e-006) | Medium | verified | The too-far reply is dated today with no date field, and can be marked twice | dr-requests-id-reply |
| [E2E-005](#e2e-005) | Medium | verified | A proof date before the ID request is accepted, and the request stays paused | dr-requests-id |
| [E2E-004](#e2e-004) | Medium | verified | A late request answered in part is not counted or listed as late | Overview and Requests header |
| [E2E-001](#e2e-001) | Low | verified | Export gives no sign that the file was saved | dr-requests-ask, Export |
| [MOD-072](#mod-072) | Low | verified | follow.rs repeats the event insert and the name fallback | plugins/downlink/backend/src/requests/follow.rs:444 |
| [ERR-012](#err-012) | Low | verified | Close and Check again write in several steps, not one | plugins/downlink/backend/src/requests/follow.rs:487 |
| [CMT-018](#cmt-018) | Info | verified | A test-data stub names chunk 28, which is done | tools/testdata/src/downlink/mod.rs:34 |
| [MOD-073](#mod-073) | Low | verified | csv_cell is copied from Uplink, and the copies already differ | plugins/downlink/backend/src/export.rs:207 |
| [ERR-014](#err-014) | Low | verified | RemoveDialog shows no way out when the removal lookup fails | plugins/downlink/ui/src/pages/records/RemoveDialog.tsx:25 |
| [E2E-002](#e2e-002) | Info | rejected | One request is exported only from the remove dialog | dr-requests-ask |
| [MOD-074](#mod-074) | Info | rejected | export() reads each request again after listing them | plugins/downlink/backend/src/export.rs:52 |
| [SEC-048](#sec-048) | Low | verified | downlink_default_check skips the plugin's context check | apps/desktop/src-tauri/src/commands/downlink/requests.rs:249 |
| [SEC-047](#sec-047) | Low | verified | Nothing checks that a shipped company's request form is https | plugins/downlink/tools/companies/src/lib.rs:55 |
| [CMT-015](#cmt-015) | Low | verified | Two comments say the opener allows only http and https, but it now allows mailto | apps/desktop/src-tauri/capabilities/default.json:4 |
| [MOD-061](#mod-061) | Low | verified | The overview and the Requests list group and label rows separately, and small helpers are copied | plugins/downlink/ui/src/pages/overviewParts.ts:30 |
| [MOD-062](#mod-062) | Low | verified | Open <company> on the overview opens the Requests page on its first row, not that company | plugins/downlink/ui/src/pages/overviewParts.ts:21 |
| [UI-008](#ui-008) | Low | verified | Letter ready in the list does not match the panel's check for a request kept by hand | plugins/downlink/backend/src/requests/view.rs:242 |
| [MOD-063](#mod-063) | Low | verified | The deadline rule is written into the Wait screens while the law files hold it | plugins/downlink/ui/src/pages/requests/WaitStep.tsx:86 |
| [TEST-006](#test-006) | Low | verified | Wait-step decisions in the UI have no test | plugins/downlink/ui/src/pages/requests/DueBox.tsx:12 |
| [ERR-010](#err-010) | Low | verified | Ask drops a failed choices load and shows Loading for good | plugins/downlink/ui/src/pages/requests/AskStep.tsx:36 |
| [MOD-064](#mod-064) | Low | verified | Two new Wait components and the overview are over 100 lines | plugins/downlink/ui/src/pages/requests/IdBox.tsx:15 |
| [MOD-066](#mod-066) | Low | verified | The Requests list filters every request for each company, with two queries per request | plugins/downlink/backend/src/requests/view.rs:206 |
| [MOD-067](#mod-067) | Low | verified | The received day is worked out twice in Rust | plugins/downlink/backend/src/requests/view.rs:29 |
| [MOD-068](#mod-068) | Low | verified | Ask keeps its own hand list of rights | plugins/downlink/ui/src/pages/requests/AskStep.tsx:10 |
| [ERR-011](#err-011) | Low | verified | The company import tool's public functions return a bare String | plugins/downlink/tools/companies/src/lib.rs:72 |
| [CMT-016](#cmt-016) | Low | verified | Store helpers whose names do not say what they do have no comment | plugins/downlink/backend/src/requests/store.rs:95 |
| [STD-007](#std-007) | Low | verified | Model text reaches the terminal unfiltered when the catalog's model step fails | plugins/uplink/tools/catalog/src/model_step.rs:153 |
| [MOD-049](#mod-049) | Medium | verified | StepHelp is copied byte for byte into each plugin UI | plugins/downlink/ui/src/StepHelp.tsx:1 |
| [MOD-050](#mod-050) | Low | verified | Where you live's status is worked out twice, and Prepare's Companies note is fixed text | plugins/downlink/ui/src/pages/prepare/Prepare.tsx:20 |
| [NAME-006](#name-006) | Low | verified | "Place" means a journey position in core and a country in Downlink | plugins/downlink/backend/src/residence.rs:43 |
| [TEST-005](#test-005) | Low | verified | The committed coverage check reads only Uplink's file | tools/testdata/src/coverage.rs:280 |
| [MOD-052](#mod-052) | Low | verified | Laws::law has no caller | plugins/downlink/backend/src/laws.rs:122 |
| [MOD-053](#mod-053) | Low | verified | Which country names take "the" is a hand list in the UI | plugins/downlink/ui/src/pages/places.ts:4 |
| [CMT-014](#cmt-014) | Low | verified | Two comments disagree on which chunk brings the overview's counts | plugins/downlink/backend/src/lib.rs:37 |
| [UI-007](#ui-007) | Low | verified | AppLogo uses an inline style for a fixed value | apps/desktop/src/shell/AppLogo.tsx:6 |
| [MOD-048](#mod-048) | Medium | verified | Journey status is copied into each plugin | plugins/downlink/backend/src/lib.rs:27 |
| [MOD-055](#mod-055) | Low | verified | companies/mine.rs holds validation, search, and storage in one 657-line file | plugins/downlink/backend/src/companies/mine.rs:1 |
| [ERR-008](#err-008) | Low | verified | Two company-screen calls drop a failure without a message | plugins/downlink/ui/src/pages/prepare/AddCompany.tsx:40 |
| [MOD-056](#mod-056) | Low | verified | pick folds every name on the list once per picked company | plugins/downlink/backend/src/companies/mine.rs:303 |
| [MOD-057](#mod-057) | Low | verified | The ways a company takes requests are worked out twice | plugins/downlink/backend/src/requests/mod.rs:584 |
| [MOD-058](#mod-058) | Low | verified | SendStep and LetterStep are over 100 lines each | plugins/downlink/ui/src/pages/requests/SendStep.tsx:30 |
| [ERR-009](#err-009) | Info | verified | mark_sent checks 'already sent' outside the write | plugins/downlink/backend/src/requests/mod.rs:460 |
| [SEC-046](#sec-046) | Low | verified | Two shipped regulator complaint pages are plain http, and the test allows it | plugins/downlink/data/laws/gdpr.toml:210 |
| [MOD-045](#mod-045) | Low | verified | The plugin id is a string literal in many places | apps/desktop/src-tauri/src/commands/gmail/mod.rs:14 |
| [NAME-005](#name-005) | Low | verified | Commands and constants still say gmail for the plugin whose id is uplink | docs/app/architecture.md:102 |
| [UI-005](#ui-005) | Low | verified | The Cloud service group disappears when its load fails, and shows nothing while it waits | apps/desktop/src/routes/settings/CloudGroup.tsx:37 |
| [UI-006](#ui-006) | Low | verified | Accent swatches hard-code the dark-scheme colors | apps/desktop/src/routes/settings/Settings.tsx:26 |
| [CMT-013](#cmt-013) | Low | verified | The job gate's public pieces have no comment | crates/core/src/jobs.rs:18 |
| [UI-001](#ui-001) | Low | verified | Raw shadows and radii in stylesheets | packages/ui-kit/src/Switch.module.css:7 |
| [TEST-003](#test-003) | Medium | verified | New limits and a UI rule have no test | crates/core/src/ai/proposal.rs:16 |
| [ERR-002](#err-002) | Medium | verified | Library and storage text reaches the user as it is | plugins/uplink/backend/src/moving/save.rs:115 |
| [MOD-030](#mod-030) | Medium | verified | The same status is worked out in several places, some from display text | plugins/uplink/ui/src/pages/move/Copy.tsx:292 |
| [MOD-047](#mod-047) | Low | verified | The gh release view field list is written twice, and the exported copy is never used | tools/release/publish.mjs:17 |
| [SEC-045](#sec-045) | Low | verified | Publish checks that each installer has a .sig but never verifies it | tools/release/publish.mjs:35 |
| [SEC-042](#sec-042) | Medium | verified | The release build runs downloads nobody checks, and then signs the installers | .github/workflows/build.yml:82 |
| [SEC-043](#sec-043) | Low | verified | Nothing checks that the bundler used the pre-checked AppImage tools | .github/workflows/build.yml:94 |
| [SEC-044](#sec-044) | Low | superseded | The Windows SDK tree hash covers the real files but not where the links point | .github/workflows/build.yml:121 |
| [ERR-004](#err-004) | Medium | verified | One failed mailbox check stops the watch for good | plugins/degoogle-gmail/backend/src/finish/watch.rs:282 |
| [MOD-037](#mod-037) | Medium | verified | On the checklist is defined three times, and a service accepted from the watch cannot be moved | plugins/degoogle-gmail/backend/src/services/placement.rs:446 |
| [MOD-038](#mod-038) | Low | verified | A shown proposal rebuilds the whole checklist on every poll, and Move polls each second with nothing running | crates/core/src/ai/chat.rs:355 |
| [ERR-005](#err-005) | Low | verified | Changing a line permission while its server is down erases the pick | crates/core/src/ai/tool_uses.rs:162 |
| [UI-003](#ui-003) | Low | verified | A tool line says no tool fits when the server was not asked or did not answer | apps/desktop/src/routes/ToolUses.tsx:36 |
| [UI-004](#ui-004) | Low | verified | The tool lists show nothing while they wait | apps/desktop/src/routes/settings/ToolServerRows.tsx:23 |
| [CMT-010](#cmt-010) | Low | verified | A comment sits on the wrong function, and three lines no longer hold | plugins/degoogle-gmail/backend/src/services/guide_proposal.rs:151 |
| [MOD-039](#mod-039) | Low | verified | Long components that MOD-031 did not cover | plugins/degoogle-gmail/ui/src/pages/accounts/Accounts.tsx:37 |
| [MOD-040](#mod-040) | Low | verified | The test helper installed is copied five times in one crate | plugins/degoogle-gmail/backend/src/lib.rs:320 |
| [STD-004](#std-004) | Medium | verified | The Overview shows fixed statuses, and a rule against that | `Overview.tsx:116` |
| [ERR-001](#err-001) | Medium | verified | A failed copy, send, or archive job shows no reason, and a failed copy can stick | `copy/run.rs:72` |
| [NAME-002](#name-002) | Low | verified | "Tool" means two different things in the assistant code | `proposal.rs:51` |
| [NAME-003](#name-003) | Low | verified | Three words in the list have a second meaning in code | `watch.rs:50` |
| [DEP-011](#dep-011) | Low | verified | async-executor 1.14.0 is yanked | Cargo.lock:236 |
| [SEC-041](#sec-041) | Low | verified | The catalog model step runs in a temp folder with a name anyone can guess | tools/catalog/src/model_step.rs:138 |
| [CMT-012](#cmt-012) | Low | verified | Five public functions in the catalog TUI have no comment | tools/catalog/src/tui/app.rs:74 |
| [ERR-007](#err-007) | Low | verified | The catalog model step returns a bare String error | tools/catalog/src/model_step.rs:35 |
| [TEST-004](#test-004) | Low | verified | page_addresses drops a real page when a picture word is earlier on its line | crates/core/src/ai/tool_uses.rs:336 |
| [CMT-011](#cmt-011) | Low | verified | public_https says it keeps the tool off this computer, and it does not | tools/catalog/src/checks.rs:146 |
| [ERR-006](#err-006) | Low | verified | The catalog screens hide a read failure, and every spawn error says not installed | tools/catalog/src/tui/app.rs:124 |
| [STD-006](#std-006) | Medium | verified | The catalog model step can read and write any file while it reads web pages | tools/catalog/src/tui/model.rs:7 |
| [UI-002](#ui-002) | Low | verified | Inline styles with fixed values | `appState.tsx:90` |
| [SEC-040](#sec-040) | Low | verified | The panel says nothing is sent while a search on Allow is on its way | apps/desktop/src/shell/panelNotes.ts:5 |
| [SEC-039](#sec-039) | Low | verified | A line on Allow moves to another server tool when its pick is not listed | crates/core/src/ai/tool_uses.rs:114 |
| [SEC-038](#sec-038) | Low | verified | Uninstall keeps Allow, while a reinstall says it asks each time | crates/core/src/lifecycle.rs:96 |
| [SEC-037](#sec-037) | Low | verified | A restored backup brings Allow, so a service name goes to a restored server with no question | crates/core/src/data_folder/backup.rs:255 |
| [SEC-036](#sec-036) | Low | verified | answer_tool_ask checks neither the plugin nor the assistant setting | crates/core/src/ai/proposal.rs:223 |
| [SEC-035](#sec-035) | Medium | verified | A proposal waiting on Ask each time keeps the model it started with | crates/core/src/ai/proposal.rs:99 |
| [STD-005](#std-005) | Low | verified | The advisory scans leave out fuzz/Cargo.lock, which resolves a different zip from the app | .claude/skills/code-review-ledger/SKILL.md:66 |
| [CMT-009](#cmt-009) | Low | verified | Comments that no longer hold | `tell.rs:215` |
| [CMT-008](#cmt-008) | Low | verified | Public functions with no one-line comment | `structure.txt` |
| [MOD-032](#mod-032) | Low | verified | Three backend functions hold several jobs | `copy/run.rs:19` |
| [ARCH-004](#arch-004) | Low | verified | Journey rules are back in the shell's Gmail commands and start-up | `prepare.rs:157` |
| [MOD-036](#mod-036) | Low | verified | The plugin's most-changed file is mostly migrations and re-exports | `lib.rs:122` |
| [MOD-035](#mod-035) | Low | verified | Moving between parts is written by hand in seven places, in two forms | `Overview.tsx:26` |
| [MOD-033](#mod-033) | Low | verified | Unused types, a state nothing writes, and an unused dependency | `jobs.rs:8` |
| [MOD-029](#mod-029) | Medium | verified | Checklist order scans the list inside a sort, and runs every second | `placement.rs:223` |
| [TEST-002](#test-002) | Medium | verified | UI logic has no test, and the test command covers only the ui-kit | `package.json:12` |
| [TEST-001](#test-001) | Medium | verified | Limits and fixes with no test | `chat.rs:28` |
| [ERR-003](#err-003) | Low | verified | Public archive functions return a bare String | `archive.rs:80` |
| [MOD-034](#mod-034) | Low | verified | Opening the picked archive is written six times | `takeout.rs:211` |
| [MOD-028](#mod-028) | Medium | verified | The archive walk is written three times, and the tgz copy lost its progress | `archive.rs:120` |
| [MOD-031](#mod-031) | Medium | verified | Page components hold their state, rules, and every branch in one body | `Checklist.tsx:23` |
| [SEC-021](#sec-021) | Medium | verified | A Takeout read keeps every distinct header value, and re-copies the sets every 32 messages | `mail_pass.rs:81` |
| [SEC-023](#sec-023) | High | verified | A restored backup decides where the keychain's mail passwords go, and the watch sends one with no click | `imap.rs:71` |
| [SEC-024](#sec-024) | Medium | verified | A paused job in a backup runs on Resume, with restored paths and recipients, and skips the send confirmation | `jobs.rs:274` |
| [SEC-026](#sec-026) | Medium | verified | The service scan has no limit on rows, and rewrites all of them every 32 messages | `scan.rs:160` |
| [SEC-027](#sec-027) | Medium | verified | The mailbox watch holds every INBOX header block in memory, unattended | `imap.rs:287` |
| [SEC-028](#sec-028) | Medium | verified | Service names go into the Markdown table unescaped | `export.rs:185` |
| [SEC-029](#sec-029) | Medium | verified | The sender topic sends a stranger's name to the model with no length limit | `assistant.rs:107` |
| [SEC-030](#sec-030) | Low | verified | A draft sends mail-derived text and earlier model output as the user's own words | `actions.rs:133` |
| [SEC-031](#sec-031) | Low | verified | A restored Ollama address gets questions and topic data with no new consent | `panel.rs:101` |
| [SEC-032](#sec-032) | Low | verified | Saved mail files use default permissions, and a failed save leaves its part | `files.rs:71` |
| [SEC-033](#sec-033) | Low | verified | HTTP clients follow a system proxy, including for this computer | `net.rs:25` |
| [SEC-034](#sec-034) | Low | verified | The panel leaves the tool out when the model is not local | `AssistantPanel.tsx:272` |
| [CMT-004](#cmt-004) | Low | verified | Working functions in the assistant files have no one-line comment | `Shell.tsx:169` |
| [CMT-007](#cmt-007) | Low | verified | Working functions in files in this change have no one-line comment | `guide.rs:67` |
| [SEC-025](#sec-025) | Low | accepted-risk | The runner program is never checked after its first unpack, and a chosen data folder brings its own | `models.rs:386` |
| [SEC-020](#sec-020) | High | verified | A restored backup decides where the keychain's cloud key goes | `cloud.rs:271` |
| [SEC-022](#sec-022) | Low | verified | The mark that keeps local messages from a cloud service can be cleared on a move back | `chat.rs:412` |
| [MOD-020](#mod-020) | Info | verified | The https scheme check is repeated in one file | `guide_proposal.rs:168` |
| [MOD-021](#mod-021) | Low | verified | chat.rs keeps the assistant's shared types above its logic | `chat.rs:25` |
| [MOD-022](#mod-022) | Low | verified | The Gmail UI has a file named constants.ts, holding a third hand copy of the tool ids | `constants.ts` |
| [MOD-023](#mod-023) | Low | verified | The no-redirect HTTP client is written by hand at each call | `chat.rs:274` |
| [MOD-024](#mod-024) | Low | verified | A proposal's state is three fields reset in three places, and starting a question is written three times | `proposal.rs:70` |
| [MOD-025](#mod-025) | Info | verified | read_with and save_with are test seams with no test | `guide_proposal.rs:253` |
| [MOD-026](#mod-026) | Low | verified | "A blank label becomes the address" is written three times | `guide_proposal.rs:321` |
| [MOD-027](#mod-027) | Low | verified | apps/desktop/src/routes is past the CS-FOLDER line, with a Settings group in it | `routes/` |
| [STD-003](#std-003) | Low | verified | Add a rule that text from mail reaching a model is marked as data | `guide_proposal.rs:125` |
| [CMT-006](#cmt-006) | Info | verified | Two cloud helpers have no one-line comment | `cloud.rs:45` |
| [SEC-019](#sec-019) | Medium | verified | A cloud key could go over plain http on a private network | `cloud.rs:111` |
| [SEC-002](#sec-002) | Medium | verified | Archive entries, lines, and messages are read into memory with no size cap | `contacts.rs` |
| [SEC-009](#sec-009) | Medium | verified | A .tgz member's long name or PAX block has no size cap | `tar_records.rs` |
| [SEC-015](#sec-015) | Low | verified | One vCard can hold unlimited addresses, and the duplicate check is quadratic | `contacts.rs` |
| [SEC-016](#sec-016) | Low | verified | IMAP limits trust the server's stated size, or apply after the data is in memory | `pass.rs` |
| [SEC-017](#sec-017) | Low | verified | A Date header's zone can put a quote into the APPEND command | `mbox.rs` |
| [SEC-010](#sec-010) | Medium | verified | The panel can say "Nothing is sent anywhere" while the question goes to Ollama | `panel.rs:80` |
| [MOD-014](#mod-014) | Medium | verified | The runner's process code sits in the download file, and a starting model holds a lock | `runner.rs:46` |
| [SEC-011](#sec-011) | Low | verified | The runner takes requests from anything that can reach its loopback port | `fetch.rs:219` |
| [SEC-012](#sec-012) | Low | verified | Chat sends to the saved address without checking it again | `chat.rs:146` |
| [SEC-014](#sec-014) | Low | verified | Three assistant commands do not check the plugin is installed and on | `chat.rs:236` |
| [MOD-018](#mod-018) | Low | verified | Core's integration tests repeat the sample plugin and the stand-in server | `tests/stand_ins/mod.rs` |
| [NAME-001](#name-001) | Low | verified | A test-data function is named for a spec row | `scenarios.rs:287` |
| [CMT-005](#cmt-005) | Low | verified | New assistant functions have no one-line comment | `tools.rs:28` |
| [SEC-008](#sec-008) | Medium | verified | A chat reply has no total size limit | `chat.rs:167` |
| [SEC-013](#sec-013) | Low | verified | Conversations travel in plain http on the local network | `assistant.rs:88` |
| [ARCH-007](#arch-007) | Low | verified | Starting the watch again still decides in the shell | `finish.rs:64` |
| [MOD-015](#mod-015) | Low | verified | jobs.rs keeps its own copy of opening a plugin's database | `jobs.rs:377` |
| [MOD-016](#mod-016) | Low | verified | Pieces of the job list are kept in feature modules | `models.rs:23` |
| [CMT-003](#cmt-003) | Low | verified | Comments that no longer hold, and a field no screen reads | `settings.rs:50` |
| [MOD-012](#mod-012) | Medium | verified | Small UI pieces are copied, or kept inside one page | `Shell.tsx:166` |
| [MOD-017](#mod-017) | Low | verified | The Gmail UI has a second size format | `format.ts:12` |
| [MOD-019](#mod-019) | Low | verified | The test-data plugin folder is past the CS-FOLDER line | `degoogle_gmail/` |
| [MOD-013](#mod-013) | Low | verified | Mixed folders are past the CS-FOLDER line | `crates/core/src` |
| [SEC-004](#sec-004) | High | verified | A crafted backup can put a program in the runner folder, and the next launch starts it | `backup.rs:213` |
| [ARCH-005](#arch-005) | Medium | verified | The test-data CLI's GreenMail command, scenario list, and `pnpm try` name Gmail | `main.rs:120` |
| [ARCH-006](#arch-006) | Medium | verified | Plugin tests write their own mailboxes and open no fixture file | `lib.rs:532` |
| [MOD-008](#mod-008) | Medium | verified | mbox.rs and copy.rs are above 600 lines without their tests | `mail/mbox.rs`, `moving/copy.rs` |
| [MOD-009](#mod-009) | Medium | verified | The two mail sources repeat their passes and their stored summary | `takeout/mail_pass.rs` |
| [MOD-005](#mod-005) | Medium | verified | Four Rust files are above 600 lines without their tests | `services/scan.rs`, `moving.rs` |
| [SEC-005](#sec-005) | Medium | verified | The backup limit counts compressed bytes, so a small backup can unpack without limit | `backup.rs:172` |
| [SEC-006](#sec-006) | Medium | verified | A .tgz Takeout has no limit on how many entries are listed | `archive.rs:457` |
| [MOD-011](#mod-011) | Medium | verified | Core copies small pieces, or keeps a shared one in a feature module | `models.rs:235` |
| [MOD-010](#mod-010) | Medium | verified | The busy and error wrapper is written 30 times across the UI | `Accounts.tsx:155` |
| [MOD-003](#mod-003) | Medium | verified | The polling loop and error-text code are repeated across the UI | `TellContacts.tsx:53` |
| [MOD-007](#mod-007) | Medium | verified | Three copies of the web-address rule and of `counted` | `catalog.rs:374` |
| [CMT-001](#cmt-001) | Low | verified | Comments and one permission line say things that are no longer true | `manifest.toml:26` |
| [DEP-008](#dep-008) | Low | accepted-risk | crypto-bigint 0.5.5 has a timing advisory, with no fix on the age path | `RUSTSEC-2026-0387` |
| [DEP-009](#dep-009) | Low | accepted-risk | basic-toml is unmaintained, through age's translation macros | `RUSTSEC-2026-0374` |
| [CMT-002](#cmt-002) | Info | superseded | Many functions have no one-line comment | `jobs.rs` |
| [SEC-001](#sec-001) | High | verified | A non-ASCII Date or Subject header panics the scan and stops every job | `scan.rs:802` |
| [SEC-003](#sec-003) | Low | verified | The checklist export writes to a path from the webview, outside save targets | `commands.rs:799` |
| [DEP-001](#dep-001) | High | verified | quick-xml 0.38.4 has two advisories, one reachable from a filter file | `Cargo.toml:45` |
| [DEP-002](#dep-002) | High | verified | zip 2.6.1 has six advisories, none reachable by how the app reads archives | `Cargo.toml:35` |
| [ARCH-001](#arch-001) | High | verified | The Gmail plugin UI depends on Tauri plugin packages directly | `package.json:18` |
| [ARCH-002](#arch-002) | Medium | verified | The shell's commands.rs holds Gmail workflow logic | `commands.rs:251` |
| [ARCH-003](#arch-003) | Medium | verified | The test-data CLI's archive command is Gmail-only | `main.rs:16` |
| [MOD-001](#mod-001) | Medium | verified | commands.rs is 850 lines, and one plugin command touches four hand-edited files | `commands.rs` |
| [MOD-002](#mod-002) | Medium | verified | The multi-part archive finder is copied between core and the plugin | `files.rs:292` |
| [MOD-004](#mod-004) | Medium | verified | Accounts.tsx is 1146 lines and Move.tsx is 761 | `Accounts.tsx`, `Move.tsx` |
| [MOD-006](#mod-006) | Medium | verified | The part-page breadcrumb and title are copied, and Move borrows Prepare's stylesheet | `Prepare.tsx:195` |
| [DEP-004](#dep-004) | Low | accepted-risk | glib 0.18.5 is marked unsound | `RUSTSEC-2024-0429` |
| [DEP-005](#dep-005) | Low | accepted-risk | paste and proc-macro-error are unmaintained build-time macros | `RUSTSEC-2024-0436` |
| [DEP-006](#dep-006) | Low | accepted-risk | zbus_names, zvariant, and zvariant_derive are unmaintained, on the keychain path | `RUSTSEC-2026-0371` |
| [DEP-007](#dep-007) | Info | accepted-risk | Direct dependencies behind their newest release, with no advisory | `direct-outdated.py` |
| [STD-001](#std-001) | Info | verified | Look at grouping a folder with more than 10 code files | `docs/workflow/code-standards.md` |
| [STD-002](#std-002) | Info | verified | Exempt tests, plain getters, and one-line trait methods from CS-CMT | `docs/workflow/code-standards.md` |

## Details

### DEP-018

**picomatch 4.0.7 has a regex denial-of-service advisory, build-time only**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Low |
| Confidence | high |
| Rule | SEC-SUPPLY |
| Found | 2026-11-18 |
| Evidence | GHSA-fc5q-39xc-vjpf (osv.json:1064-1122) via vite 8.3.5 and tinyglobby; last_affected 4.0.7, no fixed version; pnpm-audit does not report it. |
| Why it matters | Runs in the dev server and build on the repo's own globs; no runtime boundary. |
| Suggestion | Accept the risk like the other no-fix dev-chain advisories; bump vite or tinyglobby when a fix lands. |
| Decision | Accept risk: build-time only, no fixed version; bump vite when one lands, 2026-11-18 |

### PERF-022

**Guides ticks, a run's start, Mark checked, and Discard commit one row at a time**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High |
| Confidence | medium |
| Rule | PERF-LOOP |
| Note | Fixed in 37m1, 2026-11-18: Guides ticks, run start, Mark checked, Discard, keep, and set_category use with_tx; set_ticks prepares once; hand-written transactions in Uplink and Downlink use with_tx. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | set_ticks (store.rs:546-560) deletes then inserts every row, format! per row, through with_db (view.rs:158, 178); start_run (run.rs:74), mark_checked (view.rs:233), discard (view.rs:241), keep (run.rs:414), set_category (placement.rs:292), save_summary (takeout/mod.rs:388) also write in with_db; gmail_imap/mod.rs:415 and scan/mod.rs:307 hand-write the transaction. |
| Why it matters | One tick on a 600-row checklist is about 600 synced commits, about 3 s under the plugin lock, against a 100 ms budget; two ways to write a transaction. |
| Suggestion | with_tx at each site, prepare_cached in set_ticks, and with_tx in place of the two hand-written transactions. |
| Decision | Accept, fix in 37m1, 2026-11-18 |

### PERF-018

**Update check writes to the app database on the async runtime**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High |
| Confidence | high |
| Rule | PERF-BLOCK |
| Note | Fixed in 37m1, 2026-11-18: note_update_check runs through commands::blocking. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | async fn ask calls note_update_check (a std Mutex lock and synced SQLite write, updates.rs:171-176) on a tokio worker, from check_for_update and check_at_launch; install_update already uses spawn_blocking. |
| Why it matters | Waits on the app_db mutex jobs hold, stalling a shared runtime worker. |
| Suggestion | Run note_update_check in spawn_blocking. |
| Decision | Accept, fix in 37m, 2026-11-18 |

### PERF-017

**Moving a checklist row, and each watch proposal, commits one row at a time**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | PERF-LOOP |
| Note | Fixed in 37m1, 2026-11-18: placements and watch proposals in one transaction; the whole-checklist read is PERF-005. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | write_service_ranks upserts every service in the group, one autocommit each (placement.rs:411-421, 307-331, 367-375); watch.rs:376-404 propose likewise; move_service reads the whole checklist first. |
| Why it matters | One tap on a 600-service group costs up to 600 synced commits under the plugin lock, against 100 ms. |
| Suggestion | One transaction with prepare_cached, as PERF-002; write only the two swapped ranks when ranks exist. |
| Decision | Accept, fix in 37m, 2026-11-18 |

### PERF-016

**A model download writes progress to the app database on every network read**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | medium |
| Rule | PERF-LOOP |
| Note | Fixed in 37m1, 2026-11-18: the download reports through jobs::Throttle. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | report(have) after every read (fetch.rs:116-134) → app_db lock and UPDATE job autocommit (models.rs:124-130, jobs/mod.rs:229-232); models are 5 GB and 14 GB. |
| Why it matters | Roughly 100,000 to 900,000 synced commits per download, each holding the lock main-thread commands need. |
| Suggestion | Throttle in jobs::report (or the reporter) so this and PERF-003 share one fix. |
| Decision | Accept, fix in 37m, 2026-11-18 |

### PERF-003

**A Gmail-source scan writes progress to the app database once per message**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High |
| Confidence | medium |
| Rule | PERF-LOOP |
| Note | 2026-11-18, 37m1 deep review: core's throttle is in, but a report with total 0 or past its total is always written (watch.rs:317 reports total 0: about 7,800 commits on d27-huge). Fixed in 37m1, 2026-11-18: core's Throttle writes at most four reports a second, the first reaching a known total, and a new phase; a total of 0 waits too. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | progress(n) per message → ctx.report → UPDATE job autocommit under the app_db lock (jobs/mod.rs:135-139, 229-232); the archive path reports per 32, Gmail's read per 256. |
| Why it matters | Up to 250,000 synced commits on the app DB, each taking the lock list_jobs and most commands need. |
| Suggestion | Report at most every N messages or few hundred ms. |
| Decision | Accept, fix in a performance chunk, 2026-11-18 |

### PERF-002

**Job saves and checkpoints commit one row at a time**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High |
| Confidence | medium |
| Rule | PERF-LOOP |
| Note | Fixed in 37m1, 2026-11-18: with_tx on the plugin context; Takeout pause on d27-huge 7,540 ms to 17 ms. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | Takeout pause reinserts up to 100,000 domains one autocommit each (takeout/mod.rs:376-382), contacts and filters likewise (:294-306); copy checkpoint updates each ticked folder every 32 messages (moving/copy/run.rs:73-78); synchronous=FULL under WAL (storage/mod.rs:81). |
| Why it matters | Pause and quit run far past the 1 s budget, and the copy pays a sync per folder per 32 messages, all under the plugin lock. |
| Suggestion | One transaction per save and checkpoint, with prepare_cached; scan::save already does it. |
| Decision | Accept, fix in a performance chunk, 2026-11-18 |

### PERF-001

**Synchronous Tauri commands run on the main thread and wait on the plugin DB lock jobs hold**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High |
| Confidence | high |
| Rule | PERF-BLOCK |
| Note | 2026-11-18, 37m1 deep review: 158 commands run through commands::blocking; four async commands still read storage on the runtime (uplink_imap_connect, uplink_imap_recount, uplink_copy_connect, uplink_copy_count). Fixed in 37m1, 2026-11-18: every command reads app state through commands::blocking or blocking_app on the blocking pool, the four async ones included; the check holds it. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | About 160 of 183 commands are plain pub fn (main thread per tauri's attr.command docs); one Mutex<Connection> per plugin shared with jobs (storage/mod.rs:22); gmail_imap/mod.rs:415-465 holds it over up to 250,000 inserts; uninstall polls wait_idle up to 30 s (control.rs:11, jobs/mod.rs:104-113). |
| Why it matters | The window stops repainting while a job writes; uninstall can freeze it up to 30 s. |
| Suggestion | #[tauri::command(async)] or async fn with spawn_blocking for every command that touches storage, files, or the gate; shorten what jobs hold the lock across. |
| Decision | Accept, fix in a performance chunk, 2026-11-18 |

### TEST-044

**The async-command check passes async commands that read storage off the blocking pool**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in 37m1, 2026-11-18: commands-async.test.mjs also fails an async command reading state without the helper, and a bare spawn_blocking. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | blockingCommands flags only non-async commands taking State; uplink_imap_connect, uplink_imap_recount (prepare.rs:172-204), uplink_copy_connect, uplink_copy_count (moving.rs:137-202) are async fn and run approve_host, apply, context, and the views on the runtime. |
| Why it matters | The one guard for D-APP-078 already lets four commands through; uplink_copy_count runs during a copy, under the plugin lock. |
| Suggestion | Fail an async fn taking State or calling app.state::<Core>() with no blocking( call; route the four through blocking. |
| Decision | Accept, fix in 37m1, 2026-11-18 |

### SEC-101

**Delete data and uninstall can run alongside other plugin commands**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-STORE |
| Note | Fixed in 37m1, 2026-11-18: core counts each plugin's uses; delete_data and uninstall refuse new ones and wait up to 30 s for running ones (plugin_host/in_use.rs). Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | delete_data stops jobs, closes the DB, clears secrets, removes the folder, clears work, waiting only for jobs; commands now run concurrently on the blocking pool; a command holding a context, starting a job (jobs/control.rs:25-41), or finishing a sign-in (copy/mod.rs:193) can write after the delete. ERR-009 relied on commands being serial. |
| Why it matters | A plugin folder, job row, or app password can come back after the user deleted it; on Windows an open handle can leave the delete half done. |
| Suggestion | A per-plugin lifecycle lock that context() and start_job take and uninstall/delete_data hold exclusively; a test running a delete beside a command. |
| Decision | Accept, fix in 37m1, 2026-11-18 |

### SEC-102

**Two model downloads can start at once and share one .part file**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-SUPPLY |
| Note | Fixed in 37m1, 2026-11-18: begin_download and remove_model claim the download slot with compare_exchange. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | start_model_download checks is_running, but begin_download sets running only after writing the job row and reading the catalog; two calls on the blocking pool both pass; both threads open the same .part (fetch.rs:89-149); the first to finish clears running. |
| Why it matters | Bytes can change after the hash check and before the model runs or the runner unpacks. |
| Suggestion | Set running with compare_exchange at the top of begin_download, cleared on every early return; the same for remove_model. |
| Decision | Accept, fix in 37m1, 2026-11-18 |

### ERR-074

**The end of a Takeout read is written in several commits, the finished marker first**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-ERR |
| Note | Fixed in 37m1, 2026-11-18: a Takeout read's end, and its pause, are each one transaction. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | read returns Finished once summary exists (:262-265); finish writes save_summary (:284, three autocommits), folder sets (:285), and extras (:287-340) in separate transactions; the pause path writes two. |
| Why it matters | A quit between them leaves a summary without contacts, filters, or folder sets, and the next run returns Finished. |
| Suggestion | One with_tx for summary, folder sets, and extras; one for the pause path. |
| Decision | Accept, fix in 37m1, 2026-11-18 |

### ERR-075

**Bare spawn_blocking calls show the user a raw task error**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ERR |
| Note | Fixed in 37m1, 2026-11-18: every command reaches the pool through blocking or blocking_app, which word a failed join as one sentence. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | 19 tauri::async_runtime::spawn_blocking(...).await? calls (app.rs, assistant.rs, claude.rs, data.rs, update.rs, prepare.rs, moving.rs) convert a JoinError through From<Display>; blocking words it as one sentence. |
| Why it matters | A panic in Connect Claude, Back up, or Move data folder reaches the user as internal text. |
| Suggestion | Send them through blocking, or a variant for bodies that return early or restart. |
| Decision | Accept, fix in 37m1, 2026-11-18 |

### MOD-222

**157 of 158 command bodies start with the same line**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-BOIL |
| Note | Fixed in 37m1, 2026-11-18: blocking hands the body &Core; blocking_app for the bodies that need the app. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | blocking(app, move \|app\| appears 158 times; let core = app.state::<Core>(); is the first line of 157. |
| Why it matters | Each command is about 8 lines where 3 carry its meaning, and new commands copy the wrapper. |
| Suggestion | blocking hands the closure &Core; an AppHandle variant for Startup, PendingUpdate, or restart. |
| Decision | Accept, fix in 37m1, 2026-11-18 |

### MOD-223

**An unused import in the developer-only ship commands**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Note | Fixed in 37m1, 2026-11-18: imports dropped; the lint step also runs clippy with dev-catalog. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | use tauri::State; is unused; the module builds only under dev-catalog, which the check's clippy never builds. |
| Why it matters | pnpm dev warns, and code behind the feature can rot unseen. |
| Suggestion | Drop the import; add a clippy step with --features dev-catalog. |
| Decision | Accept, fix in 37m1, 2026-11-18 |

### CMT-055

**Six public commands and core functions have no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 37m1, 2026-11-18: one doc line each. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-18 |
| Evidence | app_state, accept_privacy, list_plugins (app.rs), uplink_journey_status (prepare.rs:21), delete_plugin, job_id (core jobs/mod.rs) have no doc line. |
| Why it matters | Every other command says what it is for and which story it serves. |
| Suggestion | One line each, with the story ID. |
| Decision | Accept, fix in 37m1, 2026-11-18 |

### SEC-100

**Removing a service leaves its found guides and its Delete account ask in the database**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-STORE |
| Note | Fixed in 37e, 2026-11-17. 2026-11-18, 37m1 deep review: remove_service still leaves guide_tick, guide_check_tick, and guide_run_service rows keyed by the removed service; re-adding the name inherits its tick. Fixed in 37m1, 2026-11-18: remove_service also clears guide_tick, guide_check_tick, and guide_run_service. Verified in the 37m2 light review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | remove_service clears own_guide, own_task and others, but not found_guide or the new guide_delete_ask table. |
| Why it matters | The service's domain and found steps stay in the file and its backups after the user removed it. |
| Suggestion | Add found_guide and guide_delete_ask to remove_service's table list. |
| Decision | Accept, fix in 37m1, 2026-11-18 |

### DEP-017

**chrono is unmaintained, through async-imap and rmcp**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Low |
| Confidence | high |
| Rule | SEC-DEP |
| Found | 2026-11-18 |
| Evidence | RUSTSEC-2026-0543 (cargo-audit, deny, osv) for chrono 0.4.45 via async-imap 0.12.0 and rmcp 3.9.0; no patched version; no direct dependency. |
| Why it matters | A date-parsing crate on the IMAP path gets no future fixes. |
| Suggestion | Accept the risk as DEP-012 was; watch async-imap and rmcp for a release without chrono. |
| Decision | Accept risk, no patched chrono; watch async-imap and rmcp, 2026-11-18 |

### MOD-111

**models.rs is over 600 lines**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-SIZE |
| Note | Fixed in chunk 35j, 2026-11-08. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-08 |
| Evidence | 622 lines in four parts: the catalog (25-217), the screen types, the download thread, and the Core methods. |
| Why it matters | The catalog grew this chunk and is data and parsing the download thread does not need. |
| Suggestion | Move the catalog to ai/catalog.rs. |
| Decision | Accept, fix now, 2026-11-08. |

### SEC-099

**The manifest's Claude line says what Find sends, not what Check sends**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-CLAIM |
| Note | Fixed in 37c, 2026-11-17. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | sends names only names, domains and task names; a Check also sends each guide's current sections and why it may be stale (request.rs:55-72). |
| Why it matters | The Catalog shows this text for the permission, so guide contents leaving the computer is not said. |
| Suggestion | Add 'and, for a Check, each guide's current steps and whether it is old or flagged'. |
| Decision | Accept, fix now, 2026-11-17. |

### TEST-039

**The rule for which guide opens has no test, and a caller re-tests GM-39.3 with a retyped value**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in 37c, 2026-11-17. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | opensOn, newer_than_ours and findRow have no test; guides_tab.rs asserts estimate < 6, retyped from D-GM-121. |
| Why it matters | UI logic with no test; a caller re-proving a rule with a copied value. |
| Suggestion | Move opensOn to a .ts with a test table, add a newer_than_ours case, drop the < 6 assert. |
| Decision | Accept, fix now, 2026-11-17. |

### CMT-053

**Comments that no longer hold, and a shared function with none**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 37c, 2026-11-17. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | flags.rs:19 'GuideWhich guide on a task'; ai/mod.rs's list is old; scenarios.rs today() omits the check day; FoundGuide.tsx:146's comment; saved_use has none. |
| Why it matters | A reader is misled. |
| Suggestion | Reword each and add a line to saved_use. |
| Decision | Accept, fix now, 2026-11-17. |

### MOD-208

**recheck_found reads every found guide to update one**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-LIST |
| Note | Fixed in 37c, 2026-11-17. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | read_found loads and parses every row to update one, per matched task; read_found has a stray inner block. |
| Why it matters | Work grows with every found guide. |
| Suggestion | Select the one row; drop the block. |
| Decision | Accept, fix now, 2026-11-17. |

### ERR-071

**Removing an added task leaves its found guide, and a new task can inherit it**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-STATE |
| Note | Fixed in 37e, 2026-11-17. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | remove_task_with deletes own_task and own_guide, not found_guide; add_task_with reuses own-<MAX(position)+1>, so removing the last task and adding another gets the same id, and read_found's join shows the old guide on the new tab. |
| Why it matters | A guide found for one task reappears, unchecked, under a different task's name in the tab, Review and the export. |
| Suggestion | Delete the found_guide row in remove_task_with, with a test: add, find, remove, add again. |
| Decision | Accept, fix now, 2026-11-17. |

### CMT-054

**Comments that no longer hold after found guides moved to tab ids**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 37e, 2026-11-17. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | FoundGuide says a found guide is only on a built-in task tab; store.rs says a removed task takes its found guide with it, which it does not. |
| Why it matters | The next reader assumes a found guide always has a TaskId. |
| Suggestion | Reword both. |
| Decision | Accept, fix now, 2026-11-17. |

### UI-015

**Delete account asked is read from the task list, not from the backend**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | medium |
| Rule | CS-STATUS |
| Note | Fixed in 37e, 2026-11-17. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | deleteAsked comes from row.tasks.includes('delete-account'); the backend sends delete_offered only. |
| Why it matters | The button's state is a side effect of tasks. |
| Suggestion | Send delete_asked in FindRow. |
| Decision | Accept, fix now, 2026-11-17. |

### MOD-210

**The app's today as text is built the same way in two places**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 37g, 2026-11-17. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | finish::today and guides::store::today both return Clock::of(ctx).today.to_string(). |
| Why it matters | A change to the day's form must be made twice. |
| Suggestion | One today(ctx) in mail::day, called by both. |
| Decision | Accept, fix now, 2026-11-17. |

### ERR-072

**A mistyped fixed day falls back to the real clock without a word**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ERR |
| Note | Fixed in 37g, 2026-11-17. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | set_today and the FREEORBIT_TODAY start day store any string; Clock::of drops one that does not parse. |
| Why it matters | A typo such as 2026-1-13 quietly runs on today, failing tests far from the typo. |
| Suggestion | Check the format in Core::set_today and at the start day, and say so. |
| Decision | Accept, fix now, 2026-11-17. |

### NAME-017

**One type has two names in core: AppDay and FixedDay**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-NAME |
| Note | Fixed in 37g, 2026-11-17. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | core imports AppDay as FixedDay and uses that name in Core and JobEnv. |
| Why it matters | Searching for either name misses the other. |
| Suggestion | Use AppDay throughout and drop the alias. |
| Decision | Accept, fix now, 2026-11-17. |

### TEST-042

**The pacing test sleeps 1.5 s and asserts on wall-clock time**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Note | Fixed 2026-11-17: messages returns the pace and the /paced route sleeps it; a_guide_reply_carries_its_pace asserts the value, with no sleep. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | only_the_apps_address_is_paced calls respond for /paced/v1/messages, which sleeps 1500 ms, then asserts elapsed >= 1500 ms there and < 500 ms for /v1/messages. |
| Why it matters | 37h exists to cut test time, and this test adds 1.5 s; the < 500 ms bound can flake on a loaded machine with tests in parallel. |
| Suggestion | Pull out pace(guide, paced) -> Duration, assert on its value, and keep the one sleep at the call site. |
| Decision | Accept, fix now, 2026-11-17. |

### MOD-211

**Cached scenario folders are never deleted**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed 2026-11-17: built folders go under one run folder in the temp directory; each run removes run folders more than an hour old. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | Each built folder is a TempDir held in a static OnceLock map; statics are not dropped at exit, so every run leaves its built folders in the temp directory. |
| Why it matters | Over 150 folders a run, with databases and test-secrets.json, pile up in /tmp, which is RAM here. |
| Suggestion | Keep built folders under one per-run folder, and remove stale run folders when the next run starts. |
| Decision | Accept, fix now, 2026-11-17. |

### ERR-073

**Cache check ignores read failures, so it can pass on blind data**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ERR |
| Note | Fixed 2026-11-17: the fingerprint, row counts, file walk, and naming check return errors; any read error builds that scenario fresh, saying why. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | row_counts skips a database that fails to open, counts fall back to -1, tables to empty, and the Core reads use .ok(); the same failure on both sides makes before and after match. |
| Why it matters | The probe exists to catch a bad copy; swallowed read errors let one through as copyable. |
| Suggestion | Return Result from the fingerprint's reads, and treat any read error as Fresh, saying why on stderr. |
| Decision | Accept, fix now, 2026-11-17. |

### MOD-212

**Each plugin's testkit.rs is the same 38 lines, copied**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed 2026-11-17: the lookups live in testdata-base's testkit, taking the plugin; each plugin's testkit.rs only names its plugin. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | plugins/uplink/tools/testdata/src/testkit.rs and plugins/downlink/tools/testdata/src/testkit.rs match line for line: find, today_for, register, build, open, differing only in which crate::plugin() they call. |
| Why it matters | A third plugin copies it again, and a fix to the cache or register path must be made in each copy. |
| Suggestion | Put the five functions in freeorbit_testdata_base, taking the plugin's fn() -> TestDataPlugin; each testkit.rs becomes a few lines. |
| Decision | Accept, fix now, 2026-11-17. |

### MOD-213

**Small helpers written again across the test-data crates**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed 2026-11-17: pretty_json and sha256_hex in testdata-base, used by all five sites. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | pretty (pretty JSON plus a newline) is in updates/fixtures.rs:12, assess/fixtures/mod.rs:27, and downlink manifest.rs:93; sha256 as hex is in assess/mod.rs:327 and testdata-base stand_in/files.rs:89. |
| Why it matters | After the split they can no longer share a module by accident. |
| Suggestion | Move both into testdata-base, next to rng.rs. |
| Decision | Accept, fix now, 2026-11-17. |

### MOD-215

**rust-changed.mjs and rust-tests.mjs import each other**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 37l: tools/check/rust-binaries.mjs holds build, label, launchOptions, and jobs; rust-tests.test.mjs tests lastTimes and a binary that cannot start. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | rust-tests.mjs imports build from rust-changed.mjs, and rust-changed.mjs imports defaultJobs, lastTimes, runAll from rust-tests.mjs; both also read FREEORBIT_TEST_JOBS. |
| Why it matters | The cycle loads only because both sides use the imports after load; a top-level use would break whichever file is not the entry. |
| Suggestion | Move build and the jobs setting into a third file, such as tools/check/rust-binaries.mjs, that both runners import. |
| Decision | Accept, fix now, 2026-11-17. |

### MOD-216

**Launching a test binary and its label are written in two files**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in 37l: tools/check/rust-binaries.mjs holds build, label, launchOptions, and jobs; rust-tests.test.mjs tests lastTimes and a binary that cannot start. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | rust-tests.mjs runBinary and test-times.mjs both spawn binary.executable with cwd binary.dir and CARGO_MANIFEST_DIR; test-times.mjs builds the label by hand that rust-tests.mjs label() builds. |
| Why it matters | A label change in one silently breaks the slowest-first order, as lastTimes just misses. |
| Suggestion | Export label and the launch options from one file and use them in both. |
| Decision | Accept, fix now, 2026-11-17. |

### TEST-043

**lastTimes and the runner's spawn-error path have no test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | medium |
| Rule | CS-TEST |
| Note | Fixed in 37l: tools/check/rust-binaries.mjs holds build, label, launchOptions, and jobs; rust-tests.test.mjs tests lastTimes and a binary that cannot start. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | rust-tests.test.mjs covers order, defaultJobs, pool, and runAll; lastTimes and the spawn error branch are untested. |
| Why it matters | The label match between test-times.json and lastTimes is what keeps the slowest-first order, and nothing checks it. |
| Suggestion | Test lastTimes on a test-times.json in the shape test-times.mjs writes, and runAll on a missing executable. |
| Decision | Accept, fix now, 2026-11-17. |

### MOD-217

**The services folder path is retyped in the ship dialog**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed 2026-11-17: ShipPreview.path from SERVICES_FOLDER, shown by the dialog. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | ShipButton.tsx:41 and :80 write plugins/uplink/data/services, which is SERVICES_FOLDER in ship/mod.rs:33. |
| Why it matters | If the folder moves, the dialog shows the old path and no test catches it. |
| Suggestion | ShipPreview carries the relative path, built from SERVICES_FOLDER and file_name. |
| Decision | Accept, fix now, 2026-11-17 |

### MOD-219

**Three hand-written copies of the link mapping in ship/file.rs**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-BOIL |
| Note | Fixed 2026-11-17: From<&GuideSource> and From<&GuideLink> for OutLink. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | file.rs maps a link to OutLink { label, address } at 92-99, 195-201 and 243-249. |
| Why it matters | A new link field must be added in three places. |
| Suggestion | From<&GuideSource> and From<&GuideLink> for OutLink, used in all three. |
| Decision | Accept, fix now, 2026-11-17 |

### MOD-220

**matches repeats the full GuideBody path**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed 2026-11-17: GuideBody imported. Verified in the 37m1 deep review, 2026-11-18. |
| Found | 2026-11-17 |
| Evidence | crate::services::catalog::GuideBody is written four times in matches; the module is imported at line 23. |
| Why it matters | Noise for the reader. |
| Suggestion | Add GuideBody to the use line. |
| Decision | Accept, fix now, 2026-11-17 |

### MOD-043

**tools/catalog/src has 20 files of three kinds**

| Field | Value |
| --- | --- |
| Status | superseded |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FOLDER |
| Note | 2026-11-05: now plugins/uplink/tools/catalog/src, 21 code files. 2026-11-08, 36b: the catalog tool's src has 22 code files. 2026-11-12: now plugins/uplink/tools/catalog/src, 22 top-level .rs files plus tui/; check.rs and checks.rs still side by side. 37d removed the catalog tool (D-GM-134) |
| Found | 2026-11-03 at c2975d1 |
| Evidence | 20 direct code files. check.rs next to checks.rs is a real trap for a reader. |
| Why it matters | A reader cannot tell a command from shared plumbing. |
| Suggestion | Group the commands in a commands folder. |
| Decision | Defer, 2026-11-03: do when those files next change. |

### ERR-070

**Guides test data keeps today in a process-wide setting, written outside its lock**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in 37c, 2026-11-17. Verified in the 37g review: no process-wide today left, 2026-11-17. |
| Found | 2026-11-17 |
| Evidence | set_today locks only the write; on_day resets to a fixed day; plugin calls read today outside the lock while tests run in parallel; the check day is also set by name prefix in scenarios.rs. |
| Why it matters | A test can read another test's day. |
| Suggestion | Pass a fixed day into the plugin calls, or hold the lock for a whole build and test; put the day on Scenario. |
| Decision | Accept, fix now, 2026-11-17. |

### STD-017

**A task name over 80 characters is cut in the request, then fails the reply match, so the paid run is wasted**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | none |
| Note | Fixed in 37e; CS-SAME-LIMIT added, 2026-11-17. |
| Found | 2026-11-17 |
| Evidence | Names may be 300 characters (MAX_TASK_NAME) but the request cuts them to 80; check_reply matches the full stored name. |
| Why it matters | A long-named task can never get a guide, and each run for it costs money. |
| Suggestion | Match the reply against the same cut name that was sent; propose a rule that a limit applied before a model call is applied the same way to its reply. |
| Decision | Accept, fix now, 2026-11-17. |

### SEC-087

**A save target's .part opens an existing file or link, skipping the private mode**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-STORE |
| Note | Fixed in 38q, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | create and create_in open part_of(path) with create(true) and truncate/append; 0o600 applies only to a new file; no create_new or O_NOFOLLOW; commit renames over the target. |
| Why it matters | Another account that can write the chosen folder can plant the .part and read the letter, export, or mail file. |
| Suggestion | Open a fresh .part with create_new and O_NOFOLLOW; on resume check owner and mode 0600 before appending. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### SEC-088

**Default save names are built from company names that keep / and ..**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-PATH |
| Note | Fixed in 38q, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | defaultPath uses company names (export, RemoveDialog, Ways, FollowStep); hand-over names drop only control characters. |
| Why it matters | A sender's display name can pick the dialog's starting folder or name. |
| Suggestion | Replace / \ : and trim leading dots before defaultPath, as safe_name does. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### SEC-089

**The GreenMail test image is pinned by tag, not digest**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | SEC-SUPPLY |
| Note | Fixed in 38q, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | IMAGE = docker.io/greenmail/standalone:2.1.3, run with podman. |
| Why it matters | A moved tag runs another image on developer machines and CI. |
| Suggestion | Pin to greenmail/standalone:2.1.3@sha256:<digest>. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### SEC-090

**The fast Rust test step treats a failed git diff as nothing changed**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | SEC-FAIL |
| Note | Fixed in 38q, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | splits git diff stdout without checking status; an empty list prints "No Rust package changed" and returns 0. |
| Why it matters | The check passes when it cannot do its work; only --all catches it. |
| Suggestion | On a non-zero git status, return null so every package runs. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### ARCH-011

**The App's launch states install both plugins, yet are listed as "The app, no plugin"**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | ARCH (project-structure.md test-data level) |
| Note | Fixed in 38q, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | `app()` includes app::states::all(), which installs and seeds Uplink and Downlink; listed() labels them plugin "app", "The app, no plugin"; the ai_off test lists plugin prefixes by hand. |
| Why it matters | The ARCH-010 pattern returns through app/: pnpm try shows plugin states under no plugin, and the AI-off list needs a hand edit per plugin. |
| Suggestion | Record in project-structure.md that app/ holds App-spec states on the built-ins and label them by what they install; replace the prefix list with an ai_on flag on Scenario. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### ERR-062

**A paused journey whose plugin this build does not ship stops the app from opening**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ERR |
| Note | Fixed in 38q, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | For an off plugin, self.plugin(id)? returns UnknownPlugin; plugin_state rows are never pruned; appState loads paused journeys in one Promise.all, so the app shows "could not read its data folder". |
| Why it matters | A folder restored from a build with another plugin opens to a dead end. |
| Suggestion | Skip rows whose plugin is not built in, in Rust, with a test. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### TEST-034

**The scroll fade's more-below rule has no test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Note | Fixed in 38q, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | scrollTop + clientHeight < scrollHeight - 2 decides data-more; used by ListDetail, PartLayout, ScanTab, Checklist; no ui-kit test covers it. |
| Why it matters | The rule and its tolerance are UI logic that shows only on screen. |
| Suggestion | A pure hasMoreBelow(top, height, scrollHeight) tested in node. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### CMT-047

**project-structure.md lists only one ui-kit hook**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 38q, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | hooks/ row names useCloseOnOutside only; useScrollFade is new and exported. |
| Why it matters | The folder table no longer says what the folder holds. |
| Suggestion | Add useScrollFade to the row. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### CMT-046

**A comment left on the wrong function, and functions with no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 38q, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | "A request, with its letter as the user sees it now." sits above letter_check; PluginContext::new, Skipped::read, Existing::read, checklist id, FileStore and new have none; 58 test-data public functions too. |
| Why it matters | A reader takes letter_check for the request view; the rest do not say what they are for. |
| Suggestion | Drop view.rs:335; add a line to each; say FileStore holds hosts too. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### MOD-184

**Check again skips the one-open-request-per-kind rule**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in 38q, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | check_again inserts a request and writes rights directly; set_rights (mod.rs:138) and reopen (follow.rs:301) call open_of_kind first. |
| Why it matters | With an open access request already, Check again makes a second one that set_rights would refuse. |
| Suggestion | Call open_of_kind in check_again, or move it into the one helper that writes rights; test with an open access request then Check again. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### CMT-048

**scrub_key's comment took service_problem's line, which now has none**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in 38i2, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | The line 'What a service said when it refused something, short, without the key.' sits above scrub_key's doc, and service_problem at line 103 has no comment; the structure scan lists it. |
| Why it matters | One merged comment on scrub_key, and service_problem undocumented. |
| Suggestion | Move that line back onto service_problem. |
| Decision | Accept, fix now, 2026-11-15. |

### TEST-035

**scrub_key's test is a second test module with a duplicate case**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in 38i2, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | cloud.rs has mod tests; the diff adds mod scrub_tests. Cases 3 and 4 are the same key split by a line break, once escaped and once literal. |
| Why it matters | Two test modules in one file, and a case that adds nothing. |
| Suggestion | Move the test into mod tests and keep one split-key case. |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-187

**Memory and disk are read again on every model_status poll**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-LIST |
| Note | Fixed in 38i2, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | model_status calls machine::total_memory and free_space each time; useAssistantModels.ts:57 polls modelStatus every second during a download, and free_space builds a fresh Disks list. |
| Why it matters | A disk and memory scan each second, for numbers that only matter before a download starts. |
| Suggestion | Skip the reading while a download runs, or read once when the row shows. |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-188

**The backup passphrase rule is written in Rust and again in TypeScript**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 38i3, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | backup.rs has MIN_PASSPHRASE and backup_passphrase (NFC, code points); passphrase.ts repeats both with the same message; stage_restore normalizes inline a third time. |
| Why it matters | D-APP-064 lives in two languages with separate tests, so a change to it must be made twice and can drift. |
| Suggestion | Let core own the rule: a command returning the problem, and one NFC helper in Rust. |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-189

**take_restored reads plugin_secret outside the secrets module, and mixes four jobs**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in 38i3, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | take_restored selects plugin_id, key FROM plugin_secret, as backup.rs keep_secret_list and lifecycle.rs do; secrets.rs owns the writes. It also opens app_db three times. |
| Why it matters | Readers outside secrets.rs must know the table's shape; one function reads settings, finds missing keys, names plugins, and checks the cloud. |
| Suggestion | One secrets function listing saved keys; the reconnect list in its own function. |
| Decision | Accept, fix now, 2026-11-15. |

### CMT-049

**medium in the App test data has no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in 38i3, 2026-11-15. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-15 |
| Evidence | pub(crate) fn medium has no doc comment; the structure scan lists it. |
| Why it matters | A reader cannot tell what the medium state holds without reading its body. |
| Suggestion | One line on what it holds. |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-191

**Stripping rule IDs left a broken comment and empty assert tails**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed on app/sec-093-mask-topic: sentence rewritten, cargo fmt run, 2026-11-16. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | manifest.rs:3 read '//!, read back...'; follow_up, forwarding, and notify tests had whitespace-only assert tails after the lean prune removed their messages. |
| Why it matters | A comment that no longer reads as a sentence, and noisy diffs. |
| Suggestion | Rewrite the sentence and run cargo fmt. |
| Decision |  |

### SEC-093

**Chat on a rewriting topic sends the letter's details unmasked**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | medium |
| Rule | SEC-MIN |
| Note | Fixed on app/sec-093-mask-topic, 2026-11-16: topic context masked with the question's masks and tested; turn read before the on check and compared in the marking lock; two comments added. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | send_chat (chat.rs:438-464) masks only the question; messages() (:363-381) sends marked_data(context) unmasked. Downlink reword_topic (assistant.rs:359) puts the letter, with name, account, and reference, in the context. Only rewrite_topic checks rewrites; start_draft masks (actions.rs:183). |
| Why it matters | The reword action promises details go to the model as placeholders. The desktop panel keeps to rewrite_topic, but core and the webview command do not enforce it, and the removed SEC-086 wait now relies on masking on every path. |
| Suggestion | Mask the topic context with the same Masks before messages(), or refuse send_chat on a topic that rewrites; add a core test with a stand-in plugin whose rewriting topic holds a detail. |
| Decision | Accept, fix in its own chunk after testdata/lean, 2026-11-16. |

### ERR-065

**send_chat checks the assistant is on before the lock that marks the reply**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | low |
| Rule | SEC-FAIL |
| Note | Fixed on app/sec-093-mask-topic, 2026-11-16: topic context masked with the question's masks and tested; turn read before the on check and compared in the marking lock; two comments added. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | assistant_settings()?.on is read at chat.rs:432; the lock that sets replying and reads held.turn is at :444-463; turning off runs end_replies after saving (assistant.rs:193-194). Also topic_context, question_masks, and read_masks run before the lock. |
| Why it matters | Turned off between the check and the lock, end_replies finds nothing running, and the send takes the new turn and reaches the model with the assistant off. ERR-064 closed the gap after marking, not this one. |
| Suggestion | Capture the turn before the on check and refuse in the marking lock if it changed, or re-check on inside the chats.with closure; test turning off between check and marking. |
| Decision | Accept, fix with SEC-093, 2026-11-16. |

### CMT-051

**Two crate-visible functions have no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed on app/sec-093-mask-topic, 2026-11-16: topic context masked with the question's masks and tested; turn read before the on check and compared in the marking lock; two comments added. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | ChatLine::new (types.rs:33) and pub(crate) ai_on_local (tools/testdata/src/downlink/optional_ai/states.rs:88) have no comment, while ai_on_drafted and ai_on_no_model do. |
| Why it matters | The rule asks one line saying what each public function is for. |
| Suggestion | Add a one-line comment to each. |
| Decision | Accept, fix with SEC-093, 2026-11-16. |

### NAME-015

**Stale dataset IDs left in names and prose after the dataset merge**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed on testdata/datasets, 2026-11-16: canary list, test name, comment, and TYPED_ADDRESSES renamed. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | ai-session-end's expect listed -D33-1 and -D34-4; records test named every_d31_canary with a D31 comment; Uplink's provider const D31. |
| Why it matters | A reader or a canary scan looks for markers that no longer exist. |
| Suggestion | Rename to the D32-101/204 and D30 markers and plain names. |
| Decision |  |

### SEC-094

**An empty fetch-domain list lets Claude read any page**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-FAIL |
| Note | Fixed in 37a: no web_fetch tool without domains; plugin-api says empty means no page is read; tested. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | task_body adds allowed_domains only when fetch_domains is non-empty; web_task.rs documents empty as any; ClaudeTasks::run refuses nothing. |
| Why it matters | The threat model's web-page-to-Claude row says a fetch reaches only the plugin's domains (D-GM-072); an empty list fails open to the whole web. |
| Suggestion | Send no web_fetch tool when fetch_domains is empty (or refuse when max_fetches > 0), and drop 'Empty means any' from the plugin-api contract. |
| Decision | Accept, fix in 37a, 2026-11-16. |

### SEC-095

**A paused task may reset its search and fetch caps each round**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | Medium |
| Rule | SEC-CLAIM |
| Note | Fixed in 37a: each paused round gets only the searches and fetches left (cap_web_tools); tested at the tool level. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | The pause_turn loop resends the same body, with the same max_uses, up to 4 times. |
| Why it matters | If max_uses is per request, one task can run up to 4x the searches the plugin asked for, so the capped-count and spend promises hold only per round. |
| Suggestion | Subtract the searches counted so far from the next round's max_uses, stop at none left, and test with a stand-in that pauses twice. |
| Decision | Accept, fix in 37a, 2026-11-16. |

### SEC-096

**gitleaks flags the stand-in's synthetic test key header**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | SEC-SECRET |
| Note | Fixed in 37a: .gitleaks.toml allowlists APPCANARY-<word>-<4 digits>; gitleaks clean over the range. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | gitleaks generic-api-key on 'x-api-key: APPCANARY-wrong-0001', a synthetic canary (R-APP-10). |
| Why it matters | Not a real credential, but a noisy scan hides a later real hit. |
| Suggestion | Add an APPCANARY allowlist regex to .gitleaks.toml beside the DLPH one, or build the header at run time. |
| Decision | Accept, fix in 37a, 2026-11-16. |

### MOD-192

**ModelRequest::stream dispatches Claude by an early return and an unreachable arm**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 37a: one match picks every target; the unreachable arm is gone. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | An early return for Target::Claude, then 'Target::Claude { .. } => unreachable!' in the match below. |
| Why it matters | The compiler no longer proves every target is handled; a new target is added in two places. |
| Suggestion | Match once at the top: Claude to claude::chat::stream, the rest to a private stream_openai. |
| Decision | Accept, fix in 37a, 2026-11-16. |

### MOD-193

**Claude's chat reader repeats chat.rs's stream reader with different limits**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 37a: ai/stream.rs holds the limits and the bounded data-line reader both formats use; a bad line ends either reply. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | Both read capped data: lines with a running reply cap; caps are 512 KiB vs 256 KiB, line 256 KiB vs 1 MiB, time 300 s vs 600 s; a bad line is skipped in one and ends the reply in the other. |
| Why it matters | One bound written twice with different numbers; a fix to one misses the other. |
| Suggestion | Share one bounded data:-line reader or its constants, keeping only the event-to-words step per format. |
| Decision | Accept, fix in 37a, 2026-11-16. |

### ARCH-012

**ai::chat and ai::claude import each other, and chat holds the web-task type to count spend**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in 37a: marked_data moved to ai/marked.rs; chat holds a SpendLog, not ClaudeTasks. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | chat.rs calls claude::chat::stream; claude/task.rs imports chat::marked_data; Target::Claude holds Arc<ClaudeTasks> only for count. |
| Why it matters | Chat needs the whole web-task object to add a cost, and the modules depend both ways. |
| Suggestion | Give chat a small spend handle shared with ClaudeTasks, and move marked_data to a module neither owns. |
| Decision | Accept, fix in 37a, 2026-11-16. |

### TEST-038

**Claude chat's reply cap and streamed error event have no test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in 37a: read_events tests an error event and a reply past the limit. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | read_events' MAX_REPLY_BYTES cut-off and its 'error' event branch are untested. |
| Why it matters | A limit and a failure path in new code are unproven. |
| Suggestion | Add one read_events case with an error event and one past the cap. |
| Decision | Accept, fix in 37a, 2026-11-16. |

### ERR-067

**A task's yes is spent before the key and running-place checks**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-STATE |
| Note | Fixed in 37b1: the Ask-each-time count is checked first and taken only after the key and a running place are held. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | line_allows decrements the Ask-each-time count before key() and start() can refuse. |
| Why it matters | A task refused for no key or three running uses up one of the run's allowed tasks. |
| Suggestion | Take the allowance last, once the key and place are held. |
| Decision | Accept, fix in 37b1, 2026-11-16. |

### CMT-052

**Public functions in changed files have no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in 37b1: one-line comments on the five catalog type functions and gmail_prepare_started. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | types.rs:46, 60, 74, 135, 144 and testdata scenarios.rs:63 gmail_prepare_started. |
| Why it matters | CS-CMT asks one line on each public function. |
| Suggestion | Add one line each. |
| Decision | Accept, fix in 37b1, 2026-11-16. |

### MOD-197

**The replace-your-guide flow for a found guide is written twice**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed 2026-11-16: guide/useReplaceFound.tsx holds the seed, saveTo and Replace dialog; FoundGuide and BulkEdit use it. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | FoundGuide.tsx and Review.tsx BulkEdit each seed the tab from the found guide, build the same saveTo (uplinkSaveFoundGuide then reload), hold the write behind setReplace until confirmed, and show the same Replace / Keep mine dialog with identical text. |
| Why it matters | GM-38.13's rule and wording sit in two places; a change to one misses the other. |
| Suggestion | One hook, such as useReplaceFound(organization, tab), returning saveTo and the dialog, used by FoundGuide and BulkEdit. |
| Decision | Accept, fix now, 2026-11-16. |

### MOD-198

**The plural helper is written three times in the Guides UI**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed 2026-11-16: plural(n, noun) in guidesText.ts; services, guides and Review call it. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | guidesText.ts services and guides, and Review.tsx count, each build `${n} word${n === 1 ? "" : "s"}`. |
| Why it matters | Small, but each new noun adds a copy. |
| Suggestion | One plural(n, noun) in guidesText.ts that services, guides, and Review's count call. |
| Decision | Accept, fix now, 2026-11-16. |

### MOD-199

**guides::run::send_all is 109 lines**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed 2026-11-16: outcome() and progress() split out of send_all. Verified in the 37c deep review, 2026-11-17. |
| Found | 2026-11-16 |
| Evidence | send_all holds the spawn loop, the cap check, the reply-to-state match (about lines 205-225), and the progress report (236-247); MOD-195's split moved the weight here and 37b2's progress line pushed it past 100. |
| Why it matters | Over the function length rule; the cap logic is the riskiest part and is hardest to read here. |
| Suggestion | Pull the match on the answer into outcome(ctx, run, item, answer) and the progress line into its own function. |
| Decision | Accept, fix now, 2026-11-16. |

### MOD-195

**guides::run::run is 157 lines and writes the left-out update twice**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in 37b1: run splits into queue, send_all, and finish, with one left_out helper. Verified in the 37b2 light review, 2026-11-16. |
| Found | 2026-11-16 |
| Evidence | Queue building, the 3-at-once loop, the end state, and the tick reset in one function; two left-out blocks differ only in text. |
| Why it matters | A change to one run rule means reading all of them. |
| Suggestion | Split into queue, the loop, and finish, with one left_out helper. |
| Decision | Accept, fix in 37b1, 2026-11-16. |

### SEC-097

**A failed Claude task's cost never reaches the run, so the cap undercounts it**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-FAIL |
| Note | Fixed in 37b1: WebTaskFailed carries the cost so far; the run adds it to spent and the service; core test a_task_that_fails_after_a_paid_round_reports_its_cost. Verified in the 37b2 light review, 2026-11-16. |
| Found | 2026-11-16 |
| Evidence | cost is reply.cost_micros on Ok and 0 on every WebTaskError, though core may have billed rounds (Refused, Unfinished, too many steps, a later Said, NoReply estimate). |
| Why it matters | A run where services fail after paid rounds can pass the user's cap, and those services show as costing nothing. |
| Suggestion | Carry the cost so far in WebTaskError, add it to spent and set_service on errors, and test a task that fails after a paid round. |
| Decision | Accept, fix in 37b1, 2026-11-16. |

### ERR-066

**The Guides view can mark a just-started run stopped, and two Fetches can race**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-STATE |
| Note | Fixed in 37b1: one lock in the Guides commands covers the run's start, its job, and the view's cut-off check. Verified in the 37b2 light review, 2026-11-16. |
| Found | 2026-11-16 |
| Evidence | view() calls stop_cut_guides_run whenever no Guides job exists; uplink_fetch_guides starts the run before start_job, and guides_running then start are two steps. |
| Why it matters | A refresh between start_run and start_job stops the new run, and nothing runs. |
| Suggestion | Start the job first, or treat only runs from before this app session as cut off. |
| Decision | Accept, fix in 37b1, 2026-11-16. |

### MOD-196

**The Guides module builds today's date in two places**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 37b1: one store::today() for run and view. Verified in the 37b2 light review, 2026-11-16. |
| Found | 2026-11-16 |
| Evidence | run.rs defines today(); view.rs repeats Clock::system().today inline. |
| Why it matters | One decision made twice. |
| Suggestion | One today() shared by both. |
| Decision | Accept, fix in 37b1, 2026-11-16. |

### TEST-037

**Merged datasets' marker blocks are hand-kept and unchecked**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Info |
| Confidence | medium |
| Rule | CS-NAME |
| Found | 2026-11-16 |
| Evidence | Hundreds blocks (D32-101, D32-201, D28-101) are written by hand in each Markers row and manifest string; no test checks they never overlap. |
| Why it matters | Two parts could reuse one marker number unnoticed. |
| Suggestion | Derive markers from one constant per part, or test that no marker is used by two parts. |
| Decision | Reject: each dataset keeps its own prefix and its blocks are spelled out in its Markers row; a checker is more guard than the risk (D-WF-101), 2026-11-16. |

### TEST-036

**The ERR-065 turn-off guard in send_chat has no test**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Found | 2026-11-16 |
| Evidence | turn_before and the held.turn != turn_before refusal appear only in chat.rs; no test reaches the new refusal. |
| Why it matters | The refusal could be removed with no test failing. |
| Suggestion | A test that raises the turn between the read and the lock, or say why not in ERR-065's decision. |
| Decision | Reject: not hit deterministically without a test-only hook; the guard matches ERR-064's, 2026-11-16. |

### ERR-064

**A request can take a turn already raised by turning the assistant off**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Low |
| Rule | CS-STATE |
| Note | Fixed in 38h3, 2026-11-16. Verified in the light run on testdata/lean, 2026-11-16. |
| Found | 2026-11-16 |
| Evidence | model_request reads chats.turn() in its own lock, after send_chat or start_draft marked the reply or draft running in another. |
| Why it matters | If the assistant is turned off between the two, the answer is not dropped (R-DR-122); the window is narrow. |
| Suggestion | Read the turn in the same lock that marks the reply or draft running, and pass it on. |
| Decision | Accept, fix now, 2026-11-16. |

### TEST-033

**EventKind's stored names are listed twice with no round-trip test; a missed kind vanishes**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in 38q, 2026-11-15. Verified in the light run on testdata/lean, 2026-11-16. |
| Found | 2026-11-15 |
| Evidence | as_str is an exhaustive match; parse searches a hand-written array; event_row skips kinds parse cannot read; CloseOutcome has the same shape. |
| Why it matters | A kind added to the enum and as_str but not the array is saved and then vanishes with no error. |
| Suggestion | Test parse(as_str(k)) == Some(k) for every variant, or build both from one list. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### CMT-050

**Two Downlink AI states now shared with the plugin tests have no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in 38h3, 2026-11-16. Verified in the light run on testdata/lean, 2026-11-16. |
| Found | 2026-11-16 |
| Evidence | ai_on_drafted, now pub(crate), and ai_on_local_edited have no doc line; the structure scan lists both. |
| Why it matters | A reader of the tests cannot see which state each builds. |
| Suggestion | One line on each naming the state. |
| Decision | Accept, fix now, 2026-11-16. |

### SEC-092

**A topic's masks are made at its first question and never re-read**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-MIN |
| Note | Fixed in 38h3, 2026-11-16. Verified in the light run on testdata/lean, 2026-11-16. |
| Found | 2026-11-16 |
| Evidence | question_masks returns held.masks when non-empty; it re-reads only when empty or on a new topic. A detail edited, or first filled in, between two questions goes as typed; a later literal [MY NAME] is filled in; an all-blank topic re-reads every time. |
| Why it matters | A corrected name asked about on the same topic reaches the model, and the user's own placeholder-shaped text is changed in later lines. |
| Suggestion | Re-read the details and pick tokens against each new question, keeping earlier tokens' values for filling old lines. |
| Decision | Accept, fix now, 2026-11-16. |

### SEC-091

**Masking matches the exact text only, so other spellings of a detail reach the model**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | Medium |
| Rule | SEC-MIN |
| Note | Fixed in 38h3, 2026-11-16. Verified in the light run on testdata/lean, 2026-11-16. |
| Found | 2026-11-16 |
| Evidence | mask() finds each value by case-folded substring; it falls back to exact case when folding changes byte length (İ, ẞ). No NFC/NFD folding, no collapsed white space, and a first name alone or a name split across a line is not masked. |
| Why it matters | D-DR-039 promises the model never sees my name, account, or references; a pasted reply or question in these forms sends them silently. |
| Suggestion | Fold both to NFC with collapsed spaces, match case-insensitively by chars, and mask each word of a name; tests for İ, NFD, a wrapped name, and a first name. |
| Decision | Accept, fix now, 2026-11-16. |

### ERR-063

**The draft's masks and sent text live beside the draft and are reset in four places**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATE |
| Note | Fixed in 38h3, 2026-11-16. Verified in the light run on testdata/lean, 2026-11-16. |
| Found | 2026-11-16 |
| Evidence | Held gains draft_masks and draft_sent beside draft; they are set in actions.rs, cleared in end_replies, and taken in finish_draft; masks is reset separately in two places. |
| Why it matters | Fields that change together are held apart, so a new way to end a draft must remember all three. |
| Suggestion | Hold masks and sent text in one running-draft struct, and give the topic masks one reset. |
| Decision | Accept, fix now, 2026-11-16. |

### SEC-086

**Reword sends the user's name, account, and reference to the model**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-MIN |
| Note | Fixed in 38q, 2026-11-15. Verified 2026-11-16: 38h3 masks the details; Reword runs with them filled in. |
| Found | 2026-11-15 |
| Evidence | draft() sends the whole letter, filled from Details, and the topic context holds it too; nothing masks name, account, or reference; D-DR-039's masking is chunk 38h3, not started. |
| Why it matters | With a cloud model, Reword sends real personal details the task does not need, against D-DR-039. |
| Suggestion | Ship 38h3's masking before Reword is offered, or turn reword-letter off until then; test that no Details value is sent. |
| Decision | Accept, fix now in 38q, 2026-11-15. |

### STD-016

**Changing one tool-use line asks every saved tool server twice**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | none: proposed "A command does its slow work once" |
| Note | Rule CS-ONCE added to code-standards, 2026-11-15; the fix waits on its own chunk. |
| Found | 2026-11-15 |
| Evidence | set_tool_use calls uses_with_state (tool_servers -> usable_tools per server over the network), then returns tool_uses, which calls it again. |
| Why it matters | Each Ask, Allow, or Off waits on two rounds to every server; a silent server doubles its timeout. |
| Suggestion | Apply the saved change to the states already built; add the rule if the reviewer agrees. |
| Decision | Accept, a chunk of its own, 2026-11-15. |

### ARCH-010

**Shell scenarios are built on Uplink, yet listed as "The app, no plugin"**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | ARCH dependency rule (project-structure.md, tools/testdata level) |
| Note | Fixed in 91c492c, 2026-11-13. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-13 |
| Evidence | project-structure.md:196 says scenarios.rs stays free of plugin names. update-ready (:48-51) and restored (:135-141) call uplink::scenarios::gmail_fresh; backup-to-restore (:128-132) calls uplink::updates::midway. listed() (:85-93) labels them plugin "app", "The app, no plugin". |
| Why it matters | A second plugin or retiring D23 means editing the shared file, and pnpm try labels Uplink states as having no plugin. |
| Suggestion | Put shell states that need plugin data behind the registry, or move them into uplink/, or record the exception in project-structure.md. |
| Decision | Accept, fix now, 2026-11-13. |

### MOD-164

**Archive-and-manifest writing is written five times in Uplink's test data**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 91c492c, 2026-11-13. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-13 |
| Evidence | assess/mod.rs:413-441 repeats uplink/mod.rs:345-370; uplink/mod.rs:293-319 and :322-341 are two writers for one job; move_mail/mod.rs:373-392 and discover/mod.rs:396-413 add two more; the manifest path is built five ways; write_files makes a placeholder assess::Archive (:330-334). |
| Why it matters | Each new dataset copies the writer; a naming change e2e_files.rs depends on lands in five places. |
| Suggestion | One write_archive(parts, form, out, label, manifest_text); each generate returns its parts and manifest text. |
| Decision | Accept, fix now, 2026-11-13. |

### MOD-165

**The Overview words a moved item's status in its own copy of the Move page's logic**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in 91c492c, 2026-11-13. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-13 |
| Evidence | itemState and moveNote (overviewParts.ts:177-213) repeat moveNotes.ts itemNote (:59-76) with drift ("Saving the file" vs "Saving, N%"); used at Overview.tsx:252-253 and overviewParts.ts:77; moveSteps.ts:84-85 applies needsArchive, which the copy lacks. |
| Why it matters | On IMAP mail with no archive the Overview says Not started where Move says Needs a Takeout archive, and each new state is added twice. |
| Suggestion | Build the Overview's item rows from moveSteps by id, as stepById does, and delete itemState and moveNote. |
| Decision | Accept, fix now, 2026-11-13. |

### MOD-167

**Core waits for a job to stop in three different loops**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 91c492c, 2026-11-13. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-13 |
| Evidence | Gate::wait_idle (jobs/mod.rs:104-113) returns false on timeout; wait_until_idle (control.rs:136-143) polls 200x10ms and gives up silently; pause_all_jobs (:112-120) has its own 50ms loop after calling pause_plugin_jobs per plugin, each able to wait 2 s; stop_plugin_jobs (:91-98) waits again. |
| Why it matters | Three timeouts and two failure behaviours for one question; a backup with busy plugins can wait 2 s per plugin first. |
| Suggestion | Keep Gate::wait_idle; pause_plugin_jobs only signals; each caller waits once with its own limit. |
| Decision | Accept, fix now, 2026-11-13. |

### CMT-041

**GENERATOR_UPDATED's comment is a 25-line chunk history**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-CMT |
| Note | Fixed in 91c492c, 2026-11-13. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-13 |
| Evidence | uplink/mod.rs:11-35 lists what chunks 38c2 to 38e3 added and retired; Downlink's GENERATOR_UPDATED (downlink/mod.rs:17) has none; the live gap is also at uplink/ask/mod.rs:9. |
| Why it matters | It retells history git and chunks-done.md hold, and grows each chunk. |
| Suggestion | Cut it to one line on what the date means, plus any gap that still holds. |
| Decision | Accept, fix now, 2026-11-13. |

### MOD-168

**overallStatus is used only by its test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-DEAD |
| Note | Fixed in 91c492c, 2026-11-13. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-13 |
| Evidence | overviewParts.ts:32 exports overallStatus; its only caller is overviewParts.test.ts:114-117; Overview.tsx:114 uses overallLine. |
| Why it matters | A reader takes it for the Overview's status logic, and its test proves nothing the screen shows. |
| Suggestion | Delete it and its test lines. |
| Decision | Accept, fix now, 2026-11-13. |

### NAME-010

**The Uplink plugin id is held in a variable named gmail**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-NAME |
| Note | Fixed in chunk 35j, 2026-11-08. Deep review 2026-11-13: fixed in uplink/mod.rs, but takeout.rs:58 still names the Uplink id gmail. Fixed in 91c492c, 2026-11-13. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-08 |
| Evidence | let gmail = plugin().id; passed as the plugin id. |
| Why it matters | Gmail names the mail Uplink moves from, as NAME-009 kept it. |
| Suggestion | Rename it uplink. |
| Decision | Accept, fix now, 2026-11-13. |

### MOD-170

**The moved-from state is an empty string for "was kept by hand"**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-TYPES |
| Note | Fixed in 38h2: store.rs has WrittenUnder, mapped once at the column. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | `moved_from` holds three states in one Option<String>: None, Some("") for a letter written while kept by hand, and Some(law name). follow_move writes unwrap_or_default() and view.rs:544 turns "" into from_law None. |
| Why it matters | Two files must agree on a sentinel no type names, and migration 0007 has no comment. |
| Suggestion | Name the three states with a small enum mapped once in the store layer. |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-171

**Plain::parse repeats the rights-order check from Laws::parse**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 38h2: laws.rs check_rights serves both. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | laws.rs:189-195 and laws.rs:287-292 both build ids from rights, compare to RightId::ALL, and return the same message. |
| Why it matters | A fifth right needs two edits, and the two messages can drift. |
| Suggestion | One helper both call. |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-059

**requests/mod.rs is 783 lines, with types, storage, views, and the save file**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-SIZE |
| Note | Fixed in chunk 29's commit on downlink/chunk-29-ask-send, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. Back 2026-11-15: requests/mod.rs is 644 lines and view.rs 653, over 600, after 38h2's move work. Fixed in 38h2: moves.rs, files.rs, and rows.rs split out; mod.rs is 589 lines and view.rs 532. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-05 |
| Evidence | 595 lines of code before the inline tests at 596, and 783 in all. |
| Why it matters | Past the 600-line flag, and chunks 30 to 32 add to this module. |
| Suggestion | Split into `requests/store.rs` (the stored row and SQL) and `requests/view.rs` (RequestView and request). |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-070

**view::request and mark are over the function limit**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in f8bf0e1. Verified in the deep review of 2026-11-06. Back 2026-11-15: view::request is 120 lines, over 100, with 38h2's move note and by-hand follow. Fixed in 38h2: follow_of and move_note pulled out; request is 78 lines. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-05 |
| Evidence | `view.rs:343-482` `request` is 139 lines: load, template, letter and blanks (re-deriving blanks that `letter_ready` and `compose` also decide), ID reply, follow-up source, assembly. `mod.rs:226-339` `mark` is 113 lines with a 65-line guard-and-value match (`:250-315`). |
| Why it matters | Changing how blanks are counted or what a mark accepts means reading the whole function, and the blanks rule is in three places. |
| Suggestion | Split `request` into `letter_of(...)` and `id_reply_of(...)`. Move `mark`'s match into `mark_value(view, mark)`. |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-175

**SOON_SHOWN is exported but used only in its own file**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-DEAD |
| Note | Fixed in 38p: the export is dropped. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | overviewParts.ts:70 exports SOON_SHOWN; only lines 74-75 of the same file read it, and LateAndSoon.tsx and the test use soonShown. |
| Why it matters | The export suggests other code relies on the number when none does. |
| Suggestion | Drop the export. |
| Decision | Accept, fix now, 2026-11-15. |

### CMT-042

**The focusVisible cast in Select.close has no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-CMT |
| Note | Fixed in 38p: a comment says why. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | Select.tsx:78 calls focus({ focusVisible: false } as FocusOptions); the cast hides that focusVisible is not in the DOM types. |
| Why it matters | A reader cannot tell whether the cast is a workaround or a mistake, or when it can go. |
| Suggestion | Add a one-line comment saying why. |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-176

**The message-refused rule is written in Rust and again in TypeScript, and the UI never reads the backend's**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | 2026-11-15: the unread Tell.message_refused field is gone; run() checks with message_refused, the UI checks the unsaved draft. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | tell.rs message_refused and tellParts.ts:38 messageRefused hold the same four-way match and sentences; Tell.message_refused is not read by the UI, only by run() and a test. |
| Why it matters | A wording or blank-rule change needs two edits with nothing tying them. |
| Suggestion | Keep the TS check for the unsaved draft and drop the field, or pin the TS sentences to the backend's with a test. |
| Decision | Accept, fixed in 38j2, 2026-11-15 |

### MOD-177

**tell.rs is 617 lines before its tests**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-SIZE |
| Note | 2026-11-15: the send job moved to tell/send.rs (201 lines); tell/mod.rs is 465. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | Tests start at line 618; the file holds the Tell tab state and commands (1-460) and the send job (465-617). |
| Why it matters | Past the 600-line flag, with two jobs that share little. |
| Suggestion | Move the send job into tell/send.rs. |
| Decision | Accept, fixed in 38j2, 2026-11-15 |

### MOD-178

**moving/view.rs state grew to 110 lines with the re-pick block inline**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | 2026-11-15: copied_elsewhere_status() beside copy_status. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | A 16-line block (124-138) looks up the pick, calls copied_elsewhere, and builds an ItemStatus by hand, a third hand-built copy. |
| Why it matters | Over 100 lines, and the ItemStatus shape is written in three places. |
| Suggestion | Extract copied_elsewhere_status(ctx, picked) -> Option<ItemStatus> beside copy_status. |
| Decision | Accept, fixed in 38j2, 2026-11-15 |

### CMT-043

**Public functions with no comment above them**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | 2026-11-15: a purpose line on each of the four. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | imap.rs:369 count (edited here), takeout/filters.rs:188 is_system, takeout/contacts.rs:145 new, testdata live_states.rs:22 all. |
| Why it matters | Purpose is not stated at the definition. |
| Suggestion | Add a one-line purpose comment to each. |
| Decision | Accept, fixed in 38j2, 2026-11-15 |

### MOD-172

**ConnectForm is a 122-line component that writes the same field three times**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | 2026-11-15: 38j2 split ConnectForm into ConnectField and Approve; 95 lines, one field writer. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | ConnectForm.tsx:15-137 is 122 lines; Server, Sign in as, and App password each repeat label, TextField, and an onChange that sets the value then calls setRefused(null); the problem line, app-password button, and approval panel sit in the same body. |
| Why it matters | A fourth field, or a change to how a field clears the refusal, means three edits in one long body. |
| Suggestion | Pull out a small ConnectField (label, value, setter, reset) and move the approval Panel into its own part. |
| Decision | Fixed in 38j2, 2026-11-15 |

### MOD-182

**Two queries decide the same launch journey**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in 38i, 2026-11-15. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | `journey_place` (ORDER BY used DESC LIMIT 1, on) and `paused_journeys` both read journey_place JOIN plugin_state ordered by used; appState.tsx loads both into two refs. |
| Why it matters | Which journey comes first is decided twice; a change to the order or to what counts as on must be made in both. |
| Suggestion | Derive `journey_place` from `paused_journeys`: the first row whose state is On. |
| Decision | Accept, fix now, 2026-11-15. |

### CMT-044

**Two public scenario `all` functions have no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in 38i, 2026-11-15. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | `pub fn all()` in scenarios.rs, uplink/shared_states.rs:20, and app/states.rs:26 have no doc line. |
| Why it matters | The name does not say which scenarios each list holds. |
| Suggestion | One line on each saying which scenarios it lists. |
| Decision | Accept, fix now, 2026-11-15. |

### CMT-045

**seed_uplink's comment says it installs nothing it does**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | medium |
| Rule | CS-CMT |
| Note | Fixed in 38i, 2026-11-15. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | "Uplink installed elsewhere is seeded here" while seed_downlink installs Downlink itself. |
| Why it matters | The two seed functions differ, and the comment hides it. |
| Suggestion | Say Uplink is already installed, and the caller installs it. |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-183

**Resume resolves a plugin's name in two places**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in 38i, 2026-11-15. Verified by 38q's deep review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | `name` and `where` both do findPlugin(...)?.name ?? "this plugin". |
| Why it matters | The fallback wording is written twice. |
| Suggestion | One pluginName helper. |
| Decision | Accept, fix now, 2026-11-15. |

### TEST-032

**The unchecked-Move warning has no test on its true branch**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | medium |
| Rule | CS-TEST |
| Note | Fixed in 38j3: the_check_compares_the_saved_count_with_the_typed_one asserts Finish's move_checked open and after accept. 2026-11-15. Verified by 38i's light review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | `delete_knows_when_forwarding_is_on_and_move_is_not_checked` asserts `!move_checked` only, with nothing copied; never a settled check or an accepted difference (GM-23.11). |
| Why it matters | `move_checked` could be stuck at either value and the test would pass. |
| Suggestion | Add a case that settles the Move check, an accepted count difference included, and assert `move_checked` is true. |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-181

**Migration 0022's second statement is indented**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 38j3: indent removed, hash a5d9a180d3e81a24. 2026-11-15. Verified by 38i's light review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | The second ALTER TABLE line starts with four spaces; the file is hashed in migrations.rs. |
| Why it matters | A later tidy-up changes the released hash. |
| Suggestion | Fix the indent now, before release, and update the hash. |
| Decision | Accept, fix now, 2026-11-15. |

### MOD-180

**Finish's view builds the whole Move state to read one flag**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD, CS-LIST |
| Note | Fixed in 38j3: moving::view::is_checked reads only the check; state shares the_check. 2026-11-15. Verified by 38i's light review, 2026-11-15. |
| Found | 2026-11-15 |
| Evidence | `crate::moving::view::state(ctx, jobs)?.check_done` builds the archive summary, folders, review, copy view, and item statuses (moving/view.rs:68-165) to read one bool. |
| Why it matters | Every Finish read runs the full Move read, and Finish now depends on how Move builds its page. |
| Suggestion | Expose a small `moving::check_done(ctx, jobs)` that computes only what check_done needs. |
| Decision | Accept, fix now, 2026-11-15. |

### TEST-031

**A scan-class test restates the spec's values in the test**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Info |
| Confidence | Low |
| Rule | CS-TEST |
| Found | 2026-11-15 |
| Evidence | organizations/tests.rs:89-219: the doc comment says values are restated here; the table retypes the headers and expected rows of discover.md's scan-message and formats.md's classes. |
| Why it matters | A retyped copy can drift from the spec without a check noticing. |
| Suggestion | Read the class values from a tools/testdata fixture where one exists; else record in the comment why the plugin crate keeps its copy. |
| Decision | Reject: the plugin crate cannot read the generator; values restated is the plugin's pattern, 2026-11-15. |

### MOD-166

**Downlink's export helper sits in the Requests page folder while a shared part imports it**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 91c492c, 2026-11-13. Seen fixed by the light run at 9931fcef plus 38h2, 2026-11-15. |
| Found | 2026-11-13 |
| Evidence | parts/RemoveDialog.tsx:6 imports ../pages/requests/exportRequests.ts; RemoveDialog is used by prepare/Companies.tsx:8 and requests/RequestPanel.tsx:8. |
| Why it matters | A shared part depends on a page, and the next shared part will copy the pattern. |
| Suggestion | Move exportRequests.ts into src/parts/ or text/. |
| Decision | Accept, fix now, 2026-11-13. |

### MOD-169

**The file name of a picked path is worked out twice**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 91c492c, 2026-11-13. Seen fixed by the light run at 9931fcef plus 38h2, 2026-11-15. |
| Found | 2026-11-13 |
| Evidence | DataDialogs.tsx:144 and downlink exportRequests.ts:14 both do path.split(/[\\/]/).pop() ?? path. |
| Why it matters | Every save or pick that reports a name will copy it. |
| Suggestion | Export it from plugin-client's desktop.ts beside pickFile and pickSaveTarget. |
| Decision | Accept, fix now, 2026-11-13. |

### ERR-060

**The app database lock is held across a folder listing when a picked file is read or noted**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATE |
| Note | Fixed in 91c492c, 2026-11-13. Seen fixed by the light run at 9931fcef plus 38h2, 2026-11-15. |
| Found | 2026-11-13 |
| Evidence | FileStore::info holds the app_db guard from :31 through parts_of (read_dir, :328) and describe; open (:47-55) drops it first; Core::note_file (:391-392) runs metadata, canonicalize, parts_of, describe under the lock (:232-249); job progress and the pause check need the same lock. |
| Why it matters | A large or slow folder stalls every command and the running job while it is listed. |
| Suggestion | Read the path under the lock and drop it before disk work; in note_file lock only for the INSERT. |
| Decision | Accept, fix now, 2026-11-13. |

### ERR-061

**FileSecrets reads without the lock its writes take**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-STATE |
| Note | Fixed in 91c492c, 2026-11-13. Seen fixed by the light run at 9931fcef plus 38h2, 2026-11-15. |
| Found | 2026-11-13 |
| Evidence | get (secrets.rs:146-148) reads with no lock; change (:129-137) holds self.lock and rewrites the file with std::fs::write (truncate, then write). Debug-only test secrets store. |
| Why it matters | A read mid-write gets a JSON error, so a test sign-in reads as failed: a flaky test state. |
| Suggestion | Take self.lock in get, or write to a temp file and rename it. |
| Decision | Accept, fix now, 2026-11-13. |

### SEC-085

**gitleaks reports the synthetic stand-in passwords in eight records, with no allowlist**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | SEC-SECRET |
| Note | Fixed in 91c492c, 2026-11-13. Seen fixed by the light run at 9931fcef plus 38h2, 2026-11-15. |
| Found | 2026-11-13 |
| Evidence | gitleaks.json has 8 generic-api-key records: the AUTH PLAIN token at stand_in/mailbox/tests.rs:151 (decodes to a DLPH-D39-CANARY password), shared/stand-ins.md:13, and six imapgate-*.json fixtures at line 6 with DLPH-D28-CANARY-APPPW-1. All are canaries for loopback stand-ins. No .gitleaksignore at the root. |
| Why it matters | Eight noise records every scan make a real secret committed later easier to miss. |
| Suggestion | Add a gitleaks allowlist for DLPH-*-CANARY-* values or these paths, and build the test token at run time. |
| Decision | Accept, fix now, 2026-11-13. |

### MOD-098

**Text buttons are drawn in nine page stylesheets beside the ui-kit's text Button**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-SHARE |
| Note | Fixed in chunk 36c. 2026-11-08, 35j deep review: one restyle is left, .inlineLink in MoveSteps.module.css on the ui-kit text Button at Copy.tsx and Followup.tsx. Fixed in chunk 35j, 2026-11-08. Deep review 2026-11-13: confirmed gone. |
| Found | 2026-11-08 |
| Evidence | Button's `.text` (Button.module.css:102) is copied as page classes: GuideEditor `.add`, Checklist `.addLink`, Downlink Requests `.link`, Companies `.link`, Downlink Overview `.link`, TellContacts `.link`, Finish `.link`, Prepare `.forget`, and MoveSteps `.inlineLink` (underlined). Quiet frameless copies: GuideEditor `.quiet`, `.cross`, `.removeSource`, Checklist `.cancel`. |
| Why it matters | A look reaches the Button's tokens, not these copies, and they have no frame, so the controls check cannot catch them. |
| Suggestion | Use `Button variant="text"`, with an icon slot and a quiet frameless variant if needed, and remove the page classes. Let the controls check flag a button class that resets its border and sets a pointer. |
| Decision | Accept, fix now, 2026-11-08. |

### CMT-036

**project-structure.md lists tools/ai and tools/git, which are gone**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-12: fixed in Step 6 (app/structure-finish). Deep review 2026-11-13: confirmed gone. |
| Found | 2026-11-12 |
| Evidence | Lines 50 and 52 list ai/ and git/; tools/ holds design, release, and testdata since 041d46f. |
| Why it matters | The structure doc is the layout's reference. |
| Suggestion | Drop the two lines. |
| Decision | Accepted, fix in Step 6, 2026-11-12 |

### CMT-027

**Both e2e-tester agents point at the deleted app-testing skill**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in K3e2 before its commit: both agents name docs/app/app-testing.md. Deep review 2026-11-13: confirmed gone. |
| Found | 2026-11-09 |
| Evidence | Both say "Section 2 of `.claude/skills/app-testing/SKILL.md`, for the commands"; K3e2 deletes that file. |
| Why it matters | The blind tester is told to read a file that no longer exists. |
| Suggestion | Point both at docs/app/app-testing.md. |
| Decision | Accept, fix now, 2026-11-09. |

### MOD-132

**release.commands repeat the paths the pnpm release scripts hold**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in K3g before its commit: release.commands call the pnpm scripts. Deep review 2026-11-13: confirmed gone. |
| Found | 2026-11-09 |
| Evidence | release.commands next, check, set, and verify call tools/release/preflight.mjs and version.mjs directly; package.json's release:check and release:version call the same scripts, and pnpm check and the runbook still use those scripts. |
| Why it matters | A moved script must be changed in two places. |
| Suggestion | Point release.commands at the pnpm scripts (pnpm -s release:check next, and so on), so package.json alone holds each path. |
| Decision | Accept, fix now, 2026-11-09. |

### MOD-123

**Freeorbit's config lists the deleted code-reviewer agent as a loose doc**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-DEAD |
| Note | Fixed in K3b before its commit (kit v0.4.1). Deep review 2026-11-13: confirmed gone. |
| Found | 2026-11-08 at ed13b03 |
| Evidence | .workflow/config.json lists .claude/agents/code-reviewer.md under docs.loose; this change deletes that file. |
| Why it matters | A stale exemption, and a recreated file there would skip the doc checks. |
| Suggestion | Remove the entry. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-112

**stand_in.rs is 630 lines above its tests, and the scanner does not list tools/**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-SIZE |
| Note | Fixed in chunk 35j, 2026-11-08. Deep review 2026-11-13: confirmed gone. |
| Found | 2026-11-08 |
| Evidence | 727 lines, tests from 631, holding model and runner files, the slow IMAP pass-through, scripts, HTTP and the tool server, the update feed and test-env, and the unit lifecycle. structure.txt lists no file under tools/. |
| Why it matters | Each stand-in chunk added to this one file, and the scan does not report it. |
| Suggestion | Make a stand_in/ folder (script, server, files, slow_imap), and check whether the structure scan skips tools/. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-117

**stand_in.rs repeats its own file names and its CLI check**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 35j, 2026-11-08. Deep review 2026-11-13: confirmed gone. |
| Found | 2026-11-08 |
| Evidence | catalog_json names held.gguf, local.gguf, and runner.tar.gz, and serve_model_file matches them again; start() computes cli and then repeats the file_stem test. |
| Why it matters | A name changed in one place serves a 404 for a file its own catalog lists. |
| Suggestion | One table of files that both read, and reuse cli. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-118

**The scenario test helper is copied into eight test modules**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 35j, 2026-11-08. Deep review 2026-11-13: confirmed gone. |
| Found | 2026-11-08 |
| Evidence | fn build(name) -> (TempDir, Core) is in scenarios.rs, uplink/scenarios.rs, frame_states.rs, mail_server_states.rs, journey_states.rs, downlink/scenarios.rs, and likely takeout.rs and scan_mailbox.rs; scenarios::find already finds one by name. |
| Why it matters | Each new state file copies it again. |
| Suggestion | One #[cfg(test)] pub fn build in scenarios.rs on find, used by each module. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-163

**A narrow-width rule in Requests.module.css can never match**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Note | The rule moved to Send.module.css as .way > .wayText inside the 800px container query, and the dead rule left Requests.module.css. Checked at a 470px page: the address keeps 195px and Open as a draft wraps under it (46px before). Deep review 2026-11-13: confirmed gone. |
| Found | 2026-11-12 |
| Evidence | `@container (max-width: 800px) { .way > .grow { min-width: 160px; } }`, but `.way` is defined only in send/Send.module.css and Ways.tsx:17 takes `stepStyles.way`, so the hashed class matches nothing. Left behind by the MOD-106 split (rule from #51). |
| Why it matters | At narrow width the address shrinks to nothing (`.grow` is `min-width: 0`) instead of the buttons wrapping under it, and the stylesheet misleads the next reader. |
| Suggestion | Move the rule into send/Send.module.css with a class of its own there (a local `.grow` used in WayRow, or `.way > :nth-child(2)`), and check it in the app at narrow width. |
| Decision | Accepted, fix in its own session, 2026-11-12 |

### MOD-150

**lib.rs still holds the picked-file, hidden-help, and job methods**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-12: the file, help, and job methods are impl Core blocks in plugin_host/files.rs, plugin_host/help.rs, and jobs/control.rs; jobs.rs is now jobs/mod.rs; lib.rs is 320 lines. Deep review 2026-11-13: confirmed gone. |
| Found | 2026-11-12 |
| Evidence | impl Core wrappers for files:: (note_file, note_save_target, approve_host, save_target, forget_file), help:: (hidden_help, set_help_hidden), and jobs:: sit in lib.rs (546 lines) while journey, handover, lifecycle, ticks, backup, updates, and ai/ carry their own impl Core. |
| Why it matters | Half of a plugin_host feature is in lib.rs, and the next one has two patterns to copy. |
| Suggestion | Move files and help methods into impl Core blocks in plugin_host/files.rs and help.rs, and the job methods beside jobs.rs. |
| Decision | Accepted, fix in its own session, 2026-11-12 |

### TEST-029

**The screen review's overview entry still points at the old flat path**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-TEST |
| Note | 2026-11-12: fixed in Step 6 (app/structure-finish). |
| Found | 2026-11-12 |
| Evidence | entriesOf returns pages/Overview.tsx; since D-APP-038 it is pages/overview/Overview.tsx, so entriesOf("uplink\|overview") is []. No entriesOf test for an overview place (only placeOf at screen-scope.test.mjs:87). |
| Why it matters | Overview screens reach no files of their own, so a change to a file they share can leave them off both review lists. |
| Suggestion | Use the pages/${part}/ prefix for overview too, and add an entriesOf test on the real layout. |
| Decision | Accepted, fix in Step 6, 2026-11-12 |

### MOD-152

**Dead classes in five page stylesheets**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Note | 2026-11-12: fixed in Step 6 (app/structure-finish). |
| Found | 2026-11-12 |
| Evidence | No styles.<name> use: downlink requests/Requests.module.css .question .lead .inset .letterHead .link .listRow .way; uplink move/MoveSteps.module.css .form .formLabel .formWide .input (a framed input); desktop routes/catalog/Catalog.module.css .choiceTitle .installedNote; uplink accounts OpenService .taskGuide, ScanTab .listTitle, guide/GuideEditor .taskName .add. |
| Why it matters | A reader or the controls check takes them as live; .input is a framed control outside the ui-kit. |
| Suggestion | Delete them, rechecking each by grep. |
| Decision | Accepted, fix in Step 6, 2026-11-12 |

### MOD-151

**Pieces several pages share sit in one page's folder**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-12: fixed in Step 6 (app/structure-finish). |
| Found | 2026-11-12 |
| Evidence | Shell.tsx:9 and first-run/FirstRun.tsx:8 import from routes/settings/DataDialogs.tsx; uplink move/Move.tsx:23 imports firstWaitingStep from overview/overviewParts.ts:252 though it uses only moveSteps; downlink pages/records/ is not a journey part and holds RemoveDialog and exportRequests used by prepare/ and requests/. |
| Why it matters | Shared pieces live where only one page would look, and the next plugin copies the exception. |
| Suggestion | Move firstWaitingStep into move/moveSteps.ts, Downlink records/ into parts/ and text/, and DataDialogs into a desktop parts/. |
| Decision | Accepted, fix in Step 6, 2026-11-12 |

### CMT-037

**Two public constructors and a public method in core have no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-12: fixed in Step 6 (app/structure-finish). |
| Found | 2026-11-12 |
| Evidence | FileSecrets::new (secrets.rs:107), TestFolderSecrets::new (:219, hashes the data folder into a prefix), Core::jobs (lib.rs:331). |
| Why it matters | TestFolderSecrets::new does work its name hides. |
| Suggestion | One-line comments. |
| Decision | Accepted, fix in Step 6, 2026-11-12 |

### ERR-057

**Reading a picked file's siblings can show raw OS error text**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ERR |
| Note | 2026-11-12: fixed in Step 6 (app/structure-finish). |
| Found | 2026-11-12 |
| Evidence | parts_of maps read_dir and entry errors with e.to_string(); callers at :39, :56, :245 wrap it in PluginError::Other, so the user can see "Permission denied (os error 13)". |
| Why it matters | A folder the app cannot list gives a library string, not a sentence that says what to do. |
| Suggestion | Map both to one sentence that says what to do. |
| Decision | Accepted, fix in Step 6, 2026-11-12 |

### ERR-056

**check_migration_order is public and returns a bare String**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-ERR |
| Note | 2026-11-11: fixed in Step 2 (app/mod-rs). 2026-11-12: deep review confirmed fixed. |
| Found | 2026-11-11 |
| Evidence | pub fn check_migration_order(..) -> Result<(), String>; its only callers are write_migrations (lib.rs:28) and its tests. |
| Why it matters | The local CS-ERR rule asks a public function for the crate's error type; this one needs no public use. |
| Suggestion | Make it private. |
| Decision | Accepted, fixed in Step 2, 2026-11-11 |

### CMT-035

**Three public constructors and one id have no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-11: fixed in Step 2 (app/mod-rs). 2026-11-12: deep review confirmed fixed. |
| Found | 2026-11-11 |
| Evidence | HeaderScan::new (mbox/mod.rs:33), MboxScan::new(reader, skip) (:73), App::new (plugins/uplink/tools/catalog/src/tui/app/mod.rs:132); MoveItem::id (moving/mod.rs:45) is borderline as a plain getter. |
| Why it matters | A public function says what it is for; skip on MboxScan::new is not plain from its name. |
| Suggestion | Add one-line comments. |
| Decision | Accepted, fixed in Step 2, 2026-11-11 |

### SEC-018

**A tool server's JSON reply has no size limit**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-PARSE |
| Note | 2026-11-02: rmcp reads a JSON reply itself and has no hook for a limit, so the fix needs a client of our own. The comment at `:31` now says what is and is not bounded. 2026-11-11: basis changed, rmcp 3.9.0 fixes RUSTSEC-2026-0462; tracked with the new DEP finding. 2026-11-11: closed with DEP-016. rmcp 3.9.0 caps a plain JSON reply, which was the reason no fix existed. 2026-11-12: closed with DEP-016; rmcp 3.9.0 caps JSON replies at 16 MiB. |
| Found | 2026-11-02 at a1a622a |
| Evidence | `crates/core/src/ai/tool_server.rs:165-170` joins every content block, and `:126-132` cuts to `MAX_RESULT_CHARS` only after. An SSE reply is one event, held to 4 MB by `MAX_EVENT_BYTES`. A reply sent as `application/json` has no cap: rmcp 3.8.0 reads it with `response.bytes()` and no length check, and the client at `:72-77` sets no body limit. Only the 60 s `CALL_LIMIT` and 10 s `LIST_LIMIT` bound it. The comment at `:31` holds only for SSE. |
| Why it matters | A misbehaving server the user connected can make the app hold a reply of any size until the time limit. Reach is small, since the server is on the user's network or https. |
| Suggestion | Add a limit at the transport, such as a capped client or a size check before parsing. Joining as you go would remove only the second copy. |
| Decision | Accepted risk: the server is one the user connected, and the fix would need a client of our own, 2026-11-02. |

### DEP-016

**rmcp 3.8.0 buffers an unbounded JSON reply (RUSTSEC-2026-0462); 3.9.0 fixes it**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-PARSE |
| Note | Folds in SEC-018's changed basis. 2026-11-11: rmcp 3.9.0 holds a JSON reply to 16 MiB and an error to 64 KiB; the comment at tool_server.rs:29-30 says so. Closes SEC-018 with it. 2026-11-12: deep review confirmed fixed (libsqlite3-sys 0.39.1, rmcp 3.9.0). |
| Found | 2026-11-11 |
| Evidence | deny-advisories.txt:344; Cargo.lock has rmcp 3.8.0 with transport-streamable-http-client-reqwest. Only time bounds a reply: connect 10 s (tool_server.rs:74), each call 60 s (:151), the client a connect timeout only (net.rs:52). |
| Why it matters | A connected tool server can stream an endless body, even before initialize completes, and exhaust memory. SEC-018 accepted this because no fix existed; one does now. |
| Suggestion | Bump rmcp to 3.9.0, change the comment at tool_server.rs:29-30, and close SEC-018 with this. |
| Decision | Accepted, fix in its own session apart from the structure moves, 2026-11-11 |

### DEP-015

**libsqlite3-sys 0.38.2 bundles SQLite before 3.54.0 (RUSTSEC-2026-0459)**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-SUPPLY |
| Note | 2026-11-11: restore skips any *.sqlite-wal, -shm, or -journal entry at unpack (backup.rs), with a test that plants each. rusqlite moves to 0.41.1 with rusqlite_migration 2.7.0, so libsqlite3-sys 0.39.1 bundles SQLite 3.54.1. 0.42 was not used: rusqlite_migration 2.7 needs rusqlite ^0.41. 2026-11-12: deep review confirmed fixed (libsqlite3-sys 0.39.1, rmcp 3.9.0). |
| Found | 2026-11-11 |
| Evidence | deny-advisories.txt:102; Cargo.lock has libsqlite3-sys 0.38.2 under rusqlite 0.40.2 (bundled). Restore lets any app.sqlite-* name through the unpack filter (copy.rs:28, backup.rs:212-221), and check_versions (backup.rs:92) opens the unpacked app.sqlite beside it. |
| Why it matters | A database opened beside a -wal of another page size can return stale memory bytes; a crafted backup is the one route, and it is age-encrypted with the user's passphrase. |
| Suggestion | Drop journal files (app.sqlite-wal, -shm) at unpack, or move rusqlite to 0.42 with rusqlite_migration 2.7 (2.6 needs rusqlite ^0.40). |
| Decision | Accepted, fix in its own session apart from the structure moves, 2026-11-11 |

### MOD-145

**An area id that prefixes another could mix their frames**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Low |
| Confidence | Low |
| Rule | CS-MOD |
| Note | Area ids are lowercase words joined by hyphens, checked at init, so one cannot hold a slash. |
| Found | 2026-11-10 |
| Evidence | startsWith(top + '/') with ids like app and app/sub. |
| Why it matters | Frames from two areas could mix. |
| Suggestion | Guard the prefix. |
| Decision | rejected 2026-11-10 (Ken) |

### STD-013

**The question-pictures port is fixed at 8765 with no conflict handling**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Info |
| Confidence | Low |
| Rule | CS-MOD |
| Note | Left as is: one fixed port is enough for one project's sheets. |
| Found | 2026-11-10 |
| Evidence | Another server on 8765 would block it. |
| Why it matters | The sheet would not open. |
| Suggestion | Make the port a setting. |
| Decision | rejected 2026-11-10 (Ken) |

### DEP-014

**workflow-init runs the kit from a tag, which can move**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Info |
| Confidence | Medium |
| Rule | SEC-SUPPLY |
| Note | Kit tags are never moved, the same as every pin in package.json and the plugin settings. |
| Found | 2026-11-09 |
| Evidence | npx --package git+...#<tag>. |
| Why it matters | A moved tag would run other code. |
| Suggestion | Pin by commit hash. |
| Decision | rejected 2026-11-09 (Ken) |

### MOD-140

**The kit's AGENTS.md data slot has no closing marker**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Medium |
| Confidence | Low |
| Rule | CS-MOD |
| Note | A kit doc carries only the opening wf:local line by design; sync writes the closing one. |
| Found | 2026-11-09 |
| Evidence | Only <!-- wf:local data --> is in the template. |
| Why it matters | A sync might garble the part. |
| Suggestion | Close the slot. |
| Decision | rejected 2026-11-09 (Ken) |

### DEP-013

**Freeorbit still pinned kit v0.19.0 while its scripts call v0.20.0's commands**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-DEP |
| Note | The pin moves to v0.20.0 in Freeorbit's PR, after the kit tag, as in every chunk. |
| Found | 2026-11-09 |
| Evidence | The pin was #v0.19.0 in the reviewed diff. |
| Why it matters | prepare and check would call commands 0.19.0 does not have. |
| Suggestion | Bump the pin before the merge. |
| Decision | rejected 2026-11-09 (Ken) |

### ERR-031

**The threat-model check reads Done as stepWords[0]**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Low |
| Confidence | Low |
| Rule | CS-STATUS |
| Note | stepWords[0] is Done by default and by rule; buildOrder.done is the done file's path, not a word. |
| Found | 2026-11-09 |
| Evidence | startsWith(stepWords[0]). |
| Why it matters | Wrong if the first word is not the done word. |
| Suggestion | Use another key. |
| Decision | rejected 2026-11-09 (Ken) |

### MOD-127

**Freeorbit's config lists the moved design-test-data skill as a loose doc**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-DEAD |
| Note | Fixed in K3d before its commit (kit v0.6.1 for NAME-011). Verified in the K3e3 light run (2026-11-09). |
| Found | 2026-11-09 at 7da5ea4 |
| Evidence | docs.loose lists .claude/skills/design-test-data/SKILL.md, which this change deletes; the skill now ships from the kit's testdata plugin. |
| Why it matters | Dead config that doc:facts growth reports on every run. |
| Suggestion | Remove the entry. |
| Decision | Accept, fix now, 2026-11-09. |

### MOD-130

**docs.loose still lists the deleted app-testing SKILL.md**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Note | Fixed in K3e2 before its commit. Verified in the K3e3 light run (2026-11-09). |
| Found | 2026-11-09 |
| Evidence | `.claude/skills/app-testing/SKILL.md` is under docs.loose; K3e2 deletes the file. |
| Why it matters | The docs check carries an entry for a doc that does not exist, as MOD-123 and MOD-127 did. |
| Suggestion | Remove the line. |
| Decision | Accept, fix now, 2026-11-09. |

### STD-012

**No boundary row for the test driver's inspector and /tmp state**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Info |
| Confidence | medium |
| Rule | none (proposes a test-driver rule) |
| Found | 2026-11-09 |
| Evidence | The kit driver opens an unauthenticated WebKit inspector on 127.0.0.1:9333+N and keeps state under fixed /tmp/<name>-agent paths, made without a mode or symlink check and removed with rmSync force. The threat model lists another account on the computer, but no boundary row or out-of-scope line covers the dev and test driver. |
| Why it matters | On a shared machine another account could script the test window or plant a symlink at the state path. Debug build, synthetic data, 15-minute life. |
| Suggestion | Create the state folder 0700 and refuse a symlink (or use XDG_RUNTIME_DIR) in the kit, and add a threat-model line that the test driver assumes a single-user machine. |
| Decision | Accept risk: single-user machine; out-of-scope line in the threat model, 2026-11-09. |

### SEC-061

**The release job installs the kit it never uses, and keeps the deploy key through signing**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Low |
| Confidence | High |
| Rule | SEC-SUPPLY |
| Note | Verify downgraded it from Medium to Low: the kit has no lifecycle scripts or dependencies at the pinned commit. Fixed in K1 before its commit: the kit is optional and the deploy-key steps are gone from build.yml and release.yml. Was fixed by making the kit optional; superseded the same day when the repo went public. |
| Found | 2026-11-08 at ae44f19 |
| Evidence | release.yml:54-65 writes the kit deploy key and sets core.sshCommand and url.insteadOf globally, then runs pnpm install, which fetches freeorbit-workflow (pnpm-lock.yaml pins 1445550a). Nothing in release.yml calls wf. The Sign step (100-111) gets TAURI_SIGNING_PRIVATE_KEY with the key and config still in place. At the pinned commit the kit has no install scripts and no dependencies, so no kit code runs today. |
| Why it matters | The signing key is the asset whose loss signs anyone's code. A later kit commit that adds an install script or dependency would run in this job with less review than release.yml itself gets. |
| Suggestion | Leave the kit out of the release job's install and drop its deploy-key step, or at least remove the key and git config before Sign. |
| Decision | Accept risk: Ken made the kit repo public for simplicity, so the release job installs it again; at the pinned commit it has no install scripts or dependencies, 2026-11-08. |

### SEC-062

**The Claude plugin pin is a tag, while the lockfile pins a commit**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Info |
| Confidence | High |
| Rule | SEC-SUPPLY |
| Note | Conflicts with decision 2026-11-08 (pinned to a tag so every machine is on one version). Verify downgraded it from Low to Info. |
| Found | 2026-11-08 at ae44f19 |
| Evidence | .claude/settings.json pins the freeorbit-workflow marketplace with "ref": "v0.1.0"; pnpm-lock.yaml pins the same kit to commit 1445550a. A git tag can be moved. |
| Why it matters | The plugin's skills load into each developer's session. Only someone with write access to the kit repo could move the tag. |
| Suggestion | Use the commit SHA as ref if the marketplace allows it, kept equal to the lockfile commit. |
| Decision | Accept risk: keep the tag, as decided, 2026-11-08. |

### MOD-097

**The controls check can no longer see a framed control**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-SHARE |
| Note | Verify downgraded it from Medium, as no missed control was named. Fixed in chunk 36b. Verified in the 35j deep review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | `controls.mjs:78` counts a frame only for a literal `border: 1px`. Chunk 36a moved every border onto `var(--border-width…)`, and the tests use only literal `1px`. No missed control was found yet. |
| Why it matters | The code half of `pnpm design:controls` now passes whatever a page draws, so CS-SHARE's check is silently gone. |
| Suggestion | Count a `var(--border-width…)` border as a frame, and add a test in the token form. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-109

**Copy to the clipboard is written twice**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Verify downgraded it from Low: the overlap is three lines. Fixed in chunk 36b. Verified in the 35j deep review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | useTell.ts:105-113 and copy.ts:5-11 each wrap navigator.clipboard.writeText in a try; they differ in what they return. |
| Why it matters | A small shared helper kept in two plugins. |
| Suggestion | Put copyText in plugin-client's desktop.ts, and have both use it. |
| Decision | Accept, fix now, 2026-11-08. |

### NAME-009

**GmailServiceAdded names an Uplink checklist result after Gmail**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-NAME |
| Note | Verify downgraded it from Low. Fixed in chunk 36b. Verified in the 35j deep review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | `pub struct GmailServiceAdded` (accounts.rs:98) is returned by uplink_add_service and reaches bindings.ts and Checklist.tsx. The word list says Gmail is only the mail Uplink moves from. |
| Why it matters | The name gives Gmail the second meaning NAME-005 removed. |
| Suggestion | Rename it ServiceAdded. |
| Decision | Accept, fix now, 2026-11-08. |

### CMT-023

**Two comments sit on the wrong piece**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in chunk 36b. Verified in the 35j deep review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | moveNotes.ts:78-79 stacks two doc comments above copyMatches; the first belongs to copyResult (:84). GuideEditor.tsx:330 "One section's fields in the editor." sits on type SectionUpdate, a callback type. |
| Why it matters | Readers and tooling attach each comment to the wrong item. |
| Suggestion | Move line 78 above copyResult, and reword line 330 to "How a section editor changes its section." |
| Decision | Accept, fix now, 2026-11-08. |

### TEST-009

**Two Downlink UI rules have no test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-TEST |
| Note | Fixed in chunk 36b. Verified in the 35j deep review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | LetterStep.tsx:17-22 blanksLine builds a sentence with its own plural rules; RequestPanel.tsx:48-58 decides which stages can be clicked and where each leads (pathTarget). Neither is in path.test.ts or any test. |
| Why it matters | CS-TEST counts UI logic with no test as a gap. |
| Suggestion | Move blanksLine and pathTarget into path.ts or letterLines.ts, with tests. |
| Decision | Accept, fix now, 2026-11-08. |

### UI-012

**The Catalog's Coming later rows name no chunk**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-STATUS |
| Note | Fixed in chunk 36b. Verified in the 35j deep review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | Catalog.tsx:15-19 LATER shows Leave Google Drive and Leave Google Photos, "Not built yet.", with a comment that names no chunk or decision. |
| Why it matters | CS-STATUS asks that a placeholder have a comment and a chunk. |
| Suggestion | Name the open question in the comment, or drop the rows from the frame and the screen. |
| Decision | Accept, point the comment at an open question for later plugins, 2026-11-08. |

### MOD-099

**The progress bar is drawn five ways, with no ui-kit piece**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | Medium |
| Rule | CS-SHARE |
| Note | Fixed in chunk 36c. Verified in the 35j deep review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | design-system.md lists Progress as a piece, but the ui-kit has none. Copies: Shell `.bar`, Uplink Overview `.track`, ChecklistControls `.bar`, MoveSteps `.track`, Settings `.progress`. Only AssistantGroup.tsx:61 sets role=progressbar. |
| Why it matters | A look must restyle five sheets, and most bars are not read out as progress. |
| Suggestion | Add a ui-kit Progress (value, max, tone, label) and use it at all five. |
| Decision | Accept, fix in chunk 36c, 2026-11-08. |

### MOD-100

**Requests draws its own list rows and group heads**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-SHARE |
| Note | Fixed in chunk 36c. Verified in the 35j deep review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | Requests.tsx:106-133 hand-writes a collapsing group head and `<button role="option">` rows (.listRow, .listRowOpen), where Checklist.tsx:302 uses `SelectableRow flat`. Checklist.tsx:289-295 draws the group head a second way. |
| Why it matters | Row lists are the ui-kit's (CS-SHARE). Uplink's and Downlink's selected rows can drift, and a third list would copy one. |
| Suggestion | Use `SelectableRow flat` in Requests, and add a collapsible group piece used by both lists. |
| Decision | Accept, fix in chunk 36c, 2026-11-08. |

### SEC-059

**The debug bindings export drafts in the shared temp folder under a guessable name**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | SEC-STORE |
| Note | Verify downgraded it from Low to Info. Fixed in chunk 35f: the draft is written in a new 0700 folder. Verified in the 35j deep review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | A debug build's export_bindings writes std::env::temp_dir()/freeorbit-bindings-<pid>.ts (line 205), exports to it (207), reads it back (213), and deletes it (214). run() calls it only under #[cfg(debug_assertions)] (224-225). |
| Why it matters | The file is generated type definitions, not user data. macOS and Windows temp folders are per user, and Linux's protected_symlinks and protected_regular block a planted link or file in /tmp by default. What is left is a race to swap the text between write and read, on a shared developer machine with those settings off. |
| Suggestion | Draft in a private folder, such as tempfile::tempdir() or one under target/, or export to memory and compare. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-104

**Requests is 150 lines and RequestPanel 140**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | Fixed in chunk 36c. Verified in the 35f light review: the mixed logic is gone, and what is left just over 100 lines is mostly JSX, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | Requests.tsx:17-167 holds loading, export, the list head, and the inline rows. RequestPanel.tsx:93-233 holds the load, the topic clear, the title row, and a six-way ternary for the step (:176-211). |
| Why it matters | Each body mixes loading, state, and every branch. |
| Suggestion | A RequestList (with the group piece), a RequestTitle, and a StageStep. |
| Decision | Accept, fix in chunk 36c, 2026-11-08. |

### MOD-103

**Checklist is 158 lines**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | Fixed in chunk 36c. Verified in the 35f light review: the mixed logic is gone, and what is left just over 100 lines is mostly JSX, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | Checklist.tsx:14-172: props, filter and selection state with two effects (:41-64), three handlers (:66-91), the list-detail render, and the remove dialog (:150-169). |
| Why it matters | Changing the dialog or the filters means reading the whole body. |
| Suggestion | Move :41-91 into a useChecklistView hook, and the dialog into RemoveServiceDialog. |
| Decision | Accept, fix in chunk 36c, 2026-11-08. |

### MOD-102

**Catalog is 174 lines, and five handlers repeat one shape**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | Fixed in chunk 36c. Verified in the 35f light review: the mixed logic is gone, and what is left just over 100 lines is mostly JSX, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | Catalog.tsx:34-208; install, setEnabled, acceptLines, uninstall, and deleteData (:84-107) each check the selection, then run one command. |
| Why it matters | A new plugin action adds another copy, and a reader holds the state and the render together. |
| Suggestion | Move the state and actions into useCatalogActions(selected). |
| Decision | Accept, fix in chunk 36c, 2026-11-08. |

### MOD-101

**LetterStep is 188 lines and holds the letter-keeping logic**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | Fixed in chunk 36c. Verified in the 35f light review: the mixed logic is gone, and what is left just over 100 lines is mostly JSX, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | LetterStep.tsx:25-213 holds the keeping logic (:43-79, refs, a debounce, the keep on unmount), handlers, the help and details form, the reword view, the text area, and the footer. |
| Why it matters | Changing the footer or the reword view means holding the keeping logic too. |
| Suggestion | Move :43-79 into a useKeptLetter hook beside keepLetter.ts, and the footer into LetterActions. |
| Decision | Accept, fix in chunk 36c, 2026-11-08. |

### MOD-108

**Uplink accounts/ has 14 code files in two groups**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FOLDER |
| Note | Fixed in chunk 36c, as its own move commit. Verified in the 35f light review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | The checklist files (Checklist, ChecklistControls, checklistRows, useChecklistActions) and the guide files (ServiceGuide, GuideEditor, fromMail, tabLabels, webAddress) sit together; tell/ is already a subfolder. |
| Why it matters | Four files share a prefix, and CS-FOLDER groups three or more. |
| Suggestion | Move them to accounts/checklist/ and accounts/guide/, as their own commit. |
| Decision | Accept, fix in chunk 36c, 2026-11-08. |

### MOD-107

**The letter step's files sit loose in requests/**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FOLDER |
| Note | Fixed in chunk 36c, as its own move commit. Verified in the 35f light review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | requests/ has about 15 code files; LetterStep, DetailsForm, keepLetter with its test, RewordChoice, useReword, and reword with its test belong together, beside wait/, send/, and follow/. |
| Why it matters | A reader cannot tell the letter step's pieces from the list and the panel. |
| Suggestion | Move them into requests/letter/, as their own commit. |
| Decision | Accept, fix in chunk 36c, 2026-11-08. |

### MOD-106

**Requests.module.css is 696 lines for 21 components in four folders**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-SIZE |
| Note | Fixed in chunk 36c. Verified in the 35f light review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | The stylesheet has 112 top-level classes and is imported from requests/, wait/, send/, and follow/. |
| Why it matters | A change to one Wait box means searching one large sheet. |
| Suggestion | Give wait/, send/, and follow/ their own stylesheets. |
| Decision | Accept, fix in chunk 36c, 2026-11-08. |

### MOD-105

**moving::view::state is 132 lines and queries Takeout's table itself**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | Fixed in chunk 36c. Verified in the 35f light review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | view.rs:21-153 runs its own `SELECT name, events FROM takeout_calendar` (:41) beside a call to takeout's `load_folder_sets` (:40); takeout.rs owns the table. |
| Why it matters | Two modules to keep in step when the table changes, as MOD-092 fixed for the guide. |
| Suggestion | Add takeout::load_calendars, and split out move_provider() and folder_choices(). |
| Decision | Accept, fix in chunk 36c, 2026-11-08. |

### SEC-058

**The model and runner download follows redirects to any https host**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | SEC-NET |
| Note | Fixed in chunk 36b. Verified in the 35f light review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | `download_client` (fetch.rs:35-49) stops only on a drop to http or after 5 hops, while every other client uses `Policy::none()` (net.rs:30, 48). The files are size- and SHA-256-checked before use (fetch.rs:124-145). |
| Why it matters | SEC-NET says a redirect cannot move a request to another host. A third host learns only the IP and which model is fetched, but the code and the rule disagree with no decision. |
| Suggestion | Allow only the two sites' CDN hosts, or write the exception into SEC-NET: a hash-pinned public download may follow https redirects. |
| Decision | Accept, write the exception into SEC-NET: a hash-pinned public download may follow https redirects, 2026-11-08. |

### SEC-057

**Uninstall with delete and Delete data go ahead while a job is still running**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-FAIL |
| Note | Fixed in chunk 36b. Verified in the 35f light review, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | `wait_until_idle` (lib.rs:482-489) polls `busy_plugin` 200 times at 10 ms, then returns with no result, and `pause_plugin_jobs` (lib.rs:404-405) returns Ok. `uninstall` with delete and `delete_data` (lifecycle.rs:97-101, 124-127) then close the plugin's database entry, clear its secrets, and remove its folder, while a job that has not reached a checkpoint keeps its connection. `pause_all_jobs` (lib.rs:419-425) waits up to 30 s and refuses instead. |
| Why it matters | A slow job can keep writing after Delete, and `open_plugin_db`'s `create_dir_all` can bring the folder back, which breaks SEC-STORE's "Delete leaves nothing behind". On Windows the open files stop the folder removal after the keychain entries are gone. |
| Suggestion | Have `wait_until_idle` return a Result and refuse as `pause_all_jobs` does for uninstall and delete, and read a poisoned gate lock as busy. Add a test with a job that blocks past 2 s. |
| Decision | Accept, fix now, 2026-11-08. |

### DEP-003

**block-buffer 0.10.4 can corrupt its cursor after a caught panic, with no fix on Tauri 2**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | High (by the rubric) |
| Confidence | high |
| Rule | SEC-DEP |
| Note | 2026-11-08, 36b: no scanner reports GHSA-qwgh-2vcv-g2f7 now, but block-buffer 0.10.4 is still locked. Check the advisory page before closing. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | GHSA-qwgh-2vcv-g2f7, fixed in 0.12.1. Path: block-buffer ← digest 0.10.7 ← sha2 0.10.9 ← tauri-codegen (build time) and wry 0.57.1. Needs a panic inside a digest callback that is then caught. |
| Why it matters | Hard to reach here, and digest 0.10 pins block-buffer 0.10 until Tauri moves to sha2 0.11. |
| Suggestion | Track it, and recheck when Tauri is next bumped. A candidate for accepted-risk. |
| Decision | Accepted risk. Recheck at the next Tauri bump, 2026-10-30. |

### NAME-008

**Task has no line in the word list**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-NAME |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | The word list defines no Task, and says a Job is not a task; code uses Task for a guide tab (TaskId, own_task, Add a task). |
| Why it matters | The word list is the one place a word's meaning is settled. |
| Suggestion | Add a Task row: one thing to do at a service, a tab of its guide. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-060

**The UI works out a request's status rules again, and picks the last answer in a different order from Rust**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. 2026-11-05 at 4d59535: mostly fixed. RequestView carries owes_answer and last_answer (view.rs:130-133, :242-259). Left: eventLine (progressLines.ts:62-65) still decides full or part itself and disagrees with Rust, see UI-009. Fixed in f8bf0e1. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-05 |
| Evidence | `DueBox.tsx:59` repeats `owes_answer` (`progress.rs:203-208`). `WhatCame.tsx:8-10`, `progressLines.ts:123-124`, and `WaitStep.tsx:53` take the last answer by entry order; Rust `status()` uses `ordered()`, date order. `eventLine` decides full or part again. |
| Why it matters | An older-dated answer entered after a newer one would make the status and the missing box disagree. |
| Suggestion | Have `RequestView` carry `owesAnswer`, the last answer's ticks, and `missing`, worked out in Rust from `ordered()`. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-071

**FollowStep holds two screens, and RequestPanel holds the path**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | Confidence would be settled by Ken's view on two modes in one component, as ForwardMail was. 2026-11-07: both grew, FollowStep.tsx 213 lines and RequestPanel.tsx 177, and both changed, the time the deferral named to split. Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-05 |
| Evidence | `FollowStep.tsx:35-218` is 183 lines: shared state, four handlers, the reminder screen (`:116-151`) and the complaint screen (`:153-217`), sharing only `letter` and `copy`. `RequestPanel.tsx:68-213` is 145 lines, and the path `<ol>` (`:132-162`) has its own target logic (`:112-119`). |
| Why it matters | To change the complaint screen a reader has to hold the reminder's draft and mail state too. |
| Suggestion | Split into `ReminderStep` and `ComplaintStep` around a shared letter editor, and move the path to `RequestPath`. |
| Decision | Split now, 2026-11-07. |

### MOD-081

**Date and list wording helpers are rewritten per package**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | SentLine uses ui-kit's shortDate (chunk 26). The Downlink dates.ts move is still to do. Done: Downlink's dates are in pages/dates.ts, built on ui-kit's shortDate ("4 Nov 2026"), with dayMonth ("4 Nov") and monthYear ("Nov 2026"). 2026-11-07: the dates part is done; the list join now has four copies (handoverLines.ts:23, LetterStep.tsx:18, reword.ts:10, uplink format.ts:130). Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-06 |
| Evidence | Accounts adds a dayLabel with its own MONTHS that matches ui-kit's shortDate. Uplink's format.ts has a different dayLabel. Downlink's companyLines.ts has a third MONTHS, and 14 Downlink files outside companies import its dates. The list join is in handoverLines.ts and LetterStep.tsx. |
| Why it matters | One date format has three versions, names mean two formats, one helper is untested, and a shared piece sits in a feature file. |
| Suggestion | Use ui-kit's shortDate in SentLine, and move Downlink's date helpers into a dates.ts built on ui-kit's. |
| Decision | Fix now, 2026-11-07. |

### MOD-093

**The five status names are written three times**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | ROW_STATUS (Checklist.tsx:13), STATUS_COUNTS (ChecklistControls.tsx:9), and status_label (services/export.rs:117) hold the same five strings. |
| Why it matters | The drift MOD-089 fixed for task names. |
| Suggestion | Send a status label from Rust, or build ROW_STATUS from STATUS_COUNTS. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-091

**Org is built field by field in four places**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-ADD |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | Org literals at organizations.rs:86, scan.rs:319 and :379, and finish/watch.rs:235; three only spell out empty defaults. |
| Why it matters | Each new per-organization fact needs four edits. |
| Suggestion | Add Org::named(name) with empty defaults and use it. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-092

**The guide reads the scan's table and repeats its link-and-date pairing**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | mail_unsubscribe runs its own SELECT on found_service.unsubscribe and (Some, Some) match; scan.rs owns every other read. |
| Why it matters | Two readers to keep in step when the storage changes. |
| Suggestion | Add scan::unsubscribe_for and map it in the guide. |
| Decision | Accept, fix now, 2026-11-07. |

### CMT-021

**PERSONAL's comment sits on MAX_NAME**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | The three lines about personal hosts sit directly above the MAX_NAME comment and const; PERSONAL has none. |
| Why it matters | rustdoc and a reader attach the host-list explanation to the name limit. |
| Suggestion | Move the three lines above const PERSONAL. |
| Decision | Accept, fix now, 2026-11-07. |

### CMT-022

**The hand-over dialog says only to and kind come from the page, but it also uses from**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | Line 23 says only to and kind come from the page; :41 passes next.from from the page event. |
| Why it matters | The comment records a trust boundary (SEC-050) and misstates it. |
| Suggestion | Say from, to, and kind come from the page and core checks the pair. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-090

**HandoverRequest.toName is set by the page and never read**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | SendTo.tsx:33 fills it; since SEC-050 the dialog reads only offer.toName from core. |
| Why it matters | A leftover field invites showing the page's name again. |
| Suggestion | Remove toName from HandoverRequest; declare it on HandoverDone only. |
| Decision | Accept, fix now, 2026-11-07. |

### ERR-021

**Switching plugin resets panel and chat but not draft or question**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | The reset on pluginId sets panel, chat, and showInstructions, not draft (:130) or question (:131). |
| Why it matters | The last plugin's request, error, and typed question can show for the new one. |
| Suggestion | Add setDraft(null) and setQuestion('') to the reset. |
| Decision | Accept, fix now, 2026-11-07. |

### ERR-022

**A failed Clear or Add a task hides every tab's guide until the user leaves**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ERR |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | One error serves load, clear, and addTask; GuideView shows only the ErrorLine while it is set, cleared only on a new org or a save. |
| Why it matters | After a failed action the guide stays empty on every tab. |
| Suggestion | Keep an action error apart from the load error, or clear it on a tab change. |
| Decision | Accept, fix now, 2026-11-07. |

### UI-011

**The Unsubscribe tab calls a mail the newest when an older one gave the link**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATUS |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | It says 'Your newest mail ... has an unsubscribe link', while the link is from the newest mail that has one (organizations.rs:98); unsub-newest-lacks-link shows a 2022-01-01 link with a 2022-12-31 newest mail. |
| Why it matters | The screen names the wrong mail as the newest. |
| Suggestion | Word it from the state, such as 'Your latest mail from {name} with an unsubscribe link, on {date}', in the frame too. |
| Decision | Accept, fix now, 2026-11-07. |

### TEST-008

**The unsubscribe link's length limit and its tab rules have no test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | MAX_LINK = 2048 has no test; ServiceGuide.tsx's choice of browser or draft, and when the guide shows under the link, have no TS test. |
| Why it matters | A limit and UI logic with no test can change unseen. |
| Suggestion | Add a 2049-character headers test; move the tab rule into a small tested helper. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-095

**AssistantPanel is 156 lines with three pollers**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | It polls chat, the rewrite draft, and the download, with load, the open listener, two actions, and the render. |
| Why it matters | The DR-20 rewrite added state to a body already at the line. |
| Suggestion | Move loading and the pollers into useAssistantPanel. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-094

**GuideEditor grew to 204 lines**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | The body runs 96-300 with the task name and remove, the mode switch, the note, the sections and their handlers, and the source chips. |
| Why it matters | A change to own tasks means reading the section editor's state. |
| Suggestion | Move the name row, the source chips, and the section handlers out. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-096

**SectionEditor runs three parts in one 186-line component**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in chunk 35d: SectionEditor is split into SectionHead, StepRows, and LinkRows; its form switches use Segmented. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | `SectionEditor` (GuideEditor.tsx:335-521) holds the header row (368-424), the steps or paragraph body (428-472), and the link rows (474-516). Candidates to look at, not yet read: LetterStep (187 lines), Checklist (158), FinishRetire (144), RequestPanel (140). |
| Why it matters | A change to one part means reading all three. |
| Suggestion | Split SectionEditor into its header, body, and links. Look at the candidates when next edited. |
| Decision | Defer to chunk 35d, which reworks GuideEditor's fields, 2026-11-08. |

### MOD-044

**The catalog TUI's app.rs is 898 lines and holds four jobs**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-SIZE |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. 2026-11-03: split into picker.rs, mouse.rs, review.rs and work.rs, but tui/app.rs is 602 lines, just over the 600 flag. The ticks (:520-543) and typing (:544-595) could go into one more impl App file. 2026-11-05: now plugins/uplink/tools/catalog/src/tui/app.rs, 602 lines, still over 600. 2026-11-07: tui/app.rs is 608 lines. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-03 |
| Evidence | `tools/catalog/src/tui/app.rs` is 898 lines, over the 600 flag. It holds the file picker (`:61-117`, `picker_key` at `:847-882`), the mouse (`:525-592`), the model and apply steps (`:418-481`), and the screen state with its keys. `tools/catalog/tests/tui.rs` tests it through `App::new`. |
| Why it matters | A change to the picker, the mouse, or the work steps means reading the whole file. |
| Suggestion | Move the picker to `picker.rs` and the mouse to `mouse.rs`, each as its own `impl App` block, since `picker_key` changes `App`. Keep the state and keys in `app.rs`. |
| Decision | Fix in chunk 35b, which rewrites the catalog tool, 2026-11-07. |

### SEC-056

**A mailto's local part may carry percent-encoded extra recipients**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-INJECT |
| Note | Fixed in chunk 35c: no % on either side of a mailto address; test added. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | `plain` (headers.rs:92-97) allows `%` in the local part; only the domain refuses it (line 98). `<mailto:b%40evil.test%2Ca@list.test>` passes with the domain `list.test`, and RFC 6068 decodes the `to` part and splits it on commas, giving `b@evil.test` and `a@list.test`. |
| Why it matters | It breaks SEC-053's one-recipient guarantee. The user still reads and sends the draft. |
| Suggestion | Drop `%` from the local part. Add `<mailto:b%40evil.test%2Ca@list.test>` to `a_mailto_keeps_one_address_and_only_its_subject_and_body`. |
| Decision | Accept, fix now, 2026-11-08. |

### SEC-055

**A backslash in an unsubscribe link's host passes the own-site check**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-INJECT, SEC-CLAIM |
| Note | Fixed in chunk 35c: web_link keeps only letters, digits, dots and hyphens in the host and digits in the port; the UI splits on backslash too; tests added. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | `web_link` cuts the authority at the first `/`, `?` or `#` and refuses only `@` (headers.rs:66-67). `https://evil.test\.list.test/u` gets the host `evil.test\.list.test`, which `own_link` (organizations.rs:158) accepts for `list.test`. The UI's `linkParts` (fromMail.ts:19) and `isWebAddress` split it the same way, and the browser's URL parser reads `\` as `/`, so it opens `evil.test`. |
| Why it matters | A stranger who gets mail counted under a service can offer a link to their own host as the service's, with the service's host in bold. It gets past SEC-052's fix. |
| Suggestion | Keep only hosts of letters, digits, `.` and `-` in `web_link`, and refuse any other character in the authority. Split the host the same way in the UI. Add the backslash case to `no_other_scheme_and_no_hidden_host_is_offered`. |
| Decision | Accept, fix now, 2026-11-08. |

### SEC-054

**A failed read of lines_recorded lets a plugin turn on without its new lines**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-FAIL |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | query_row(...).unwrap_or(false) reads any SQLite error as not recorded, so new_lines returns empty and set_enabled (lifecycle.rs:69-77) and updates.rs:120 skip the hold. |
| Why it matters | A transient error lets an updated plugin on without the user accepting its new lines (SEC-051). |
| Suggestion | Use .optional()? so only a missing row means false. |
| Decision | Accept, fix now, 2026-11-07. |

### SEC-053

**A header's mailto link opens with the query the sender wrote**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | low |
| Rule | SEC-INJECT |
| Note | Fixed in chunk 35, on top of dbcbf31. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | unsubscribe_link keeps everything after mailto:, cc, bcc, body and attach included; openMailDraft checks only the prefix (desktop.ts:70). |
| Why it matters | The draft the user's mail app opens carries recipients and text a stranger chose; nothing is sent without the user. |
| Suggestion | Rebuild the draft from the address and at most subject and body, re-encoded. |
| Decision | Accept, fix now, 2026-11-07. |

### SEC-052

**A stranger's List-Unsubscribe link is offered as the service's own**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-WEBVIEW |
| Note | Fixed in chunk 35, on top of dbcbf31. 2026-11-08: a backslash in the host gets past the fix; see the new SEC finding from the chunk 35c review. Verified fixed in the full deep review, chunk 36b, 2026-11-08. |
| Found | 2026-11-07 at dbcbf31 |
| Evidence | The scan keys the link to an org from forgeable From/Reply-To (organizations.rs:159-167), keeps the newest sender-set Date (:100-110), and headers.rs accepts any https host, a user part included (https://bank.test@evil.test/), never compared with the org's domains. ServiceGuide.tsx presents it as the user's own newest mail, with no address shown. |
| Why it matters | One spoofed mail can choose the link a bank's or clinic's Unsubscribe tab offers. |
| Suggestion | Keep a link only when its registrable domain is the org or a seen domain, or mark it; refuse a user part; print the address with the host in bold; optionally skip Spam. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-078

**Downlink accepts a hand-over only from Uplink, while its manifest and core offer it to any sender**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | FROM = "uplink" refuses any other sender at :73. The manifest says "Services you send from another plugin", and core's handover_targets lists Downlink for any plugin that sends services. |
| Why it matters | Two places decide who may send. A second sender would get a button that always fails, and the approved line says something the code does not do. |
| Suggestion | Pick one owner: drop the from check, or let receives name its senders and have core filter on it. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-079

**handover_targets offers a target that handover_offer then refuses**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | handover_targets adds a target when the receiver declares the kind. handover_fields also refuses when the pair shares no field. tests/handover.rs has no such case. |
| Why it matters | The rule is written twice and the copies disagree. A pair with no shared field gets a button whose dialog only shows an error. |
| Suggestion | Have handover_targets call shared_fields and skip a pair with none, and add the test. |
| Decision | Accept, fix now, 2026-11-06. |

### ERR-016

**The hand-over dialog mixes the page's request with an offer that may be stale**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | The offer is set when handoverOffer resolves, with no check that the request is still the same or open. The title uses request.toName, and Send goes to offer.to (:66). |
| Why it matters | Open for one target, cancel, open another: a late first offer names the second plugin but sends to the first. It needs two targets, and today there is one. |
| Suggestion | Ignore a reply for an older request, with an id or a gone flag, and show only the offer's names. |
| Decision | Accept, fix now, 2026-11-06. |

### UI-010

**The hand-over dialog shows no loading state**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-UI |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | The list renders only once offer is set. Until then there is a disabled Send and no line saying the list is loading. |
| Why it matters | With a long checklist the dialog looks empty and Send looks broken. |
| Suggestion | Show a short "Loading the list" line while offer and error are both null. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-080

**The shell copies Downlink's tested today() without its test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | It repeats plugins/downlink/ui/src/pages/today.ts. Only the Downlink copy has today.test.ts. |
| Why it matters | Two packages read the test-day hook, and the shell copy is unchecked. |
| Suggestion | Move today() to a pure plugin-client subpath, import it in both, and keep one test. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-082

**Whether an Uplink company can be edited is decided in SQL and again in the UI**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | SQL allows an edit on origin = 'own' OR (origin = 'uplink' AND slug IS NULL). Companies.tsx:332 uses checked === null, and companyLines.ts groups on checked. |
| Why it matters | The UI works the rule out again, as MOD-060 and MOD-069 fixed elsewhere. It agrees only because slug and checked are written together. |
| Suggestion | Add editable, and matched, to MyCompany from Rust, and read them in the UI. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-083

**The already-on-the-list sets are built twice in Downlink**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | mine.rs pick and handover.rs receive both build slug and folded-name sets from the company table. |
| Why it matters | The duplicate rule (DR-03, DR-05) lives in two copies. |
| Suggestion | Add one existing(tx) helper in companies/, used by pick and receive. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-084

**Companies and Accounts grew past 100 lines with the hand-over**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | The scanner gives Companies 143 lines and Accounts.tsx:124 127 lines. The hand-over added targets, sent state, a listener, and buttons. |
| Why it matters | Each body mixes jobs that change for different reasons. |
| Suggestion | Split Companies into SearchPanel and CompanyLists, and move Accounts' hand-over into a SendTo component. |
| Decision | Accept, fix now, 2026-11-06. |

### NAME-007

**sends means two things in the manifest**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-NAME |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | Manifest.sends is the lists handed to a plugin, and ToolUse.sends (:98) is plain words about what goes to a tool server. Both sit in plugins/uplink/manifest.toml. |
| Why it matters | Two meanings in one hand-edited file and in permissionLines.ts. |
| Suggestion | Rename one, such as hands_over and takes for the hand-over, or ToolUse.what_goes. |
| Decision | Accept, rename the hand-over keys to hands_over and takes, 2026-11-06. |

### MOD-085

**LetterStep holds the reword flow beside the letter form**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | Fixed in the chunk 33 commit: the reword flow moved to useReword.ts and RewordChoice.tsx. LetterStep is 186 lines, the letter form it had before the chunk. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | `LetterStep` runs from line 35 to 249. Lines 49-59, 109-135 and 164-169 hold the reword job: the `canReword` gate, the draft poll, the check effect, `endReword`, `useReworded`, and the reworded textarea, next to the letter form and its actions. |
| Why it matters | The reword is a separate job from the letter form, so a change to either means reading about 200 lines. |
| Suggestion | Move the reword state, the check effect, and the reworded view into a `useReword` hook or `RewordLetter` component next to `reword.ts`. |
| Decision | Accept, fix now, 2026-11-06. |

### CMT-020

**`requests::view::request` has no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in the chunk 33 commit: request() says what it returns and when it fails. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | `pub fn request` has no comment above it, while `letter_check` above it does. `assistant.rs:92` now depends on its failure when a request or company has gone. |
| Why it matters | The contract the assistant relies on, which errors mean gone, is written nowhere. |
| Suggestion | Add a one-line comment saying what it returns and when it fails. |
| Decision | Accept, fix now, 2026-11-06. |

### ERR-017

**The assistant reads every `PluginError::Other` from `request()` as gone**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ERR |
| Note | Fixed in the chunk 33 commit: the assistant asks request_exists first and passes every other error on. A D16 test covers a request that is not there. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | `assistant.rs:94` maps any `PluginError::Other(_)` to `Ok(None)`. Today the `Other` errors `request()` can reach are both gone cases: `store.rs:76` (request) and `companies/mine.rs:133` (company). `Other` is built from any `String` (`crates/plugin-api/src/error.rs:32`). |
| Why it matters | A new `Other` added inside `request()` would be swallowed, and the panel would show no topic instead of the error. |
| Suggestion | Return a distinct not-found error, or an Option, for a missing request or company, and match on that. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-086

**The row's suggested task and the tab a service opens on come from two category rules**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in the chunk 34 commit: placement::placed_category and one service lookup serve the list and the open service; a test compares each row's tag with its opening tab. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-07 |
| Evidence | The list places a row with `placement::classify` and the user's choice (`placement.rs:130-138`, `:183-186`), and `mark_rows` reads that `category_id`. `shipped_service` (`guide.rs:659-680`) settles the category again its own way, and forces Unsorted for an added row. For an added row, `FoundService.suggested` and `ServiceGuide.opens` can already disagree. No test compares them. |
| Why it matters | GM-34 says the row tag and the tab that opens first name the same task. |
| Suggestion | Settle a row's category in one placement function that both use, and test that the two values agree. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-087

**guide.rs holds six jobs in 718 lines**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-SIZE |
| Note | Fixed in the chunk 34 commit: guide/ holds mod.rs (406 lines before tests), tasks.rs, stored.rs, and tidy.rs. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-07 |
| Evidence | Tests start at line 719. It holds the tab view (100-227), save and clear (229-299), own tasks (301-465), row marking (467-490), export reads (492-557), and link and section tidying (559-654). |
| Why it matters | A change to own tasks and a change to link rules land in one file past the size line. |
| Suggestion | Split into guide/mod.rs for the view and save, tasks.rs for own tasks, tidy.rs for web_address and tidying, and put the export reads beside the export. |
| Decision | Accept, fix now, 2026-11-07. |

### ERR-018

**The guide loads twice, and a late answer can blank the open service**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in the chunk 34 commit: one guarded load keyed on organization, guide, and category, with errors shown. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-07 |
| Evidence | Lines 120-135 load with a `gone` guard. Lines 138-140 load again on organization, guide, and category, with no guard and the error swallowed (`() => undefined`). Both fire on every row change. |
| Why it matters | A late answer for the last service leaves `current` null and the detail blank, silently. |
| Suggestion | One effect with the guard and a key of organization, guide, and category, reporting errors through setError. |
| Decision | Accept, fix now, 2026-11-07. |

### ERR-019

**A refused task rename looks like success, and a failed save leaves the rename done**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-ERR |
| Note | Fixed in the chunk 34 commit: the guide saves first, then the rename, and a refused name returns a message. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-07 |
| Evidence | `GuideEditor.tsx:166-169` awaits `uplinkRenameTask`, then `uplinkSaveGuide`. `rename_task_with` (`guide.rs:362-371`) skips a blank or taken name and still returns Ok. |
| Why it matters | The user sees Save succeed while the name stayed, and a save refused on a link address keeps the new name. |
| Suggestion | Save the guide first, then rename, and return a message when a name is refused. |
| Decision | Accept, fix now, 2026-11-07. |

### ERR-020

**Every tab mounts its own Find and Check, so leaving a service clears the topic once per tab**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in the chunk 34 commit: GuideView sets up Find and Check once and passes them to each tab. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-07 |
| Evidence | `GuideView` mounts a `TabGuide` per tab (`:311-315`). Each calls `useProposalAsk`, whose cleanup calls `commands.clearAssistantTopic` (`:267-270`). `WhyLine` adds one more. |
| Why it matters | Extra calls, and a separate busy and error state per tab for one panel topic. |
| Suggestion | Call useProposalAsk once and pass its buttons down. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-089

**The task names are copied into the checklist tag**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in the chunk 34 commit: FoundService carries suggestedLabel from TaskId::label. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-07 |
| Evidence | `suggestedTag.ts:3-8` repeats `TaskId::label()` from `catalog/types.rs:142-149`. Rust sends labels on `GuideTab` but not on `FoundService`. |
| Why it matters | A renamed task drifts on the checklist tag. |
| Suggestion | Send the suggested task's label on the row from Rust. |
| Decision | Accept, fix now, 2026-11-07. |

### SEC-051

**A plugin update that adds sends or receives is never shown to an existing install**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-CMD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | required_lines holds only accounts and hosts, so new_lines never reports a new [[sends]] or [[receives]]. This chunk adds both. The install prompt shows them as required (permissionLines.ts, optional: false). |
| Why it matters | An existing install gets a new way for data to move between plugins without the line a new install shows. Each send still needs approval, and nothing leaves the computer. The module header says only lines reaching outside the computer count, so this may be intended. |
| Suggestion | Add sends:<kind> and receives:<kind> to required_lines, or record in decisions.md that hand-over lines, like storage, do not hold an update back. |
| Decision | Accept, fix now, 2026-11-06. |

### SEC-050

**The hand-over dialog names the receiver from the page's event, not from core**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-CLAIM |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | const toName = request.toName comes from the CustomEvent a plugin page sends (plugin-client/src/handover.ts). It builds the title, the lead, and the list's label. Core's HandoverOffer.toName is loaded but not used for them. |
| Why it matters | The words naming where the data goes come from the sending page, while core picks the receiver from to. A sandboxed plugin would control this line. |
| Suggestion | Use offer.toName and offer.kind once the offer loads. Trust only to and kind from the event. |
| Decision | Accept, fix now, 2026-11-06. |

### SEC-049

**Send re-reads the items, so the copy can hold fields the user never saw**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-CLAIM |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. Verified by the deep review of 2026-11-07. |
| Found | 2026-11-06 |
| Evidence | handover_send calls handover_offer again and keeps a ticked item by its key only. It refuses only when a key is gone, and never compares the fields with what the dialog showed. The dialog says "Only what is shown goes" (HandoverDialog.tsx:126). |
| Why it matters | If the checklist changes while the dialog is open, Downlink gets the new name or domains, not the ones the user approved. |
| Suggestion | Have the dialog send back the field values it showed, or a hash per key, and refuse with "The list changed since you opened it" when they differ. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-088

**Every guide command has a one-line twin that only passes the shipped catalog**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Info |
| Confidence | high |
| Rule | CS-BOIL |
| Note | Downgraded to Info by verify: a deliberate test seam used across the crate. |
| Found | 2026-11-07 |
| Evidence | Six pairs, `x` and `x_with(catalog)`, at `guide.rs:176/181`, `231/247`, `274/283`, `303/312`, `337/353`, `375/384`. The same seam is used in `provider/choice.rs`, `provider/setup.rs`, and `assistant.rs`, and the update tests depend on it. |
| Why it matters | Each new command adds a wrapper and a repeated doc comment. |
| Suggestion | Leave it, or settle the seam crate-wide as an STD- question. |
| Decision | Reject: a deliberate test seam used across the crate, 2026-11-07. |

### STD-011

**SEC-PROMPT does not say a prompt never holds a secret**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-PROMPT |
| Note | From the security coverage research. |
| Found | 2026-11-06 |
| Evidence | OWASP LLM07, system prompt leakage. Our instructions are shown to the user, but no rule keeps a key or secret out of what a model is sent. |
| Why it matters | A model can repeat its prompt, and a cloud service logs it. |
| Suggestion | Widen SEC-PROMPT. |
| Decision | Accept, rule added to code-standards.md, 2026-11-06. |

### STD-010

**No rule covers how the webview shows untrusted text or where it can go**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-CMD |
| Note | From the security coverage research. |
| Found | 2026-11-06 |
| Evidence | SEC-CMD covers the CSP and capabilities. Rendering outside text as text only, and keeping the webview from navigating or opening a window, are under no rule (ASVS V3). The code holds today. |
| Why it matters | A later change can add an HTML sink or a navigation and no rule names it. |
| Suggestion | Add SEC-WEBVIEW. |
| Decision | Accept, rule added to code-standards.md, 2026-11-06. |

### STD-009

**No rule asks that a check which fails refuses**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-CMD |
| Note | From the security coverage research. |
| Found | 2026-11-06 |
| Evidence | No SEC- rule says a check that errors must refuse rather than allow. ASVS V15 asks for failing closed. ERR-017 read an error as nothing. |
| Why it matters | A guard that errors open lets the action through. |
| Suggestion | Add SEC-FAIL. |
| Decision | Accept, rule added to code-standards.md, 2026-11-06. |

### STD-008

**No rule asks that a model or cloud service gets the least data a task needs**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-CLAIM |
| Note | From the security coverage research, docs/research/security-review-coverage.md. |
| Found | 2026-11-06 |
| Evidence | SEC-CLAIM checks that the words match the code. The 2026-11-01 decision that the assistant sees only what a pressed control adds is under no SEC- rule. OWASP LLM02 and ASVS V14 ask for data minimisation. |
| Why it matters | A topic or draft can carry more personal data than its task needs, and no review rule asks. |
| Suggestion | Add SEC-MIN. |
| Decision | Accept, rule added to code-standards.md, 2026-11-06. |

### DEP-012

**pin-utils is unmaintained, through async-imap**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Low |
| Confidence | high |
| Rule | SEC-DEP |
| Found | 2026-11-06 |
| Evidence | RUSTSEC-2026-0441 in cargo-audit, cargo deny (Cargo.lock:361), and osv, for Cargo.lock and fuzz/Cargo.lock. pin-utils 0.1.1 comes through async-imap 0.12.0 to freeorbit-uplink. No patched version exists. |
| Why it matters | No vulnerability is known. It is an archived crate on the IMAP path, like DEP-005 and DEP-006, accepted as risk at Low. |
| Suggestion | Track it with async-imap, and check again when async-imap moves to core::pin::pin! or pin-project-lite. |
| Decision | Accept risk, track with async-imap, 2026-11-06. |

### MOD-065

**requests/ has 18 code files, and the Wait pieces form a group**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FOLDER |
| Note | 2026-11-05 at 4d59535: the move is done. requests/ has send/, wait/ and follow/, and 8 code files of its own. Verified in the deep review of 2026-11-06. |
| Found | 2026-11-05 |
| Evidence | structure.txt: `plugins/downlink/ui/src/pages/requests: 18 code files`. Seven belong to Wait and five to Send; chunk 31 adds Follow up. |
| Why it matters | The folder is past the line and still growing. |
| Suggestion | Move them to `requests/wait/` and `requests/send/` in their own commit. |
| Decision | Defer to chunk 31: move into wait/ and send/ in its own commit, 2026-11-05. |

### UI-009

**An answer marked on a request kept by hand always reads "Answered in part"**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-STATUS |
| Note | Fixed in f8bf0e1. Verified in the deep review of 2026-11-06. |
| Found | 2026-11-05 |
| Evidence | `view.rs:229-231` counts a full answer's items as `law.map(...).unwrap_or(1)`, so a request kept by hand has 1. `mod.rs:292-298` keeps ticks below `view.answer_items.len()`, 0 with no law, so it stores `""`. `progress.rs:216` compares 0 >= 1, so the status is AnsweredInPart. The Wait step still offers Answered (`dueLines.ts:66-67`). `progressLines.ts:63-65` compares 0 >= 0 and shows "Answered in full"; `:115-117` shows "Next: ask for the 0 missing things, or complain"; `rows.ts:59` puts the row in Follow up. No test marks an answer on a request kept by hand. |
| Why it matters | Every request kept by hand that gets an answer shows the wrong status in the list, the panel and the overview, and the UI and Rust use two rules for full. |
| Suggestion | Use 0 items for a request with no law in `progress_of`, or a plain full/part choice. Have the timeline take full or part from Rust. Add a test. |
| Decision | Accept, 2026-11-05. |

### MOD-069

**The list and overview work out the reminder and complaint rules again, and disagree with Rust**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in f8bf0e1. Verified in the deep review of 2026-11-06. |
| Found | 2026-11-05 |
| Evidence | `followLines.ts:17-23` (`followNext`) rebuilds `follow_view` (`follow.rs:155-163`) with its own 14 days (`:11`). `RequestRow` (`view.rs:63-87`) lacks `can_remind`, `can_complain`, `complain_from`. A request reminded 14+ days ago then answered in full: the overview says "Complain to the regulator." while Rust's `can_complain` is false. `RequestPanel.tsx:28-34` `openingFollow` is a third version. |
| Why it matters | The overview tells the user to complain where the request offers nothing, and a rule change has to be made in two languages, as MOD-060. |
| Suggestion | Put `can_remind`, `can_complain`, `complain_from` on `RequestRow` and have `followNext` read them. |
| Decision | Accept, 2026-11-05. |

### ERR-013

**The close dialog's default check has no error path, and its label repeats the six months**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in f8bf0e1. Verified in the deep review of 2026-11-06. |
| Found | 2026-11-05 |
| Evidence | `CloseDialog.tsx:36-39` calls `commands.downlinkDefaultCheck(today()).then(...)` with no `catch`. Until it returns, or if it fails, `suggested` is null, "In 6 months" is selected (`:28`), `checkOn` is null (`:42`), and the request closes with no check. The label (`:90`) is fixed text while `CHECK_AFTER_MONTHS` is in `follow.rs:21`. `ClosedStep.tsx:35` has the same `.then` with no error path. |
| Why it matters | The user can choose a check, see it selected, and get none, with nothing said. |
| Suggestion | Show `ErrorLine` on failure, keep Close disabled until `suggested` is known, and build the label from a months value the backend returns. |
| Decision | Accept, 2026-11-05. |

### TEST-007

**Where a sent request opens, and the path's statuses, have no test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | MOD-new-2 in the text is MOD-069. Fixed in f8bf0e1. Verified in the deep review of 2026-11-06. |
| Found | 2026-11-05 |
| Evidence | `openingFollow` (`:28-34`), `closedWait` (`:37-42`) and `stageStatus` (`:44-65`) in `RequestPanel.tsx` decide which follow-up opens (DR-12, DR-13) and what each stage says. No test imports them; tests import only `.ts` modules. |
| Why it matters | This is UI logic with no test, where MOD-new-2's three versions of the rule meet. |
| Suggestion | Move them to `follow/followLines.ts` or `requests/path.ts` and test them. |
| Decision | Accept, 2026-11-05. |

### CMT-017

**Store helpers and the downlink Overview lack their comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in f8bf0e1. Verified in the deep review of 2026-11-06. |
| Found | 2026-11-05 |
| Evidence | `store.rs:32` `rights_text`, `:71` `stored` and `:77` `details_for` have no comment. `Overview.tsx:32-33` has a `//` comment about the frames directly above `useOverviewData`'s JSDoc (`:34`), and `Overview` (`:64`) has none. |
| Why it matters | The names do not say the rights are stored in `RightId::ALL` order, that `stored` gives the no-longer-here error, or that `details_for` falls back to empty details. |
| Suggestion | Add one line to each store helper, and move the frames comment to `Overview`. |
| Decision | Accept, 2026-11-05. |

### ERR-015

**A failed letter save is marked as kept, so the next Back or Next skips the retry**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in this change: keepLetter marks the letter kept only after the save works, and Back and Next stay on the step when it fails; keepLetter.test.ts covers a failed save then a retry. E2E-003 replayed again. Verified in the deep review of 2026-11-06. |
| Found | 2026-11-05 |
| Evidence | keep() sets kept.current = next before awaiting downlinkSetLetter, and the catch only calls setError. Next sets kept.current = text before its own await too. After a failed save, debounce, blur, Back and Next see nothing to save, and Back calls onBack() even when the save failed. |
| Why it matters | The edit E2E-003 set out to keep is lost, with only an error line shown. |
| Suggestion | Set kept.current only after the save succeeds, or restore it in the catch, and let Back and Next stay on the step when the save fails. Add a test for a failed save followed by Next. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-076

**The regulator's reference line is built by replacing "with you" in a law-file string**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in this change: both law files have reference_regulator, "My reference with {company}: {reference}", checked by the law-file test; replayed on Kestrel Bank's complaint. Verified in the deep review of 2026-11-06. |
| Found | 2026-11-05 |
| Evidence | reference_line does line.replace("with you", ...) on the law file's letter.reference, "My reference with you: {reference}" in gdpr.toml:30 and uk-gdpr.toml:29. No law-file check holds that wording. |
| Why it matters | A law file worded otherwise would put "with you" in a letter to the regulator, unflagged. |
| Suggestion | Give the law file a placeholder the code fills per recipient, or a second field for the regulator, with a law-file check. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-077

**owes_answer and days_late now decide "owes an answer" in two places**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in this change: owes_answer's comments in progress.rs and view.rs say it is no answer at all, and days_late also counts a late part answer. Verified in the deep review of 2026-11-06. |
| Found | 2026-11-05 |
| Evidence | days_late adds \|\| status == AnsweredInPart on top of owes_answer, whose comment (progress.rs:253, view.rs:136) says it decides whether a request can be late. No wrong screen today: dueCount is used only by DueBox, which the answered-in-part panel does not render. |
| Why it matters | The comment no longer holds, and the two rules can drift with the next status. |
| Suggestion | Fix the comment, or fold AnsweredInPart into owes_answer after re-checking DueBox and the test at mod.rs:657. |
| Decision | Accept, fix now, 2026-11-05. |

### CMT-019

**removeLines has no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in this change: removeLines has its comment. Verified in the deep review of 2026-11-06. |
| Found | 2026-11-05 |
| Evidence | The exported removeLines has no comment above it; its interface on line 5 has one. |
| Why it matters | It holds the remove dialog's wording, and CS-CMT asks an exported function to say what it is for. |
| Suggestion | Add a one-line comment. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-075

**follow.rs is over the 600-line limit and holds both the follow-up letters and the close writes**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-SIZE |
| Note | Split on downlink/split-follow-letters: the reminder and complaint letters, history and attachments moved to requests/follow_letters.rs (319 lines); follow.rs keeps offers, FollowView, close, reopen and the check (331 lines). Pure move. Verified in the deep review of 2026-11-06. |
| Found | 2026-11-05 |
| Evidence | structure.txt reports 633 lines with no test module; this diff added about 40. The letter text runs from asked through attachments (about lines 230-513), the database writes from close through default_check (514-633). |
| Why it matters | A wording change and a change to closing land in one file past the limit. |
| Suggestion | Move the letter composition (Source, fill, problem, history, reminder_letter, complaint_letter, attachments) into its own module, and keep close, reopen and checks in follow.rs. |
| Decision | Accept, split follow.rs as its own small change, 2026-11-05. |

### ARCH-009

**Target lives in export.rs though removal also uses it**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-TYPES |
| Found | 2026-11-05 |
| Evidence | Target is defined in export.rs and re-exported from lib.rs:29; remove.rs:13 imports it from crate::export. |
| Why it matters | remove.rs depends on the export module for a type that is not export-specific. |
| Suggestion | Move it to lib.rs if another module needs it; no change now. |
| Decision | Reject: two users, and lib.rs re-exports it, 2026-11-05. |

### E2E-018

**Nothing is ticked on Ask, though the frame ticks A copy**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | DR-06, dr-requests-ask |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › click "1plusX GmbH"` A copy of my data is ticked when Ask opens on a request with nothing chosen, as the frame shows. Replayed on 1plusX GmbH: [true,false,false,false]. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | 1plusX GmbH opens with no checkbox ticked; "A copy of my data" is only marked "Suggested first". |
| Why it matters | The app differs from its frame, and Write the letter needs a tick first. |
| Suggestion | Tick A copy by default, or change the frame. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-017

**A company already on the list cannot be opened from the search**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | DR-03: opens it, with a line saying it is already there |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › go #/plugins/downlink/prepare › click Companies › type "Search the list of companies" 123greetings › click "On your list"` 'On your list' in the search is a link that clears the search to show the list, with '<name> is already on your list.' Replayed with 123greetings. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | Clicking "On your list" on 123Greetings.com Inc. does nothing, and no line says it is there. |
| Why it matters | The user cannot jump to the company they already have. |
| Suggestion | Open it, with the "already there" line. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-016

**A 500-character name runs under Edit and Remove, and the Saved line runs past the card**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | APP-25, C13 |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › … add a 500-character name` Names are capped at 200 characters with a message; names and the Saved line wrap; the Add button says 'Add the company' for a long name. Replayed: 500 A's refused, 200 B's added, 'fits' passes. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | The long name overlaps the buttons, and "Saved AAAA…" runs off the card. |
| Why it matters | The buttons are hard to read and the note is cut off. |
| Suggestion | Wrap or cut long names, and limit the length. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-015

**A quoted local-part email is refused**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | DR-04, C5 (valid per RFC 5322) |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › … › type privacy@company.example '"data protection"@quillpost.test'` A quoted local part is accepted; spaces only inside the quotes. Replayed: '"data protection"@quillpost.test' shows no error and saves (Ken chose accept over changing C5). Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | "data protection"@quillpost.test shows "This is not an email address." |
| Why it matters | A valid but rare address cannot be added. |
| Suggestion | Accept it, or note in C5 that it is not supported. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-014

**An http:// form address is accepted though the message says a web address starts with https://**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | DR-04, C7 |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › go #/plugins/downlink/prepare › click Companies › click "Add one that is not listed" › type https:// http://…` A form address must start with https://. Replayed: http://brightkettle.test/privacy shows 'This is not a web address. It starts with https://'. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | http://brightkettle.test/privacy shows no message and Add stays active; a bare domain gets "It starts with https://". |
| Why it matters | The check and its own words disagree. |
| Suggestion | Refuse http://, or warn, and make the text match. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-011

**No way to record a second ID request while paused**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | DS-APP-9 T16, DR-11 |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Lumen Ferry"` While paused, 'They asked again' records a second request for proof; status keeps the pre-ID state for when proof comes (T16). Replayed: a second ask with 'a utility bill' is listed and the request stays Paused for ID. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | While waiting on ID the only mark is "Mark proof sent". |
| Why it matters | A second ask from the company cannot be recorded. |
| Suggestion | Allow another ID request mark while paused. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-010

**The letter does not carry today's date**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | DR-07: today's date filled in |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › click "123Greetings.com Inc." › click "A copy of my data" › click "Write the letter"` The letter's first line is today's date, above the greeting (frame redrawn). Replayed: the 123Greetings.com Inc. letter starts '14 May 2026'. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | The letter holds "15 June 2026" (the deadline) but not 14 May 2026. |
| Why it matters | The letter does not say when it was written. |
| Suggestion | Add the date, or change DR-07. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-009

**The complaint leaves out the refusal reason, and says "you hold" to the regulator**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | DR-13: what went wrong |
| Note | Replayed 2026-11-05. Replay: `downlink-wait-mixed › click Quillfeed › click "Write the complaint"` The complaint gives the refusal reason in its history and uses each right's 'complained' wording ('a copy of my personal data'). Replayed on downlink-wait-mixed: Quillfeed's complaint quotes 'SYNTHETIC: cannot identify you', no 'you hold'. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | Quillfeed's complaint lacks "cannot identify you" and says "personal data you hold about me". |
| Why it matters | The regulator does not see why it was refused, and the wording points at the wrong party. |
| Suggestion | Include the reason, and say the company holds the data. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-008

**The reminder has no date when marked sent, and its letter omits the due date**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | DR-12 |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Kestrel Bank" › click "Write a reminder"` Mark reminder sent (and Mark complaint sent) take an On: date; the reminder always names the due date. Replayed: Kestrel's reminder says 'The law gave you until 1 May 2026 to answer.' and the date field shows today. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | No date field on Mark reminder sent; Kestrel's reminder does not name the due date 1 May. |
| Why it matters | An earlier reminder is dated wrong, and the letter lacks a line DR-12 asks for. |
| Suggestion | A date field, and the due date in the letter. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-007

**A noted reference is not carried into the reminder**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | DR-10: later letters to that company include it |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Kestrel Bank" › click "Write a reminder"` The reference the company gave goes in the reminder ('My reference with you') and the complaint ('My reference with <company>'). Replayed: Kestrel Bank's reminder holds TEST-REF-88123. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | Kestrel Bank's reference TEST-REF-88123 is not in its reminder letter. |
| Why it matters | The company cannot match the reminder to its case. |
| Suggestion | Put the reference in the reminder and the complaint. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-006

**The too-far reply is dated today with no date field, and can be marked twice**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | DR-10, DS-APP-9 R9 |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Lumen Ferry" › click "Write that reply" › click "Mark reply sent" ×2` Mark reply sent has an On: date, today by default, and a reply to one request for proof is marked once (backend refuses a second). Replayed: dated 1 Apr, then the button is gone and 'Reply marked sent 1 Apr' shows. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | There is no date field, and two clicks on Mark reply sent add the line twice on 14 May. |
| Why it matters | A reply sent earlier cannot be dated, and a double click makes a false history. |
| Suggestion | A date field defaulting to today, and no second mark of the same reply. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-005

**A proof date before the ID request is accepted, and the request stays paused**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | DR-11 |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Lumen Ferry" › proof-on 2026-03-05 › click "Mark proof sent"` Proof or a reply dated before the latest request for proof is refused; the date field's minimum is that day. Replayed: proof on 2026-03-05 gives 'The day cannot be before they asked for proof.' Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | Proof on 5 Mar, before the ID request of 9 Mar, is accepted as "Proof sent. The deadline started again." while the status stays "Paused for ID". |
| Why it matters | The history contradicts itself and the deadline never restarts. |
| Suggestion | Refuse a proof date before the ID request, as a date before sending is refused. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-004

**A late request answered in part is not counted or listed as late**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | DR-01, DS-APP-12 O3 |
| Note | Replayed 2026-11-05. Replay: `downlink-mixed-overview › go #/plugins/downlink/requests` An answer in part past the due date counts and lists as late (DS-APP-12 O3). Replayed on downlink-mixed-overview: header '3 late', Kestrel Bank 'Late 13 days' and in Late and due soon. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | Kestrel Bank, due 1 May and answered in part on 20 Apr, is not late on 14 May: the header reads "2 late · 3 due in 7 days · 2 not sent". |
| Why it matters | A company 13 days past its date is missing from Late and due soon. |
| Suggestion | Count and list it as late, as DS-APP-12 says. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-001

**Export gives no sign that the file was saved**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | DR-16: I can save every request to a file I choose |
| Note | Replay: `downlink-wait-mixed › go #/plugins/downlink/requests › set the save stub › click Export`. Replayed 2026-11-05. Fixed on downlink/export-saved-line: Export says "Saved <file>.", replayed. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | After Export in the toolbar, the page shows no "Saved" or "Exported" line and no file name, though the file is written. "Export first" in the remove dialog does change to "Exported". |
| Why it matters | The user cannot tell the save worked, or where the file went. |
| Suggestion | Show a short line after Export, such as "Saved Downlink requests.csv", as the dialog does. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-072

**follow.rs repeats the event insert and the name fallback**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in f8bf0e1. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `follow.rs:444-459` `insert_event` has its own `INSERT INTO request_event`; `mod.rs:316-328` has another with `letter`. `follow.rs:299-303` (`fill`) and `view.rs:404-408` (`id_reply`) each write the `"[your name]"` fallback. |
| Why it matters | A new event column or a change to the placeholder has to be made twice. |
| Suggestion | One `insert_event` that takes the letter, and one `name_or_blank(details)` beside `letter.rs`'s blanks. |
| Decision | Accept, 2026-11-05. |

### ERR-012

**Close and Check again write in several steps, not one**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATE |
| Note | Fixed in f8bf0e1. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `follow.rs:487-495` `close` inserts the Closed event, then sets `check_on`, each in its own `ctx.with_db`. `follow.rs:540-545` `check_again` runs `start_request`, `set_rights`, then clears the check, in three. `with_db` (`crates/plugin-api/src/context.rs:78-84`) only locks the mutex and runs the closure, with no transaction. |
| Why it matters | If a later write fails, the request is closed with no check, or an empty request is left on the list and the old check stays. |
| Suggestion | Do each operation in one `with_db` closure, in one transaction. |
| Decision | Accept, 2026-11-05. |

### CMT-018

**A test-data stub names chunk 28, which is done**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in f8bf0e1. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `tools/testdata/src/downlink/mod.rs:34` says "They arrive with chunk 28's company list." Chunk 28 is done and the shipped list has over 1000 companies (`list.rs:97`). |
| Why it matters | It is error text a maintainer sees, and it no longer holds. |
| Suggestion | Update or drop the line. |
| Decision | Accept, 2026-11-05. |

### MOD-073

**csv_cell is copied from Uplink, and the copies already differ**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Verify found the `\r` drift, 2026-11-05. Fixed in the chunk 32 commit: Uplink guards a leading \r, with a test. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `plugins/downlink/backend/src/export.rs:207` and `plugins/uplink/backend/src/services/export.rs:299` both define `csv_cell`. Downlink guards a leading `\r`, Uplink does not. Nothing ties the copies together. |
| Why it matters | The function guards against spreadsheet formula injection, so a fix in one copy and not the other leaves a hole, as the `\r` difference shows. |
| Suggestion | Add `\r` to Uplink's guard now. Move the function to a shared crate when either copy changes again. |
| Decision | Accept, fix now, 2026-11-05. |

### ERR-014

**RemoveDialog shows no way out when the removal lookup fails**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in the chunk 32 commit: a failed lookup shows the dialog with Keep it. Confirmed by the light diff review of 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | When `downlinkRemoval` fails, the component renders only an inline `ErrorLine`. Neither `Companies.tsx` nor `RequestPanel.tsx` clears `removing` except through `onCancel` or `onRemoved`, so pressing Remove again does nothing. |
| Why it matters | After an error such as "That is no longer on your list." the removal state cannot be cleared until the panel unmounts. |
| Suggestion | On failure, show the dialog with Keep it and the error line, so `onCancel` is reachable. |
| Decision | Accept, fix now, 2026-11-05. |

### E2E-002

**One request is exported only from the remove dialog**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Info |
| Confidence | High |
| Rule | DR-16: I can save every request, or one |
| Note | Ken decided on 2026-11-05 (chunk 32 start) that Export first is how one request is exported; the blind tester found it again. Replay: `downlink-wait-mixed › click Quillfeed › click Remove › expect Export first`. |
| Found | 2026-11-05 |
| Evidence | The toolbar Export saves all requests whichever is open. A one-request file comes only from "Export first" in the remove dialog. |
| Why it matters | A user who wants one request's record without removing it has no way to get it. |
| Suggestion | Keep it as decided, or add Export for the open request. |
| Decision | Reject, as decided at chunk 32 start, 2026-11-05. |

### MOD-074

**export() reads each request again after listing them**

| Field | Value |
| --- | --- |
| Status | rejected |
| Severity | Info |
| Confidence | High |
| Rule | CS-LIST |
| Found | 2026-11-05 |
| Evidence | `export` calls `requests(ctx, today)`, then `request(ctx, id, today)` per wanted row, each with its own queries. `RequestRow` lacks events, letters, and follow, which the export needs. |
| Why it matters | The work grows per request. At personal-record scale it is fine. |
| Suggestion | Do nothing now. Filter in SQL first if the export ever feels slow. |
| Decision | Reject: the list row lacks letters and history, and the scale is small, 2026-11-05. |

### SEC-048

**downlink_default_check skips the plugin's context check**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | SEC-CMD |
| Note | ERR-new-8 in the text is ERR-013. Fixed in f8bf0e1. Confirmed fixed by the chunk 32 light review, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `requests.rs:249-251` returns `default_check(closed_on)` without `core.context(DOWNLINK)?` and takes no `core` state. Every other command in the file calls it first. |
| Why it matters | SEC-CMD asks every command to check its plugin's approved manifest. This one only does date arithmetic, so the risk is small, but the next copy may not. |
| Suggestion | Call `core.context(DOWNLINK)?` and return `Result<Date, CommandError>`, which also gives ERR-new-8 an error to show. |
| Decision | Accept, 2026-11-05. |

### SEC-047

**Nothing checks that a shipped company's request form is https**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | SEC-NET |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `lib.rs:55` copies `form: text(record.webform)` with no scheme check. `list.rs:95-101` checks only that a contact exists. `Ways.tsx:115` opens `form` with `openWebAddress`, which accepts `http://` (`format.ts:34`), and `capabilities/default.json:12` allows `http://*`. No shipped `form =` line is `http://` today. |
| Why it matters | The next import could ship a plain-http form. The user would paste a letter with their name and account into a page someone on the network could read or change. The regulator pages had the same gap, closed by a test requiring `https://`. |
| Suggestion | Have the importer refuse or flag a `webform` that is not `https://`, and test that every shipped `form` starts with `https://`. A form the user adds stays as entered. |
| Decision | Accept, fix now, 2026-11-05. |

### CMT-015

**Two comments say the opener allows only http and https, but it now allows mailto**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `default.json:4` says "http and https only" while `:12` allows `mailto:*`. `desktop.ts:40` says only http and https leave the app; `openMailDraft` (`:52-60`) opens `mailto:`. |
| Why it matters | The next reviewer of what the webview may open would read the wrong scope. |
| Suggestion | Reword both comments to name the `mailto:` drafts. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-061

**The overview and the Requests list group and label rows separately, and small helpers are copied**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `rows.ts:51-61` `groupRows` and `overviewParts.ts:30-38` `blocks` use the same filters. `Overview.tsx:34-36` says "Not started" where `rows.ts:34-37` says "Not sent". The way is worded twice (`DueBox.tsx:60`, `progressLines.ts:78`), the day count three times, and `Overview.tsx:88` can read "1 companies". |
| Why it matters | A change to a group rule or phrase has to be made in two places, and the two pages already differ. |
| Suggestion | Build `blocks` from `groupRows`'s filters; one unsent label, one `wayWords`, one `daysBetween`; use `companiesLine` in the lead. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-062

**Open <company> on the overview opens the Requests page on its first row, not that company**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-DEAD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `overviewParts.ts:21,23,25` sets `Suggestion.row`, read only by its test. Every overview button calls `openPart(PLUGIN, "requests")`, and `Requests.tsx:25` opens the first row. |
| Why it matters | The button names one company and the click shows another. |
| Suggestion | Pass the request key through the part link and select it, or drop `row` and name no company. |
| Decision | Accept, fix now, 2026-11-05. |

### UI-008

**Letter ready in the list does not match the panel's check for a request kept by hand**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-STATUS |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `view.rs:242-244` sets `letter_ready` from rights, name, and account. For a by-hand request `blanks` is empty (`view.rs:292-302`) and `LetterStep.tsx:99` checks only that the text is not empty. |
| Why it matters | A by-hand request with its letter written shows Not sent while the panel counts it ready. |
| Suggestion | Work out `letter_ready` as blanks empty and letter not empty, shared by `requests()` and `request()`. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-063

**The deadline rule is written into the Wait screens while the law files hold it**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | "one month" and "two more months" are fixed text in `WaitStep.tsx:86-87`, `:114`, `MarkForm.tsx:88`, `IdBox.tsx:122`, `:130`. The law files hold `months`, `extension_months`, `extension_words`; `RequestView` carries only `rule_words`, and `DueBox.tsx:12-17` string-replaces them. |
| Why it matters | A law with another period would show wrong deadlines, and a rewording in a law file breaks `dayOne`. Same case as MOD-053. |
| Suggestion | Carry `extension_words` and a due-box line or the month numbers on `RequestView`. |
| Decision | Accept, fix now, 2026-11-05. |

### TEST-006

**Wait-step decisions in the UI have no test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | No tests for `DueBox.tsx:12-17` `dayOne`, `:59-68`, the `:88` replaces, `WaitStep.tsx:15-26` `marksFor`, `:69`, or `:82` `capped`. |
| Why it matters | These lines decide what the user is told about lateness and which marks they may make. |
| Suggestion | Move them into pure functions with tests, and pass the due box bare numbers. |
| Decision | Accept, fix now, 2026-11-05. |

### ERR-010

**Ask drops a failed choices load and shows Loading for good**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `AskStep.tsx:36-38` sets empty choices on failure with no error; `:65` shows "Loading the choices…" whenever `choices` is empty. |
| Why it matters | The user waits on a load that already failed. Same pattern as ERR-008. |
| Suggestion | Keep the error and show it with `ErrorLine`; show Loading only while the call runs. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-064

**Two new Wait components and the overview are over 100 lines**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `DueBox.tsx:20` is 121 lines, `IdBox.tsx:15` 129, `Overview.tsx:49` 155 (structure.txt). Each holds two jobs. |
| Why it matters | A reader has to hold two jobs to change one. |
| Suggestion | Split DueBox into DueSummary and ChangeDates, IdBox into ProofBox and ReplyBox, and give Overview a LateAndSoon component. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-066

**The Requests list filters every request for each company, with two queries per request**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-LIST |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `view.rs:206-210` filters stored rows inside the loop over companies; `:198-201` runs `details_for` and `events_for` per request; `request()` loads every company to find one. The overview polls every 5 s. |
| Why it matters | The work grows faster than the data. Same case as MOD-056. |
| Suggestion | Group by company once, read details and events in one query each, and have `request()` read one company. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-067

**The received day is worked out twice in Rust**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `view.rs:29-39` `due_for` repeats `progress.rs:100-106` `received`. `due_preview` uses the first and `deadline` the second. |
| Why it matters | The preview and the saved due date come from two copies of one rule. |
| Suggestion | Have `due_for` call `received(law, sent, by, None)`. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-068

**Ask keeps its own hand list of rights**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `AskStep.tsx:10` `const ORDER: RightId[]`, used by `toggle` (`:51-53`). Rust already orders rights (`RightId::ALL`). |
| Why it matters | A right added to a law file and `RightId` would show, and toggling it would drop it silently. |
| Suggestion | Order by `choices.map(c => c.id)`. |
| Decision | Accept, fix now, 2026-11-05. |

### ERR-011

**The company import tool's public functions return a bare String**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `lib.rs:72` `import` and `:111` `write` return `Result<_, String>`. Uplink's catalog tool has `CatalogError` (from ERR-007). |
| Why it matters | The two plugin tools now differ, and CS-ERR asks for the crate's error type. |
| Suggestion | Add a small error type, as the catalog tool does. |
| Decision | Accept, fix now, 2026-11-05. |

### CMT-016

**Store helpers whose names do not say what they do have no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-CMT |
| Note | Fixed in the chunk 30 commit, 2026-11-05. Verified gone in the deep review at 4d59535, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `store.rs:95` `offer_for`, `:44` `read`, and `view.rs:117` `choices` (falls back to the first law) have no comment. |
| Why it matters | Their rules cannot be seen from their names. |
| Suggestion | Add one line to each. |
| Decision | Accept, fix now, 2026-11-05. |

### STD-007

**Model text reaches the terminal unfiltered when the catalog's model step fails**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-INJECT |
| Note | Fixed in the chunk 30 commit: plain_line filters the model step's error. SEC-INJECT now lists terminal output, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `model_step.rs:153-157` builds "The model step stopped: {}" from `claude_result(&done.stdout)` or raw stderr, printed by `main.rs:28` with `eprint!`. The same file's `reason_in` (`:55-66`) strips control characters. |
| Why it matters | The model reads open web pages, so a page could get escape sequences printed to the maintainer's terminal. SEC-INJECT does not list terminal output. |
| Suggestion | Run the error text through the same filter as `reason_in`, and add terminal output to SEC-INJECT's list. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-049

**StepHelp is copied byte for byte into each plugin UI**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `plugins/downlink/ui/src/StepHelp.tsx` and `plugins/uplink/ui/src/StepHelp.tsx` are identical except for `PLUGIN`. |
| Why it matters | The hide and show logic, with its rollback, lives in two places, and a third plugin makes a third copy. |
| Suggestion | Move it to `packages/plugin-client` as a `StepHelp` that takes `pluginId`, or a hook. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### MOD-050

**Where you live's status is worked out twice, and Prepare's Companies note is fixed text**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `Prepare.tsx:20-21` and `Overview.tsx:88-89` repeat the residence status expression, and disagree before a pick (`progress` against `none`). `Prepare.tsx:27` shows fixed "None yet". The chunk 28 comment is at `:90`, not `:27`. |
| Why it matters | One status decided in two components, with no test. |
| Suggestion | Add a tested `residenceStep(residence)` in `places.ts`, use it in both pages, and put the chunk 28 comment at the Companies note. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### NAME-006

**"Place" means a journey position in core and a country in Downlink**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | Core has `JourneyPlace` and `set_journey_place`. Downlink adds `Place` (a country), `downlink_places`, `places.ts`, and `placeLine`, in the same bindings namespace. |
| Why it matters | The word list gives each word one meaning. |
| Suggestion | Rename Downlink's type to a country word and the command to `downlink_countries`, and add Downlink's words to the word list. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### TEST-005

**The committed coverage check reads only Uplink's file**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `the_committed_gmail_coverage_parses_and_names_real_stories` opens only `coverage_path(freeorbit_uplink::ID)`. Downlink's coverage file is not checked. |
| Why it matters | A Downlink coverage row naming a removed story, or failing to parse, goes unnoticed. |
| Suggestion | Loop over `test_data_plugins()`, skip a plugin with no coverage file, and rename the test. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### MOD-052

**Laws::law has no caller**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-DEAD |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `pub fn law(&self, id)` has no caller. The `pub use` of `Laws` hides the dead-code warning. |
| Why it matters | Unused public surface. |
| Suggestion | Drop it until chunk 29 needs it. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### MOD-053

**Which country names take "the" is a hand list in the UI**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-LIST |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `const WITH_THE = new Set(["NL", "GB"])` in the UI, while names live in `data/countries.toml`. |
| Why it matters | A new law covering such a country would not prompt a UI change. |
| Suggestion | Add an optional field per country in `countries.toml`, carried on the view. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### CMT-014

**Two comments disagree on which chunk brings the overview's counts**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `lib.rs:37` says chunks 28 to 31. `Overview.tsx:36` says 29 to 31. |
| Why it matters | One of them no longer holds. |
| Suggestion | Make them agree. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### UI-007

**AppLogo uses an inline style for a fixed value**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `style={{ flex: "none" }}` is not computed. |
| Why it matters | CS-UI allows an inline style only for a computed value. |
| Suggestion | Use a class in a module. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### MOD-048

**Journey status is copied into each plugin**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed on app/shared-journey-status: JourneyStatus and PluginContext::journey_status/start_journey are in plugin-api with one test; both plugins re-export the enum, bindings hold one JourneyStatus, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `JourneyStatus`, `journey_status`, and `start_journey` in `downlink/backend/src/lib.rs` match `uplink/backend/src/lib.rs:134-138` and `:264-291`. Both migrations create the same `journey` table. Downlink needs a serde rename, and `bindings.ts` holds two identical union types. |
| Why it matters | APP-09 is an app story. Each new plugin copies the table, enum, functions, and rename. |
| Suggestion | Put `JourneyStatus` and the journey read and start in `plugin-api`, with one test, and have the plugins call it. |
| Decision | Accept, fix in a session of its own, 2026-11-05 |

### MOD-055

**companies/mine.rs holds validation, search, and storage in one 657-line file**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-SIZE |
| Note | Fixed in chunk 28's commit on downlink/chunk-28-companies, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `mine.rs` has 432 lines of code before its tests at line 434, and 657 in all: wire types (16-124), own-company validation (126-178), the shipped-list search (225-291), and storage (180-223, 293-432). |
| Why it matters | The code alone is past the ~400-line target and the file is past the 600-line flag. A change to the email rule, the search order, or removal opens the same file. |
| Suggestion | Move `check_own`, `email_ok`, `form_ok`, and `OwnProblems` to `companies/own.rs`, and `search`, `search_in`, `ListMatch`, and `ListSearch` to `companies/search.rs`. Leave storage in `mine.rs`. |
| Decision | Accept, fix now in chunk 28, 2026-11-05 |

### ERR-008

**Two company-screen calls drop a failure without a message**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in chunk 28's commit on downlink/chunk-28-companies, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `AddCompany.tsx:40` calls `downlinkCheckOwn` and `Companies.tsx:77` calls `downlinkMyCompanies`, each with `.then` and no `catch`. After startup the global handler drops the rejection. |
| Why it matters | In AddCompany, Save stays disabled with no reason given. In Companies, the list stays stale with no error. |
| Suggestion | Catch both and show the message with `setError` and `ErrorLine`, as the search effect does. |
| Decision | Accept, fix now in chunk 28, 2026-11-05 |

### MOD-056

**pick folds every name on the list once per picked company**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-LIST |
| Note | Fixed in chunk 28's commit on downlink/chunk-28-companies, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `pick` (`mine.rs:303-315`) calls `by_name` for each slug, and `by_name` (`:208-223`) reads and folds every row each time: about k times n folds. |
| Why it matters | Work grows with the list for each new item, which CS-LIST rules out. |
| Suggestion | Build the set of folded names once before the loop in `pick`, and add each new name to it. |
| Decision | Accept, fix now in chunk 28, 2026-11-05 |

### MOD-057

**The ways a company takes requests are worked out twice**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 29's commit on downlink/chunk-29-ask-send, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `requests::ways` is called only from its own test. `SendStep.tsx:24-27` works out the same email, form, post order from the contact, and repeats the labels at lines 124, 138, 158, and 195. |
| Why it matters | The tested rule is not the one that runs, and a fourth way would touch both. |
| Suggestion | Send the ways in `RequestView`, worked out by the Rust `ways`, and have the UI read them. |
| Decision | Accept, fix now in chunk 29, 2026-11-05 |

### MOD-058

**SendStep and LetterStep are over 100 lines each**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in chunk 29's commit on downlink/chunk-29-ask-send, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `SendStep` runs about 188 lines (30-218): the due preview, three handlers, three near-identical way rows, and a nested due-line expression with no test. `LetterStep` runs about 143 lines. |
| Why it matters | A reader has to hold four jobs to change one. |
| Suggestion | A `WayRow` component, a tested `dueLine` helper, and LetterStep's details form split out. |
| Decision | Accept, fix now in chunk 29, 2026-11-05 |

### ERR-009

**mark_sent checks 'already sent' outside the write**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-STATE |
| Note | Fixed in chunk 29's commit on downlink/chunk-29-ask-send, 2026-11-05. Verified by the deep review of chunk 30, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `mark_sent` checks `sent_on` through `request()`, then updates in a second `with_db` with no `AND sent_on IS NULL`. The other setters check and write in one `with_db`. The commands are synchronous today, so they cannot interleave. |
| Why it matters | The guard is not where the write is, which a later async command or second writer would expose. |
| Suggestion | Add `AND sent_on IS NULL` to the UPDATE and treat 0 rows changed as already sent. |
| Decision | Accept, fix now in chunk 29, 2026-11-05 |

### SEC-046

**Two shipped regulator complaint pages are plain http, and the test allows it**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-NET |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. Verified in the light review of 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `gdpr.toml:210` (Estonia, `http://www.aki.ee/`) and `:280` (Liechtenstein complaint form) are `http://`. `laws.rs` `every_complaint_page_is_a_web_address` accepts `http://`. `capabilities/default.json:12` lets the opener open `http://*`. Nothing opens the page yet. |
| Why it matters | The complaint chunk will open this page for the user to type in their complaint. Over plain http, someone on the network can read or swap it. |
| Suggestion | Use the regulators' https addresses where they serve one, and make the test require `https://`. Where none exists, record a decision and say on screen that the page is not encrypted. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### MOD-045

**The plugin id is a string literal in many places**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 19g, 2026-11-03. Verified in the deep review of 2026-11-04. |
| Found | 2026-11-03 |
| Evidence | commands/gmail/mod.rs:14 has const GMAIL = "uplink". plugins/uplink/ui/src/plugin.ts:2 has PLUGIN = "uplink". tools/testdata/src/uplink has 30 copies of const GMAIL or "uplink" in 17 files, for example scenarios.rs:10 and takeout.rs:551. Many backend tests call core.context("uplink"). plugins/uplink/backend/src/lib.rs exports no id constant. src-tauri/src/lib.rs:10 says it is the only place, with apps/desktop/src/plugins.ts, that names plugins. |
| Why it matters | The rename had to touch each one. A copy that drifts from the manifest fails at run time with no plugin with the id, not at compile time, and the lib.rs:10 comment no longer holds. |
| Suggestion | Export pub const ID from freeorbit_uplink, checked against the manifest in manifest_is_valid, and use it in the shell and tools/testdata. Give backend tests one helper for the context, and fix the lib.rs:10 comment. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### NAME-005

**Commands and constants still say gmail for the plugin whose id is uplink**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | The 19g decision says the folders, crate, package, routes, and keychain service follow the id, and does not name the commands. Fixed in chunk 19g, 2026-11-03. Verified in the deep review of 2026-11-04. |
| Found | 2026-11-03 |
| Evidence | architecture.md:102 says plugin commands are namespaced by plugin id (gmail_journey_status). The id is uplink (plugins/uplink/manifest.toml:1), but the plugin commands in src-tauri/src/lib.rs:87-145 are gmail_*, in commands/gmail/, with the constant GMAIL. |
| Why it matters | Gmail now means both the mail source (gmail_imap, mailFromGmail) and the plugin, and the architecture line contradicts the code. |
| Suggestion | Rename the commands to uplink_*, the folder to commands/uplink/, and the constant to UPLINK, or reword architecture.md:102 to say the prefix is gmail_. Add a line to the word list either way. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### UI-005

**The Cloud service group disappears when its load fails, and shows nothing while it waits**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed in chunk 19g, 2026-11-03. Verified in the deep review of 2026-11-04. |
| Found | 2026-11-03 |
| Evidence | CloudGroup.tsx:27 sets error when cloudService() fails, and :37 returns null while service is null. ErrorLine is only inside the group bodies (:68, :116). ToolServerRows.tsx:23-28 handles the same case with a waiting note and the error. |
| Why it matters | A failed load hides the whole group, so the user gets no sentence and nothing to retry. |
| Suggestion | Render the GroupBox with a waiting note, or the ErrorLine, while service is null. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### UI-006

**Accent swatches hard-code the dark-scheme colors**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed in chunk 19g, 2026-11-03. Verified in the deep review of 2026-11-04. |
| Found | 2026-11-03 |
| Evidence | Settings.tsx:26-31 has swatch hex values that copy tokens.css:27, :119, :128 and :135, and :194 applies them as an inline style. The light-scheme accents differ (tokens.css:101, :142, :151, :158). |
| Why it matters | A token change leaves the swatch on the old color, and in Light mode the swatches show the dark colors. |
| Suggestion | Add a swatch token per accent, or a data-accent class that reads the accent's token, and drop the inline style. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### CMT-013

**The job gate's public pieces have no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in chunk 19g, 2026-11-03. Verified in the deep review of 2026-11-04. |
| Found | 2026-11-03 |
| Evidence | jobs.rs:18 pub struct Gate, :30 pub fn new, :41 pub fn wake, and :117 pub struct JobEnv have no doc comment. The other public items in the file do. |
| Why it matters | A reader of Core cannot tell what the gate guards or when wake should be called. |
| Suggestion | One line each, such as: pauses, quit, and which job runs, shared by core and the job thread. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### UI-001

**Raw shadows and radii in stylesheets**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed: `--shadow-menu`, radius tokens, and 50% for circles. Reviewed 2026-11-03 at 14fa2e9, deep: still there. ServiceGuide.module.css:36 has border-radius 999px. Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: two raw radii left, border-radius: 999px in packages/ui-kit/src/Switch.module.css:7 and apps/desktop/src/routes/settings/Settings.module.css:44, against design-system.md:60. Circles use 50%, but there is no token or rule for a pill. Fixed in chunk 19g, 2026-11-03. Verified in the deep review of 2026-11-04. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Select.module.css:61`, `ChecklistControls.module.css:131`, and raw radii in `GuideEditor`, `TellContacts`, `ServiceGuide`, `MoveSteps`, `Guide`, and others. `design-system.md:60` says no raw radius or shadow. |
| Why it matters | Those corners ignore the user's Corners choice. |
| Suggestion | Add `--shadow-menu`, and use the radius tokens. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### TEST-003

**New limits and a UI rule have no test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: the guide limits are tested (guide_proposal.rs:469-493) and usesNote has a test. Core's MAX_SEARCH_CHARS and MAX_PAGE_CHARS (crates/core/src/ai/proposal.rs:16-17, used at :127 and :141) still have no test that sends text past them. Fixed in chunk 19g, 2026-11-03. Verified in the deep review of 2026-11-04. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | MAX_SECTIONS, MAX_ITEMS, MAX_PROMPT_DOMAINS (guide_proposal.rs), and MAX_SEARCH_CHARS, MAX_PAGE_CHARS (proposal.rs) have no test. usesNote and hostOf are logic inside ToolUses.tsx. |
| Why it matters | These limits bound model output and outside text. |
| Suggestion | One small test per limit, and move the line functions to a tested file. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### ERR-002

**Library and storage text reaches the user as it is**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in ca4e2b4. Reviewed 2026-11-03 at 14fa2e9, deep: still there. tell.rs:411 passes lettre text, and placement.rs:392 shows no service. Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: storage and IO errors are plain sentences now. Three paths still pass library text: save.rs:115, :146, :149, :151, :186, :197 map io errors to strings, so a full disk reads 'No space left on device (os error 28)' on MoveItemStep.tsx:103; plugin-api/src/secrets.rs:3, :5 'keychain error: {0}'; core/src/error.rs:31-37 'plugin x is turned off'. Fixed in chunk 19g, 2026-11-03. Verified in the deep review of 2026-11-04. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `commands/mod.rs:30-35` turns any `Display` into the message. `plugin-api/src/error.rs:17-22`, `core/src/error.rs:5-12`, and `imap.rs:106` give library text. `run.rs:231-238` has plain sentences on the copy path only. `tell.rs:370`, `:377-380`, and `jobs.rs:190` pass raw text. |
| Why it matters | A mistyped server shows a resolver error with nothing to do next. |
| Suggestion | One mapping from `ImapError` to a sentence on all paths. A plain sentence in `CommandError` for storage and IO errors. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### MOD-030

**The same status is worked out in several places, some from display text**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 386110e, with `CopyPhase` and one rule for who is still to tell. Reviewed 2026-11-03 at 14fa2e9, deep: still there. Overview.tsx:179 compares display text, and Still to tell is written twice. Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: one branch on display text left, copyResult(folder, site) === 'Same.' at Copy.tsx:292. Every other status comes from phase or state. Fixed in chunk 19g, 2026-11-03. Verified in the deep review of 2026-11-04. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | Copy state: `view.rs:173-183`, `Copy.tsx:38-48`, `Move.tsx:324-334`. `Copy.tsx:56-67` branches on a pill's text, and `Move.tsx:315` tests `note.startsWith("Ready.")`. "Still to tell" is at `TellContacts.tsx:34`, `:134`, `:382`, `:428`, and `tell.rs:322`, `:348`. |
| Why it matters | A new state or a change of words needs every copy changed by hand. |
| Suggestion | Return the phase and pending count from the backend, and map a phase to words in one function. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### MOD-047

**The gh release view field list is written twice, and the exported copy is never used**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-DEAD |
| Note | Fixed in chunk 19e, uncommitted: FIELDS removed, and a test pins the fields publish.yml asks for. Verified in the deep review of 2026-11-04. |
| Found | 2026-11-04 at b93125e |
| Evidence | publish.mjs:17 exports FIELDS, which nothing imports. publish.yml:50 writes the same five fields out by hand, and the comment on FIELDS says the workflow uses it. |
| Why it matters | If problems() needs another field, the constant may change but the workflow not, and the check runs on missing data with no test to catch it. |
| Suggestion | Delete FIELDS, or pin it to publish.yml with a test. |
| Decision | Accept, fix now, 2026-11-04. |

### SEC-045

**Publish checks that each installer has a .sig but never verifies it**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-SUPPLY |
| Note | Fixed in chunk 19e, uncommitted: Publish downloads the draft's files and verifies each signature and latest.json before publishing. Checked against the real v0.1.0-rc.1 draft. Verified in the deep review of 2026-11-04. |
| Found | 2026-11-04 at b93125e |
| Evidence | problems() checks only asset names, states and sizes. publish.yml goes from gh release view to gh release edit --draft=false. Signatures are verified only at staging (feed.mjs:61). The publish.yml header says it checks the signatures, which overstates it. |
| Why it matters | A draft changed after staging by someone with write access would be published. The updater would refuse it, but a first-time download would not. |
| Suggestion | Download the draft's installers and .sig files in Publish and run verifyFile with UPDATE_PUBLIC_KEY before publishing, or record in Known gaps that Publish trusts the draft as staged. |
| Decision | Accept, fix now, 2026-11-04. |

### SEC-042

**The release build runs downloads nobody checks, and then signs the installers**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-SUPPLY |
| Note | Also listed as Unpinned build downloads under the chunk 19c to 19e open questions in build-order.md. Fixed in chunk 19h on branch chunk-19h (729717d), 2026-11-04. The AppImage tools are checked against recorded hashes and the Windows SDK tree hash held on two fresh downloads and a cache hit. Verified 2026-11-04: AppImage tools re-checked; the Windows SDK tree hash was dropped as an accepted risk in the threat model. |
| Found | 2026-11-03 |
| Evidence | build.yml:82-85 says Tauri downloads linuxdeploy and its AppImage plugin from the plugin's continuous release, not pinned, then runs pnpm tauri build --bundles appimage. build.yml:73-74 says the Windows SDK and CRT that cargo-xwin downloads are not pinned by hash, and the cache at :75-78 is keyed only on the cargo-xwin version. release.yml:87-98 signs what that build uploaded with TAURI_SIGNING_PRIVATE_KEY. Only cargo-xwin is pinned (:70). |
| Why it matters | SEC-SUPPLY asks that a download is checked against its hash or signature before use. A changed upstream file would go into the installer, and our key would sign it, so the signature check in tools/release/feed.mjs:52 cannot tell. Not under Known gaps in the threat model. |
| Suggestion | Download linuxdeploy and its plugin at fixed releases, check them against SHA-256 values kept in the workflow, and place them where the bundler looks. Check the cached xwin SDK against a recorded hash. Or add both to Known gaps as an accepted risk with its reason. |
| Decision | Accept, fix in its own chunk before 19e, 2026-11-03. |

### SEC-043

**Nothing checks that the bundler used the pre-checked AppImage tools**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-SUPPLY |
| Note | Fixed in chunk 19h, 2026-11-04. Tested on sample folders; the first build on main proves it in CI. Verified 2026-11-04: build.yml re-hashes the tools after the AppImage build. It checks only AppRun* and *.AppImage names. |
| Found | 2026-11-04 |
| Evidence | build.yml:94-104 checks each tool once, before Build the AppImage (:106-107), and places it in $HOME/.cache/tauri. The bundler skips a download only when a file of that exact name is in its tools folder, which follows XDG_CACHE_HOME. After the build nothing checks the folder again or fails when the bundler fetched a file itself. tools/release/build-tools.txt:3-5 says a CLI update may need new rows. |
| Why it matters | After a CLI update that renames a tool, or a moved cache folder, the bundler would quietly fetch the unchecked file again, including the continuous plugin, and the build would stay green. The CLI is locked at 2.12.4, so this needs a reviewed lockfile change first. |
| Suggestion | After Build the AppImage, run sha256sum -c on the tools folder again, and fail if it holds a file build-tools.txt does not list. |
| Decision | Accept, fix now in chunk 19h, 2026-11-04. |

### SEC-044

**The Windows SDK tree hash covers the real files but not where the links point**

| Field | Value |
| --- | --- |
| Status | superseded |
| Severity | Low |
| Confidence | Low |
| Rule | SEC-SUPPLY |
| Note | Fixed in chunk 19h, 2026-11-04. Tested on sample folders; the first build on main proves it in CI. 2026-11-04: the tree hash and its link check were dropped, by Ken, as an accepted risk in the threat model. |
| Found | 2026-11-04 |
| Evidence | build.yml:121 hashes find crt sdk -type f, and :123 only counts the links. The cache step comment at :83-84 says the whole tree is checked. Some links point at a parent folder (troubleshooting.md, the Windows SDK tree hash entry). |
| Why it matters | A changed link in a restored cache could point the linker outside the hashed files. Only this workflow writes that cache. |
| Suggestion | Fail when any link resolves outside .cache/xwin/xwin, with realpath and a prefix test, since link targets themselves differ between downloads. Or reword the comment to say the real files. |
| Decision | Accept, fix now in chunk 19h, 2026-11-04. |

### ERR-004

**One failed mailbox check stops the watch for good**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | save_check is the only writer of watch_state.problem (watch.rs:282, :287). view (:96-102) turns a stored problem into Takeout mode, should_check (:136-139) goes false, and run returns at :248-250 before it signs in, so nothing clears it. FinishWatch.tsx:45 hides Check now. |
| Why it matters | One start with no network ends mailbox watching permanently. |
| Suggestion | Keep trying while the problem is unreachable, clear refused when the sign-in changes, and keep Check now. Test that a later good check clears it. |
| Decision | Accept, fix now, 2026-11-03. |

### MOD-037

**On the checklist is defined three times, and a service accepted from the watch cannot be moved**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | scan.rs:322-345 and checklist.rs:174-200 count scanned, accepted, and added rows. placement.rs:446-460 leaves out accepted rows, and require_service and require_in use it. |
| Why it matters | Moving an accepted service fails with raw text naming no service. |
| Suggestion | Have read_bare and require_visible use scan::visible_orgs, and keep the count rule in one place. |
| Decision | Accept, fix now, 2026-11-03. |

### MOD-038

**A shown proposal rebuilds the whole checklist on every poll, and Move polls each second with nothing running**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-LIST |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | chat_state runs read_proposal on every poll (chat.rs:353-355), and guide_row calls scan::status then .find (guide_proposal.rs:66). Move.tsx:35 and Prepare.tsx:74 poll at a fixed 1000ms. Downgraded by verify: no user-visible slowdown shown. |
| Why it matters | Work is repeated while nothing changes, the pattern MOD-029 stopped elsewhere. |
| Suggestion | Build guide_row on scan::visible_row, and poll fast only while a job runs. |
| Decision | Accept, fix now, 2026-11-03. |

### ERR-005

**Changing a line permission while its server is down erases the pick**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATE |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | tool_uses.rs:115-116 drops a saved pick that is not listed, ToolUses.tsx:93 sends null, and :162 overwrites server and tool. |
| Why it matters | A briefly down server plus one change loses the user choice. |
| Suggestion | Keep the saved pick when only the permission changed. |
| Decision | Accept, fix now, 2026-11-03. |

### UI-003

**A tool line says no tool fits when the server was not asked or did not answer**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATUS |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | tool_server.rs:203-207 gives an empty list with the assistant off and for a server that does not answer. tool_uses.rs:272-275 reports NotAllowed for a server that is down. |
| Why it matters | The status names the wrong state and sends the user to the wrong place. |
| Suggestion | Carry not answering and assistant off as their own states. |
| Decision | Accept, fix now, 2026-11-03. |

### UI-004

**The tool lists show nothing while they wait**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | ToolServerRows.tsx:23 and ToolUses.tsx:51 render only an empty ErrorLine until the first reply, and tool_server.rs:24 allows 10 seconds per step per server. |
| Why it matters | With a server down the section stays blank for 20 seconds or more. |
| Suggestion | Show a short waiting line while the list is null. |
| Decision | Accept, fix now, 2026-11-03. |

### CMT-010

**A comment sits on the wrong function, and three lines no longer hold**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | guide_proposal.rs:151 sits above broken_step. :1-2 and :78 say nothing else goes to the assistant, while proposal.rs:143-146 adds search and page text. docs/app/project-structure.md:83 is out of date. |
| Why it matters | A wrong line about what a model receives misleads the next reader. |
| Suggestion | Move the comment and reword the lines. |
| Decision | Accept, fix now, 2026-11-03. |

### MOD-039

**Long components that MOD-031 did not cover**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | Accounts.tsx:37 is 199 lines, MoveItemStep.tsx:41 is 151, MoveCheck.tsx:13 is 134. |
| Why it matters | Actions hide the page, and each step repeats its markup. |
| Suggestion | Move Accounts actions into a hook, and split the two move components. |
| Decision | Accept, fix now, 2026-11-03. |

### MOD-040

**The test helper installed is copied five times in one crate**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | fn installed at lib.rs:320, guide.rs:377, placement.rs:539, checklist.rs:216, export.rs:320. |
| Why it matters | A change to how a test opens core means five edits. |
| Suggestion | One shared cfg(test) helper beside fixture. |
| Decision | Accept, fix now, 2026-11-03. |

### STD-004

**The Overview shows fixed statuses, and a rule against that**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | Medium: a frame could intend this |
| Rule | Proposed |
| Note | Fixed in bdeffe9, and CS-STATUS is added. Reviewed 2026-11-03 at 14fa2e9, deep: still there. Overview.tsx:228-229 and MoveCheck.tsx:44-48 still do not read the state. Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Overview.tsx:116` counts only Prepare and Finish, `:135` prints "of 4 parts done", `:230` fixes Accounts at Not started, and `:203` shows "After an import" for an IMAP copy. |
| Why it matters | At the end of the journey the Overview says 2 of 4 parts done and Accounts not started. |
| Suggestion | Add "A status on a screen comes from the state it names, and a placeholder has a comment and a chunk." Compute the Accounts and Move parts. |
| Decision | Accept, fix now, 2026-11-03. |

### ERR-001

**A failed copy, send, or archive job shows no reason, and a failed copy can stick**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in ca4e2b4, with a test. Reviewed 2026-11-03 at 14fa2e9, deep: still there. A failure at moving/copy/run.rs:40-44 leaves folders Pending with no reason. Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Shell.tsx:140` shows only running and paused jobs. In `copy/run.rs`, after `set_states(..Copying)` at `:72`, `?` exits at `:145`, `:154`, `:161`, `:177`, and `:180` skip `fail_all`. `view.rs:168-192` sets an empty message. `tell.rs:182-202`, `watch.rs:100-103`, and `takeout.rs:175` drop the job's message. |
| Why it matters | A removed drive leaves folders on Copying with no reason. Picking a non-Takeout file on Finish looks as if nothing happened. |
| Suggestion | Add the failed job's message to `CopyView`, `Tell`, `Watch`, and the extras status. Turn any copy error into `fail_all`. |
| Decision | Accept, fix now, 2026-11-03. |

### NAME-002

**"Tool" means two different things in the assistant code**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed: a plugin's kind is an action, and `ai/tools.rs` is `ai/actions.rs`. The table `declined_ai_tool` keeps its name, since a released migration may not change. Fixed 2026-11-02 before the commit of chunk 12b. 2026-11-02: code is renamed, but `lib.rs:411` and `:422` keep `_tool_id` for an action, and comments at `assistant.rs:1` and `proposal.rs:44` still say tool. Fixed the remaining names and comments. Fixed 2026-11-02 after fa95b45. 2026-11-02: the old word remains at `permissionLines.ts:15`, `:68`, `commands/app.rs:213`, `project-structure.md:35`, `:82`, and `architecture.md:62`, `:66`, `:178`. Fixed the remaining words in code and docs. Reviewed 2026-11-03 at 14fa2e9, deep: still there. Old word in commands/assistant.rs:47, :79, ai/types.rs:86. Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | In `proposal.rs`, `tool_id` and `require_tool` (`:51`) mean a plugin's assistant tool. `ToolCall`, `tool_call` (`:62`), `tool_text`, and `ProposalState.tool` mean the user's server tool. `assistant_read_proposal` takes both `tool_id` and `tool_text` (`plugin-api/src/lib.rs:109-112`). |
| Why it matters | A reader works out from context which one a name means, in code that decides what is sent where. |
| Suggestion | Keep "tool" for the user's server and name the plugin's kind "action" or "helper tool", or the reverse. |
| Decision | Accept, fix now, 2026-11-03. |

### NAME-003

**Three words in the list have a second meaning in code**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-NAME |
| Note | Fixed: `WatchSender`, `mail_is_from_gmail`, and "cloud service" as a fixed phrase. Reviewed 2026-11-03 at 14fa2e9, deep: still there. was_source, mail source, and Proposals for watch senders remain. Fixed 2026-11-03, after the deep review at 14fa2e9. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `watch.rs:50` `Proposal`, `gmail_imap.rs:54`, `:63`, `:191` source, `commands::app::cloud_service` and `cloud.rs:87`. |
| Why it matters | `FinishWatch.tsx:3` imports a `Proposal` that is not the word list's proposal. |
| Suggestion | `WatchSender` and `mail_origin`, and `cloud_model`, or an exception in the list. |
| Decision | Accept, fix now, 2026-11-03. |

### DEP-011

**async-executor 1.14.0 is yanked**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | SEC-DEP |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 |
| Evidence | `cargo deny check advisories` gives `warning[yanked]` for async-executor 1.14.0, and `Cargo.lock:236-237` pins it. It comes in through zbus 5.19.0, by secret-service 5.2.0, zbus-secret-service-keyring-store 1.0.1, and keyring 4.2.0 to dealphabet-core, and by tauri-plugin-opener 2.7.2 to dealphabet-desktop. It has no RustSec advisory. |
| Why it matters | A yanked version is one its author withdrew, usually for a defect, and this one sits on the keychain path. |
| Suggestion | Run `cargo update -p async-executor`, then scan again. If no other version resolves, accept the risk and say why. |
| Decision | Accept, fix now, 2026-11-03. |

### SEC-041

**The catalog model step runs in a temp folder with a name anyone can guess**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-MODEL |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 |
| Evidence | `model_step.rs:138-141` builds `temp_dir().join(format!("dealphabet-catalog-{}", std::process::id()))` and calls `fs::create_dir_all`, which accepts a folder that already exists, with no owner check and no mode. `:151` calls only `remove_dir`, which does nothing on a folder that holds files. threat-model.md:43 says the model runs in an empty folder. |
| Why it matters | Another account on the computer can make that folder first and put a `CLAUDE.md` in it. Whether `--setting-sources ""` stops `claude` reading it is not settled. The model holds only web search and web fetch, so the reach is small. |
| Suggestion | Make the folder with `tempfile::tempdir()`, which gives a unique folder only this account can open, or use `create_dir` and fail when it exists. Check once whether `claude` reads a `CLAUDE.md` there. |
| Decision | Accept, fix now, 2026-11-03. |

### CMT-012

**Five public functions in the catalog TUI have no comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 |
| Evidence | No doc comment on `Picker::open` (tui/app.rs:74), `App::new` (tui/app.rs:197, which also runs `refresh`), `screen` (tui/draw.rs:58), `Move::from_key` (tui/scroll.rs:20), or `Scroll::go` (tui/scroll.rs:55). `open` also skips dotfiles, puts folders first, and filters on mail endings. |
| Why it matters | A reader cannot tell what these do from the name, especially `open` and `go`. |
| Suggestion | Add a one-line comment to each. |
| Decision | Accept, fix now, 2026-11-03. |

### ERR-007

**The catalog model step returns a bare String error**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 |
| Evidence | `ModelStep::ask` (`model_step.rs:35`) and `ClaudeCode::ask` (`:137`) are public and return `std::result::Result<String, String>`. `run_batch` wraps the error at `:97` with `.map_err(CatalogError::new)`. |
| Why it matters | A second error type sits beside `CatalogError` across a public function. |
| Suggestion | Return the crate's `Result<String>` from `ask`, and drop the `map_err` at `:97`. |
| Decision | Accept, fix now, 2026-11-03. |

### TEST-004

**page_addresses drops a real page when a picture word is earlier on its line**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-TEST |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. Verified in the deep review of 2026-11-03 at df0b4bd, after chunk 19g. |
| Found | 2026-11-03 |
| Evidence | `label` gathers every word on the line since the last address (`tool_uses.rs:336`), and `:341` tests `label.contains(name)` for each of `PICTURE_LABELS` (`:317`). In `{"title": "Change profile image", "url": "https://help.x.test/p"}` the help page is dropped. "logout" and "logon" contain "logo". The test at `:415-434` puts its JSON picture field right before the address, so it never has a title. |
| Why it matters | Find takes its 3 pages from this list, so a dropped help page is one fewer useful read. |
| Suggestion | Match only the label right before the address, as the decision of 2026-11-03 says, and add a test with a one-line JSON result whose title says image or logout. |
| Decision | Accept, fix now, 2026-11-03. |

### CMT-011

**public_https says it keeps the tool off this computer, and it does not**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-CMT |
| Note | Fixed 2026-11-03. Verified 2026-11-03 in the light run on c2975d1..07595ee. |
| Found | 2026-11-03 at c2975d1 |
| Evidence | The comment at checks.rs:146-147 overclaims: a name resolving to 127.0.0.1 passes, and pages.rs does no IP check. Certificates are checked against public roots, and redirects stay on one host, so an ordinary local service fails the handshake. |
| Why it matters | The comment promises more than the check gives. |
| Suggestion | Reword the comment to what it checks. |
| Decision | Accept, fix now, 2026-11-03. |

### ERR-006

**The catalog screens hide a read failure, and every spawn error says not installed**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed 2026-11-03. Verified 2026-11-03 in the light run on c2975d1..07595ee. |
| Found | 2026-11-03 at c2975d1 |
| Evidence | app.rs:124 shows an unreadable draft as a blank pane, and :132 hides read errors other than a missing file. model.rs:45 reports every spawn error as not installed. |
| Why it matters | The screen names the wrong state. accept reads the draft itself, so nothing bad ships. |
| Suggestion | Log the read error, and match NotFound for the not-installed sentence. |
| Decision | Accept, fix now, 2026-11-03. |

### STD-006

**The catalog model step can read and write any file while it reads web pages**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | Medium |
| Rule | New rule for a model tool scope |
| Note | SEC-MODEL added to the rubric and the threat model. The model step now holds web tools only, in an empty folder, confirmed by a denied read and write test. |
| Found | 2026-11-03 at c2975d1 |
| Evidence | model.rs passes bare Read, Write, and WebFetch with no path limit, no denied tools, and no working directory. .claude/settings.local.json has no deny rules. SKILL.md asks the model to stay in the batch folder, as an instruction only. Read also reaches .cache/catalog/candidates.toml, the personal service list. The threat model has no boundary for this step. |
| Why it matters | A hostile page could steer the model to read a secret and send it out through a fetch, or write a source file or a build.rs that the next cargo run executes, with no prompt in -p mode. Corrected by verify: .claude and .git are protected paths. |
| Suggestion | Scope the tools to the batch folder, run in a folder holding only that, and add a rule and a threat-model boundary for a model that holds tools. |
| Decision | Accept, fix now, 2026-11-03. |

### UI-002

**Inline styles with fixed values**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium: a boundary may keep them so it works if the CSS fails |
| Rule | CS-UI |
| Note | Fixed with tokens and a class. Reviewed 2026-11-03 at 14fa2e9, deep: still there. appState.tsx:90 and ErrorBoundary.tsx:21 keep inline styles. Fixed 2026-11-03, after the deep review at 14fa2e9. Reviewed 2026-11-03 at c2975d1, light: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `appState.tsx:90`, `ErrorBoundary.tsx:21`, `Icon.tsx:115`. |
| Why it matters | 13px is a banned size. |
| Suggestion | Use a class, or say why the boundary needs it. |
| Decision | Accept, fix now, 2026-11-03. |
### SEC-040

**The panel says nothing is sent while a search on Allow is on its way**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | SEC-CLAIM |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Reviewed 2026-11-03 at c2975d1, light: now fixed. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | panelNotes.ts:5 adds the tool line only when tools has a name, and :11 otherwise says nothing is sent. note_tool runs only after a call succeeds (proposal.rs:123, :137). |
| Why it matters | For up to 60 seconds the panel states something untrue. |
| Suggestion | Set a tool-in-use field from the plan before the call, and build the line from it. |
| Decision | Accept, fix now, 2026-11-03. |

### SEC-039

**A line on Allow moves to another server tool when its pick is not listed**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | SEC-CLAIM |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Reviewed 2026-11-03 at c2975d1, light: now fixed. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | tool_uses.rs:114-120 falls through to the only fitting tool on any server, and listed holds only servers answering now. planned keeps ask false. remove_tool_server keeps allow. |
| Why it matters | Allow carries to a tool and host the user never allowed for that plugin. |
| Suggestion | Treat an automatic pick as Ask unless it equals the saved choice. |
| Decision | Accept, fix now, 2026-11-03. |

### SEC-038

**Uninstall keeps Allow, while a reinstall says it asks each time**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | SEC-CLAIM |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Reviewed 2026-11-03 at c2975d1, light: now fixed. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | uninstall with delete_data (lifecycle.rs:96-100) omits the delete that delete_data has at :126-129. install writes only declined lines (:47-51). permissionLines.ts:75 says it asks each time. |
| Why it matters | The user approves a line whose wording is false. |
| Suggestion | Move the delete into clear_plugin_work, and reset lines at install. |
| Decision | Accept, fix now, 2026-11-03. |

### SEC-037

**A restored backup brings Allow, so a service name goes to a restored server with no question**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-TRUST |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Reviewed 2026-11-03 at c2975d1, light: now fixed. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | backup.rs:255-266 clears a non-local Ollama address and leaves tool_server and plugin_tool_use. tool_uses.rs:175-188 plans a restored allow row with ask false. The Known gap at docs/app/threat-model.md:64 covers the address only. |
| Why it matters | A crafted backup can send each Find to a server the user never entered, with no prompt. |
| Suggestion | On restore, reset permissions to ask, and clear tool servers off this computer as the Ollama address is. |
| Decision | Accept, fix now, 2026-11-03. |

### SEC-036

**answer_tool_ask checks neither the plugin nor the assistant setting**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | SEC-CMD |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Reviewed 2026-11-03 at c2975d1, light: now fixed. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | proposal.rs:223-251 and commands/assistant.rs:210-217 have no require_on and no assistant setting check. set_enabled, uninstall, and set_assistant_on leave parked in place. |
| Why it matters | A parked step can still call the tool and a model for a plugin that is off, or with the assistant off. |
| Suggestion | Check require_on and the assistant setting first, and drop the parked proposal when either turns off. |
| Decision | Accept, fix now, 2026-11-03. |

### SEC-035

**A proposal waiting on Ask each time keeps the model it started with**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-CLAIM |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. Reviewed 2026-11-03 at c2975d1, light: now fixed. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | proposal.rs:95-99 parks the Ask, which holds a fixed target (chat.rs:120). proposal.rs:250 restarts it. set_plugin_model (ai/panel.rs:60-64) does not touch held.proposal.parked. The select at apps/desktop/src/shell/AssistantPanel.tsx:207 stays active while the card waits. |
| Why it matters | After picking a local model the panel says it runs on this computer, and Send still goes to the cloud service, against APP-31. |
| Suggestion | In answer_tool_ask, rebuild the target with chat_target before restarting, or end the parked proposal when the model changes. |
| Decision | Accept, fix now, 2026-11-03. |

### STD-005

**The advisory scans leave out fuzz/Cargo.lock, which resolves a different zip from the app**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | SEC-DEP addition |
| Note | Rule added to SEC-DEP on 2026-11-03, the scan covers fuzz/Cargo.lock, and zip is aligned at 9.1.3. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | SKILL.md passes only Cargo.lock and pnpm-lock.yaml. fuzz/Cargo.lock has zip 9.2.2, and Cargo.lock has zip 9.1.3. |
| Why it matters | Fuzz code has no advisory check, and a clean fuzz run covers a zip the app does not ship. |
| Suggestion | Scan every committed lockfile, and keep the zip versions aligned. |
| Decision | Accept, fix now, 2026-11-03. |

### CMT-009

**Comments that no longer hold**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed, and the SMTP port moved into `Tell`. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `tell.rs:215-216`, `Move.tsx:29-30`, `chat.rs:46`, `project-structure.md:82`. Verify lowered `TellContacts.tsx:21`, which describes the test server, but the SMTP port is decided in the UI while `tell.rs:375` branches on it. |
| Why it matters | A wrong comment misleads the next reader. |
| Suggestion | Correct the lines, and move the port into `Tell`. |
| Decision | Accept, fix now, 2026-11-02. |

### CMT-008

**Public functions with no one-line comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium: the scan counts plain getters |
| Rule | CS-CMT |
| Note | Fixed: the scan lists 11 left, all plain getters or constructors. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | 109 in `structure.txt`, such as `jobs.rs:123`, `core/lib.rs:94`, `view.rs:20`, `tell.rs:95`. |
| Why it matters | `state` and `view` do much more than their names say. |
| Suggestion | Add the line, file by file. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-032

**Three backend functions hold several jobs**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in 7e9511f. `copy_pass` (135 lines) and `moving::view::state` (132) stay long, since they run straight through one job. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `moving/copy/run.rs:19` 187 lines, `moving/view.rs:20` 146, `tell.rs:95` 110. |
| Why it matters | `run` mixes control flow with the failure handling in ERR-001. |
| Suggestion | A `CopyPass` with `prepare`, `copy_one`, and `finish`, `check_done()`, and `load_tell(conn)`. |
| Decision | Accept, fix now, 2026-11-02. |

### ARCH-004

**Journey rules are back in the shell's Gmail commands and start-up**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | project-structure.md, apps/desktop |
| Found | 2026-10-31 at f7e848e |
| Evidence | `commands/gmail/prepare.rs:157-170` decides a new Gmail source drops archive jobs and forgets the file. `commands/gmail/finish.rs:22-31` holds a queueing rule. `src-tauri/src/lib.rs:161-170` holds the watch's 15-minute timer. `commands/mod.rs:3` says the rules live in core or the plugin. |
| Why it matters | The plugin's tests cannot reach these rules, and a second plugin would add its own timer to the shell. |
| Suggestion | Have the plugin return what the shell should do, and give the plugin API a periodic hook. That may need a plugin-api change. |
| Decision | Accept, fix now, 2026-11-02. |
| Note | Fixed 2026-10-31, in the commit that sets this status. The plugin returns `CoreStep`s, and `Core::apply` carries them out: `gmail_imap_connect` returns them with its problem line, and `finish/watch.rs` holds the queueing rule and the 15 minutes. `Plugin::tick_every` and `Plugin::tick` are the periodic hook, `Core::tick` runs whichever plugin is on and due, and the shell's one timer names no plugin. Ken chose this shape on 2026-10-31. Plain delete-then-start pairs in the commands stay. Verified 2026-10-31 by the review at be1c00e. 2026-11-02: reopened and lowered to Low by verify. `prepare.rs:72-75`, `:83-86`, `:94-97`, `accounts.rs:33-36`, `moving.rs:55-64`, `:150-154`, and `tell.rs:79-81` order drops, clears, and starts in the shell, while `prepare.rs:161` and `finish.rs` take `CoreStep`s from the plugin. Fixed in 7e9511f, with `CoreStep::Plugin`. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |

### MOD-036

**The plugin's most-changed file is mostly migrations and re-exports**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-TYPES |
| Note | Fixed in 386110e. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `backend/src/lib.rs:122-351` is `MIGRATIONS`, 230 of 509 lines. |
| Why it matters | The `Plugin` impl is hard to find. |
| Suggestion | Move the constant to `migrations.rs`. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-035

**Moving between parts is written by hand in seven places, in two forms**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 386110e. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `TellContacts.tsx:124`, `:196`, `Move.tsx:96`, `Finish.tsx:124`, `Overview.tsx:26`, `ScanTab.tsx:14`, `MoveItemStep.tsx:277`. |
| Why it matters | Any plugin UI will need it. |
| Suggestion | `openPart(pluginId, part)` in `plugin-client`. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-033

**Unused types, a state nothing writes, and an unused dependency**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-DEAD |
| Note | Fixed in 386110e. `serde_json` was a false report, since `tauri::generate_context!` uses it, so it is listed as ignored. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Checkpoint` and `JobId` in `plugin-api/src/jobs.rs`. `JobState::Queued` is never written. `Move.tsx:180-184` cannot happen. `Tell.done` and `Tell.total` are unread. `serde_json` in `src-tauri/Cargo.toml:20`. |
| Why it matters | Each `Queued` arm suggests a state that does not exist. |
| Suggestion | Remove them. Add `JobState::is_active()` if a check stays. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-029

**Checklist order scans the list inside a sort, and runs every second**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | Medium: a timing at 2,000 rows would settle it |
| Rule | CS-LIST |
| Note | Fixed in 386110e. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `placement.rs:223-228` and `:289-293` run `.find` inside a sort. `Accounts.tsx:69` and `Overview.tsx:90` poll every second, `Overview.tsx:65` writes each time, and `guide.rs:306-310` loads the whole list to find one row. |
| Why it matters | Work grows faster than the data, on a timer, while nothing has changed. |
| Suggestion | A name map before the sort, a direct lookup in `shipped_service`, and fast polling only while a job runs. |
| Decision | Accept, fix now, 2026-11-02. |

### TEST-002

**UI logic has no test, and the test command covers only the ui-kit**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in 2872fc4, with pure logic moved out of components. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `replyBlocks.test.ts` is the only UI test file. Untested: `permissionLines.ts`, `tellStatus`, `copyResult`, `copyNote`, `fromGmail`, `itemNote`, `splitServer`, `dayLabel`, `kindsLine`, `webAddress`, `formatBytes`, `percent`. |
| Why it matters | `webAddress` claims the same rule as the backend with nothing to hold it there. |
| Suggestion | Widen the test command and start with the pure functions. |
| Decision | Accept, fix now, 2026-11-02. |

### TEST-001

**Limits and fixes with no test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in 2872fc4. The proxy test fails without the fix. Pause is tested, and the batch size is not. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `MAX_QUESTION_CHARS`, `MAX_DATA_CHARS`, `MAX_NAME` and `MAX_DISTINCT` in `organizations.rs`, `.no_proxy()`, `HEADER_BATCH` and pause, and the tgz progress. |
| Why it matters | A limit nobody tests can go quietly, and these guard against crafted input. |
| Suggestion | One small test per limit, at limit + 1, and a loopback test with `HTTP_PROXY` set. |
| Decision | Accept, fix now, 2026-11-02. |

### ERR-003

**Public archive functions return a bare String**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in 19239db for the archive. `filters::parse`, `providers::parse`, and `check_address` keep a bare String, since that text is the sentence shown under a field or a shipped-file check. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `archive.rs:80`, `:92-98`, `:331-336`, `:417`, `:496`, `tgz.rs:14`, `filters.rs:22`, `providers.rs:81`, `setup.rs:138`. |
| Why it matters | Callers wrap each with `.map_err(PluginError::Other)`. |
| Suggestion | Return `PluginError`. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-034

**Opening the picked archive is written six times**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 19239db. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `save.rs:25-28`, `copy/run.rs:158-162`, `watch.rs:284-288`, `takeout.rs:211-215`, `:247-254`, `scan.rs:181-188`. Only two check for an empty list. |
| Why it matters | The checks already differ between copies. |
| Suggestion | `archive::open(ctx, key)`. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-028

**The archive walk is written three times, and the tgz copy lost its progress**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 19239db. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `takeout/archive.rs:120-148` and `:337-347` are one listing pass. `:171-206`, `:207-245`, and `:355-389` are one class match. `progress(` is only at `:152` and `:198`, so tgz at `:233-238` never reports. `kind` is a string. |
| Why it matters | A .tgz read stays at 0% until it ends, and a new class means editing both branches. |
| Suggestion | One `walk(files, kind, visit)`, with `kind` an enum. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-031

**Page components hold their state, rules, and every branch in one body**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in c31b7c2 to 6f5a7fa, a commit per screen, with pure functions out first and tests beside them. Nothing changed on screen: the text and control names of 29 screen states and 97 states through dialogs, reorder mode, each Move step, and the panel match a capture from before the split. What stayed long: `SectionEditor` 186, with no state of its own, only fields bound to one section. `Catalog` 171, `Prepare` 165, `Checklist` 157, and `AssistantPanel` 140 hold their state and small named actions, and pass the rest down, so about a third is the prop list. `ForwardMail` 125, three steps in order. `useTell` 122, one owner for what the tab keeps across a visit to the results. `Move` 114, `AddressStep` 104, `TellContacts` 104, and `PluginDetail` 101 run straight through. `Accounts` 191 and `GuideEditor` 163 were not part of this finding. Reviewed 2026-11-03 at 14fa2e9, deep: now fixed. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Checklist.tsx:23` 311 lines, `TellContacts.tsx:44` 307, `Catalog.tsx:43` 289, `Move.tsx:31` 280, `AssistantGroup.tsx:46` 225, `Prepare.tsx:44` 205, `Overview.tsx:80` 199, `AssistantPanel.tsx:102` 188, `SectionEditor` 186, `Setup.tsx:11` 180, `Followup.tsx:47` 172. |
| Why it matters | Each screen change means reading 200 to 300 lines, and logic in a component cannot be tested alone. |
| Suggestion | Split into named pieces and hooks, with pure functions out first. |
| Decision | Accept, fix last and on its own, since it is the riskiest, 2026-11-02. |

### SEC-021

**A Takeout read keeps every distinct header value, and re-copies the sets every 32 messages**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | Medium |
| Rule | SEC-PARSE |
| Note | Fixed by merging once per mailbox, and `MAX_DISTINCT` in `limits.rs`. Fixed 2026-11-02 before the commit of chunk 12b. 2026-11-02: the re-copy is gone and counts are capped, but no byte limit applies, and each value can reach the 256 KB header block (`mail_pass.rs:81-95`, `limits.rs:36-40`). Fixed: a value past `MAX_SUMMARY_VALUE` is not kept, so a summary has a byte limit. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `mbox.rs:124-167`: `record` adds to `folder_sets`, `delivered_to`, `to`, `header_names`, `domains`, `charsets`, and `encodings` with no count limit, and `limits.rs` has no constant for them. `mail_pass.rs:60` calls `merge` after every 32 messages, and `:80-84` clones each whole cumulative set. |
| Why it matters | Memory grows with distinct values in the decompressed mail, and time is quadratic. A crafted archive of about a million messages with unique senders means billions of string clones on the read job. One fixture with a million distinct senders would settle the severity. |
| Suggestion | Merge once at the end of a mailbox, or add only what is new. Add a limit in `limits.rs` for distinct values kept. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-023

**A restored backup decides where the keychain's mail passwords go, and the watch sends one with no click**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High |
| Confidence | High |
| Rule | SEC-TRUST |
| Note | Fixed with `set_server_secret` and `server_secret`. The SMTP host is set by the send confirmation, and restored jobs are gone, so that path needs a fresh confirm. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `imap.rs:71-73`: `kept_account` takes the host from `ctx.host()` and the password from `ctx.secret()`, and nothing links them. The host is the `approved_host` row in `app.sqlite` (`files.rs:95-108`). The password is saved bare (`copy.rs:165`, `gmail_imap.rs:151`). `apply_pending_restore` leaves those rows (`backup.rs:237-243`). `lib.rs:207-213` ticks at launch, and `watch.rs:158-164` and `:238-241` sign in with no user action. `tell.rs:360-364` and `gmail_imap.rs:196-205` pair their passwords the same way. |
| Why it matters | A backup naming another IMAP host sends the new mailbox password there at the next launch, and TLS does not help. It also happens with no attacker: connect A, back up, reconnect to B, restore. |
| Suggestion | Store `host:port` inside each keychain entry and refuse a mismatch in `kept_account` and `tell::run`. Add a test that restores a changed host. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-024

**A paused job in a backup runs on Resume, with restored paths and recipients, and skips the send confirmation**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | Medium: a test that restores a paused `tell-send` row and calls `resume_jobs` would settle it |
| Rule | SEC-TRUST |
| Note | Fixed: a restore deletes job and `save_target` rows. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `jobs.rs:274-280` sets every paused row running. `Resume.tsx:27` calls it from the launch offer. `tell.rs:354-365` sends the restored message to the restored `tell_pick` list, and the confirmation is only on `gmail_tell_send`. `save.rs:86` and `:144` write to the restored `save_target` path, truncating it (`files.rs:71-76`). |
| Why it matters | One Resume press can mail a crafted message from the new mailbox, against "Nothing is sent until you confirm", or overwrite any file the user can write. |
| Suggestion | On restore, delete job and `save_target` rows, or mark them so each needs its own start. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-026

**The service scan has no limit on rows, and rewrites all of them every 32 messages**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | Medium: a fixture with a million distinct sender domains would settle it |
| Rule | SEC-PARSE |
| Note | Fixed with `MAX_DISTINCT`, `MAX_NAME`, and a save every 5 seconds. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `organizations.rs:70-89`: `orgs`, `org.domains`, and `org.addresses` have no cap. `scan.rs:160-161` calls `save` every 32 messages, and `:231-266` deletes and reinserts every row inside `with_db`. |
| Why it matters | A crafted Takeout gets the unbounded memory and quadratic work SEC-021 removed from the read pass. While a save runs, every command on the plugin database waits. |
| Suggestion | Apply `MAX_DISTINCT` to organizations and each row's sets, and write only changed rows or save on a fixed time. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-027

**The mailbox watch holds every INBOX header block in memory, unattended**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | Medium: measuring a mailbox of about 10,000 messages with 256 KB headers would settle it |
| Rule | SEC-PARSE |
| Note | Fixed: `each_header` fetches 500 at a time, keeps nothing, and checks pause. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `imap.rs:287-299`: `headers` fetches `1:*`, and `out` keeps every block up to 256 KB, with no count or total. `watch.rs:240-246` runs this in one `block_on` with no pause, every 15 minutes. |
| Why it matters | A stranger can send large-header mail, and a server can list any number of messages. Either can fill memory on a timer, and Pause cannot stop it. |
| Suggestion | Fetch in batches like `walk`, keep only what `absorb` needs, and check pause between batches. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-028

**Service names go into the Markdown table unescaped**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-INJECT |
| Note | Fixed: table cells use `markdown_text`. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `export.rs:185-190`: `markdown_cell` handles only `\`, `\|`, and line breaks. `:112` uses it for the service name, and `:127` uses the fuller `markdown_text`. The name can be a stranger's `List-Id` phrase (`organizations.rs:168-171`). |
| Why it matters | A name such as `![x](https://evil.example/p.png)` becomes a remote image or a live link when the export is rendered. |
| Suggestion | Run `markdown_text` first, then escape the pipes. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-029

**The sender topic sends a stranger's name to the model with no length limit**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-PROMPT |
| Note | Fixed: `marked_data` cuts outside text at 8,000 characters in core, with `cut_name` and a limit on domains. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `assistant.rs:107-109`: `sender_context` uses `row.name` whole. `cut_name` is only in `guide_proposal.rs`. `guide_proposal.rs:78` joins all of `row.domains`. `chat.rs:294-311` caps conversation lines, and the topic context has no cap. |
| Why it matters | A stranger's text can push the instructions out of a small model's context, and adds cost at a cloud service with each question. |
| Suggestion | Cut a topic's context once in core, and use `cut_name` in `sender_context`. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-030

**A draft sends mail-derived text and earlier model output as the user's own words**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium: settled by whether `takeout_owner` counts as outside text |
| Rule | SEC-PROMPT |
| Note | Fixed: a draft goes through `marked_data`, with a fixed user line. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `actions.rs:133-136` sends `draft.request` as `user` with no `DATA_NOTE`. `assistant.rs:127-133` builds it from `takeout_owner` and `tell.body`, which can hold an earlier draft. Neither has a limit. |
| Why it matters | A crafted Takeout or an earlier reply reaches the model as an instruction, and the result goes into a message the user may send. |
| Suggestion | Send the request as data under `DATA_NOTE`, with a fixed user line. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-031

**A restored Ollama address gets questions and topic data with no new consent**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium: settled by whether this joins Known gaps |
| Rule | SEC-NET |
| Note | Fixed: a restore clears an Ollama address off this computer. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `assistant.rs:165` and `panel.rs:101-104` use the restored address after `check_address`. `ASSISTANT_ON` and `DEFAULT_MODEL` restore with it. An https address passes. The panel names the server. |
| Why it matters | A user can send checklist rows and questions to a server they never entered. A cloud address needs a key and a confirmation, and this needs neither. |
| Suggestion | Clear `ollama_address` on restore unless it is on this computer, or ask once as `CloudConfirm` does. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-032

**Saved mail files use default permissions, and a failed save leaves its part**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium: checking a real install's umask would settle it |
| Rule | SEC-STORE |
| Note | Fixed: new files are 0600 and the data folder 0700 on Unix. A partial mail file stays, because a retry resumes it. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `files.rs:71-76` and `:90` create files with no mode. No non-test code sets permissions. `save.rs:86-128` has no cleanup when a job fails. |
| Why it matters | A whole mailbox in an mbox can be readable by other accounts, and a partial copy can outlive its job. |
| Suggestion | Open these with mode 0600 on Unix, and remove the part on failure when nothing can resume it. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-033

**HTTP clients follow a system proxy, including for this computer**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium: a run with `HTTP_PROXY` pointed at a listener would settle it |
| Rule | SEC-CLAIM |
| Note | Fixed: `.no_proxy()` for this computer. Not tested with a real proxy. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `net.rs:25-28`, `:37-41`, and `runner.rs:88` never call `.no_proxy()`, and reqwest uses proxy settings from the environment by default. |
| Why it matters | If loopback is not exempt, chat to `127.0.0.1`, with the runner key, goes in plain text to the proxy while the panel says nothing is sent anywhere. |
| Suggestion | Call `.no_proxy()` for loopback targets, or on all these clients. |
| Decision | Accept, keep the proxy for cloud services, 2026-11-02. |

### SEC-034

**The panel leaves the tool out when the model is not local**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium: checking the panel with a tool and a remote model would settle it |
| Rule | SEC-CLAIM |
| Note | Fixed: all three panel lines name the tool, and Settings says when a tool is not encrypted. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `AssistantPanel.tsx:272-279`: only the local branch names the tool, though `proposal.rs:17` calls it in all cases. `check_address` allows a tool over plain http on the private network, and no screen says it is not encrypted. |
| Why it matters | A service name goes to a third server without being mentioned, and possibly in clear text on the network. |
| Suggestion | Add the tool to all three lines, and show the not-encrypted wording in `ToolServerRows`. |
| Decision | Accept, fix now, 2026-11-02. |

### CMT-004

**Working functions in the assistant files have no one-line comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-CMT |
| Note | 2026-11-02: most functions now have their line. `Shell.tsx:169` (`JobLink`) and `chat.rs:118` (`Chats::with`) have none. Fixed. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-10-31 at be1c00e |
| Evidence | `chat.rs:75`, `:126`, `assistant.rs:153`, and functions in `fetch.rs`, `models.rs`, and `Shell.tsx`. |
| Why it matters | STD-002 narrowed the rule to this kind of function. |
| Suggestion | Add the line to each. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. The working functions have their one-line comment. |

### CMT-007

**Working functions in files in this change have no one-line comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `guide.rs:67,71,108,137,214,235,280,289,302,319`, `guide_proposal.rs:321`, `ui/src/format.ts:13,19,24,41,53,65,71,90,95`, `GuideEditor.tsx:47,51,55,67,71,77,92`, `runner.rs:57`, `tool_server.rs:147`, `cloud.rs:136`. |
| Why it matters | `tidy_section` drops blank rows and refuses bad addresses, and `start_server` starts a process. A reader has to infer both from the body. |
| Suggestion | Add one line to each as the file is next changed. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-025

**The runner program is never checked after its first unpack, and a chosen data folder brings its own**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Low |
| Confidence | Medium: settled by whether a user-picked data folder is inside the trust line |
| Rule | SEC-SUPPLY |
| Note | Verify lowered this from Medium: `MODELS` is not in a backup (`copy.rs:27-34`), so it needs a whole folder from an attacker. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `models.rs:386-389`: `model_home` takes whatever `find_server` finds. `runner.rs:67-73` runs it. `fetch.rs` checks only the archive's hash, once. `location.rs:57-64` accepts any folder with an `app.sqlite`. |
| Why it matters | A crafted folder picked on the missing-folder screen, or a moved data folder on a disk someone else can write, runs unpinned code at the first question. |
| Suggestion | Check the program and its libraries against pinned hashes before each start. |
| Decision | Accept risk, 2026-11-02. It needs a whole folder from an attacker. |

### SEC-020

**A restored backup decides where the keychain's cloud key goes**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High |
| Confidence | High |
| Rule | SEC-NET |
| Note | Takes over the rest of SEC-019. Fixed by tying the key to its address inside the keychain entry, so a restored address never gets it and a same-address restore keeps working. `cloud_target` and `check_cloud` check the scheme, and `tool_call` and `tool_server` run `check_address`. A restored tool address is not cleared: it passes those checks, and it gets only the service names of the restored data. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `cloud.rs:271-282` reads the address from `app.sqlite` and the key from the keychain, with no `check_address` or https check. `check_cloud` (`:197-204`) is the same. Consent is `cloud_confirmed:<address>`, also in `app.sqlite`. A restore replaces that file, and nothing in `data_folder` touches `cloud_` settings. There is one key entry, `cloud_api_key`. `tool_server.rs:264-275` uses a saved `TOOL_ADDRESS` with no check. |
| Why it matters | A backup that sets the address, its consent flag, and the default model sends the saved key and the user's questions there on the next question, with no confirmation, even over plain http. It also happens without an attacker: connect A, back up, reconnect to B, restore. B's key goes to A. SEC-012 fixed this class for Ollama only, and the cloud branch at `panel.rs:86-88` returns before that check. |
| Suggestion | Clear `cloud_address`, `cloud_model`, `cloud_confirmed:*`, and any `cloud:` model choice on restore, or bind the key to its address in the keychain entry. Run the `connect_cloud` scheme check in `cloud_target` and `check_cloud`, and `check_address` in `tool_call`. Add a test that restores a changed address. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-022

**The mark that keeps local messages from a cloud service can be cleared on a move back**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | SEC-NET |
| Note | Fixed with `earlier_fresh`, which a move back puts back. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `chat.rs:408-423`: `mark_fresh_start` overwrites `fresh_from` when the chat moves, then sets it to `None` when `!moved && fresh_from == Some(lines)`, and the earlier mark is not restored. Two local lines, then cloud A with one question, then reconnect to B and pick it, then reconnect to A and pick it. The two local lines go to A. |
| Why it matters | Lines never sent to a cloud service go to one, against "The messages above are not sent to it" (`AssistantPanel.tsx:81`). It needs two reconnects with no question in between. |
| Suggestion | Keep the line count of the last send per address, or clear the mark only when no earlier mark was replaced. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-020

**The https scheme check is repeated in one file**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | 2026-11-02: a third copy now, at `guide_proposal.rs:168` (`same_page`), `:200` (`is_https`), and `:311-312` (`saved_section`), so its "until that code is next touched" condition is met. Fixed with `https_url`. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at a1a622a |
| Evidence | `services/guide_proposal.rs:164` (`is_https`) and `:266` (`saved_section`) make the same check. `guide.rs` `web_address` is a different rule, since it accepts http. `saved_section` has no direct test. |
| Why it matters | What the panel lists as left out and what `saved_section` keeps could drift apart. |
| Suggestion | Share the check inside `guide_proposal.rs`, and test `saved_section` directly. |
| Decision | Accept, fix with MOD-026, 2026-11-02. |

### MOD-021

**chat.rs keeps the assistant's shared types above its logic**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-TYPES |
| Note | Fixed with `ai/types.rs`. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `chat.rs:25-215` holds 8 constants and 9 of 12 type definitions before the first logic. `Speaker`, `ChatLine`, `ProposalState`, `DraftState`, `Ask`, and `DATA_NOTE` are used in `proposal.rs:8` and `tools.rs:8`, and `Target` in `cloud.rs:18`. |
| Why it matters | Types used by two or more files go in the feature's `types.rs`, and an existing file moves when next changed. A reader passes 190 lines to reach the streaming logic. |
| Suggestion | Move the state types to `crates/core/src/ai/types.rs`. Leave the private `Delta*` types and reply limits. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-022

**The Gmail UI has a file named constants.ts, holding a third hand copy of the tool ids**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-TYPES |
| Note | Fixed: ids come from the bindings, and the file is `plugin.ts`. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `plugins/degoogle-gmail/ui/src/constants.ts` holds the plugin id, four tool ids, and `TAKEOUT_PAGE`. The ids are also typed in `manifest.toml:40-52`, `backend/src/assistant.rs:15-17`, and `guide_proposal.rs:18`. `plugin_tests/assistant.rs:245` covers the Rust side only. |
| Why it matters | A renamed tool makes `useAssistantTools(PLUGIN).includes(...)` quietly false, and the button vanishes with no error. |
| Suggestion | Rename by purpose, such as `assistantTools.ts`. Exporting the ids through the bindings would remove the UI copy. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-023

**The no-redirect HTTP client is written by hand at each call**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed with `no_redirect_client` and `no_redirect_async_client` in `net.rs`. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `chat.rs:274-280`, `cloud.rs:110-115`, and `assistant.rs:125-130` each build a blocking client with `Policy::none()`. `tool_server.rs:73-78` does so for the async client. |
| Why it matters | Refusing redirects keeps a request on its checked host, and each new caller has to remember it. |
| Suggestion | Add one builder in `net.rs` that takes the limits. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-024

**A proposal's state is three fields reset in three places, and starting a question is written three times**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed with `HeldProposal`, `Held::end_proposal`, `Core::ask`, and `Ask::start`. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | The reset of `chat.proposal`, `proposal_reply`, and `tool_text` is at `proposal.rs:70-72`, `:176-178`, and `tools.rs:82-84`. `ask_about` at `tools.rs:66-69` changes `topic_source` without it. The `Ask` block plus spawn is at `chat.rs:477-487`, `proposal.rs:96-110`, and `tools.rs:135-148`. |
| Why it matters | A new field on a proposal must be reset at each site, and a missed site goes unnoticed. No live fault was found from `ask_about`. |
| Suggestion | Hold them in one `Option<HeldProposal>`. Add one helper that builds and starts an `Ask`. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-025

**read_with and save_with are test seams with no test**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-BOIL |
| Note | Fixed: each pair is one function. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `guide_proposal.rs:253` and `:340` each say "with the catalog passed in, so tests can use their own". Only their one-line wrappers call them (`:249`, `:336`). |
| Why it matters | Each is a wrapper pair for nothing, and the comment does not hold today. Verify lowered this to Info: the cost is small. |
| Suggestion | Fold each pair into one function, or export them and use them in tests. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-026

**"A blank label becomes the address" is written three times**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed with `label_or_address`. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `guide_proposal.rs:229-233` (`proposal_link`), `:321-326` (`saved_label`), and `guide.rs:259-263` (`tidy_section`). |
| Why it matters | What the panel shows and what Save stores come from separate code, against the promise at `ProposalCard.tsx:29`. |
| Suggestion | Share one small function, with MOD-020's fix. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-027

**apps/desktop/src/routes is past the CS-FOLDER line, with a Settings group in it**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FOLDER |
| Note | Fixed: `routes/settings/`. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `routes/` has 12 code files. Six belong to Settings: `Settings`, `AssistantGroup`, `CloudGroup`, `ToolServerRows`, `UpdatesGroup`, and `DataDialogs`. `Shell.tsx:9` imports `RestoredNote` from `routes/DataDialogs.tsx`. |
| Why it matters | The rule applies when a change adds a file past the line, and six files share one job. |
| Suggestion | Move the Settings pieces to `routes/settings/` as a commit of its own. |
| Decision | Accept, fix now, 2026-11-02. |

### STD-003

**Add a rule that text from mail reaching a model is marked as data**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | None fits, a proposed SEC- rule |
| Note | Added SEC-PROMPT to code-standards.md. `row_facts` goes under `DATA_NOTE`, and the name is cut at 120 characters. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `chat.rs:36` says topic data "can come from a stranger's mail", and `:393-395` puts `DATA_NOTE` before it. `guide_proposal.rs:125` sets `request: row_facts(&row)`, and `proposal.rs:101` sends it as a plain `user` message. `row.name` comes from a List-Id phrase (`organizations.rs:167-171`) with no length limit. The same name goes into the user's tool query (`tool_server.rs:138`). |
| Why it matters | A sender can put instructions in text the model treats as the user's request, and steer the tool's query. Output reaches only the proposal card, https-only links, and the user's Save. A link on the sender's own domain is not marked. |
| Suggestion | Add "SEC-PROMPT. Text that comes from outside the app and reaches a model is sent as marked data, never as the user's words." Send `row_facts` under `DATA_NOTE` and cap the name's length. |
| Decision | Accept, fix now, 2026-11-02. |

### CMT-006

**Two cloud helpers have no one-line comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | 2026-11-02: both now have their line. |
| Found | 2026-11-02 at 4708a71 |
| Evidence | `cloud_id` and `confirmed_key` had no `///` line. |
| Why it matters | CS-CMT asks for one on each function. |
| Suggestion | Add a line to each. |
| Decision | Accepted, fixed in the same chunk, 2026-11-02. |

### SEC-019

**A cloud key could go over plain http on a private network**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-NET |
| Note | 2026-11-02: `connect_cloud` refuses anything else, tested by `a_key_is_never_sent_over_http_on_the_network`. |
| Found | 2026-11-02 at 4708a71 |
| Evidence | `connect_cloud` took the address through `check_address`, which allows http for any private-looking host. The key went out with `bearer_auth` at `cloud.rs:66` and `chat.rs:269`. Settings said https, but nothing enforced it. |
| Why it matters | A real key would cross the network in clear text, and it went against the 2026-11-02 decision. |
| Suggestion | Accept https only, plus http on this computer. |
| Decision | Accepted as Medium, fixed in the same chunk, 2026-11-02. |

### SEC-002

**Archive entries, lines, and messages are read into memory with no size cap**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-PARSE |
| Note | 2026-10-31: two gaps remain. `mbox.rs:299` and `:315` still use `read_until`, and `:329` builds a whole message in memory, on the path `moving/save.rs:107` uses. `moving/save.rs:136-142` keeps every contacts entry in `parts`, capped each but not in total. 2026-10-31: the save path holds one entry at a time, but the read pass still keeps every parsed contact, with no total across entries (`takeout/archive.rs`, `contact_cards`). |
| Found | 2026-10-30 at 76fa728 |
| Evidence | Whole-entry reads: archive.rs:323-326 (vCard), archive.rs:363-366 (filter XML), moving.rs:680-684 (contacts, all held at once), moving.rs:734-737 (calendars). Unbounded lines and blocks: mbox.rs:207-208 (`read_until`), mbox.rs:163-172 (a message with no blank line puts its body in the header lines), mbox.rs:381-408 (one whole message for the IMAP copy), archive.rs:712-713 (calendar lines). No `.take(` on any reader. |
| Why it matters | Deflate can expand about 1000 to 1, so a small crafted entry or a one-line mbox can force gigabytes of allocation and crash the app during the Takeout read. |
| Suggestion | `Read::take(MAX)` per kind of entry, returning the existing "could not be read" error. Cap line and header-block length in the mbox reader, and skip and count an oversized message in the copy. |
| Decision | Accepted, 2026-10-30. Accepted again, for a session of its own, 2026-10-31. Accepted again, in the parsing session, 2026-10-31. |
| Fixed | 2026-10-30, in 11c38ea. New backend/src/limits.rs: vCard and calendar entries are capped at 128 MiB and filter XML at 16 MiB through `read_entry` (archive.rs, moving/save.rs), returning the "could not be read" error. mbox and calendar lines are cut at 64 KiB and still counted in full, and a header block keeps at most 256 KiB. `each_message` visits a message over 64 MiB with `too_big` and no bytes, and copy.rs counts it as turned away. Tests: `a_long_line_is_cut_and_keeps_its_ending`, `an_entry_past_its_cap_is_refused`, `long_lines_are_cut_but_counted_in_full`, `a_message_too_big_to_hold_is_visited_without_bytes`. Not covered: `copy_messages` (the move's mail file) still holds one whole message and reads unbounded lines, because cutting would change the copied bytes. |
| Fixed again | 2026-10-31, on `claude/sec-002-streaming-905a30`. The mail file now streams, so a message of any size, the 64 MiB ones the IMAP copy skips included, is copied whole and byte for byte. `copy_messages` reads at most `MAX_LINE` at a time, holds at most `MAX_HEADER_BLOCK` plus one piece of a message to read its labels, then writes the rest as it reads. A label past that block is not seen, so such a message counts as Archived. Contacts: one pass finds any "All Contacts" file, a second writes each chosen entry and drops it, so one entry of at most 128 MiB is held. An entry over that cap still gives the "could not be read" error, and now leaves a part-written contacts file, which the next save replaces. Tests: `a_one_line_message_past_the_cap_is_copied_in_pieces`, `a_large_message_left_out_writes_nothing`, `a_skipped_large_message_is_neither_counted_nor_written`, `from_inside_a_long_line_does_not_start_a_message`, `headers_with_no_end_stop_being_held_at_the_block_cap`, `only_the_all_contacts_file_counts_as_it`, and in tools/testdata `a_message_with_very_long_lines_is_saved_byte_for_byte` and `group_files_are_saved_only_when_there_is_no_all_contacts_file`. Not covered: the saved mail file has no size cap, so a crafted archive can fill the disk it is saved to. |
| Fixed third time | 2026-10-31, in the parsing session's commit. Contacts kept from all of an archive's vCard files stop at 256 MiB, counted once parsed in `ContactFiles`, and past that the read gives the "could not be read" error. `contacts::parse` joins folded lines as they pass and no longer holds a `String` per line, which could cost far more than the 128 MiB file. The same gap on filters is closed: one archive's filter files share the 16 MiB cap. Tests: `contacts_past_the_archive_total_are_refused`, `filter_text_past_its_total_is_refused`. Not covered: the saved mail file still has no size cap, as noted in the row above. |

### SEC-009

**A .tgz member's long name or PAX block has no size cap**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | medium |
| Rule | SEC-PARSE |
| Found | 2026-10-31 at be1c00e |
| Evidence | tar 0.4.46 reads GNU long-name and PAX blocks with `read_all`, bounded only by the block's own header. `takeout/archive.rs` and `data_folder/backup.rs` iterate `entries()`, so a block is read before any check runs. `entry.size()` counts only the final member. |
| Why it matters | Long names compress very well, so a small crafted archive can force gigabytes of allocation. The user picks the file, which makes this less likely. |
| Suggestion | Use `entries().raw(true)` with a cap, in a small shared reader. |
| Decision | Accepted, in the parsing session, 2026-10-31. |
| Fixed | 2026-10-31, in the parsing session's commit. New `crates/plugin-api/src/tar_records.rs` sits between the decompressor and `tar`: past the end of a member, a read may go only 1 MiB further before the next member, or it fails. The readers in `takeout/tgz.rs`, `takeout/archive.rs`, and `data_folder/backup.rs` use it. This differs from the suggestion: `raw(true)` drops PAX sizes, which a member past 8 GiB may need, and the long paths `unpack_in` uses. The cap takes its position from what `tar` reports, so a PAX size cannot hide a record inside a body. A GNU sparse member is refused, because its size is not its bytes. `tgz.rs` is split out of `archive.rs` to keep it under CS-SIZE. Paths listed from one `.tgz` stop at 256 MiB in all, since a capped name times 500,000 entries would still be large. Tests: six in `tar_records.rs`, `a_long_name_past_the_cap_is_refused_and_one_inside_it_is_read`, `listed_paths_past_their_total_are_refused`, `a_backup_with_a_tar_record_past_the_cap_is_refused`, and the fixtures `takeout-long-name.tgz`, `takeout-deep-path.tgz`. Not covered: `ai/fetch.rs` still calls `entries()` plain on the runner archive, which the finding did not name. |

### SEC-015

**One vCard can hold unlimited addresses, and the duplicate check is quadratic**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-PARSE |
| Found | 2026-10-31 at be1c00e |
| Evidence | `takeout/contacts.rs:66` runs a linear check for each EMAIL line, with no count limit, and `parse` has no pause check. |
| Why it matters | One crafted card can hold the job thread for hours. |
| Suggestion | Cap addresses per card. |
| Decision | Accepted, in the parsing session, 2026-10-31. |
| Fixed | 2026-10-31, in the parsing session's commit. A card keeps its first 100 addresses and drops the rest, so the duplicate check stays small and `parse` is linear in the file. Test: `a_card_keeps_at_most_its_cap_of_addresses`. |

### SEC-016

**IMAP limits trust the server's stated size, or apply after the data is in memory**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-PARSE |
| Found | 2026-10-31 at be1c00e |
| Evidence | `gmail_imap/pass.rs:117` tests `RFC822.SIZE` from the server, `:204` treats a missing size as 0, and `fetch_body` keeps whatever arrives. Header limits run after parsing. |
| Why it matters | A hostile or broken server at a user-entered host can force large allocations. |
| Suggestion | Drop a body larger than `MAX_MESSAGE`, treat a missing size as too big, and reword the comment. |
| Decision | Accepted, in the parsing session, 2026-10-31. |
| Fixed | 2026-10-31, in the parsing session's commit. A missing `RFC822.SIZE` counts as too big, a body past `MAX_MESSAGE` is dropped whatever was stated, and the `MAX_MESSAGE` comment says what it bounds. `fetch_heads` drops a header past `MAX_HEADER_BLOCK`, and a Message-ID past 998 bytes is not kept. Tests: `a_missing_or_large_stated_size_is_not_fetched`, `a_body_past_the_limit_is_dropped_whatever_was_stated`, `a_message_id_past_the_limit_is_not_kept`. Not covered: these run on bytes async-imap already holds, and its 512 MiB buffer cap is what bounds one response. The tests check the two rules and do not run against a hostile server. |

### SEC-017

**A Date header's zone can put a quote into the APPEND command**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-PARSE |
| Found | 2026-10-31 at be1c00e |
| Evidence | `zone_ok` tests length and sign only, and `imap.rs:336` wraps the date in quotes with no escaping. A split on whitespace means no space or line break can arrive. |
| Why it matters | The impact is limited to a malformed command for that message. |
| Suggestion | Check the zone's digits. |
| Decision | Accepted, in the parsing session, 2026-10-31. |
| Fixed | 2026-10-31, in the parsing session's commit. `zone_ok` now needs a sign and four digits, so a quote cannot reach the APPEND command. Test: `a_date_zone_must_be_a_sign_and_four_digits`. |

### SEC-010

**The panel can say "Nothing is sent anywhere" while the question goes to Ollama**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-NET |
| Found | 2026-10-31 at be1c00e |
| Evidence | `panel.rs:80-90` falls through to `Target::Ollama` when `downloaded_paths` finds no runner. `runs_here` looks only at `ready_models`, so it says local. A new pinned runner build leaves the old folder empty, so this is reachable after an app update. |
| Why it matters | With Ollama on another computer, the user's words leave the machine under a screen that says they do not. |
| Suggestion | A ready model with no runner refuses. Never fall through to Ollama for a listed id, and use one function for both answers. |
| Decision | Accepted, fix now, in chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `model_home` is the one answer for chat and the panel. A listed model with no runner refuses, and nothing goes to Ollama. |

### MOD-014

**The runner's process code sits in the download file, and a starting model holds a lock**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-10-31 at be1c00e |
| Evidence | `ai/fetch.rs` holds the process code, and `runner.rs:46` builds a throwaway `DownloadControl`. `Runner::address` holds its mutex through the start, up to ten minutes, and `stop`, `touch`, and `stop_if_idle` take the same mutex. |
| Why it matters | A model that is starting cannot be stopped, so quit, restart, Remove, and the shell's one timer can each wait up to ten minutes. |
| Suggestion | Move the process code to `runner.rs` with its own stop flag, and start outside the lock. |
| Decision | Accepted, fix now, in chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. The process code is in `runner.rs`. A start holds its own lock, and a counter of stops ends it. `stop` waits for that, so no process outlives the app. |

### SEC-011

**The runner takes requests from anything that can reach its loopback port**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-NET |
| Found | 2026-10-31 at be1c00e |
| Evidence | `fetch.rs:219-221` passes no `--api-key`, and the port is found by binding and dropping a listener. |
| Why it matters | Another local user, or a web page able to reach the port, can use the model and may see prompts. |
| Suggestion | Pass a random per-start `--api-key`, and send it from `Ask::stream`. |
| Decision | Accepted, fix now, in chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. Each start gets a random key, passed in `LLAMA_API_KEY` so it is not in the process list. The pinned build b12017 answered 401 without it. |

### SEC-012

**Chat sends to the saved address without checking it again**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-NET |
| Found | 2026-10-31 at be1c00e |
| Evidence | `list_models` runs `check_address`, and chat uses the stored string directly. A restore replaces `app.sqlite`, so an address can arrive without `set_ollama_address`. |
| Why it matters | A crafted backup can set a plain http public address that chat would use. |
| Suggestion | Call `check_address` when the URL is built. |
| Decision | Accepted, fix now, in chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `chat_target` runs `check_address`, so a restored address is refused before anything is sent. |

### SEC-014

**Three assistant commands do not check the plugin is installed and on**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-CMD |
| Found | 2026-10-31 at be1c00e |
| Evidence | `chat_state`, `set_plugin_model`, and `dismiss_model_tip` call `self.plugin` only, where `send_chat` and `assistant_panel` call `require_on`. |
| Why it matters | A plugin that is off can have its conversation read and its settings written. The impact is small today. |
| Suggestion | Use `require_on` in all three. |
| Decision | Accepted, fix now, in chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `chat_state`, `set_plugin_model`, and `dismiss_model_tip` use `require_on`. |

### MOD-018

**Core's integration tests repeat the sample plugin and the stand-in server**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-10-31 at be1c00e |
| Evidence | Sample plugins at `core.rs:11`, `data_folder.rs:16`, `plugin_update.rs:10`, and `chat.rs:21`, and stand-ins at `assistant.rs:17`, `chat.rs:68`, and `model_download.rs:63`. |
| Why it matters | Chunk 20d adds more chat tests. |
| Suggestion | A `crates/core/tests/common/mod.rs`. |
| Decision | Accepted, with MOD-017 and MOD-019, 2026-10-31. |
| Fixed | 2026-10-31, in f2925a1 and the commit that moves `data_folder.rs` onto the shared module. `crates/core/tests/stand_ins/mod.rs` holds the sample plugin, the server loop, the file server, `sha`, and `runner_archive`. The name is `stand_ins`, not `common`, because CS-NAME rules out `common`. `plugin_ticks.rs` keeps its `Ticker`, which does a different job. |

### NAME-001

**A test-data function is named for a spec row**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | 2026-11-02: renamed to `shares_by_status`. The name suggested in the finding did not fit, since the shares are by status. 2026-11-02: verified by the light review of chunk 20f. `scenarios.rs` uses `shares_by_status`. |
| Found | 2026-11-02 at a1a622a |
| Evidence | `tools/testdata/src/degoogle_gmail/scenarios.rs:287` is `fn d10_shares`, and the test at `:613` repeats it. The data value `profile: "d17"` and the generated `Takeout-d17.zip` carry the same label. |
| Why it matters | The name says nothing to a reader without the test-data spec. |
| Suggestion | Name it for what it holds, such as `share_by_size_band`. |
| Decision | Accepted, for the function name only, 2026-11-02. |

### CMT-005

**New assistant functions have no one-line comment**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | 2026-11-02: each of the ten functions now has its line. 2026-11-02: verified by the light review of chunk 20f. Each of the ten functions has its line. |
| Found | 2026-11-02 at a1a622a |
| Evidence | No comment above `crates/core/src/ai/tools.rs:28` (`require_tool`) and `:39` (`read_topic`), `plugins/degoogle-gmail/backend/src/assistant.rs:21` (`topic`), `:49` (`provider_prompts`), `:59` (`provider_context`), `:89` (`sender_context`), or `services/guide_proposal.rs:101` (`ask_with`), `:163` (`is_https`), `:214` (`read_with`), `:281` (`save_with`). |
| Why it matters | `require_tool` and `ask_with` carry checks, and a reader has to infer that from the body. |
| Suggestion | Add one line to each. |
| Decision | Accepted, 2026-11-02. |

### SEC-008

**A chat reply has no total size limit**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-PARSE |
| Note | 2026-11-02: verified by the light review of chunk 20f. `read_stream` bounds a reply with `MAX_REPLY_BYTES` and `MAX_REPLY_LINE`. |
| Found | 2026-10-31 at be1c00e |
| Evidence | `crates/core/src/ai/chat.rs:167` caps each line, and `append` grows the reply with no total. `REPLY_LIMIT`, 10 minutes, is the only other bound. `chat_state` clones the whole conversation, and the panel polls every 200 ms. |
| Why it matters | A faulty or hostile server at the Ollama address can stream gigabytes and crash the app. |
| Suggestion | Keep a running total, and end the reply with the "stopped early" line past it. |
| Decision | Accepted, fix now, in chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. A reply past 256 KB stops with the "stopped early" line and keeps what came. |

### SEC-013

**Conversations travel in plain http on the local network**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | SEC-NET |
| Note | 2026-11-02: verified by the light review of chunk 20f. `check_address` refuses http outside private hosts, and an Ollama address carries no secret. |
| Found | 2026-10-31 at be1c00e |
| Evidence | `check_address` allows http for private hosts. Before 20c that carried a model list, and now it carries the conversation. The panel names the server, not that the link is unencrypted. |
| Why it matters | Someone on the same network can read text that may quote mail. Ollama has no TLS of its own. |
| Suggestion | Record the exception, and say "not encrypted" in the panel for an http address. |
| Decision | Accepted, fix now. Plain http on the user's own network is an allowed exception, and the panel says the link is not encrypted, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. The panel says "and is not encrypted" for an http server. The exception is in decisions.md. |

### ARCH-007

**Starting the watch again still decides in the shell**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | project-structure.md, apps/desktop |
| Note | 2026-11-02: verified by the light review at a1a622a. `finish.rs:61-63` passes `stopped` straight to `watch_set_stopped`, so the shell no longer decides. |
| Found | 2026-10-31 at be1c00e |
| Evidence | `commands/gmail/finish.rs:64-67` decides on `!stopped`, ticks, and applies. |
| Why it matters | It is a journey rule the plugin's tests cannot reach. |
| Suggestion | Have `watch_set_stopped` return `CoreStep`s. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `watch_set_stopped` takes the jobs and returns `CoreStep`s. |

### MOD-015

**jobs.rs keeps its own copy of opening a plugin's database**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-02: verified by the light review at a1a622a. `jobs.rs:380-387` only calls `storage::shared_plugin_db`. |
| Found | 2026-10-31 at be1c00e |
| Evidence | `jobs.rs:377-387` and `lifecycle.rs:131-144` hold the same steps. |
| Why it matters | A change needs two edits. |
| Suggestion | One function over the `plugin_dbs` map. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `storage::shared_plugin_db` is the one function over `plugin_dbs`. |

### MOD-016

**Pieces of the job list are kept in feature modules**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-02: verified by the light review at a1a622a. `APP_JOBS` is defined once in Rust, at `jobs.rs:304`. The one copy left is the TypeScript constant at `Shell.tsx:14`, which cannot be shared without a binding. |
| Found | 2026-10-31 at be1c00e |
| Evidence | `APP_JOBS` is in `ai/models.rs`, and `Shell.tsx` repeats it. `pause_all_jobs` is in `data_folder/location.rs`, and updates call it. `Manifest::validate` accepts the id `app`. |
| Why it matters | A plugin with the id `app` would have jobs that never run. |
| Suggestion | Move both, and refuse `app` as a plugin id. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `APP_JOBS` is in `jobs.rs`, `pause_all_jobs` is in `lib.rs`, and the manifest refuses the id `app` as `RESERVED_ID`. |

### CMT-003

**Comments that no longer hold, and a field no screen reads**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-02: verified by the light review at a1a622a. `settings.rs` and `provider/setup.rs` no longer carry the old wording. |
| Found | 2026-10-31 at be1c00e |
| Evidence | `settings.rs:42` and `:50` mention the sidebar note, and `assistant_ready` is read only by tests. `provider/setup.rs:5` says advanced mode. `jobs.rs:400` and `ticks.rs:25-29` no longer match. |
| Why it matters | The comments send a reader to code that is gone. |
| Suggestion | Correct the lines, and drop `assistant_ready`. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. The comments are corrected and `assistant_ready` is gone. |

### MOD-012

**Small UI pieces are copied, or kept inside one page**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-10-31: `UpdatesGroup.tsx:6` still takes its dialog styles from `DataDialogs.module.css`. 2026-11-02: verified by the light review at a1a622a. `UpdatesGroup.tsx:6` imports `DialogText.module.css`. |
| Found | 2026-10-31 at f7e848e |
| Evidence | `Shell.tsx:166` matches `format.ts:24`. `Overview.tsx:286-290` repeats `Finish.tsx:160-163`. `ChecklistControls.tsx:56` repeats `Select.tsx:38-46`. `const PLUGIN` is in 9 files. `TAKEOUT_PAGE` is in two. `UpdatesGroup.tsx:6-7` takes a date helper and a stylesheet from DataDialogs. |
| Why it matters | The same text and rules drift apart, and a second plugin cannot reuse what sits in Gmail pages. |
| Suggestion | `percent` in plugin-client, a close-on-outside hook in ui-kit, one constants file, and a neutral date helper. |
| Decision | Accepted, with MOD-010, 2026-10-31. Accepted again, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that shares the UI pieces. `percent` and `longDate` (was `backupDate`) are in packages/plugin-client/src/format.ts, with `errorText`, and Shell uses `percent`. `useCloseOnOutside` is in ui-kit, used by Select and by ChecklistControls, which keeps its own Escape. `PLUGIN` and `TAKEOUT_PAGE` are in plugins/degoogle-gmail/ui/src/constants.ts. `watchState` is one function in the plugin's format.ts, for Overview and Finish. Left: UpdatesGroup still imports DataDialogs.module.css for its dialog text. Checked in the app: Select and the filter menu close on an outside click, and the menu on Escape. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `UpdatesGroup` and `DataDialogs` share `DialogText.module.css`. |

### MOD-017

**The Gmail UI has a second size format**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-02: verified by the light review at a1a622a. `format.ts` has no division by 1024 and uses the shared `formatBytes`. |
| Found | 2026-10-31 at be1c00e |
| Evidence | `plugins/degoogle-gmail/ui/src/format.ts:12-17` divides by 1024, and core counts in thousands. |
| Why it matters | The same size reads 5.15 GB in one place and 4.8 GB in another. |
| Suggestion | One rule, from a shared helper or the backend. |
| Decision | Accepted, in a session of their own with MOD-018 and MOD-019, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that shares the size format and core's test stand-ins. `formatBytes` lives in `plugin-client`, counts in thousands with the same steps as core's `format_bytes`, and the Gmail copy is gone. It says "0 B" where core returns nothing, because Gmail shows a size for an empty mailbox. |

### MOD-019

**The test-data plugin folder is past the CS-FOLDER line**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FOLDER |
| Note | 2026-11-02: verified by the light review at a1a622a. The folder has 12 code files plus `plugin_tests/`, and `d17.rs` is now `scan_mailbox.rs`. |
| Found | 2026-10-31 at be1c00e |
| Evidence | `tools/testdata/src/degoogle_gmail` has 17 code files, and `d17.rs` is named for a spec row. |
| Why it matters | A listing does not separate what writes data from what tests the plugin. |
| Suggestion | Group the test modules, and rename `d17.rs`, as a commit of its own. |
| Decision | Accepted, with MOD-017 and MOD-018, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that groups the Gmail test modules. The six test modules moved to `plugin_tests/`, and `d17.rs` is now `scan_mailbox.rs`. The folder holds 10 code files and `mod.rs`. |

### MOD-013

**Mixed folders are past the CS-FOLDER line**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-FOLDER |
| Note | 2026-10-31: the Gmail part is done, with `backend/src` grouped in f1259d3 and `ui/src/pages` in 55a72ce. `crates/core/src` is left, at the start of 20c, so this stays open. Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-31 at f7e848e |
| Evidence | `plugins/degoogle-gmail/ui/src/pages` has 22 code files, `plugins/degoogle-gmail/backend/src` 25, and `crates/core/src` 19, each with groups available. The structure run held this back under its cap, and it was brought back because Ken asked for the new standard to be checked. |
| Why it matters | A folder listing that shows what the code does helps people and agents find code. |
| Suggestion | Group each as a commit of its own, starting with `crates/core/src` at the start of 20c. |
| Decision | Accepted. crates/core/src at the start of 20c, the other two in the refactor session, 2026-10-31. |
| Fixed | 2026-10-31. `crates/core/src` groups `ai/` and `data_folder/`, and the Gmail backend and pages were grouped in the refactor. |

### SEC-004

**A crafted backup can put a program in the runner folder, and the next launch starts it**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High |
| Confidence | medium |
| Rule | SEC-PATH |
| Note | Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-31 at f7e848e |
| Evidence | `crates/core/src/backup.rs:213-219` moves every top-level entry of an unpacked backup into the data folder, except the two markers, and `is_backed_up_entry` is used only when moving old data aside. `unpack_archive` checks entry type and path, not the top-level name. `models.rs:269-271` returns any `llama-server` in the runner folder with no checksum, and `:294` skips the fetch if the model exists. `models.rs:470-481` resumes a paused download from rows the restored `app.sqlite` supplies, on the same launch, and `model_fetch.rs:218` spawns the file. `location.txt` and `move-done.txt` can arrive the same way. |
| Why it matters | A backup file and its passphrase from someone else become a program run as the user, with no further click. The checksum pin does not protect this path. |
| Suggestion | Refuse any top-level entry `is_backed_up_entry` does not accept in `unpack_archive`, and move only those in `apply_pending_restore`. Do not trust a runner folder because a file of the right name is in it. Check the chain with a test. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that closes this review. `unpack_archive` refuses any entry outside what a backup holds, and `apply_pending_restore` moves only those names, so a backup cannot reach `models` or the location files. The runner folder stays unchecked after this, since nothing can now plant in it through a restore. |

### ARCH-005

**The test-data CLI's GreenMail command, scenario list, and `pnpm try` name Gmail**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | project-structure.md, tools/testdata |
| Found | 2026-10-31 at f7e848e |
| Evidence | `tools/testdata/src/main.rs:120-125`, `greenmail.rs:19-20` and `:119`, `scenarios.rs:37-55`, and `try.mjs:32-33`, `:97`, `:219`, `:266`. |
| Why it matters | A second plugin edits all four files. |
| Suggestion | Add the seed, the list, and the hint to `TestDataPlugin`, and have `try.mjs` take the id from `list --tsv`. |
| Decision | Accepted, 2026-10-31. |
| Note | Fixed 2026-10-31: `TestDataPlugin` has `name`, `scenarios`, `scenario_hint`, and `mail_server_seed`, and its `profiles` carry what `pnpm try` says about each. main.rs, greenmail.rs, and scenarios.rs loop over the registry and name no plugin. `GMAIL_USER` and the printed Gmail sign-in are in degoogle_gmail/mod.rs. try.mjs takes the plugin from `list --tsv` and the profiles from the new `profiles <plugin> --tsv`, so `--archive` resolves once the scenario is known. stamp.rs still lists the plugin's dates, and lib.rs its backend, as project-structure.md allows. Verified 2026-10-31 by the review at be1c00e. |

### ARCH-006

**Plugin tests write their own mailboxes and open no fixture file**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | medium |
| Rule | project-structure.md, tools/testdata |
| Found | 2026-10-31 at f7e848e |
| Evidence | `plugins/degoogle-gmail/backend/src/lib.rs:532`, `:627`, `:672`, `archive.rs:589`, `:629`, and `mbox.rs:631` write mail inline. No file in the backend mentions a fixture. |
| Why it matters | Decision 2026-10-29 says a plugin test does not invent a mailbox, since such a mailbox never hears about a spec change. |
| Suggestion | Move these to fixtures or to tests in tools/testdata, or say in project-structure.md that very small parser strings are fine. |
| Decision | Accepted. Allow very small parser strings in project-structure.md, and move the larger cases to fixtures, 2026-10-31. |
| Note | Fixed 2026-10-31: project-structure.md, test-data-process.md, the `design-test-data` skill, and decisions.md allow very small parser strings. The named, paused, and job-thread reads moved from lib.rs to `tools/testdata/src/degoogle_gmail/takeout.rs`, on the tiny and small profiles. The failed read and the archive.rs tests open fixtures, with `takeout-zip64.zip` new. The counts test was dropped, since `a_tiny_archive_matches_its_manifest_and_hides_bodies` covers it. mbox.rs reads the new `mbox-ten-senders.mbox`. No `ZipWriter` is left in the backend. Left inline as parser strings: the short mailboxes in mbox/messages.rs and the rest of mbox.rs, and the small files in takeout/contacts.rs and takeout/filters.rs. Verified 2026-10-31 by the review at be1c00e. |

### MOD-008

**mbox.rs and copy.rs are above 600 lines without their tests**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-SIZE |
| Note | Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-31 at f7e848e |
| Evidence | `mbox.rs` has 624 lines before tests, and `copy.rs` 639, where `run` alone is 188 lines. |
| Why it matters | Each holds several jobs, and both grow with the two mail sources. |
| Suggestion | Move address helpers beside headers.rs, message passes to `mbox/messages.rs`, and the copy job to `copy/run.rs`. |
| Decision | Accepted, in the refactor session with the CS-FOLDER grouping of backend/src, 2026-10-31. |
| Fixed | 2026-10-31, in 0e367f8 and af18676, grouped in f1259d3. Before tests, `mail/mbox.rs` is 388 lines, with the message passes in `mail/mbox/messages.rs` (262), and the address helpers moved to `mail/headers.rs` (325). `moving/copy.rs` is 351, with the job in `moving/copy/run.rs` (286). No behavior changed. |

### MOD-009

**The two mail sources repeat their passes and their stored summary**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-31 at f7e848e |
| Evidence | `mail_pass.rs:110-181` repeats `archive.rs:348-405`. `gmail_imap/pass.rs:34-100` and `:105-169` repeat one another. `gmail_imap.rs:106-125` and `:172-193` follow `copy.rs:143-157` and `:515-531`. `gmail_imap.rs:413-435` writes the same SQL as `takeout.rs:367-373` and `:442-447`. |
| Why it matters | A fix to archive walking needs two edits, and the summary table has two writers. |
| Suggestion | Build `scan_mail` on `each_entry`, share a folder walk and a sign-in helper, and have `takeout.rs` own the writes. |
| Decision | Accepted, in the refactor session, 2026-10-31. |
| Fixed | 2026-10-31, in 2ab26b1. `scan_mail` is built on `archive::each_entry`. `gmail_imap/pass.rs` has one `walk` behind `each_message` and `each_header`. `imap.rs` has `typed_account` and `kept_account`, used by Gmail and the copy. `takeout.rs` owns `write_summary` and `write_folder_sets`, and Gmail's read calls them in its transaction. No behavior changed. Checked with the GreenMail tests, and in the app against GreenMail: connect, read, scan, and copy. |

### MOD-005

**Four Rust files are above 600 lines without their tests**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-SIZE |
| Note | 2026-10-31: `scan.rs` is 619 lines and `moving.rs` is 616 before tests, so two are above the line again. Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | plugins/degoogle-gmail/backend/src/scan.rs is 837 lines, with no tests: jobs and storage 136-405, organization rules 407-689, header decoding 515-620 and 690-837. moving.rs is 825 before its tests, archive.rs 822 before its tests, and crates/core/src/lib.rs 740, with the plugin lifecycle at 203-298 and 599-740 and the journey place at 462-523. |
| Why it matters | Each holds two or three separate jobs. Header decoding is general mail parsing that belongs beside mbox.rs. |
| Suggestion | `scan.rs` → `headers.rs`. `moving.rs` → `moving/save.rs`. `archive.rs` → `mail_pass.rs` (and drop the copy in MOD-002). Core `lib.rs` → `lifecycle.rs` and `journey.rs`. |
| Decision | Accepted, 2026-10-30. Accepted again, in the same refactor session, 2026-10-31. |
| Fixed | 2026-10-30, in 11c38ea. Header decoding moved to backend/src/headers.rs (315 lines with tests), and scan.rs is 590. The mail header pass moved to backend/src/mail_pass.rs (221), and archive.rs is 661 with its tests. The save jobs moved to backend/src/moving/save.rs (260), and moving.rs is 640 with its tests. The core plugin lifecycle moved to crates/core/src/lifecycle.rs (236) and the journey place to journey.rs (84), and core lib.rs is 454. |
| Fixed again | 2026-10-31, in af18676 and 0e367f8, grouped in f1259d3. Before tests, `services/scan.rs` is 391 lines, with the organization rules in `services/scan/organizations.rs` (238), and `moving.rs` is 298, with the page state in `moving/view.rs` (332). No behavior changed. |

### SEC-005

**The backup limit counts compressed bytes, so a small backup can unpack without limit**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-PARSE |
| Note | Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-31 at f7e848e |
| Evidence | `crates/core/src/backup.rs:172-173` applies `plain.take(MAX_UNPACKED_BYTES)` before `GzDecoder`. `entry.unpack_in` at `:183` keeps no running total. |
| Why it matters | A small crafted backup can fill the disk during the restore check. |
| Suggestion | Limit after the decompressor, or total `entry.size()`, with a test on a highly compressible entry. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that closes this review. The limit is a running total of `entry.size()`, after decompression, with a test on a tiny file that claims nine gigabytes. |

### SEC-006

**A .tgz Takeout has no limit on how many entries are listed**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | low-to-medium |
| Rule | SEC-PARSE |
| Note | Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-31 at f7e848e |
| Evidence | `plugins/degoogle-gmail/backend/src/archive.rs:453-477` `list_tgz` pushes one `Listed` per entry with no count limit, and `:126` keeps a second copy of each path. limits.rs has no count constant. |
| Why it matters | Tar headers compress very well, so a small .tgz can hold gigabytes of paths. The user picks the file, so a crafted one is less likely. |
| Suggestion | Add `MAX_ARCHIVE_ENTRIES` to limits.rs, and return `INCOMPLETE` past it. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that closes this review. `MAX_ARCHIVE_ENTRIES` in limits.rs, checked in `list_tgz`. |

### MOD-011

**Core copies small pieces, or keeps a shared one in a feature module**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-31 at f7e848e |
| Evidence | `jobs.rs:378-388` matches `lib.rs:464-475`. `backup.rs:124` and `updates.rs:56` each define `unix_seconds`. `models.rs:254-258` and `:327-336` write job rows `jobs.rs` already writes. `size_label` and `format_bytes` differ, so Settings would show a 5.15 GB model as about 4916 MB. `tls_config` is in assistant.rs and `write_whole` in backup.rs, each used elsewhere. |
| Why it matters | Chat in 20c adds another client and more job writes. |
| Suggestion | One size format, plain functions in jobs.rs, `write_whole` in data_copy.rs, and `tls_config` in a small `net.rs`. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that closes this review. One `format_bytes` in thousands, with GB, so a model reads the same everywhere. Row writes are plain functions in jobs.rs, `Core::flags` uses `flags_query`, `settings::now_seconds` is the one clock, `write_whole` is in data_copy.rs, and `tls_config` is in net.rs. |

### MOD-010

**The busy and error wrapper is written 30 times across the UI**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-31 at f7e848e |
| Evidence | `setBusy(true)` appears 30 times in 14 files, 11 in Accounts.tsx. Local copies at `Move.tsx:45-55`, `Finish.tsx:58-70`, `Settings.tsx:111-121`, `UpdatesGroup.tsx:36-47`, `DataDialogs.tsx:53-70`. `role="alert"` appears 35 times. Accounts.tsx `pause` and `resume` do not clear the error, while `start` does. |
| Why it matters | Each new page copies it, and the copies already differ. |
| Suggestion | Move `useAction` to plugin-client, and add an error line to ui-kit. |
| Decision | Accepted, before chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that shares the UI pieces. `useAction` moved to packages/plugin-client/src/action.ts, beside `usePolled`, and `run` now resolves to whether the action worked. `ErrorLine` is new in ui-kit. Each page keeps only its own spacing in its `.error` class, and the ui-kit piece sets the color. No `setBusy` is left outside `useAction`: all 14 files use it, including Catalog, FirstRun, Resume, Setup, ServiceGuide, GuideEditor, and TellContacts. Accounts `pause` and `resume` now clear the old error, and `resume` shows a failure, where before it was unhandled. Left as they are: the start-up message in appState.tsx, ErrorBoundary, and the refused lines and BringMail's `.problem`, which have their own look. Checked in the app against scenarios, with `fits` on every touched screen at 1280×800 and 800×560, and a real failed read on Prepare showing in the danger color with its 12px margin. Not checked in the app: Accounts clearing an old error, because its poll clears the error within a second. |

### MOD-003

**The polling loop and error-text code are repeated across the UI**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed 2026-10-30, in d5c05f7: `usePolled(command, ms, { onData, onError })` in packages/plugin-client/src/polling.ts runs the six loops (TellContacts, Prepare, Overview, Move, Accounts, Shell Activity). `errorText(err)` in packages/plugin-client/src/index.ts replaces every `err instanceof Error ? err.message : String(err)`. TellContacts now keeps polling after a failed poll, at 3 s, where before it stopped. The busy and error wrapper in Move.tsx:60-70 is unchanged. Checked 2026-10-30 in the app at 1280×800 and 800×560 against gm-accounts, gm-move-guided, gm-move-check, gm-move-connect, and gm-prepare, with `fits` passing on every touched screen. 2026-10-31: `apps/desktop/src/routes/AssistantGroup.tsx:76-88` runs its own `setInterval` with no error handling, because `usePolled` cannot be switched on and off. The busy wrapper has spread, see MOD-010. Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | The same polling `useEffect` (a `gone` flag, a timer, `window.setTimeout(() => void tick(), …)`) is in TellContacts.tsx:53, Prepare.tsx:91, Overview.tsx:87, Move.tsx:40-58, Accounts.tsx:142, and apps/desktop/src/shell/Shell.tsx:98. `err instanceof Error ? err.message : String(err)` appears 38 times in 15 `.tsx` files. Move.tsx:60-70 has a busy and error wrapper other pages repeat. |
| Why it matters | Each new page copies the loop, and a timing or cleanup fix needs six edits. |
| Suggestion | A `usePolled(command, ms)` hook and an `errorText(err)` helper in ui-kit or plugin-client. |
| Decision | Accepted, 2026-10-30. Accepted again, with MOD-010, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that shares the UI pieces. `usePolled` takes a fourth argument, `on`, and AssistantGroup uses it in place of its `setInterval`. A failed poll now shows in the group's error line. Turning `on` true polls at once, where the `setInterval` waited a second. Checked in the app with the test model: Downloading shows, and the row refreshes when the download ends. A failed poll was not forced, since the app's command call cannot be replaced from a test. |

### MOD-007

**Three copies of the web-address rule and of `counted`**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed 2026-10-30 for the UI, in d5c05f7: the one `isWebAddress` is in packages/plugin-client/src/desktop.ts, with the backend's rule (no whitespace anywhere). GuideEditor imports it, and ServiceGuide opens links through `openWebAddress`. GuideEditor and Move use format.ts's `counted`. The backend copies in catalog.rs and guide.rs are left to the backend session. Checked 2026-10-30 in the app at 1280×800 and 800×560 against gm-accounts, gm-move-guided, gm-move-check, gm-move-connect, and gm-prepare, with `fits` passing on every touched screen. 2026-10-31: `packages/ui-kit/src/Guide.tsx:25-27` keeps its own `counted`, and `holds` is close to `GuideEditor.tsx:91-97`. The web-address part is fixed. Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | The http/https rule is in backend catalog.rs:374-386 and guide.rs:171-190, in ui GuideEditor.tsx:35-47, and in ServiceGuide.tsx:11 as `/^https?:\/\/[^\s/?#]+/i`, which unlike the others does not reject whitespace later in the address. `counted` is in ui/src/format.ts:7, GuideEditor.tsx:93, and Move.tsx:329, and they format numbers differently. |
| Why it matters | The two UI copies of the rule already differ. |
| Suggestion | One `isWebAddress` module both pages import (or the shared opener from ARCH-001), and `format.ts`'s `counted` everywhere. |
| Decision | Accepted, 2026-10-30. Accepted again, with MOD-012, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that shares the UI pieces. `counted` and `grouped` moved to packages/ui-kit/src/format.ts, since ui-kit does not depend on plugin-client, and Guide.tsx and the plugin import them from there. `guideHolds` in Guide.tsx replaces both `holds`. A count of 1,000 or more in a guide summary now has its comma. Checked in the app: a collapsed section says "1 link", and a guide saves and clears. The backend copies of the web-address rule remain, as the Note says. |

### CMT-001

**Comments and one permission line say things that are no longer true**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Verified 2026-10-31 by the review at be1c00e. |
| Found | 2026-10-31 at f7e848e |
| Evidence | `crates/core/src/lib.rs:1-2` says jobs, backup, updates, and the runner are still to come. `commands/app.rs:231` and `plugin-api/src/jobs.rs:30` say Activity box. `gmail_imap.rs:1`, `takeout.rs:65`, and `BringMail.module.css:1` say advanced mode. `manifest.toml:26` says "only in advanced mode", which reaches the user through the Network line. `greenmail.rs:19` names `seed_gmail`. `storage.rs:126` says plugin folder. |
| Why it matters | The manifest line is wrong in words the user can read. |
| Suggestion | Correct each line. The line key uses the host, so rewording should not hold the plugin back. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that closes this review. All the listed lines are corrected, and the manifest line no longer says advanced mode. |

### DEP-008

**crypto-bigint 0.5.5 has a timing advisory, with no fix on the age path**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Low |
| Confidence | high |
| Rule | SEC-DEP |
| Found | 2026-10-31 at f7e848e |
| Evidence | Cargo.lock:914 has 0.5.5, patched `>=0.7.6`. Path: crypto-bigint <- elliptic-curve <- p256 <- age 0.12.1 and hpke. age 0.12.1 is the newest stable. The app uses only age's scrypt passphrase path. |
| Why it matters | The P-256 code is not on the path the app uses. Downgraded from High by the verify pass, as DEP-004 was. |
| Suggestion | Track it, and recheck when age moves to a newer elliptic-curve. |
| Decision | Accepted risk. Unreachable from scrypt, with no fix. Recheck when age moves to a newer elliptic-curve, 2026-10-31. |

### DEP-009

**basic-toml is unmaintained, through age's translation macros**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Low |
| Confidence | high |
| Rule | SEC-DEP |
| Found | 2026-10-31 at f7e848e |
| Evidence | basic-toml 0.1.10 <- i18n-config <- i18n-embed-fl and i18n-embed-impl <- age 0.12.1. The scanner reports no safe upgrade. |
| Why it matters | No known vulnerability, and it serves macro crates. |
| Suggestion | Track it with the age dependency. |
| Decision | Accepted risk. Track it with age, 2026-10-31. |

### CMT-002

**Many functions have no one-line comment**

| Field | Value |
| --- | --- |
| Status | superseded |
| Severity | Info |
| Confidence | medium |
| Rule | CS-CMT |
| Found | 2026-10-31 at f7e848e |
| Evidence | 482 of 1109 Rust functions and 75 of 196 top-level TS functions, by a text match that counts test helpers. Downgraded to Info by the verify pass. |
| Why it matters | The rule asks for one line on each function. This is a tally, not one defect. |
| Suggestion | Add the lines as files are touched, or propose exempting trivial getters. |
| Decision | Superseded by STD-002, which narrows CS-CMT, 2026-10-31. |

### SEC-001

**A non-ASCII Date or Subject header panics the scan and stops every job**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High |
| Confidence | high |
| Rule | SEC-PARSE |
| Note | Verified 2026-10-31: `parse_date` and `decode_q` work on bytes, and `run_job` is wrapped in `catch_unwind`. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | plugins/degoogle-gmail/backend/src/scan.rs:802 `parse_date` slices `&value[i..i + 10]` on byte offsets, so a Date such as `... +0100 (Mitteleuropäische Zeit)` panics; it is called at scan.rs:413. `decode_q` at scan.rs:739 slices `&input[i + 1..i + 3]` the same way, reached through `decode_subject` (scan.rs:505), for example `=?utf-8?q?=aé?=`. crates/core/src/jobs.rs:160 calls `plugin.run_job` on the single `dealphabet-jobs` thread with no `catch_unwind` anywhere in the repo. |
| Why it matters | Anyone who mails the user controls these headers, and some mail clients write such dates on their own. The job thread dies, so no later job runs until a restart, and resuming panics again at the same message. |
| Suggestion | Parse on bytes or check `is_char_boundary` in both functions, with tests for both headers. Separately, wrap `run_job` in `catch_unwind`, so one plugin bug fails one job. |
| Decision | Accepted, 2026-10-30. |
| Fixed | 2026-10-30, in 11c38ea. `parse_date` and `decode_q` moved to plugins/degoogle-gmail/backend/src/headers.rs and now parse on bytes, with tests for both headers (`a_date_with_a_non_ascii_zone_name_does_not_panic`, `a_q_word_with_a_non_ascii_byte_after_equals_does_not_panic`). crates/core/src/jobs.rs wraps `run_job` in `catch_unwind`, so a panic fails that job, tested by `a_panicking_job_fails_alone_and_the_next_job_still_runs` in crates/core/tests/core.rs. `cargo test --workspace` passes. |

### SEC-003

**The checklist export writes to a path from the webview, outside save targets**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Low (downgraded from Medium by verify) |
| Confidence | medium |
| Rule | SEC-PATH |
| Note | Conflicts with decision 2026-10-30, "Plugins write files through save targets". Fixed 2026-10-30, in 21ece82: `gmail_export_checklist` (apps/desktop/src-tauri/src/commands/gmail/accounts.rs) records the path with `note_save_target` under `EXPORT_TARGET`, and the plugin's `write_checklist` (backend/src/export.rs) opens it with `create_file`. Test `writes_only_to_the_picked_save_target`; checked in the app with app-testing. Verified 2026-10-31: `gmail_export_checklist` goes through `note_save_target`, and no `std::fs` write is left in it. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | apps/desktop/src-tauri/src/commands.rs:799-807 `gmail_export_checklist` takes `path: String` and calls `std::fs::write(Path::new(&path), text)`. `gmail_move_save` (commands.rs:386-397) and `gmail_note_archive` (264-269) go through `note_save_target` and `note_file`, but crates/core/src/files.rs:160-193 and 213-244 only check that the folder exists. The paths come from `@tauri-apps/plugin-dialog` calls in the plugin UI. Today there are no `innerHTML` sinks, and the production CSP has no inline script (tauri.conf.json:24). |
| Why it matters | A script-injection bug in the UI would become a file write anywhere the user can write. Verify downgraded it because no such bug exists today. |
| Suggestion | Send the export through `note_save_target` and `create_file` like the other saves. Later, open the dialogs from Rust so a path never comes from JS, and drop `dialog:allow-open` and `dialog:allow-save` from capabilities/default.json. |
| Decision | Accepted, 2026-10-30. |

### DEP-001

**quick-xml 0.38.4 has two advisories, one reachable from a filter file**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High |
| Confidence | high |
| Rule | SEC-DEP |
| Note | Verified 2026-10-31: No quick-xml advisory in any scanner. The plugin resolves to 0.41.0, not the 0.42.0 this note gave. 0.42.0 comes through `plist`. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | RUSTSEC-2026-0194 (quadratic duplicate-attribute check, CVSS 7.5) and RUSTSEC-2026-0195 (`NsReader` unbounded allocation), both patched in 0.41.0. Cargo.toml:45 `quick-xml = "0.38"`, used by dealphabet-degoogle-gmail. 0194 is reached at plugins/degoogle-gmail/backend/src/filters.rs:42 `e.attributes().flatten()`, on any `*filter*.xml` in the archive (archive.rs:745-749). 0195 is not reached, because filters.rs uses `Reader`, not `NsReader`. |
| Why it matters | A crafted filter file can keep a CPU core busy for seconds to minutes during the Takeout read. |
| Suggestion | `quick-xml = "0.41"` or later (a semver-breaking bump). Until then, `.with_checks(false)` at filters.rs:42. |
| Decision | Accepted, 2026-10-30. |
| Fixed | 2026-10-30, in 11c38ea. Cargo.toml `quick-xml = "0.41"`, resolved to 0.42.0. filters.rs uses `normalized_value(XmlVersion::Implicit1_0)` in place of the deprecated `unescape_value`. `cargo audit` lists no quick-xml advisory. |

### DEP-002

**zip 2.6.1 has six advisories, none reachable by how the app reads archives**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High (the rubric rates a known advisory High) |
| Confidence | high |
| Rule | SEC-DEP |
| Note | Verified 2026-10-31: zip is 9.1.3, with no advisory in any scanner. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | GHSA-m665-v7pm-7grj (header parser differential, `ZipStreamReader`, fixed 9.0.5), GHSA-q7v9-x93c-xqv3, RUSTSEC-2026-0367, RUSTSEC-2026-0368, RUSTSEC-2026-0369 (all in `ZipArchive::extract`, fixed 9.0.0), GHSA-8hxf-qr8p-62x4 (AES, not compiled with `default-features = false`). Cargo.toml:35 `zip = { version = "2", ... }`, used by dealphabet-degoogle-gmail and dealphabet-testdata. The app reads entries only through `ZipArchive::by_index` and extracts nothing, and archive.rs:759-765 rejects `..`, absolute, and NUL entry names. |
| Why it matters | Not exploitable today. A later change that calls `extract` or the stream reader would be. |
| Suggestion | `zip = { version = "9.0.5", default-features = false, features = ["deflate"] }`, a major jump. Recheck the `ZipWriter` and `SimpleFileOptions` calls in tools/testdata/src/degoogle_gmail/takeout.rs and the tests. |
| Decision | Accepted, 2026-10-30. |
| Fixed | 2026-10-30, in 11c38ea. Cargo.toml `zip = { version = "9.0.5", default-features = false, features = ["deflate"] }`, resolved to 9.1.3. `ZipFile::name` now returns a `Result`, handled in archive.rs `list_zip`. The `ZipWriter` and `SimpleFileOptions` uses compile unchanged. Four zip fixtures were regenerated with `dealphabet-testdata fixtures degoogle-gmail`, because zip 9 compresses to different bytes. `cargo audit` lists no zip advisory. |

### ARCH-001

**The Gmail plugin UI depends on Tauri plugin packages directly**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | High |
| Confidence | high |
| Rule | project-structure.md dependency rules ("A plugin UI depends only on `ui-kit` and `plugin-client`") |
| Note | Fixed 2026-10-30, in d5c05f7: `pickFile`, `pickFolder`, `pickSaveTarget`, `isWebAddress`, and `openWebAddress` (http or https only) are in packages/plugin-client/src/desktop.ts. The two Tauri plugin packages moved from plugins/degoogle-gmail/ui/package.json to packages/plugin-client/package.json, and no file under plugins/ imports `@tauri-apps`. Checked 2026-10-30 in the app at 1280×800 and 800×560 against gm-accounts, gm-move-guided, gm-move-check, gm-move-connect, and gm-prepare, with `fits` passing on every touched screen. Verified 2026-10-31: No file under plugins/ imports `@tauri-apps`. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | plugins/degoogle-gmail/ui/package.json:18-19 declares `@tauri-apps/plugin-dialog` and `@tauri-apps/plugin-opener`. Eight pages import them: TellContacts, Prepare, Copy, ServiceGuide, Setup, Move, Accounts, and Followup, under plugins/degoogle-gmail/ui/src/pages/. Only ServiceGuide.tsx:14-15 checks for http or https before `openUrl`. |
| Why it matters | A second plugin would copy the pattern, and the scheme check and the dialog calls would spread across plugins instead of living in one place. |
| Suggestion | Put "pick a file", "pick a save target", and "open a web address" behind plugin-client or ui-kit, and drop the two dependencies. |
| Decision | Accepted, 2026-10-30. |

### ARCH-002

**The shell's commands.rs holds Gmail workflow logic**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | project-structure.md, apps/desktop ("It stays thin") |
| Note | Fixed 2026-10-30, in 21ece82: backend/src/shell.rs holds `archive_jobs`, `move_view`, `copy_folders`, and `ticked_folders`, with a test. tell.rs has `JOB_PART` (`TELL_JOB_PART`). The shell uses `GMAIL` everywhere and `std::fs` nowhere. Verified 2026-10-31: commands.rs is gone, and the listed rules are in the plugin. Newer rules in the shell are ARCH-004. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | apps/desktop/src-tauri/src/commands.rs: 251-259 `drop_archive_jobs` decides which Gmail jobs a new archive cancels. 341-359 builds the move view. 498-504 works out the ticked folders. 643 hard-codes the job part `"accounts"` where others use plugin constants. 806 writes the export with `std::fs::write` (see SEC-003). 162, 170, 178, and 304 use the literal `"degoogle-gmail"`, though `const GMAIL` is at 182. |
| Why it matters | Journey rules in the shell cannot be reached by the plugin's tests or the test-data scenarios, and a second plugin would add its own here. |
| Suggestion | Move those rules into the Gmail backend as functions the command calls, and use `GMAIL` everywhere. |
| Decision | Accepted, 2026-10-30. |

### ARCH-003

**The test-data CLI's archive command is Gmail-only**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | project-structure.md, tools/testdata ("so adding a plugin does not grow the CLI's Gmail-specific logic") |
| Note | Fixed 2026-10-30, in 21ece82: `TestDataPlugin` has `choose_archive`, the usage is `archive <plugin> <file> --data <folder> [--read]`, the Gmail lines are in tools/testdata/src/degoogle_gmail/mod.rs, and `pnpm try` passes the plugin. Verified 2026-10-31: The archive command goes through `TestDataPlugin`. The other Gmail commands are ARCH-005. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | tools/testdata/src/main.rs:16 usage is `archive <file> --data <app data folder> [--read]`, with no plugin. Lines 168-187 hard-code `let gmail = "degoogle-gmail";` (173) and call the Gmail crate directly. The other per-plugin commands go through `test_data_plugin(id)`. |
| Why it matters | It goes against decision 2026-10-29, that test-data generation selects one plugin first. |
| Suggestion | Add an archive entry to `TestDataPlugin`, make it `archive <plugin> <file> ...`, and move lines 173-185 into `degoogle_gmail/`. |
| Decision | Accepted, 2026-10-30. |

### MOD-001

**commands.rs is 850 lines, and one plugin command touches four hand-edited files**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | medium (whether one wrapper per plugin action is the intended shape is Ken's call) |
| Rule | CS-SIZE, CS-ADD |
| Note | Fixed 2026-10-30, in 21ece82: commands.rs is split into commands/mod.rs (22 lines), app.rs (185), and gmail/prepare.rs (128), moving.rs (214), tell.rs (83), accounts.rs (193). One wrapper per action is kept. Verified 2026-10-31: The largest command file is 275 lines. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | apps/desktop/src-tauri/src/commands.rs is 850 lines, with about 210 lines of app commands (19-228) and 51 Gmail commands (230-850). Adding `gmail_tell_told` touched backend/src/tell.rs, backend/src/lib.rs:77-82 (re-export), commands.rs:649-657 (wrapper), and src-tauri/src/lib.rs:17-78 (`collect_commands!`), then regenerated bindings. |
| Why it matters | The file grows by one wrapper per plugin action, and a second plugin lands in the same file. |
| Suggestion | Split it into `commands/app.rs` and `commands/gmail/*.rs` by part, each under 400 lines. Whether to replace per-action wrappers with a plugin-api dispatch is a separate architecture choice. |
| Decision | Accepted the split into commands/app.rs and commands/gmail/*.rs. Keep one wrapper per action for now, 2026-10-30. |

### MOD-002

**The multi-part archive finder is copied between core and the plugin**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | Verified 2026-10-31: `split_part` and `parts_of` exist only in core. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | crates/core/src/files.rs:292-347 (`parts_of`, `split_part`) and plugins/degoogle-gmail/backend/src/archive.rs:767-821 (`sibling_paths`, `split_part`) are the same algorithm. The plugin copy is reached only through `inspect_takeout` (lib.rs:30), called only from tools/testdata/src/degoogle_gmail/takeout.rs. |
| Why it matters | The app splits archives with core's copy while the shape check and fixture tests use the plugin's, so the tested path is not the shipped path. The plugin copy also opens a raw path. |
| Suggestion | Delete the plugin copy and have testdata go through core's approved file. |
| Decision | Accepted, 2026-10-30. |
| Fixed | 2026-10-30, in 11c38ea. `sibling_paths`, `split_part`, and `read_path` are gone from archive.rs. `inspect_takeout` now takes a `PluginContext` and reads the approved file (takeout.rs `inspect`). The testdata shape check opens a throwaway data folder, approves the archive through `Core::note_file` (core's `parts_of`), and reads it there. `fixtures_fail_or_read_as_their_names_say` still sees "Part 2 of 3 is missing". |

### MOD-004

**Accounts.tsx is 1146 lines and Move.tsx is 761**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-SIZE |
| Note | Fixed 2026-10-30, in d5c05f7: Accounts.tsx is 321 lines, with Checklist.tsx (334), ChecklistControls.tsx (215), OpenService.tsx (141), ScanTab.tsx (127), and the service text helpers in format.ts. Move.tsx is 328 lines, with MoveItemStep.tsx (235) and MoveCheck.tsx (202). Accounts.module.css is split into Accounts, ScanTab, Checklist, ChecklistControls, and OpenService stylesheets, the largest 275 lines. Checked 2026-10-30 in the app at 1280×800 and 800×560 against gm-accounts, gm-move-guided, gm-move-check, gm-move-connect, and gm-prepare, with `fits` passing on every touched screen. Verified 2026-10-31: Accounts.tsx is 306 lines, and Move.tsx 369. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | plugins/degoogle-gmail/ui/src/pages/Accounts.tsx: text helpers 36-79, the page 81-449, `Checklist` 450-794, `OpenService` 795-877, list controls 878-1131, `ServiceList` 1132-1146. Move.tsx: the page 34-311, note helpers 312-360, item steps 362-571, the check 573-761. Accounts.module.css is 694 lines. |
| Why it matters | Both are well past 600, and Accounts mixes three tabs, the list controls, and the open service. |
| Suggestion | Accounts into `Checklist.tsx`, `ChecklistControls.tsx`, `OpenService.tsx`, `ScanTab.tsx`, and `format.ts`. Move into `MoveCheck.tsx` and `MoveItemStep.tsx`. |
| Decision | Accepted, 2026-10-30. |

### MOD-006

**The part-page breadcrumb and title are copied, and Move borrows Prepare's stylesheet**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed 2026-10-30, in d5c05f7: packages/ui-kit/src/PartHeader.tsx draws the breadcrumb back, the title, an optional pill, and the lead. Prepare, Move, and Accounts use it, and `.crumb`, `.titleRow`, and `.title` are gone from Prepare.module.css and Accounts.module.css. Move.module.css became MoveSteps.module.css, the stylesheet of the Move part's steps, which Move, MoveItemStep, MoveCheck, Copy, and Followup import. No page imports Prepare.module.css but Prepare. Checked 2026-10-30 in the app at 1280×800 and 800×560 against gm-accounts, gm-move-guided, gm-move-check, gm-move-connect, and gm-prepare, with `fits` passing on every touched screen. Verified 2026-10-31: The part pages use `PartHeader`. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | The same breadcrumb markup is at Prepare.tsx:195-199, Move.tsx:96-100, and Accounts.tsx:158-162. `.crumb`, `.titleRow`, and `.title` are the same in Prepare.module.css:1-27 and Accounts.module.css:8-35. Move.tsx:22 imports `./Prepare.module.css`, and Copy.tsx and Followup.tsx use Move.module.css. packages/ui-kit/src/PageHeader.tsx has no breadcrumb. |
| Why it matters | Every part page in every plugin has this header (decision 2026-10-27), so it is a shared piece kept inside one feature. |
| Suggestion | A part-page header in ui-kit with a breadcrumb back, title, optional pill, and lead, or an extended `PageHeader`. |
| Decision | Accepted, 2026-10-30. |

### DEP-004

**glib 0.18.5 is marked unsound**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Low |
| Confidence | high |
| Rule | SEC-DEP |
| Found | 2026-10-30 at 76fa728 |
| Evidence | RUSTSEC-2024-0429 / GHSA-wrw7-89jp-8q8g on `glib::VariantStrIter`, patched in 0.20.0. Path: gtk 0.18 and webkit2gtk ← tauri 2.12.5 and wry (Linux). The app does not call `VariantStrIter`. |
| Why it matters | Upstream, with no fix inside Tauri 2's GTK stack. |
| Suggestion | Track upstream. A candidate for accepted-risk. |
| Decision | Accepted risk. Upstream, no fix in Tauri 2, 2026-10-30. |

### DEP-005

**paste and proc-macro-error are unmaintained build-time macros**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Low |
| Confidence | high |
| Rule | SEC-DEP |
| Found | 2026-10-30 at 76fa728 |
| Evidence | RUSTSEC-2024-0436 on paste 1.0.15 (via specta and tauri-specta rc.26). RUSTSEC-2024-0370 on proc-macro-error 1.0.4 (via glib-macros and gtk3-macros in the Tauri Linux stack). Both run only at build time, with no known vulnerability. |
| Why it matters | No upgrade is available on either path. |
| Suggestion | Track specta and Tauri. No action now. |
| Decision | Accepted risk. Build-time only, no upgrade path, 2026-10-30. |

### DEP-006

**zbus_names, zvariant, and zvariant_derive are unmaintained, on the keychain path**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Low |
| Confidence | high |
| Rule | SEC-DEP |
| Found | 2026-10-30 at 76fa728 |
| Evidence | RUSTSEC-2026-0371 (zbus_names 4.3.5), RUSTSEC-2026-0370 (zvariant 5.15.1), RUSTSEC-2026-0372 (zvariant_derive 5.15.1), all merged into zbus 6. Path: zbus 5.19.0 ← secret-service 5.2.0 ← zbus-secret-service-keyring-store 1.0.1 ← keyring 4.2.0 ← dealphabet-core, and also tauri-plugin-opener. |
| Why it matters | The Linux keychain code will stop getting fixes. |
| Suggestion | Bump keyring once its Secret Service store moves to zbus 6. |
| Decision | Accepted risk. Recheck when keyring moves to zbus 6, 2026-10-30. |

### DEP-007

**Direct dependencies behind their newest release, with no advisory**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | Info |
| Confidence | high |
| Rule | SEC-DEP |
| Found | 2026-10-30 at 76fa728 |
| Evidence | From direct-outdated.py: rusqlite 0.40.2 → 0.41.1, specta 2.0.0-rc.26 → rc.27, specta-typescript 0.0.13 → 0.0.14. Tauri, tauri-build, and the two Tauri plugins have only 3.0.0 alphas newer. quick-xml and zip are in DEP-001 and DEP-002. |
| Why it matters | No fix asked for. rusqlite and specta are pinned to their partners (see troubleshooting.md, Building). |
| Suggestion | None. |
| Decision | Accepted risk. No advisory, 2026-10-30. |

### STD-001

**Look at grouping a folder with more than 10 code files**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-FOLDER |
| Note | Proposed by Ken on 2026-10-31, not by a review run. |
| Found | 2026-10-31 at bbc7fe2 |
| Evidence | `plugins/degoogle-gmail/backend/src` has 25 code files, `plugins/degoogle-gmail/ui/src/pages` 22, and `crates/core/src` 19, each mixing different jobs. `packages/ui-kit/src` has 22, one component per file, and stays flat. |
| Why it matters | A folder listing that reads like a table of contents lets a person or an agent find code without reading it, and shows where a new file belongs. |
| Suggestion | Add CS-FOLDER as a guideline. Grouping starts with `crates/core/src` at the start of chunk 20c. |
| Decision | Accepted, and added to code-standards.md, 2026-10-31. |

### STD-002

**Exempt tests, plain getters, and one-line trait methods from CS-CMT**

| Field | Value |
| --- | --- |
| Status | verified |
| Severity | Info |
| Confidence | high |
| Rule | CS-CMT |
| Note | Proposed by Ken on 2026-10-31, from CMT-002. |
| Found | 2026-10-31 at f7e848e |
| Evidence | CMT-002 counted 482 of 1109 Rust functions and 75 of 196 TS functions with no comment, a count that includes test helpers. |
| Why it matters | A one-line comment on a function whose name says it all adds noise, and a rule most code breaks stops being read. |
| Suggestion | Narrow CS-CMT. |
| Decision | Accepted, and CS-CMT changed, 2026-10-31. |
