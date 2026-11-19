# Review findings

Last reviewed: 3234f5f8 on 2026-11-20, diff.
Deep reviewed: 95a6c8c0 on 2026-11-19.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `a9857dc1..c030622a` and chunk 37x, `3234f5f8` | 2026-11-20 | diff |
| `c030622a..3ebfe154` and uncommitted | 2026-11-20 | diff |
| `2b42c54d..a9857dc1`, chunk 37p | 2026-11-19 | diff |
| `029f4e08..4610060e`, chunk 37v | 2026-11-19 | diff |
| `9dbb398d..029f4e08` and uncommitted | 2026-11-19 | diff |
| `95a6c8c0..5e5beda0` and the 37r changes | 2026-11-19 | diff |
| `5e5beda0..a3812736` and uncommitted | 2026-11-19 | diff |
| `5e5beda0..5e5beda0` and uncommitted | 2026-11-19 | diff |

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
| [MOD-237](#mod-237) | Low | deferred | Three Uplink test-data tests run past 100 lines, checking many states in turn | plugins/uplink/tools/testdata/src/move_mail/tests.rs:388 |
| [E2E-046](#e2e-046) | Info | deferred | A localized Takeout is read as having no mail | uplink-prepare |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [TEST-048](#test-048) | Info | fixed | Plugin tests check the replace dialog's English sentences instead of its shape | plugins/uplink/tools/testdata/src/plugin_tests/guide_proposal.rs:259 |
| [MOD-243](#mod-243) | Low | fixed | The page-size estimate is written twice, with a bare 4 for characters a token | crates/core/src/ai/claude/task.rs:255 |
| [DEP-010](#dep-010) | Info | fixed | More packages behind their newest release, beyond DEP-007's list | `direct-outdated.txt` |
| [ARCH-008](#arch-008) | Medium | fixed | The shell and core carry the Gmail plugin's guide wording | `ProposalCard.tsx:29` |
| [SEC-098](#sec-098) | Medium | fixed | A run's cap is checked against 6 to 10 cent estimates, while one task can cost many times that | plugins/uplink/backend/src/services/guides/run.rs:242 |
| [MOD-241](#mod-241) | Low | fixed | FindNew and Requests stay over 100 lines after the memo glue | plugins/uplink/ui/src/pages/accounts/guides/FindNew.tsx:22 |
| [MOD-239](#mod-239) | Low | fixed | FinishWatch is 110 lines | plugins/uplink/ui/src/pages/finish/FinishWatch.tsx:14 |
| [MOD-174](#mod-174) | Info | fixed | The same .nowrap rule is written in two modules | apps/desktop/src/parts/DialogText.module.css:29 |
| [MOD-153](#mod-153) | Info | fixed | The ui-kit Select is one long component | packages/ui-kit/src/controls/Select/Select.tsx:20 |
| [MOD-046](#mod-046) | Low | fixed | Settings keeps Appearance and Storage inline while its other groups are their own files | apps/desktop/src/routes/settings/Settings.tsx:92 |
| [MOD-110](#mod-110) | Low | fixed | Long hooks and components mix state, pollers, and handlers in one body | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:9 |
| [MOD-042](#mod-042) | Low | fixed | Prepare and Move are over the line | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:43 |
| [MOD-054](#mod-054) | Low | fixed | FinishRetire holds three screens in one 142-line body | plugins/uplink/ui/src/pages/finish/FinishRetire.tsx:12 |
| [MOD-190](#mod-190) | Low | fixed | LetterStep is over 100 lines again | plugins/downlink/ui/src/pages/requests/letter/LetterStep.tsx:16 |
| [MOD-194](#mod-194) | Low | fixed | ClaudeGroup mixes three screens in one 139-line component | apps/desktop/src/routes/settings/ClaudeGroup.tsx:33 |
| [MOD-202](#mod-202) | Low | fixed | The Guides UI repeats backend wording and rules | plugins/uplink/ui/src/pages/accounts/guides/guidesText.ts:4 |
| [MOD-205](#mod-205) | Low | fixed | Guides tab components are over 100 lines | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:41 |
| [MOD-218](#mod-218) | Low | fixed | FoundGuide grows past the function limit | plugins/uplink/ui/src/pages/accounts/guide/FoundGuide.tsx:41 |
| [MOD-231](#mod-231) | Low | fixed | Two more components over 100 lines | apps/desktop/src/shell/HandoverDialog.tsx:26 |
| [MOD-206](#mod-206) | Low | fixed | Other components over 100 lines that the ledger does not hold | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:94 |
| [TEST-047](#test-047) | Low | fixed | Memoized row comparators list each field by hand, untested | plugins/uplink/ui/src/pages/accounts/guides/FindNew.tsx:190 |
| [MOD-240](#mod-240) | Low | fixed | The Tell tab's watched tables are a hand-kept copy of what tell::state reads | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:22 |
| [PERF-021](#perf-021) | Low | fixed | Tool servers are listed one after another, and the hang-up has no time limit | crates/core/src/ai/tool_server.rs:197 |
| [PERF-014](#perf-014) | Low | fixed | Long lists draw every row and regroup on every render (Requests, Find new) | plugins/downlink/ui/src/pages/requests/Requests.tsx:62 |
| [PERF-011](#perf-011) | Low | fixed | The 600-row checklist re-renders whole on every poll and tick | plugins/uplink/ui/src/pages/accounts/Checklist.tsx:92 |
| [PERF-012](#perf-012) | Medium | fixed | Contacts cross IPC on every poll of three Uplink pages, and the Tell tab redraws every row | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:45 |
| [PERF-030](#perf-030) | High | fixed | The Tell tab re-reads, re-sends, and redraws every contact on any Uplink write | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:70 |
| [PERF-009](#perf-009) | Low | fixed | A masked chat reply is refilled from the start on every streamed token | crates/core/src/ai/chat.rs:96 |
| [PERF-029](#perf-029) | Medium | fixed | The chat's words wait at least 150 ms before the panel hears of them, then come at most twice a second | crates/core/src/ai/chat.rs:57 |
| [PERF-028](#perf-028) | High | fixed | Every pause check during a scan locks the app database and runs a query, once per message | crates/core/src/jobs/mod.rs:240 |
| [CMT-062](#cmt-062) | Info | fixed | Reads::read has no doc comment | plugins/uplink/backend/src/services/guides/list.rs:172 |
| [MOD-238](#mod-238) | Low | fixed | lists is 102 lines | plugins/uplink/backend/src/services/guides/list.rs:191 |
| [PERF-036](#perf-036) | Low | fixed | The Guides view scans every found guide per run row, and every row per waiting service | plugins/uplink/backend/src/services/guides/view.rs:86 |
| [PERF-035](#perf-035) | Medium | fixed | Every checklist read parses every found guide's JSON to get a set of organization keys | plugins/uplink/backend/src/services/guide/mod.rs:463 |
| [NAME-016](#name-016) | Low | fixed | Module and component names no longer say what they hold | plugins/uplink/backend/src/services/guides/flags.rs:1 |
| [MOD-179](#mod-179) | Info | fixed | Mailbox-name encoding is applied at each IMAP call site | plugins/uplink/backend/src/imap.rs:294 |
| [MOD-173](#mod-173) | Info | fixed | absorb is 79 lines and updates each organization's fields inline | plugins/uplink/backend/src/services/scan/organizations/mod.rs:71 |
| [MOD-041](#mod-041) | Low | fixed | copy_pass is 136 lines | plugins/uplink/backend/src/moving/copy/run.rs:41 |
| [MOD-201](#mod-201) | Low | fixed | One Guides view reads the checklist three times and the found guides three times | plugins/uplink/backend/src/services/guides/view.rs:67 |
| [MOD-204](#mod-204) | Low | fixed | The URL checks are written in several places | plugins/uplink/backend/src/services/guides/reply.rs:329 |
| [MOD-209](#mod-209) | Low | fixed | The own-task query and the found-guide label are each written twice | plugins/uplink/backend/src/services/guide/tasks.rs:143 |
| [UI-016](#ui-016) | Low | fixed | The watch step's two busy labels read one checking flag that covers both jobs | plugins/uplink/backend/src/finish/watch/mod.rs:119 |
| [MOD-228](#mod-228) | Low | fixed | My own card is no one to tell is decided twice, in two different ways | plugins/uplink/backend/src/tell/mod.rs:278 |
| [MOD-229](#mod-229) | Low | fixed | watch_proposal rows are read into an Org twice, and watch SQL still sits outside store.rs | plugins/uplink/backend/src/finish/watch/mod.rs:239 |
| [MOD-203](#mod-203) | Low | fixed | Find and Check repeat the same start, queue, and tick code | plugins/uplink/backend/src/services/guides/run.rs:36 |
| [MOD-207](#mod-207) | Low | fixed | crates/core/src/ai has five files about the downloaded model with no group | crates/core/src/ai/models.rs:1 |
| [NAME-004](#name-004) | Low | fixed | Ask has four meanings in the assistant code | crates/core/src/ai/proposal.rs:71 |
| [MOD-186](#mod-186) | Low | fixed | Downlink's backend test helpers are copied, and the shared ones sit in the export module | plugins/downlink/backend/src/requests/mod.rs:600 |
| [MOD-230](#mod-230) | Low | fixed | The fold-once cache for the shipped list is written twice and folds differently | plugins/downlink/backend/src/companies/list.rs:58 |
| [MOD-185](#mod-185) | Low | fixed | A request's history is worded in Rust for the export and again in TypeScript, and they differ | plugins/downlink/backend/src/export.rs:130 |
| [TEST-046](#test-046) | Low | fixed | useLive's 500 ms gap and trailing read have no test | packages/plugin-client/src/live.ts:21 |
| [TYPES-002](#types-002) | Low | fixed | Watched table and topic names are typed by hand on the client | packages/plugin-client/src/changes.ts:21 |
| [MOD-051](#mod-051) | Low | fixed | A new plugin in test data also touches the stamp list and writes four stub entry points | tools/testdata/src/stamp.rs:16 |
| [NAME-014](#name-014) | Low | fixed | Test data imports the Uplink crate as gmail | tools/testdata/src/uplink/live_states.rs:8 |
| [MOD-214](#mod-214) | Low | fixed | The test-data tool's run is 162 lines and repeats argument parsing | tools/testdata/src/main.rs:47 |
| [CMT-061](#cmt-061) | Info | fixed | Four public test-data functions have no comment | plugins/uplink/tools/testdata/src/assess/imap.rs:170 |
| [CMT-060](#cmt-060) | Info | fixed | The assistant panel's key comment sits above the pane handle | apps/desktop/src/shell/Shell.tsx:63 |
| [MOD-236](#mod-236) | Low | fixed | The model download percent is worked out twice | crates/core/src/ai/models.rs:126 |
| [MOD-235](#mod-235) | Low | fixed | Shell finds the assistant panel through DOM sibling order | apps/desktop/src/shell/Shell.tsx:75 |
| [PERF-034](#perf-034) | Low | fixed | A pane drag writes storage and redraws the shell on every pointer move | packages/ui-kit/src/layout/PaneHandle/PaneHandle.tsx:60 |
| [MOD-234](#mod-234) | Low | fixed | The icon-and-input search field is built and styled three times | plugins/uplink/ui/src/pages/accounts/checklist/Checklist.module.css:43 |
| [MOD-233](#mod-233) | Info | fixed | The next-part labels are listed a second time | plugins/uplink/ui/src/parts/NextPart.tsx:7 |
| [MOD-232](#mod-232) | Low | fixed | Select all builds the whole Move view in the command just to get folder names | apps/desktop/src-tauri/src/commands/uplink/moving.rs:48 |
| [DEP-024](#dep-024) | Low | fixed | lettre 0.11.23: a bare LF or CR in a body is not dot-stuffed | RUSTSEC-2026-0561 |
| [DEP-023](#dep-023) | Medium | fixed | lettre 0.11.23: a whitespace-only EHLO reply makes the client panic | RUSTSEC-2026-0562 |
| [DEP-022](#dep-022) | Medium | fixed | lettre 0.11.23: an address with a quoted local part is delivered to a different mailbox | RUSTSEC-2026-0563 |
| [DEP-020](#dep-020) | High | fixed | lettre 0.11.23: an SMTP reply with no end fills memory | RUSTSEC-2026-0565 |
| [DEP-019](#dep-019) | High | fixed | lettre 0.11.23: on a STARTTLS connection, someone on the network can forge SMTP replies | RUSTSEC-2026-0560 |
| [TEST-040](#test-040) | Low | fixed | The own-task reply rules and the Delete ask toggle have no unit tests | plugins/uplink/backend/src/services/guides/reply.rs:504 |
| [UI-014](#ui-014) | Low | fixed | Counts say guides but count services | plugins/uplink/ui/src/pages/accounts/guides/guidesText.ts:64 |
| [UI-013](#ui-013) | Low | fixed | The flag mark says a guide is listed in Check existing when it is not | plugins/uplink/ui/src/pages/accounts/guide/Flag.tsx:48 |
| [SEC-084](#sec-084) | Info | fixed | Kit: gitleaks reports the synthetic test token in five test files | freeorbit-workflow/test/board-frames.test.mjs:109 |
| [SEC-083](#sec-083) | Low | fixed | Kit: picture labels reach ImageMagick's label: and -annotate unchecked | freeorbit-workflow/lib/design/annotate.mjs:74 |
| [SEC-082](#sec-082) | Low | fixed | Kit: the guard checks path strings, not what Glob, Grep, or a link reach | freeorbit-workflow/plugins/core/hooks/guard.mjs:161 |
| [SEC-081](#sec-081) | Medium | fixed | Kit: client comments from monday reach a full-tool session unmarked and unbounded | freeorbit-workflow/lib/board/feedback.mjs:48 |
| [SEC-080](#sec-080) | Medium | fixed | Kit: the generated board-sync workflow runs unpinned actions beside the monday token | freeorbit-workflow/lib/github.mjs:143 |
| [SEC-079](#sec-079) | Medium | fixed | Kit: wf app screenshot paths write anywhere the user can write | freeorbit-workflow/lib/app/driver.mjs:716 |
| [SEC-078](#sec-078) | Medium | fixed | Kit: the guard's --real and db/logs/reset checks are bypassed by quoting | freeorbit-workflow/plugins/core/hooks/guard.mjs:114 |
| [SEC-077](#sec-077) | Medium | fixed | Kit: the e2e tester's Bash guard checks path text the shell then expands | freeorbit-workflow/plugins/core/hooks/guard.mjs:44 |
| [NAME-013](#name-013) | Low | fixed | Kit: lib/index.mjs is not lib's entry, and settings names two things | freeorbit-workflow/lib/index.mjs:1 |
| [CMT-040](#cmt-040) | Low | fixed | Kit: docs that no longer hold | freeorbit-workflow/README.md:12 |
| [CMT-039](#cmt-039) | Low | fixed | Kit: exported functions with no comment or a comment on the wrong symbol | freeorbit-workflow/lib/app/runner.mjs:25 |
| [CMT-038](#cmt-038) | Low | fixed | Kit: comments that sit on the wrong function or no longer hold in board and driver | freeorbit-workflow/lib/board/index.mjs:161 |
| [ERR-059](#err-059) | Low | fixed | Kit: failure paths in the review and screen scripts that mislead or stick | freeorbit-workflow/plugins/review/scripts/ledger.py:299 |
| [ERR-058](#err-058) | Low | fixed | Kit: lib/screens/run.mjs keeps project and run state in module-level mutables | freeorbit-workflow/lib/screens/run.mjs:62 |
| [TEST-030](#test-030) | Medium | fixed | Kit: the structure and deps scan scripts have no tests | freeorbit-workflow/plugins/review/scripts/structure-scan.py:62 |
| [MOD-162](#mod-162) | Low | fixed | Kit: lib/board/index.mjs re-exports for the tests only | freeorbit-workflow/lib/board/index.mjs:37 |
| [MOD-161](#mod-161) | Low | fixed | Kit: lib/ has 26 top-level code files | freeorbit-workflow/lib/config.mjs:1 |
| [MOD-160](#mod-160) | Low | fixed | Kit: bin/wf.mjs holds feature logic that belongs in lib | freeorbit-workflow/bin/wf.mjs:269 |
| [MOD-159](#mod-159) | Low | fixed | Kit: two directory locks in driver.mjs, the second untested and swallowing errors | freeorbit-workflow/lib/app/driver.mjs:477 |
| [MOD-158](#mod-158) | Low | fixed | Kit: small shared helpers copied between modules | freeorbit-workflow/lib/decisions.mjs:46 |
| [MOD-157](#mod-157) | Low | fixed | Kit: runBoard is 119 lines and plan is 99 | freeorbit-workflow/lib/board/index.mjs:469 |
| [MOD-156](#mod-156) | Medium | fixed | Kit: three DevTools clients, and the design one has no timeout and drops page errors | freeorbit-workflow/lib/design/chromium.mjs:56 |
| [MOD-155](#mod-155) | Medium | fixed | Kit: the web start, server wait, browser flags, and helpers are written two or three times | freeorbit-workflow/lib/try/open.mjs:19 |
| [MOD-154](#mod-154) | Medium | fixed | Kit: lib/app/driver.mjs is 905 lines, and driver() is one 661-line closure | freeorbit-workflow/lib/app/driver.mjs:226 |
| [MOD-149](#mod-149) | Info | fixed | wf try matched inherited answer keys, and asked cargo for the profiles three times a run | kit lib/try/index.mjs, tools/testdata/try-hooks.mjs |
| [SEC-076](#sec-076) | Low | fixed | A relative app.try.home resolved against the current folder | kit lib/try/index.mjs tryHome |
| [ERR-055](#err-055) | Low | fixed | An archive for an app scenario with no plugin gave a confusing error | tools/testdata/try-hooks.mjs plan |
| [ERR-054](#err-054) | Low | fixed | wf try sent SIGTERM to the servers and did not wait | kit lib/try/open.mjs openApp |
| [ERR-053](#err-053) | Low | fixed | A web server with no url that failed to start was silent | kit lib/try/open.mjs openApp |
| [SEC-075](#sec-075) | Medium | fixed | wf try for a Tauri app would open real data off Linux | kit lib/try/open.mjs openApp |
| [ERR-052](#err-052) | Medium | fixed | A no answer was lost from wf try's repeat command | kit lib/try/index.mjs againCommand |
| [ERR-051](#err-051) | Medium | fixed | wf try --keep on a half-built folder opened an empty app | kit lib/try/index.mjs tryOnce |
| [ERR-050](#err-050) | Medium | fixed | Closing a try window stopped an agent's stand-in model and screen GreenMail | tools/testdata/app-hooks.mjs stop |
| [ERR-049](#err-049) | Medium | fixed | wf try skipped stop when prepare failed, and a signal while starting left servers and GreenMail running | kit lib/try/index.mjs tryOnce |
| [MOD-147](#mod-147) | Low | fixed | An exited unit not yet reaped looked active | kit lib/app/runner.mjs processRunner active |
| [STD-014](#std-014) | Low | fixed | app.web.sandbox read as covering every Chromium launch | kit lib/settings.mjs, web-app-testing SKILL.md |
| [MOD-148](#mod-148) | Low | fixed | wf app stop, status, and logs needed a browser installed | kit lib/app/driver.mjs appSettings |
| [TEST-028](#test-028) | Low | fixed | The process runner's stop test passed without the process dying | kit test/platform.test.mjs |
| [ERR-048](#err-048) | Medium | fixed | A stale or reused pid file could have the process runner signal an unrelated group | kit lib/app/runner.mjs processRunner pid |
| [ERR-047](#err-047) | Medium | fixed | The process runner's stop did not wait for the group to exit | kit lib/app/runner.mjs processRunner stop |
| [MOD-146](#mod-146) | High | fixed | The auto runner picked systemd when it was installed but no user manager ran | kit lib/app/runner.mjs runnerKind |
| [CMT-034](#cmt-034) | Info | fixed | Why an empty screen list skips the storyboard was not said | kit lib/design/docchecks.mjs |
| [TEST-027](#test-027) | Low | fixed | The frame checks had no test for a png in the wrong section, a name in two folders, or a storyboard on disk | kit test/docchecks.test.mjs |
| [MOD-144](#mod-144) | Low | fixed | A frame in the wrong folder was also reported as missing its picture | kit lib/design/docchecks.mjs |
| [ERR-046](#err-046) | Medium | fixed | The kit's storyboard check read only tracked files, where the old extension read the disk | kit lib/design/docchecks.mjs |
| [TEST-026](#test-026) | Low | fixed | The lane checks had no test through doc:check, nor for the waits skip or a missing contract row | kit test/lanes.test.mjs |
| [CMT-033](#cmt-033) | Info | fixed | steps()'s doc comment sat above LANE_ASKS | kit lib/tracks.mjs |
| [SEC-074](#sec-074) | Low | fixed | --agreed was accepted outside a lane's wf done | kit lib/tracks.mjs runTrack |
| [MOD-143](#mod-143) | Low | fixed | Started lanes were the first two build-order groups by position | kit lib/lanes.mjs laneProblems |
| [ERR-045](#err-045) | Low | fixed | A lane could wait on itself | kit lib/lanes.mjs laneProblems |
| [ERR-044](#err-044) | Low | fixed | A Waits on cell of 'None.' or a dash read as a row name | kit lib/lanes.mjs waitsOn |
| [ERR-043](#err-043) | Low | fixed | A lane named like an object key, such as 1-constructor, crashed wf ready | kit lib/tracks.mjs steps |
| [MOD-142](#mod-142) | Info | fixed | The sheet address said localhost while the server binds 127.0.0.1 | kit lib/design/view.mjs viewAddress |
| [ERR-042](#err-042) | Low | fixed | A launch.json holding a JSON array or null crashed init with a TypeError | kit lib/design/view.mjs withViewServer |
| [TEST-025](#test-025) | Low | fixed | No test showed a bad launch.json stops init before any write | kit test/init.test.mjs |
| [TEST-024](#test-024) | Info | fixed | A top-level $schema had no unknownKeys test | kit lib/config.mjs unknownKeys |
| [TEST-023](#test-023) | Low | fixed | Nothing checked that real configs pass the schema | kit lib/configdoc.mjs, test/settings.test.mjs |
| [ERR-041](#err-041) | Low | fixed | wf design check passed with no pictures, and read whole files or threw on a folder | kit lib/design/index.mjs checkPictures |
| [ERR-040](#err-040) | Low | fixed | The PNG check read only 'PNG' at bytes 1 to 3 | kit lib/design/index.mjs pngSize |
| [TEST-022](#test-022) | Low | fixed | A short, empty, or non-PNG picture had no test in the PNG frame check | kit lib/design/index.mjs, test/design.test.mjs |
| [CMT-032](#cmt-032) | Info | fixed | plan()'s doc comment omitted what it now returns | kit lib/ai.mjs plan |
| [MOD-141](#mod-141) | Low | fixed | ai:sync dropped any opencode.json path under the kit's plugins folder | kit lib/ai.mjs reconcile |
| [ERR-039](#err-039) | Low | fixed | A malformed .claude/settings.json made ai:sync turn every kit plugin on | kit lib/ai.mjs enabledPlugins |
| [TEST-021](#test-021) | Low | fixed | The OpenCode filter had no test for the fallback, a disabled plugin's agent, or a project path | kit test/ai.test.mjs |
| [TEST-020](#test-020) | Low | fixed | The page picker and db had no test, and phone rendering was lost across commands | kit lib/app/driver.mjs connectChromium, test/app.test.mjs |
| [ERR-038](#err-038) | Low | fixed | A failed web start left units running, and go swallowed page errors | kit lib/app/driver.mjs startWeb, navigate, webProcessRssMb |
| [SEC-073](#sec-073) | Low | fixed | The page picker matched an origin by prefix and fell back to any http page | kit lib/app/driver.mjs connectChromium |
| [SEC-072](#sec-072) | Low | fixed | The browser profile under /tmp was not checked as the user's own | kit lib/app/driver.mjs startWeb |
| [SEC-071](#sec-071) | Medium | fixed | The driver could attach to another Chromium on the debugging port | kit lib/app/driver.mjs startWeb, chromiumArgs |
| [SEC-070](#sec-070) | Medium | fixed | The web kind's db ran any SQL and psql backslash commands, with the address in argv | kit lib/app/driver.mjs db |
| [TEST-019](#test-019) | Low | fixed | Init's GitHub sync failing, roles lines with no email or handle, and the solo case had no test | kit test/init.test.mjs |
| [CMT-031](#cmt-031) | Low | fixed | The admin bypass did not say it fits only an organization's repository | kit lib/defaults.mjs REASONS |
| [SEC-069](#sec-069) | Medium | fixed | The ruleset's admin bypass was 'always', wider than merging a sole reviewer's pull request | kit lib/github.mjs ruleset |
| [TEST-018](#test-018) | Low | fixed | The png short-circuit, the fenced-code skip, and init's refusals had no test | kit test/ |
| [ERR-037](#err-037) | Low | fixed | A detached HEAD passed the tracks' branch check | kit lib/tracks.mjs onBranch |
| [ERR-036](#err-036) | Low | fixed | ai.tools was not checked, and leftover OpenCode files went unreported | kit lib/init.mjs, lib/doctor.mjs |
| [ERR-035](#err-035) | Low | fixed | init's starter files followed the answers when the project already had a config, and doubled ignore lines | kit lib/init.mjs writeStarter, withIgnore |
| [ERR-034](#err-034) | Medium | fixed | A bad package.json or settings file stopped init after it had written the docs | kit lib/init.mjs writeStarter |
| [SEC-068](#sec-068) | Medium | fixed | wf init could write outside the project from a path in the answers | kit lib/init.mjs answerProblems, writeStarter |
| [TEST-017](#test-017) | Low | fixed | The shim, wf tools, the hooks command, and a bad protected pattern had no test | kit test/scripts.test.mjs |
| [CMT-030](#cmt-030) | Info | fixed | branches.md did not say a new scope must be in the config before its branch | kit docs/workflow/branches.md |
| [SEC-067](#sec-067) | Low | fixed | check.logs could point outside the project | kit lib/checks.mjs runChecks |
| [ERR-033](#err-033) | Low | fixed | A failing git config in wf hooks install failed the package install | kit lib/hooks.mjs install |
| [ERR-032](#err-032) | Low | fixed | wf tools passed with a list that yielded no tools | kit lib/tools.mjs runTools |
| [CMT-029](#cmt-029) | Info | fixed | A synced doc with no parts said to edit its wf:local parts | kit lib/docsync.mjs render |
| [MOD-139](#mod-139) | Info | fixed | The threat-model template's link only works one folder below docs | kit templates/threat-model.md |
| [ERR-030](#err-030) | Low | fixed | The threat-model check passed silently with no Architecture column | kit lib/docs/check.mjs checkThreatModel |
| [MOD-138](#mod-138) | Low | fixed | Freeorbit's local security part collapsed each SEC rule's date into one sentence | docs/workflow/code-standards.md security part |
| [CMT-028](#cmt-028) | Info | fixed | The kit's tools table lost the Linux only link on systemd-run, and the picture rule assumed the design plugin | kit docs/workflow/tools.md, docs/root/AGENTS.md |
| [NAME-012](#name-012) | Low | fixed | The index's decisions rows gave the closed folder as a repo path | kit lib/index.mjs logRows |
| [MOD-137](#mod-137) | Info | fixed | The roles block was cut with a regex built from unescaped constants | kit lib/docsync.mjs planDocs |
| [TEST-016](#test-016) | Low | fixed | Several sync and index paths had no test | kit test/docsync.test.mjs |
| [ERR-029](#err-029) | Info | fixed | A config value with a line break could write marker lines into a synced doc | kit lib/docsync.mjs fill, lib/index.mjs |
| [ERR-028](#err-028) | Low | fixed | A {{key}} with a digit or dash was left unfilled without an error | kit lib/docsync.mjs fill |
| [MOD-136](#mod-136) | Low | fixed | The kit's AGENTS.md hard-coded log paths the config sets | kit docs/root/AGENTS.md |
| [MOD-135](#mod-135) | Low | fixed | steps() holds about 70 lines with chained ternaries | kit lib/tracks.mjs:54-122 |
| [ERR-027](#err-027) | Info | fixed | quickPaths' *.md matched only top-level Markdown | kit lib/defaults.mjs tracks.quickPaths |
| [TEST-015](#test-015) | Low | fixed | changedFiles, the area track, and a hostile chunk had no test | kit test/tracks.test.mjs |
| [ERR-026](#err-026) | Medium | fixed | wf done quick passed committed app code when the merge base was missing | kit lib/tracks.mjs:28-29 |
| [SEC-066](#sec-066) | Medium | fixed | The chunk argument reached sh -c unquoted in wf ready and done | kit lib/tracks.mjs:60,73 |
| [MOD-134](#mod-134) | Low | fixed | captionLines runs twice per brief row, and item is shadowed | kit lib/screens/run.mjs:557-558 |
| [TEST-014](#test-014) | Low | fixed | The doc:check wiring of the table-cell check has no test | kit lib/docs/check.mjs:104-119 |
| [TEST-013](#test-013) | Low | fixed | The tester cannot list .cache/e2e itself, and Grep, Glob, and WebSearch are untested | kit guard.mjs:124, test/guard.test.mjs:38 |
| [MOD-133](#mod-133) | Low | fixed | The secret-file patterns are written three times, and differ | kit guard.mjs:37, lib/ai.mjs:20-24, .claude/settings.json:4-9 |
| [SEC-065](#sec-065) | Low | fixed | The guard's secret check covers Read, not Grep or Glob | kit plugins/core/hooks/guard.mjs:144-152 |
| [SEC-064](#sec-064) | Low | fixed | The guard blocks on a crash only through onFailure | kit plugins/core/hooks/guard.mjs main(), hooks.json:13 |
| [MOD-129](#mod-129) | Info | fixed | freeorbit.code-workspace is gitignored but still tracked | .gitignore:48, freeorbit.code-workspace:7 |
| [MOD-131](#mod-131) | Info | fixed | The hooks' prepare builds, caches, and starts services in one untested body | tools/testdata/app-hooks.mjs:36-92 |
| [NAME-011](#name-011) | Info | fixed | The kit's test-data-designer template still says plugin in one line | freeorbit-workflow plugins/testdata/agents/test-data-designer.md:77 |
| [MOD-128](#mod-128) | Low | fixed | four-steps' chunk-start part runs the generator directly instead of through wf testdata | docs/workflow/four-steps.md:76 |
| [MOD-126](#mod-126) | Info | fixed | A helper sits between two imports in the kit's check.mjs | freeorbit-workflow lib/docs/check.mjs:17 |
| [MOD-125](#mod-125) | Info | fixed | docProblems reads the project's copy two ways | freeorbit-workflow lib/docsync.mjs:57 |
| [MOD-124](#mod-124) | Info | fixed | A bad docs.synced entry stops doc:check instead of being listed with the other problems | freeorbit-workflow lib/docsync.mjs:53 |
| [TEST-012](#test-012) | Low | fixed | The kit's docs check has no test for a synced doc that is missing | freeorbit-workflow lib/docsync.mjs:85 |
| [CMT-026](#cmt-026) | Info | fixed | ledger_test.py's usage line names its old path | freeorbit-workflow plugins/review/scripts/ledger_test.py:4 |
| [MOD-122](#mod-122) | Info | fixed | structure-scan.py assumes Freeorbit's Rust and TypeScript layout and does not say so | freeorbit-workflow plugins/review/scripts/structure-scan.py:26 |
| [TEST-011](#test-011) | Info | fixed | The kit's scan failure paths, full mode, and the wf scan arguments have no test | freeorbit-workflow test/review.test.mjs:23 |
| [ERR-025](#err-025) | Info | fixed | wf scan diff --light with no commit wipes the scan folder, then fails in git | freeorbit-workflow bin/wf.mjs:112 |
| [ERR-024](#err-024) | Low | fixed | wf scan reports a scanner that never ran as one that found something, and always exits 0 | freeorbit-workflow lib/review.mjs:54 |
| [CMT-025](#cmt-025) | Info | fixed | Three exported functions in the kit's ai.mjs have no doc comment | freeorbit-workflow lib/ai.mjs:39 |
| [MOD-121](#mod-121) | Info | fixed | wf.mjs spells the Who decides start marker by hand | freeorbit-workflow bin/wf.mjs:81 |
| [TEST-010](#test-010) | Low | fixed | Freeorbit's frame checks moved into a kit extension with no test | tools/docs/freeorbit-docs.mjs:14 |
| [SEC-063](#sec-063) | Low | fixed | The kit deploy key stays configured for the rest of each job, and the build header says the job holds no secrets | .github/workflows/build.yml:87 |
| [MOD-120](#mod-120) | Info | fixed | Settings styles .address in two blocks | apps/desktop/src/routes/settings/Settings.module.css:18 |
| [MOD-119](#mod-119) | Low | fixed | The controls check walks the frames folder itself | tools/design/controls.mjs:183 |
| [MOD-116](#mod-116) | Low | fixed | The catalog JSON shape is read and written by hand | crates/core/src/ai/models.rs:131 |
| [CMT-024](#cmt-024) | Low | fixed | Two comments describe the wrong thing | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.module.css:11 |
| [MOD-115](#mod-115) | Low | fixed | The debug model list is replaced in two places | crates/core/src/ai/models.rs:113 |
| [MOD-114](#mod-114) | Low | fixed | The plain-file-name check is written twice, with no test | crates/core/src/ai/models.rs:122 |
| [MOD-113](#mod-113) | Low | fixed | app-testing guesses from test-env values when to start the stand-in, and misses the catalog key | .claude/skills/app-testing/scripts/app.mjs:379 |
| [ERR-023](#err-023) | Low | fixed | The download can stay running after a failed start | crates/core/src/ai/models.rs:543 |
| [SEC-060](#sec-060) | Info | fixed | A debug test catalog puts its model id, file name, and runner build into paths unchecked | crates/core/src/ai/models.rs:131 |
| [E2E-050](#e2e-050) | Info | fixed | No late proposal on a finished Proton journey | uplink-finish-watch |
| [E2E-051](#e2e-051) | Info | fixed | A contact with two emails shows one address in Tell your contacts | uplink-notify |
| [E2E-049](#e2e-049) | Info | fixed | DS-DR-19 and DS-DR-20 test data disagree with the scenarios and the shipped catalog | uplink test data |
| [E2E-048](#e2e-048) | Info | fixed | There is no advanced mode setting, so the on and off runs cannot be done | settings |
| [E2E-047](#e2e-047) | Info | fixed | Split Takeout parts are picked one file at a time | uplink-prepare |
| [E2E-045](#e2e-045) | Info | fixed | Scan rows show years, while GM-13 says earliest and latest date | uplink-scan |
| [E2E-044](#e2e-044) | Low | fixed | Ollama address applies only on leaving the field, and Gemma is still suggested | settings-ai, uplink-assistant |
| [E2E-043](#e2e-043) | Low | fixed | Replace dialog promises our guide on a row that has none | uplink-assistant |
| [E2E-042](#e2e-042) | Low | fixed | A row with its own sections has no Check for newer steps | uplink-assistant |
| [E2E-041](#e2e-041) | Low | fixed | Calendar IMAP help reads Calendar are saved | uplink-move-calendar |
| [E2E-040](#e2e-040) | Low | fixed | No-send mode says sent, gives no copy feedback, and loses the edited message | uplink-notify |
| [E2E-039](#e2e-039) | Low | fixed | Saved mail file names the data folder, org.freeorbit.desktop | uplink-move-mail |
| [E2E-038](#e2e-038) | Low | fixed | The saved mail file is not marked out of date after the folders change | uplink-move-mail |
| [E2E-037](#e2e-037) | Low | fixed | A newer Takeout with nothing new says only Nothing to review | uplink-finish-watch |
| [E2E-036](#e2e-036) | Low | fixed | A 64-character domain label is refused as not a full address | uplink-setup |
| [E2E-035](#e2e-035) | Low | fixed | The missing-archive error sits far below the Choose button | uplink-prepare |
| [E2E-034](#e2e-034) | Low | fixed | A typed copy count is taken only on Enter | uplink-move-check |
| [E2E-033](#e2e-033) | Low | fixed | Step tiles are cut off at 800 by 560 | uplink-move, uplink-prepare |
| [E2E-032](#e2e-032) | Low | fixed | Bring in your mail does not say contacts and calendars are read | uplink-prepare |
| [E2E-031](#e2e-031) | Low | fixed | An archive with no mail shows counted zeros | uplink-prepare |
| [E2E-030](#e2e-030) | Low | fixed | Checklist Export gives no sign that it saved, or where | uplink-checklist |
| [E2E-029](#e2e-029) | Low | fixed | The city-permits.gov.test row is named Gov | uplink-scan |
| [E2E-028](#e2e-028) | Low | fixed | The Watch step promises a stop it does not offer | uplink-finish-watch |
| [E2E-027](#e2e-027) | Medium | fixed | Retry the 4 asks to send, then says to connect on Move first | uplink-notify |
| [E2E-026](#e2e-026) | Medium | fixed | The failed folder is not shown before reconnecting, and the retry offers every folder | uplink-move-copy |
| [E2E-025](#e2e-025) | Medium | fixed | IMAP summary shows 0 contacts and 0 calendars as if counted | uplink-prepare-imap |
| [E2E-024](#e2e-024) | Medium | fixed | Next disappears when the filter leaves one service | uplink-checklist |
| [E2E-023](#e2e-023) | Medium | fixed | A paused scan reads 0 of N while it shows the services it found | uplink-scan |
| [E2E-022](#e2e-022) | Medium | fixed | Old Gmail address is accepted as the new address | uplink-setup |
| [E2E-003](#e2e-003) | Medium | fixed | Letter edits are lost when the user leaves the letter step any way but Next | dr-requests-letter |
| [E2E-021](#e2e-021) | Info | fixed | The scenarios use the real shipped company list, not the spec's test list | downlink scenarios |
| [E2E-020](#e2e-020) | Low | fixed | Copy the letter fails with a raw browser error, and the long letter's draft does not open | dr-requests-send |
| [E2E-019](#e2e-019) | Low | fixed | A double full stop, and Write a reminder shown twice | dr-requests-letter, dr-requests-extended |
| [E2E-013](#e2e-013) | Low | fixed | The Requests header says "Nothing needs you" while a check is due | Requests header |
| [E2E-012](#e2e-012) | Low | fixed | A paused request's history still says "Due 2 Apr" | dr-requests-id |

## Open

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

### TEST-048

**Plugin tests check the replace dialog's English sentences instead of its shape**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-TEST |
| Note | 2026-11-20, 37x: save_asks_before_it_replaces_and_says_what_comes_back tests wording()'s branches in guide_proposal.rs; the plugin tests check only replace present or absent. |
| Found | 2026-11-20 |
| Evidence | guide_proposal.rs and mine_over_ours.rs check `line.contains("cannot be brought back")` and `contains("Use our guide still brings it back")` in place of the removed has_ours flag. |
| Why it matters | A copy edit breaks them, and the branch they guard is the private wording() in guide_proposal.rs. |
| Suggestion | Test wording()'s two has_ours branches once in guide_proposal.rs, and keep the plugin tests to replace.is_some() or is_none(). |
| Decision | Accept, fix now, 2026-11-20. |

### MOD-243

**The page-size estimate is written twice, with a bare 4 for characters a token**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | 2026-11-20, 37x: CHARS_PER_TOKEN in price.rs and page_chars() in messages.rs, used by fit_to_budget, estimate_micros, and the test. |
| Found | 2026-11-20 |
| Evidence | fit_to_budget computes `fetches as usize * PAGE_TOKENS as usize * 4`, and its test repeats it as `4 * PAGE_TOKENS as usize * 4`; price.rs's estimate_micros holds the same four characters a token. |
| Why it matters | If the ratio changes, the test keeps passing against its own copy of the formula. |
| Suggestion | Name the ratio once beside PAGE_TOKENS with a small page_chars(fetches) helper, used by the code and the test. |
| Decision | Accept, fix now, 2026-11-20. |

### DEP-010

**More packages behind their newest release, beyond DEP-007's list**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | SEC-DEP |
| Note | 2026-11-03: zip is locked at 9.1.3 with 9.3.0 out (was 9.2.2), and rustls 0.23.46 sits beside 0.24.0-dev.2, a dev release that does not count. No advisory. direct-outdated.txt:5, :14. 2026-11-05 at 4d59535: psl locked at 2.1.245 with 2.1.247 out; @vitejs/plugin-react 6.1.2 to 6.2.1; zip 9.1.3 to 9.3.0 and quick-xml 0.41.0 to 0.42.0 still behind. No advisory. 2026-11-08, 36b: more direct dependencies are behind (flate2, psl, rmcp, specta, toml, zip, quick-xml, vite, plugin-react, plugin-dialog, lucide-react); no advisory. 2026-11-20, 37x: npm all current; Rust cargo update plus quick-xml 0.42 and jiff 1.0 (Ken's pick). Left behind by Ken's choice: rusqlite 0.43, sha2 0.11, specta and tauri-specta rc; prereleases tauri 3 alpha and rustls 0.24 dev do not count. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `direct-outdated.txt`: quick-xml 0.41.0 to 0.42.0, zip 9.1.3 to 9.2.2, psl 2.1.245 to 2.1.246, sha2 0.10.9 to 0.11.1. `pnpm-outdated.json`: @tauri-apps/plugin-dialog and lucide-react. None has an advisory. |
| Why it matters | No fix asked for. quick-xml and zip parse untrusted archives, and both had advisories before. |
| Suggestion | None required. Take them at the next dependency pass. |
| Decision | Fix in the cleanup chunk for Needs your call, Ken's triage, 2026-11-19. |

### ARCH-008

**The shell and core carry the Gmail plugin's guide wording**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | project-structure.md, apps/desktop and crates/core |
| Note | Reviewed 2026-11-03 at 14fa2e9, deep: evidence moved to panelNotes.ts:5 and ProposalCard.tsx:70-71. 2026-11-20, 37x: AssistantProposal.wording carries Uplink's Save label, note, and replace dialog; ProposalCard.tsx, panelNotes.ts, AssistantPanel.tsx and proposal.rs carry no plugin words, with plain fallbacks before a reply (D-APP-082). DEFAULT_TOOL_TEXT and ToolServerRows' example were already gone. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `ProposalCard.tsx:29` names `gm-accounts-ai` and GM-29, and the file has fixed plugin text at `:40`, `:87`, `:95`, `:105`, and `:113-114`. `proposal.rs:164` says "Confirm that this replaces your guide." `tool_server.rs:22` has `DEFAULT_TOOL_TEXT` about changing the email address. `AssistantPanel.tsx:264` falls back to "Ask about this move". `ToolServerRows.tsx:88` says "such as Find a guide". |
| Why it matters | A second plugin that uses proposals would show "Save as my guide", or the shell and core would need per-plugin branches. The rest of the panel already takes its words from the plugin. |
| Suggestion | Have the plugin supply the proposal's wording in `AssistantProposal`, the default tool text from the plugin or manifest, and a generic panel fallback. |
| Decision | Fix in the cleanup chunk for Needs your call, Ken's triage, 2026-11-19. |

### SEC-098

**A run's cap is checked against 6 to 10 cent estimates, while one task can cost many times that**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | SEC-CLAIM |
| Note | Fixed in 37c, 2026-11-17. 2026-11-18, 37m1 deep review: a round's output is held to the share, but input that web_fetch adds is not; web_fetch has no page-size limit (messages.rs:53-58). 2026-11-20, 37x: web_fetch pages cut to 4,000 tokens (max_content_tokens) and each fetch left counted as a full page in fit_to_budget; a first round that cannot fit is OverShare, so the run ends at its cap with the service ticked; the Fetch dialog and gm-guides-confirm say a run may pass the cap by a few cents (D-GM-148). |
| Found | 2026-11-17 |
| Evidence | send_all gates on spent + in-flight estimates + next estimate; core allows 4 rounds of 16,000 output tokens (~$0.64) plus fetched pages with no size limit, and enforces no cap; the dialog says one started may pass it by about $0.10. |
| Why it matters | Three tasks at once can pass a $0.10 cap by about $2; D-GM-068 says a run never costs more than chosen; the threat model says core starts no task past the cap. |
| Suggestion | Bound each task's worst case (fewer rounds, lower max_tokens, a page limit), or pass the remaining cap into the WebTask so core stops between rounds; make the dialog's wording match. |
| Decision | Fix in the cleanup chunk for Needs your call, Ken's triage, 2026-11-19. |

### MOD-241

**FindNew and Requests stay over 100 lines after the memo glue**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-20 (37u): FindNew 132 to 88 (Filters, GroupHead, PickFoot, Lead); Requests 102 to 86 with useRequestsExport.ts. |
| Found | 2026-11-19 |
| Evidence | structure.txt: FindNew 132 lines, Requests 102; Accounts 142, useTell 130 and TellContacts 126 are already in 37u's findings (MOD-206, MOD-110). |
| Why it matters | Long components mix state, handlers, and markup; 37p's memo code added lines. |
| Suggestion | Split FindNew's toolbar and group header, and Requests' export, with 37u. |
| Decision | Accept, fix in 37u (UI component splits), Ken, 2026-11-19. |

### MOD-239

**FinishWatch is 110 lines**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-20 (37u): FinishWatch 110 to under 60: TakeoutSteps and Proposals. |
| Found | 2026-11-19 |
| Evidence | The head, the mailbox check row, the two Takeout steps, and the proposals list with its dismissed toggle are one component. |
| Why it matters | Over the line, and not in MOD-206's list. |
| Suggestion | A TakeoutSteps component for the two steps, and the proposals list as its own. |
| Decision | Accept, fix in 37u (UI component splits), Ken, 2026-11-19. |

### MOD-174

**The same .nowrap rule is written in two modules**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-MOD |
| Note | 2026-11-20 (37u): A ui-kit NoWrap span (content/NoWrap) replaces both .nowrap copies, Ken's answer. |
| Found | 2026-11-15 |
| Evidence | DialogText.module.css:29 and Downlink Overview.module.css:68 both add `.nowrap { white-space: nowrap; }` with the comment "A date stays on one line." in 38p. |
| Why it matters | Keeping a date on one line is one decision in two places; the next screen fix may copy it again. |
| Suggestion | On a third use, add a small shared ui-kit piece and use it from each. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-153

**The ui-kit Select is one long component**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-20 (37u): Select 173 to 80 with useSelectList.ts. |
| Found | 2026-11-12 |
| Evidence | About 170 lines from :20 hold state, four refs, focus effects, two key handlers, and markup. |
| Why it matters | Keyboard fixes land in one long body. |
| Suggestion | Optional: a useSelectList hook beside it when it next changes. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-046

**Settings keeps Appearance and Storage inline while its other groups are their own files**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | 2026-11-20 (37u): Settings 168 to 91: AppearanceGroup.tsx and StorageGroup.tsx. |
| Found | 2026-11-03 |
| Evidence | Settings at Settings.tsx:92 is 160 lines (structure.txt), in a 285-line file. Updates, Assistant, and Tool servers are their own components (:166, :218, :222). Appearance (:168-216) and Storage (:137-164) are inline. |
| Why it matters | A change to the look settings means reading the folder and backup state too, while the split already exists for the other groups. |
| Suggestion | Move Appearance to AppearanceGroup.tsx, with its constants and Segmented, and optionally Storage to StorageGroup.tsx. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-110

**Long hooks and components mix state, pollers, and handlers in one body**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | Verify left out useCatalogActions.ts: a flat list of short handlers, which CS-FUNC lets stay. 2026-11-15: TellContacts is 118 lines, with the no-archive return and the refused line. 2026-11-20 (37u): useTell 130 to 97 with useTellDraft.ts; TellContacts 126 to 95 (GoFirst, archiveFirst). ForwardMail, MoveItemStep, GuideEditor wait for their next change, Ken's scope answer. |
| Found | 2026-11-08 |
| Evidence | Over 100 lines and not in the ledger: useTell.ts:9-138, Followup.tsx:26-155 ForwardMail, MoveItemStep.tsx:42-171, GuideEditor.tsx:197-324, FinishWatch.tsx:13-123. useTell has 9 useState calls, a useAction, a useRef, two pollers (32-51, 58-64), and returns 24 names, mixing the draft hand-off, message edits, copy feedback, and send. |
| Why it matters | A change to the draft flow edits the same body as send and copy, and a reader cannot hold the whole hook at once. |
| Suggestion | Split useTell into useTellDraft and the message and send part. Look at ForwardMail, MoveItemStep, and GuideEditor the same way when they next change. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-042

**Prepare and Move are over the line**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | 2026-11-03: the folder moved to plugins/uplink in chunk 19g. Prepare.tsx:43-209 and Move.tsx:28-142 still over the line. 2026-11-08, 36b: Prepare is now 173 lines and Move 123. 2026-11-15: Move is 125 lines, up 2. 2026-11-20 (37u): Prepare 173 to 96 (useProviderChoice, useArchiveActions, openingStep and prepareDone in prepareSteps.ts); Move 126 to 89 (MoveHeader, CheckStep, pickTarget). |
| Found | 2026-11-03 at c2975d1 |
| Evidence | Prepare.tsx:44-208 is 165 lines, and Move.tsx:29-141 is 113. |
| Why it matters | Prepare holds loading, polling, five handlers, and the render. |
| Suggestion | Split Prepare by its sections, and move status logic into a pure helper. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-054

**FinishRetire holds three screens in one 142-line body**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | 2026-11-08, 36b: FinishRetire is now 144 lines. 2026-11-15: FinishRetire is 153 lines after 38j3. 2026-11-20 (37u): FinishRetire 153 to 79: Retired, RetireOptions, RetireDialog. |
| Found | 2026-11-04 |
| Evidence | `FinishRetire.tsx:12-154` renders the finished summary, the choice, and the delete confirmation. |
| Why it matters | A reader has to hold three states at once to change one. |
| Suggestion | Split into `Retired`, `RetireChoice`, and `RetireDialog`. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-190

**LetterStep is over 100 lines again**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Note | 2026-11-20 (37u): LetterStep 114 to 90: LetterHelp and LetterFoot beside LetterHead and LetterActions. |
| Found | 2026-11-16 |
| Evidence | The render (LetterStep.tsx:16-129, 113 lines) holds both help variants, the rights ask, details form, move note, letter area, reword choice, and foot; the reword wiring regrew it after MOD-058 and MOD-085. |
| Why it matters | A change to the reword flow or the help text reopens one body that holds the byHand and reworded branches at once. |
| Suggestion | Move the two StepHelp variants and the below-the-area part (RewordChoice or faint line, ErrorLine, LetterActions) into small components beside LetterHead and LetterActions. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-194

**ClaudeGroup mixes three screens in one 139-line component**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | 2026-11-20 (37u): ClaudeGroup 139 to 24: ClaudeConnected, ClaudeConnect with one KeyField, ClaudeSpend's SpendRow. |
| Found | 2026-11-16 |
| Evidence | Loading, connected, and connect-plus-dialog branches in one body; the key field appears twice. |
| Why it matters | A change to the connect dialog means reading the connected view too. |
| Suggestion | Split into ClaudeConnected and ClaudeConnect, with a SpendRow. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-202

**The Guides UI repeats backend wording and rules**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-20 (37u): TASK_LABELS gone: FindRow sends labels, GuideCheckTask its label; why is the FindWhy enum; GuideLists sends minCapCents and maxCapCents from run.rs's constants. |
| Found | 2026-11-17 |
| Evidence | TASK_LABELS repeats TaskId::label at 9 sites; findRow compares row.why === 'No guide' with list.rs's string; the cap range is in TS and Rust. |
| Why it matters | A label, reason or cap change needs two languages, and the string compare breaks silently. |
| Suggestion | Send each task's label and a typed reason in FindRow; take the cap range from the backend. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-205

**Guides tab components are over 100 lines**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-20 (37u): GuidesTab 172 to 91 (NoClaude.tsx, GuidesHelp, ViewSwitch, LastRun), FindNew 132 to 88, Review 115 to 74 (ReviewList, DiscardDialog), FoundGuide 92, TabGuide to TabGuide.tsx, under 60. |
| Found | 2026-11-17 |
| Evidence | GuidesTab 168, FindNew 129, Review 115, FoundGuide 113, TabGuide 125 lines, each holding several screens. |
| Why it matters | New code over the function rule. |
| Suggestion | Split NoClaude, the pick list's group and foot, ReviewList and its discard dialog, FoundActions. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-218

**FoundGuide grows past the function limit**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Note | 2026-11-20 (37u): FoundGuide 121 to 92: FoundActions, FoundSections, DiscardFound. |
| Found | 2026-11-17 |
| Evidence | FoundGuide is 121 lines after 37d's lazy ShipButton (113 before). specta_builder is 193 lines but unchanged by 37d. |
| Why it matters | Each new action grows a component already over 100 lines. |
| Suggestion | Move the actions row into its own component. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-231

**Two more components over 100 lines**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-20 (37u): HandoverDialog 111 to about 60 with useHandoverOffer; Finish 115 to 91 with finishSteps.ts. |
| Found | 2026-11-19 |
| Evidence | structure.txt: HandoverDialog.tsx:26 is 111 lines, Finish.tsx:28 is 115. |
| Why it matters | Each holds loading logic and the view in one body. |
| Suggestion | A useHandoverOffer hook; a finishSteps(finish) function beside watchNote. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### MOD-206

**Other components over 100 lines that the ledger does not hold**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Note | 2026-11-19 (37q): the scan now lists Checklist 134 and FinishWatch 110. 2026-11-20 (37u): Accounts 142 to 96 (accountTabs, TabActions, ChecklistTab) and Checklist 135 to 80 (ServiceList). The other components it named wait for their next change, Ken's scope answer. |
| Found | 2026-11-17 |
| Evidence | Accounts 136 lines; the scan also lists Checklist 128, AssistantPanel 115, Ways 113, WaitStep 112, MarkForm 110, Overview 108. |
| Why it matters | Over the function rule. |
| Suggestion | Move the checklist section into its own component; look at the others when they next change. |
| Decision | Fix in the cleanup chunk for UI component splits, Ken's triage, 2026-11-19. |

### TEST-047

**Memoized row comparators list each field by hand, untested**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in 37p, 2026-11-19: both comparators use sameRow (plugins/uplink/ui/src/parts/sameRow.ts), every field and lists item by item, with sameRow.test.ts. |
| Found | 2026-11-19 |
| Evidence | samePickItem (9 PickRow fields) and samePersonRow (TellContacts.tsx, 4 Person fields) compare named fields; neither has a test. |
| Why it matters | A field added to the row type and shown, but left out of the comparator, leaves the row stale. |
| Suggestion | A shared shallow-equal over the whole row object, so a new field is covered. |
| Decision | Accept, fix now, Ken, 2026-11-19. |

### MOD-240

**The Tell tab's watched tables are a hand-kept copy of what tell::state reads**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in 37p, 2026-11-19: the Uplink test the_tell_tab_watches_every_table_its_read_uses reads TELL_READS from useTell.ts, renames every other table away, and runs tell::state empty and filled; it found imap_account missing, now listed. |
| Found | 2026-11-19 |
| Evidence | TELL_READS names 11 Uplink tables and approved_host; tell::state (tell/mod.rs:253) is what reads them, and no test holds the two together. |
| Why it matters | A table state starts reading is missed until the 30 s fallback read, with nothing to warn. |
| Suggestion | One constant beside state, sent through the bindings, or a test that fails when state reads a table not listed. |
| Decision | Accept, fix now, Ken, 2026-11-19. |

### PERF-021

**Tool servers are listed one after another, and the hang-up has no time limit**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-LOOP |
| Note | Fixed in 37p, 2026-11-19: tool servers are listed at once (list_all on a JoinSet), Connect reuses its own listing (tool_servers_with), and a hang-up waits at most 2 s (hang_up). Test servers_are_asked_at_once: three silent servers take under two limits, not three. |
| Found | 2026-11-18 |
| Evidence | usable_tools per server in turn, up to 10 s + 10 s each (:24,74,82,197-217); connect_tool_server lists twice (:223,233); session.cancel() has no timeout (:133,176). |
| Why it matters | Settings waits about 20 s per server that is down, added up; a stalled cancel can hold a thread. |
| Suggestion | Join the listings; reuse the first listing; wrap cancel in a short timeout. |
| Decision | Fix in the cleanup chunk for Speed (with 37p), Ken's triage, 2026-11-19. |

### PERF-014

**Long lists draw every row and regroup on every render (Requests, Find new)**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | low |
| Rule | PERF-RENDER |
| Note | Fixed in 37p, 2026-11-19: Requests groups once per read or filter (useMemo) and draws memoized RequestItem rows; Find new memoizes its filter and groups and draws memoized PickItem rows with stable handlers. |
| Found | 2026-11-18 |
| Evidence | groupRows and flatMap().find() every render (Requests.tsx:62-63, rows.ts:69-80); every SelectableRow redrawn with inline closures (:158-178); FindNew.tsx:49-52,98-115 refilters each keystroke and tick. |
| Why it matters | Up to 1,200 requests and 600 pick rows against a 100 ms budget. |
| Suggestion | Memoize grouped rows and row components, and window the lists, with PERF-011's fix. |
| Decision | Fix in the cleanup chunk for Speed (with 37p), Ken's triage, 2026-11-19. |

### PERF-011

**The 600-row checklist re-renders whole on every poll and tick**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | low |
| Rule | PERF-RENDER |
| Note | Fixed in 37p, 2026-11-19: Accounts keeps the old scan, tell, and guides values when a read changed nothing (keepIfSame), so another job's progress no longer redraws the checklist. |
| Found | 2026-11-18 |
| Evidence | Accounts.tsx:106 replaces status on every poll; Checklist.tsx:92-108, 282-311 map every row with inline closures, no memo; every tick returns a full ScanStatus. |
| Why it matters | Up to 600 rows redraw for one change, against the 100 ms tick budget. |
| Suggestion | Memoize ServiceGroup and rows; skip setStatus when nothing changed. |
| Decision | Fix in the cleanup chunk for Speed (with 37p), Ken's triage, 2026-11-19. |

### PERF-012

**Contacts cross IPC on every poll of three Uplink pages, and the Tell tab redraws every row**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | PERF-IPC |
| Note | Fixed in 37m3, 2026-11-18: Accounts and the Overview read uplink_tell_summary, counted in SQL; the Tell tab alone reads the list. 2026-11-19, 37f deep review: Accounts and Overview fixed; the Tell tab still draws every row, and now re-reads on any Uplink write (PERF-030). Fixed in 37p, 2026-11-19: with PERF-030, the Tell tab redraws only changed rows (memoized PersonRow) and re-reads only for its own tables. The one mount of every row stays, Ken's choice, no windowing. |
| Found | 2026-11-18 |
| Evidence | Accounts (1 s/5 s) and the Uplink overview (1 s while any job runs) call uplinkTellState only for a count; useTell polls it again every 3 s; tell/mod.rs:200,219-237 loads every contact; TellContacts.tsx:195-204 draws all rows with no windowing. |
| Why it matters | Up to 5,000 contacts read and sent each second during a scan or move, against 100 ms tick and 200 ms open budgets. |
| Suggestion | A small tell summary for Accounts and the overview; the Tell tab owns the list; window its rows; return only the changed person after a pick. |
| Decision | Fix in the cleanup chunk for Speed (with 37p), Ken's triage, 2026-11-19. |

### PERF-030

**The Tell tab re-reads, re-sends, and redraws every contact on any Uplink write**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | medium |
| Rule | PERF-IPC |
| Note | Fixed in 37p, 2026-11-19: useTell watches only the tables tell::state reads (TELL_READS), and job progress only while sending; PersonRow is memoized, so a re-read redraws changed rows only. Measured at 5,000 contacts: 53 ms and 500 KB per read (debug, time_the_tell_state), which a scan or move no longer triggers. Windowing left out, Ken's choice. |
| Found | 2026-11-19 |
| Evidence | useTell.ts:70 watches pluginJobs(PLUGIN); tell::state (tell/mod.rs:253-352) builds every Person; TellContacts.tsx:167,195 draws every row; send.rs:62-64 writes per recipient. |
| Why it matters | Up to 5,000 contacts (guess) read and redrawn twice a second while any Uplink job runs, against a 100 ms budget. |
| Suggestion | Watch only the tables state reads plus jobs; during a send read counts and changed results, or window the rows; measure at 5,000 contacts. |
| Decision | Fix in the cleanup chunk for Speed (with 37p), Ken's triage, 2026-11-19. |

### PERF-009

**A masked chat reply is refilled from the start on every streamed token**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-LIST |
| Note | Fixed in 37p, 2026-11-19: Masks::fill_more fills only the new part, holding back an unclosed [ tail no longer than the longest token. A 256 KB reply in 8-byte chunks: 92.9 s before, 0.12 s after (debug); test a_streamed_reply_fills_as_a_whole_one_does. |
| Found | 2026-11-18 |
| Evidence | masks.fill(sent) per chunk (chat.rs:96-97) copies and replaces the whole text per mask (mask.rs:152-158) under the Chats mutex. |
| Why it matters | Quadratic in reply length up to 256 KB; small for typical replies. |
| Suggestion | Fill only the new chunk, keeping an unfinished [TOKEN tail. |
| Decision | Fix in the cleanup chunk for Speed (with 37p), Ken's triage, 2026-11-19. |

### PERF-029

**The chat's words wait at least 150 ms before the panel hears of them, then come at most twice a second**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | PERF-IPC |
| Note | Fixed in 37p, 2026-11-19: a noted change gathers 30 ms, not 150 (NOTE_GATHER, changes.rs), and a chat-only watch reads 50 ms apart, not 500 (gapFor, changes.ts). Tests a_note_is_heard_at_once (under 80 ms) and a chat watch reads again sooner. |
| Found | 2026-11-19 |
| Evidence | chat.rs:57-58 notes chat in the shared batch; next_batch sleeps GATHER 150 ms (changes.rs:133); the chat useLive goes through GAP_MS 500 (live.ts:22,56-64). |
| Why it matters | The budget for a reply starting to stream is nothing of ours past 100 ms; the first words can wait about 650 ms, and the reply moves twice a second. D-APP-081 says chat sends its own event per chunk. |
| Suggestion | Send chat notes at once, outside the gather, and give pluginChat watches a gap under 100 ms. |
| Decision | Fix in the cleanup chunk for Speed (with 37p), Ken's triage, 2026-11-19. |

### PERF-028

**Every pause check during a scan locks the app database and runs a query, once per message**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | medium |
| Rule | PERF-LOOP |
| Note | Fixed in 37p, 2026-11-19: the pause closure reads the on/off flag at most every 250 ms (EnabledCheck, jobs/mod.rs); uninstall, delete, and turn-off still pause through the gate at once. Before: 250,000 locked queries took 2.6 s in a debug build; the test the_flag_is_read_at_most_every_quarter_second shows at most 2 reads per 100,000 checks. |
| Found | 2026-11-19 |
| Evidence | jobs/mod.rs:240-244 pause closure calls enabled() (:428-437), which locks app_db and runs an uncached query_row; the scan calls pause() per message (mail/mbox/mod.rs:106), also the watch read, Gmail pass, and mbox save. time_a_paused_read uses a counting closure. |
| Why it matters | On d27-huge that is 250,000 lock takes and statement prepares, an estimated 1.5 to 2.5 s on a disk-bound pass, contending with page refetches. |
| Suggestion | Keep plugin on/off in the Gate in memory, or check enabled at most every few hundred ms; time d27-huge through jobs::run. |
| Decision | Fix in the cleanup chunk for Speed (with 37p), Ken's triage, 2026-11-19. |

### CMT-062

**Reads::read has no doc comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-19, 37t: Reads::read has its doc comment. |
| Found | 2026-11-19 |
| Evidence | structure scan flags it; Reads::service beside it has one. |
| Why it matters | It decides what a view or run is built from. |
| Suggestion | One line saying what it reads and that rows come in checklist order. |
| Decision | Accept, fix in 37t, Ken, 2026-11-19. |

### MOD-238

**lists is 102 lines**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-19, 37t: lists is under 40 lines; one row is Asks::find_row, Review is review_rows. |
| Found | 2026-11-19 |
| Evidence | The per-row loop (asked, missing, added own tasks, why, delete-account) and the Review rows are inline. |
| Why it matters | Every Find run and view goes through it. |
| Suggestion | One row's FindRow build in its own function, and the Review rows in another. |
| Decision | Accept, fix in 37t, Ken, 2026-11-19. |

### PERF-036

**The Guides view scans every found guide per run row, and every row per waiting service**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-LIST |
| Note | 2026-11-19, 37t: the view counts each service's found guides in one pass; Reads::service looks up a by-key map. |
| Found | 2026-11-19 |
| Evidence | summary filters reads.found.values() once per run row; Reads::service is a linear find, called once per waiting service in queue (run.rs). |
| Why it matters | Quadratic in lists that reach 600 rows; within budget today. |
| Suggestion | Group found guides by organization once, and keep a by-key map of services in Reads. |
| Decision | Accept, fix in 37t, Ken, 2026-11-19. |

### PERF-035

**Every checklist read parses every found guide's JSON to get a set of organization keys**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | PERF-IPC |
| Note | 2026-11-19, 37t: mark_rows reads unchecked_organizations, a keys-only query, not every guide's JSON; a test matches it against read_found. |
| Found | 2026-11-19 |
| Evidence | mark_rows calls found_guides, which reads and serde-parses every found_guide.guide (up to 256 KB each) only to keep the organizations with checked IS NULL; it runs inside load_visible, so the checklist and each Guides read pay it, and Reads::read parses them a second time. |
| Why it matters | Checklist and Guides tab opens have a 200 ms budget, and the cost grows with found guides, which a large run fills. |
| Suggestion | A query that selects only the unchecked organizations, as own_guide's DISTINCT organization query does. |
| Decision | Accept, fix in 37t, Ken, 2026-11-19. |

### NAME-016

**Module and component names no longer say what they hold**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-NAME |
| Note | 2026-11-19, 37t: found guides, flags and checked dates moved to services::guide_store, so services::guide no longer imports services::guides; Ken chose the split only and no renames of guides or FindNew, 2026-11-19. |
| Found | 2026-11-17 |
| Evidence | services::guide and services::guides import each other; flags.rs holds flags, checked dates and check ticks; FindNew also draws Check existing. |
| Why it matters | A reader cannot tell which module owns a found guide's state; the two-way import is the shape ARCH-012 removed. |
| Suggestion | Move per-task stored state into one module both use; rename guides and FindNew for what they are. |
| Decision | Fix in the cleanup chunk for Uplink backend tidy, Ken's triage, 2026-11-19. |

### MOD-179

**Mailbox-name encoding is applied at each IMAP call site**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | 2026-11-18, 37m2 light review: each_new_header adds one more mailbox_name::encode call site. 2026-11-19, 37t: imap::examine wraps the encoding; imap.rs, gmail_imap/mod.rs and pass.rs call it; encode is left only inside the create, count, append and examine wrappers. |
| Found | 2026-11-15 |
| Evidence | encode is called at imap.rs:294, 316, 350, 371, 386, gmail_imap/mod.rs:350, and gmail_imap/pass.rs:61. |
| Why it matters | A new IMAP call that forgets encode fails only for non-ASCII folder names. |
| Suggestion | Small wrappers in imap.rs, such as examine(session, name), used by the Gmail read path too. |
| Decision | Fix in the cleanup chunk for Uplink backend tidy, Ken's triage, 2026-11-19. |

### MOD-173

**absorb is 79 lines and updates each organization's fields inline**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | 2026-11-19, 37t: absorb's per-organization updates are Org::note_link, note_name and note_day; test a_day_widens_the_earliest_and_latest. |
| Found | 2026-11-15 |
| Evidence | organizations/mod.rs:71-150: inside the for-key loop it holds the newest-link choice, the name rank, and the earliest/latest dates, the last two the same is-none-or-compares shape twice. |
| Why it matters | Each new per-organization field grows the loop body, and the date rule cannot be tested apart from header parsing. |
| Suggestion | Move the per-organization updates into methods on Org, such as Org::note_day and Org::note_link. |
| Decision | Fix in the cleanup chunk for Uplink backend tidy, Ken's triage, 2026-11-19. |

### MOD-041

**copy_pass is 136 lines**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | 2026-11-03: the folder moved to plugins/uplink in chunk 19g. copy/run.rs:41-176 still present. 2026-11-15: copy_pass is 135 lines; the present set became a count map. 2026-11-19, 37t: copy_pass is 83 lines; the message copy is Copier::message and Copier::send, the save is checkpoint(). The sign out on a ? error is unchanged, as the chunk keeps behaviour. |
| Found | 2026-11-03 at c2975d1 |
| Evidence | run.rs:41-176 holds setup, a save closure, a 50-line copy_one closure, two source arms, and the finish. The ? at :142, :147, :161, and :164 skips a best-effort sign out. |
| Why it matters | A reader has to hold every closure capture at once. |
| Suggestion | Move copy_one into a small struct with a method for a message and one for a checkpoint. |
| Decision | Fix in the cleanup chunk for Uplink backend tidy, Ken's triage, 2026-11-19. |

### MOD-201

**One Guides view reads the checklist three times and the found guides three times**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-ONCE |
| Note | 2026-11-19, 37t: guides::list::Reads reads the checklist, own guides and found guides once; lists, check_rows, queue, start and set_ticks take it; set_ticks builds its view from the same reads; the Check cap comes from store::last_cap. |
| Found | 2026-11-17 |
| Evidence | guides() calls lists(), then load_visible and found_guides again, then check_rows, which reads them a third time; set_ticks and set_check_ticks rebuild more. |
| Why it matters | The tab polls this every second during a run, twice over. |
| Suggestion | Read once into one value passed to lists and check_rows; read the cap with store::last_cap. |
| Decision | Fix in the cleanup chunk for Uplink backend tidy, Ken's triage, 2026-11-19. |

### MOD-204

**The URL checks are written in several places**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-19, 37t: services/web_address.rs holds under_domain, is_subdomain and page_key, tested once; used by reply.rs, guide_proposal.rs, scan/organizations and catalog. |
| Found | 2026-11-17 |
| Evidence | same page is in guide_proposal.rs:278 and reply.rs:335; host-under-domain is in reply.rs, scan/organizations and catalog. |
| Why it matters | A fix to one copy, such as reply.rs's user-part check, misses the others. |
| Suggestion | One small module with same_page and under_domain, tested once. |
| Decision | Fix in the cleanup chunk for Uplink backend tidy, Ken's triage, 2026-11-19. |

### MOD-209

**The own-task query and the found-guide label are each written twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-19, 37t: read_own_tasks (guide/tasks.rs) backs own_tasks, all_own_tasks and own_guides; tab_label (guide_store/found.rs) is used by read_found and run::keep; list.rs matches a written own task by OwnTab.id. |
| Found | 2026-11-17 |
| Evidence | own_tasks and all_own_tasks run the same query; the label is worked out in read_found and again in run::keep; list.rs matches 'written' by name while found is by id. |
| Why it matters | Changing how an added task is identified touches four places. |
| Suggestion | Share one query and one label function; match by id. |
| Decision | Fix in the cleanup chunk for Uplink backend tidy, Ken's triage, 2026-11-19. |

### UI-016

**The watch step's two busy labels read one checking flag that covers both jobs**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATUS |
| Note | 2026-11-19, 37t: Watch sends checking (mailbox job) and reading_takeout (Takeout job) apart; FinishWatch.tsx labels each from its own flag. |
| Found | 2026-11-19 |
| Evidence | watch/mod.rs:119-121 sets checking for JOB_KIND or TAKEOUT_JOB_KIND; FinishWatch.tsx:50 and :74 both show from it; with the mailbox unreachable both rows show. |
| Why it matters | The mailbox check makes the Takeout button say it reads an archive, and the reverse. |
| Suggestion | Send checking and reading_takeout separately, each label from its own job. |
| Decision | Fix in the cleanup chunk for Uplink backend tidy, Ken's triage, 2026-11-19. |

### MOD-228

**My own card is no one to tell is decided twice, in two different ways**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-19, 37t: is_own_card and pick_key are the one rule; summary counts through own_card_keys; test my_card_is_mine_whichever_address_it_lists_first has the user's address second. |
| Found | 2026-11-19 |
| Evidence | tell/mod.rs:278-289 leaves out a card when any email is the user's; :222-228 summary leaves out only a pick whose key equals one. The test (plugin_tests/tell.rs:30-43) holds them on typical only. |
| Why it matters | A card with the user's address second can be counted in the summary but left out of the list; GM-19.5 lives in Rust and SQL. |
| Suggestion | One SQL-backed helper or stored excluded keys; a test row with the user's address second. |
| Decision | Fix in the cleanup chunk for Uplink backend tidy, Ken's triage, 2026-11-19. |

### MOD-229

**watch_proposal rows are read into an Org twice, and watch SQL still sits outside store.rs**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-19, 37t: proposal_org in watch/store.rs is the one reader of watch_proposal's columns; decide, set_stopped, archive_read, owner and accepted moved into store.rs. |
| Found | 2026-11-19 |
| Evidence | watch/mod.rs:239-262 (accepted) and store.rs:94-111 (proposals_found) map the same columns; decide, set_stopped, the archive_read UPDATE, and owner stay in mod.rs. |
| Why it matters | A new watch_proposal column must be read in two files. |
| Suggestion | One proposal_org mapper in store.rs, and move the watch SQL beside it. |
| Decision | Fix in the cleanup chunk for Uplink backend tidy, Ken's triage, 2026-11-19. |

### MOD-203

**Find and Check repeat the same start, queue, and tick code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 37c, 2026-11-17. 2026-11-19, 37f deep review: start and start_check share begin, but queue and check_queue (run.rs:133-220) still repeat the same walk. 2026-11-19, 37t: one start(ctx, kind, cap) and one queue with a per-kind step (guides/run.rs); one set_ticks(ctx, kind) in view.rs; the shell shares start_run and set_ticks by GuidesRunKind; one tick store by RunKind already. |
| Found | 2026-11-17 |
| Evidence | start/start_check, queue/check_queue, the two Tauri start and tick commands, the two tick stores, and the two tick restores repeat each other; ticks are cleared two ways. |
| Why it matters | Each Guides change touches both halves, and they have drifted. |
| Suggestion | One start(ctx, kind, cap), one queue with a per-kind step, one tick store by RunKind, one apply_ticks, one shell helper. |
| Decision | Fix in the cleanup chunk for Uplink backend tidy, Ken's triage, 2026-11-19. |

### MOD-207

**crates/core/src/ai has five files about the downloaded model with no group**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FOLDER |
| Note | 2026-11-19, 37v: catalog, fetch, machine, models and runner moved unchanged into crates/core/src/ai/local/, with a module doc; callers use ai::local::*. |
| Found | 2026-11-17 |
| Evidence | catalog, fetch, machine, models and runner share one job beside claude/. |
| Why it matters | CS-FOLDER asks for a subfolder at three files. |
| Suggestion | Move them into ai/local/ in their own commit. |
| Decision | Fix in the cleanup chunk for Client, core, and Downlink, Ken's triage, 2026-11-19. |

### NAME-004

**Ask has four meanings in the assistant code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: the type is ModelRequest (chat.rs:129), but proposal.rs:71, :86 and :107 still name the value ask, against the word list (project-structure.md:179). Fixed in chunk 19g, 2026-11-03. 2026-11-04: still present at crates/core/src/ai/chat.rs:421, fn ask for a model request. The proposal.rs lines are gone. Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. 2026-11-05: still present. actions.rs:140 names a ModelRequest closure `ask` (chat.rs:144), also in the test at chat.rs:469. 2026-11-08, 36b: actions.rs:112,136,139 and chat.rs:471 name the typed words ask. 2026-11-19, 37v: the user's typed words are words in actions.rs (rewrite_topic, start_draft) and the rewrite_assistant_topic command and binding; the ModelRequest values are request (actions.rs:212, chat.rs test); the ProposalAsk value is proposal_ask (proposal.rs:177). ToolAsk and ToolPermission::Ask stay, as the word list allows. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | Ask (chat.rs:118), ProposalAsk (assistant.rs:31), ToolAsk and asking (types.rs:56, :65), PlannedTool.ask and ToolPermission::Ask. |
| Why it matters | A reader works out from context which is meant, in code that decides what is sent where. |
| Suggestion | Name the request ModelRequest, and add a line to the word list. |
| Decision | Fix in the cleanup chunk for Client, core, and Downlink, Ken's triage, 2026-11-19. |

### MOD-186

**Downlink's backend test helpers are copied, and the shared ones sit in the export module**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-19, 37v: Downlink's shared test helpers are in src/test_support.rs (day, add, add_with, marked, noted, sent); the copies in export.rs, requests/mod.rs, move_tests.rs, letter.rs and progress.rs are gone, and nothing imports export::tests. |
| Found | 2026-11-15 |
| Evidence | day written 5 times, add 3 times, marked twice with different parameters; mod.rs imports export::tests helpers. |
| Why it matters | Two marked functions of one name; a change to adding a test company in three places. |
| Suggestion | One #[cfg(test)] test_support module at the crate root. |
| Decision | Fix in the cleanup chunk for Client, core, and Downlink, Ken's triage, 2026-11-19. |

### MOD-230

**The fold-once cache for the shipped list is written twice and folds differently**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-19, 37v: one Folded index per list in companies/list.rs (entries and first match, one OnceLock for the shipped list), folded by one rule, trim then fold; search.rs reads folded().entries; named_and_the_search_fold_a_name_alike tests a name with stray spaces. |
| Found | 2026-11-19 |
| Evidence | list.rs:58-70 and :75-93 each hold a static OnceLock and ptr::eq branch; folded_names trims (:100), folded_entries does not (:83). |
| Why it matters | A name with stray spaces matches in named but not in search. |
| Suggestion | One folded index per list with one fold rule. |
| Decision | Fix in the cleanup chunk for Client, core, and Downlink, Ken's triage, 2026-11-19. |

### MOD-185

**A request's history is worded in Rust for the export and again in TypeScript, and they differ**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-19, 37v: Ken chose a golden file and the timeline's words (D-DR-066). export.rs event_line, undone_words and status_words now word lines as progressLines.ts does; backend/tests/history-lines.txt lists every status and event line, checked by export.rs's the_export_words_history_as_the_timeline_does and progressLines.test.ts. |
| Found | 2026-11-15 |
| Evidence | export.rs status/event_words vs progressLines.ts STATUS_LABEL/eventLine; "Undid: id asked." vs "Undid: asked for my ID."; "Waiting on ID" vs "Waiting on your ID"; a new mark kind takes 7 edits. |
| Why it matters | A wording fix or new event kind must be made twice with nothing tying them. |
| Suggestion | Send each event's line from Rust in RequestView, or pin the TS lines to the export's with a test. |
| Decision | Fix in the cleanup chunk for Client, core, and Downlink, Ken's triage, 2026-11-19. |

### TEST-046

**useLive's 500 ms gap and trailing read have no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | 2026-11-19, 37v: useLive's gap and trailing read moved unchanged into plugin-client/src/pace.ts; pace.test.ts tests the 500 ms gap, one trailing read, the 30 s fallback, no overlap, and stop with fake timers; the old live.test.ts is changes.test.ts. |
| Found | 2026-11-19 |
| Evidence | live.ts:21-22 and :50-84 hold the PERF-023 limit; live.test.ts has one test, of changes.ts touches. |
| Why it matters | A Medium finding's fix has no test, and the file named for useLive does not test it. |
| Suggestion | Rename to changes.test.ts; a live.test.ts with fake timers for the gap and one trailing read. |
| Decision | Fix in the cleanup chunk for Client, core, and Downlink, Ken's triage, 2026-11-19. |

### TYPES-002

**Watched table and topic names are typed by hand on the client**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TYPES |
| Note | 2026-11-19, 37v: core names the chat topic CHAT (changes.rs:22, used at ai/chat.rs:58); data-changed.test.mjs now finds each plugin id and table changes.ts watches in core's APP and CHAT constants or a CREATE TABLE in crates/core/migrations, and fails on a renamed table. |
| Found | 2026-11-19 |
| Evidence | changes.ts:21,24,42 write job, settings, claude_spend, and chat as strings; data-changed.test.mjs checks only the event name and fields. |
| Why it matters | A renamed table or topic still compiles, and pages refetch only on the 30 s fallback. |
| Suggestion | Export the names from core, or extend data-changed.test.mjs to find each name in core. |
| Decision | Fix in the cleanup chunk for Client, core, and Downlink, Ken's triage, 2026-11-19. |

### MOD-051

**A new plugin in test data also touches the stamp list and writes four stub entry points**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ADD |
| Note | 2026-11-05: chunk 30 adds scenario_today, another field every plugin row writes (tools/testdata/src/lib.rs:62). 2026-11-17 (37j): still present; a new plugin now touches stamp.rs, test_data_plugins() and the pub use lines in tools/testdata/src/lib.rs, plugins() in tools/testdata-base/src/lib.rs, and tools/testdata/Cargo.toml. 2026-11-19 (37w): TestDataPlugin carries a Stamp, read by stamp.rs from the registry, and shape_check and choose_archive are Option; Downlink's two stubs are gone. A new plugin still adds its Cargo entry, its row in test_data_plugins() with a pub use, and its backend in plugins(); Ken agreed that is fixed. |
| Found | 2026-11-04 |
| Evidence | `stamp.rs` keeps its own plugin list apart from the registry. `downlink/mod.rs` writes `generate`, `write_fixtures`, `shape_check`, and `choose_archive` only to return `Err`, because `TestDataPlugin` requires them. |
| Why it matters | `project-structure.md` says a new plugin adds one registry row. |
| Suggestion | Carry the stamp values on `TestDataPlugin`, and make the archive, fixture, and profile entry points `Option<fn>`. |
| Decision | Fix in the cleanup chunk for Test-data tool, Ken's triage, 2026-11-19. |

### NAME-014

**Test data imports the Uplink crate as gmail**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Note | 2026-11-17 (37j): still present, now under plugins/uplink/tools/testdata/src/. 2026-11-19 (37w): use freeorbit_uplink as uplink (and self as uplink) in all 32 files; no gmail alias left under plugins/uplink/tools/testdata/src. |
| Found | 2026-11-15 |
| Evidence | `use freeorbit_uplink as gmail;` in 21 files; the word list says Uplink is not Gmail. |
| Why it matters | The alias keeps the old word across Uplink's test data. |
| Suggestion | `use freeorbit_uplink as uplink;`, as its own commit. |
| Decision | Fix in the cleanup chunk for Test-data tool, Ken's triage, 2026-11-19. |

### MOD-214

**The test-data tool's run is 162 lines and repeats argument parsing**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Note | 2026-11-19 (37w): run is a 70-line dispatch; has, chunks_flag and ids_after_plugin replace the repeats, and list_plugins, profiles, list, greenmail and model are functions (tools/testdata/src/main.rs). |
| Found | 2026-11-17 |
| Evidence | run spans lines 47-209; the --chunks split is written twice, the ids-after-plugin join twice, --tsv read in two arms, and the greenmail start arm loops inline. |
| Why it matters | Over the 100-line mark, and each new subcommand adds to the same body. |
| Suggestion | Add chunks_flag and ids_after_plugin helpers, and move the greenmail and model arms into functions. |
| Decision | Fix in the cleanup chunk for Test-data tool, Ken's triage, 2026-11-19. |

### CMT-061

**Four public test-data functions have no comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-19 (37w): one-line comments on offered, at_setup, scanned, and test_data_plugin. |
| Found | 2026-11-19 |
| Evidence | `offered` and `at_setup` in assess/imap.rs (lines 170, 226), `scanned` in discover/states.rs:111, and `test_data_plugin` in tools/testdata/src/lib.rs:32 have no doc comment; their siblings do. |
| Why it matters | The rule asks every public function for a one-line purpose, and `offered` and `at_setup` do not say which journey state they build. |
| Suggestion | Add one line each. |
| Decision | Accept, fix in 37w, 2026-11-19. |

### CMT-060

**The assistant panel's key comment sits above the pane handle**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-19: the ERR-077 comment sits on the AssistantPanel line. |
| Found | 2026-11-19 |
| Evidence | "Keyed on the plugin, so its live reads start again (ERR-077)" is above the `PaneHandle` line; the `key=` is on `AssistantPanel` below. |
| Why it matters | A reader takes the comment to describe the handle. |
| Suggestion | Move it to the `AssistantPanel` line. |
| Decision | Accept, fix now, 2026-11-19. |

### MOD-236

**The model download percent is worked out twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-19: one percent(done, total) used by percent_phase and model_status. |
| Found | 2026-11-19 |
| Evidence | `percent_phase` (:126) and `model_status` (:379) both compute `done.saturating_mul(100).checked_div(total).unwrap_or(0)`. |
| Why it matters | The throttle's percent and the shown percent are one decision in two places, and can drift. |
| Suggestion | One `fn percent(done, total) -> u32` called by both. |
| Decision | Accept, fix now, 2026-11-19. |

### MOD-235

**Shell finds the assistant panel through DOM sibling order**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-19: AssistantSide reads the panel through a ref; no sibling walk or dead guard. |
| Found | 2026-11-19 |
| Evidence | `measureAssistant` walks `page.nextElementSibling` twice and checks a class; the `styles.assistantEdge &&` guard does nothing. |
| Why it matters | Reordering or wrapping the JSX makes the width and room read 0, and nothing at the JSX says so. |
| Suggestion | Give the panel a ref, or let `usePaneWidth` take the pane element, and drop the dead guard. |
| Decision | Accept, fix now, 2026-11-19. |

### PERF-034

**A pane drag writes storage and redraws the shell on every pointer move**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Note | 2026-11-19: width saved once on pointerup or key; the assistant's width lives in AssistantSide, so a drag redraws only the handle; the panel body is memoised per plugin. |
| Found | 2026-11-19 |
| Evidence | `move` calls `onResize` per pointermove; `resize` in `usePaneWidth` runs `setKept` and a synchronous `localStorage.setItem`; the assistant's hook sits in `Shell`, so each move re-renders the shell, and the ResizeObserver adds a second render. |
| Why it matters | A drag fires 60 to 120 events a second, each a storage write and one or two shell renders, on the Startup and Assistant hot paths; not measured. |
| Suggestion | Write the width once on pointerup, key, or reset, and set it only when the fitted width changes. |
| Decision | Accept, fix now, 2026-11-19. |

### MOD-234

**The icon-and-input search field is built and styled three times**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-19: ui-kit SearchField (packages/ui-kit/src/controls/SearchField) now used by the checklist and Downlink's company list; Select's menu search keeps its own look. |
| Found | 2026-11-19 |
| Evidence | Checklist.module.css `.search` and Checklist.tsx's label with Icon and TextField type=search copy plugins/downlink/ui/src/pages/prepare/Companies.module.css:31-56 and Companies.tsx:85-97 rule for rule; packages/ui-kit/src/controls/Select/Select.module.css:81-108 holds a near copy with other spacing, fill, and font size. |
| Why it matters | The border, focus colour, or Escape-to-clear now change in two or three places, and the next search box would be another copy. |
| Suggestion | Add a ui-kit SearchField (icon, input, Escape clears) and use it in the checklist and Downlink's company list; Select's menu search may keep its own look or take a compact variant. |
| Decision | Accept, fix now, 2026-11-19. |

### MOD-233

**The next-part labels are listed a second time**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in 37n: parts/partList.ts is the one list index.ts and NextPart read, 2026-11-19. |
| Found | 2026-11-19 |
| Evidence | NextPart.tsx:7 PARTS repeats the labels index.ts:22 lists for every part. |
| Why it matters | A renamed part must change in two places. |
| Suggestion | Take the label from the part list in index.ts. |
| Decision | Accept, fix now in 37n, 2026-11-19. |

### MOD-232

**Select all builds the whole Move view in the command just to get folder names**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in 37n: choose_all_folders reads the folder names itself; the command only calls it, 2026-11-19. |
| Found | 2026-11-19 |
| Evidence | uplink_move_choose_all calls move_view for the names, then move_view again; the junk rule lives in the plugin's choose_all_folders. |
| Why it matters | Plugin logic sits in the command, and each Select all builds the view twice. |
| Suggestion | choose_all_folders(ctx, included) reads the folder names itself; the command only calls it and returns the view. |
| Decision | Accept, fix now in 37n, 2026-11-19. |

### DEP-024

**lettre 0.11.23: a bare LF or CR in a body is not dot-stuffed**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-DEP |
| Note | Fixed in 37f: lettre 0.11.24 in Cargo.lock and fuzz/Cargo.lock, 2026-11-19. |
| Found | 2026-11-19 |
| Evidence | RUSTSEC-2026-0561. send.rs:131 sends the user's own String body. Fixed in 0.11.24. |
| Why it matters | Only the user writes the body, over their own session, so no outside party gains; listed so the update covers it. |
| Suggestion | Update lettre to 0.11.24 with the others. |
| Decision | Accept, fix now in 37f, 2026-11-19. |

### DEP-023

**lettre 0.11.23: a whitespace-only EHLO reply makes the client panic**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-DEP |
| Note | Fixed in 37f: lettre 0.11.24 in Cargo.lock and fuzz/Cargo.lock, 2026-11-19. |
| Found | 2026-11-19 |
| Evidence | RUSTSEC-2026-0562 / GHSA-23wm-4vvw-r7p2, ServerInfo::from_response, reached on every connection to a user-entered server. Fixed in 0.11.24. |
| Why it matters | The panic is caught at jobs/mod.rs:246 and the send fails; a crash on a server reply, which SEC-PARSE forbids. Limited to the job. |
| Suggestion | Update lettre to 0.11.24. |
| Decision | Accept, fix now in 37f, 2026-11-19. |

### DEP-022

**lettre 0.11.23: an address with a quoted local part is delivered to a different mailbox**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | SEC-DEP |
| Note | Fixed in 37f: lettre 0.11.24 in Cargo.lock and fuzz/Cargo.lock, 2026-11-19. |
| Found | 2026-11-19 |
| Evidence | RUSTSEC-2026-0563 / GHSA-62w5-58xq-p27j. contacts.rs:98-110 keeps any EMAIL with @; send.rs:119-121 parses it and builds the envelope. Fixed in 0.11.24. |
| Why it matters | A card showing "ana "@example.org sends the notice to ana@example.org, so the new address reaches a mailbox the user did not pick. |
| Suggestion | Update lettre to 0.11.24; a send.rs test on envelope().to() for a quoted local part. |
| Decision | Accept, fix now in 37f, 2026-11-19. |

### DEP-020

**lettre 0.11.23: an SMTP reply with no end fills memory**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | high |
| Rule | SEC-DEP |
| Note | Fixed in 37f: lettre 0.11.24 in Cargo.lock and fuzz/Cargo.lock, 2026-11-19. |
| Found | 2026-11-19 |
| Evidence | RUSTSEC-2026-0565 / GHSA-pmvc-x69f-5p9f; reachable from any server the user enters (tell/send.rs:29-31) and on STARTTLS. Fixed in 0.11.24. |
| Why it matters | The threat model lists a server filling memory; out of memory is not caught by the job's catch_unwind (jobs/mod.rs:246), so the app goes down. |
| Suggestion | Update lettre to 0.11.24. |
| Decision | Accept, fix now in 37f, 2026-11-19. |

### DEP-019

**lettre 0.11.23: on a STARTTLS connection, someone on the network can forge SMTP replies**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | high |
| Rule | SEC-DEP |
| Note | Fixed in 37f: lettre 0.11.24 in Cargo.lock and fuzz/Cargo.lock, 2026-11-19. |
| Found | 2026-11-19 |
| Evidence | RUSTSEC-2026-0560 / GHSA-q3jf-wmp2-47pg; lettre 0.11.23 -> freeorbit-uplink. tell/send.rs:101-102 uses starttls_relay for any port but 465. Fixed in 0.11.24. |
| Why it matters | A refused message can look accepted, so record() stores the person as sent and the user is told a contact was informed (SEC-CLAIM). Only on a user-entered server and port; the 465 default is not affected. |
| Suggestion | cargo update -p lettre to 0.11.24, in Cargo.lock and fuzz/Cargo.lock. |
| Decision | Accept, fix now in 37f, 2026-11-19. |

### TEST-040

**The own-task reply rules and the Delete ask toggle have no unit tests**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Note | Fixed in 37e, 2026-11-17. |
| Found | 2026-11-17 |
| Evidence | check_reply's own-task branch (one answer per name, case-insensitive, covered-without-sections refused) and set_delete_asked(false) have no tests; the one new test always answers covered. |
| Why it matters | The refusal paths that keep a bad reply from being stored never run. |
| Suggestion | A table test in reply.rs for own-task answers, and one for the Delete ask toggle. |
| Decision | Accept, fix now, 2026-11-17. |

### UI-014

**Counts say guides but count services**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATUS |
| Note | Fixed in 37c, 2026-11-17. |
| Found | 2026-11-17 |
| Evidence | ticked counts rows, each a service with one or more tasks, and FindNew, FetchDialog and RunPanel show it as guides; Review counts one row per task. |
| Why it matters | A service with two stale guides reads Check 1 guide; Review 3 guides can open 5 rows. |
| Suggestion | Count tasks where the word is guides, or say services. |
| Decision | Accept, fix now, 2026-11-17. |

### UI-013

**The flag mark says a guide is listed in Check existing when it is not**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-STATUS |
| Note | Fixed in 37c, 2026-11-17. |
| Found | 2026-11-17 |
| Evidence | An unchecked found guide stays in Review (check.rs:181), but the mark and dialog say it is listed in Check existing; ours behind my own guide is left out too (D-GM-129). |
| Why it matters | The screen promises a listing the state does not hold. |
| Suggestion | Send whether the flagged guide is listed, and word the mark from it, such as It stays in Review. |
| Decision | Accept, fix now, 2026-11-17. |

### SEC-084

**Kit: gitleaks reports the synthetic test token in five test files**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | SEC-SECRET |
| Note | 2026-11-12: fixed in kit v0.42.0 (freeorbit-workflow#56), installed with v0.43.0. |
| Found | 2026-11-12 |
| Evidence | 12 generic-api-key records for tok-0123456789abcdef in five board test files; no .gitleaksignore. |
| Why it matters | Noise in every secret scan can hide a real hit. |
| Suggestion | Add a .gitleaksignore or a gitleaks allowlist for that value in test/. |
| Decision | Accepted, fix in a kit security session, 2026-11-12 |

### SEC-083

**Kit: picture labels reach ImageMagick's label: and -annotate unchecked**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-INJECT |
| Note | 2026-11-12: fixed in kit v0.42.0 (freeorbit-workflow#56), installed with v0.43.0. |
| Found | 2026-11-12 |
| Evidence | pic.label is any string, built into -annotate and label: (:178-186); ImageMagick reads @file and expands %. |
| Why it matters | A spec label of @~/.ssh/id_rsa could draw that file into a sheet, depending on policy.xml. |
| Suggestion | Limit label to ^[A-Z0-9]{1,3}$, or escape a leading @ and %. |
| Decision | Accepted, fix in a kit security session, 2026-11-12 |

### SEC-082

**Kit: the guard checks path strings, not what Glob, Grep, or a link reach**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-PATH |
| Note | 2026-11-12: fixed in kit v0.42.0 (freeorbit-workflow#56), installed with v0.43.0. |
| Found | 2026-11-12 |
| Evidence | decide checks only args.path; Glob {pattern:"../../../home/*/.ssh/*", path:".cache/e2e"} is allowed (confirmed); a Grep glob is not run through isSecret; inside() does not resolve links. |
| Why it matters | Blind agents can list names outside the project, and a Grep can return a secret file's lines. |
| Suggestion | Refuse absolute or .. patterns, run a Grep glob through isSecret, and realpath a Read target. |
| Decision | Accepted, fix in a kit security session, 2026-11-12 |

### SEC-081

**Kit: client comments from monday reach a full-tool session unmarked and unbounded**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | SEC-PROMPT |
| Note | 2026-11-12: fixed in kit v0.42.0 (freeorbit-workflow#56), installed with v0.43.0. |
| Found | 2026-11-12 |
| Evidence | text_body is printed with no cap; the board-feedback skill (SKILL.md:17-21) has the main session read it with no untrusted-data marking. |
| Why it matters | A board guest's text reaches a session that holds Bash and edits. |
| Suggestion | Cap the length, fence it as untrusted client text, and add a skill line that it is data. |
| Decision | Accepted, fix in a kit security session, 2026-11-12 |

### SEC-080

**Kit: the generated board-sync workflow runs unpinned actions beside the monday token**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-SUPPLY |
| Note | 2026-11-12: fixed in kit v0.42.0 (freeorbit-workflow#56), installed with v0.43.0. |
| Found | 2026-11-12 |
| Evidence | actions/checkout@v4 (:143) and actions/setup-node@v4 (:147) in the environment job whose last step gets MONDAY_API_TOKEN; pnpm installed unversioned (:114) and npm install with no lockfile (:121); the check workflow the same (:102). The kit's own check.yml pins by SHA. |
| Why it matters | A moved tag or a new pnpm runs code that can read the client's board token. |
| Suggestion | Generate SHA pins with version comments, pin pnpm, and have wf github check flag an unpinned uses:. |
| Decision | Accepted, fix in a kit security session, 2026-11-12 |

### SEC-079

**Kit: wf app screenshot paths write anywhere the user can write**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-PATH |
| Note | 2026-11-12: fixed in kit v0.42.0 (freeorbit-workflow#56), installed with v0.43.0. |
| Found | 2026-11-12 |
| Evidence | shot (716-719), page (735-738), and screenshot (835-838) writeFileSync to a caller path; the guard allows `npx wf app run "shot /home/u/.bashrc"`. |
| Why it matters | A steered model can overwrite dotfiles or sources with PNG bytes. |
| Suggestion | In the driver, refuse an out path outside the run state folder or .cache/e2e, and an existing link. |
| Decision | Accepted, fix in a kit security session, 2026-11-12 |

### SEC-078

**Kit: the guard's --real and db/logs/reset checks are bypassed by quoting**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-MIN |
| Note | 2026-11-12: fixed in kit v0.42.0 (freeorbit-workflow#56), installed with v0.43.0. |
| Found | 2026-11-12 |
| Evidence | `npx wf app start "--real"`, `--re""al`, and `npx wf app "db" x` are allowed; driver.mjs:514 then opens real app data. |
| Why it matters | The tester could read the developer's real mail and send it to its provider. |
| Suggestion | Compare quote-stripped shellWords, and refuse any word still holding a quote or backslash. |
| Decision | Accepted, fix in a kit security session, 2026-11-12 |

### SEC-077

**Kit: the e2e tester's Bash guard checks path text the shell then expands**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-PATH |
| Note | 2026-11-12: fixed in kit v0.42.0 (freeorbit-workflow#56), installed with v0.43.0. |
| Found | 2026-11-12 |
| Evidence | SHELL_META lets $VAR through and inside() normalises the literal text; e2eCommand allows `head .cache/e2e/..$Z/..$Z/..$Z/..$Z/etc/passwd`, `grep -f ~/.ssh/id_rsa .cache/e2e/x`, and `wc --files0-from=~/.ssh/id_rsa .cache/e2e/x`; the Bash branch never calls isSecret. Confirmed by running e2eCommand. |
| Why it matters | The tester model holds a shell and could read any file the developer can, keys included, into its context. |
| Suggestion | Parse into words, refuse $ ~ { } * ?, check each non-flag word and file-taking flag value with inside and isSecret; a guard test per bypass. |
| Decision | Accepted, fix in a kit security session, 2026-11-12 |

### NAME-013

**Kit: lib/index.mjs is not lib's entry, and settings names two things**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | lib/index.mjs holds the docs index tables while other index.mjs files are entry points; lib/settings.mjs describes config keys while board/settings.mjs validates board config. |
| Why it matters | File names mislead a reader looking for either. |
| Suggestion | Rename to docsindex.mjs and configdescriptions.mjs. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### CMT-040

**Kit: docs that no longer hold**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | README pins #v0.4.0 (kit v0.41.0); wf.mjs:15 says wf app drives Tauri only; board-sync.md:76 Done label, :101 plan kinds, :214 token source are out of date; README wf screens row omits --defer and --sheets. |
| Why it matters | A new project copying the README pins a kit 37 versions old. |
| Suggestion | Fix each line, or say the latest tag. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### CMT-039

**Kit: exported functions with no comment or a comment on the wrong symbol**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | runnerKind, loadExtensions, design, pngSize (comment on SIGNATURE), annotate, writeState, headCommit, runTry, tryOnce, openApp. |
| Why it matters | These are module entry points other files call. |
| Suggestion | One line each. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### CMT-038

**Kit: comments that sit on the wrong function or no longer hold in board and driver**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | setupProblems' doc sits above startingLabels; 501-502 holds a stale duplicate; 468's usage omits feedback and reply; line 4 says Kanban view; driver.mjs:182 has driver()'s doc above withLock. |
| Why it matters | Two functions read with the wrong purpose. |
| Suggestion | Move each doc onto its function and fix the headers. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### ERR-059

**Kit: failure paths in the review and screen scripts that mislead or stick**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ERR |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | ledger.py writes before problems() (299-303) and re.subs a None row (170-176); direct-outdated.py reports every dep behind when cargo search fails (31-34); screens/run.mjs:306 falls back to /run/user/1000. |
| Why it matters | Each failure leaves a bad file or a wrong report. |
| Suggestion | Check problems() before writing, say which row is missing, report a failed search on its own, and use the real uid. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### ERR-058

**Kit: lib/screens/run.mjs keeps project and run state in module-level mutables**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-STATE |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | let ROOT, CONFIG, OUT, LATEST, ACCEPTED, RUN, TO_READ, instance, headless (62-68, 133-135) set by setProject, run, and worker, and read by exported jobsOf and scenarioNames; file 636 lines. |
| Why it matters | A second caller in one process sees the last project's values. |
| Suggestion | Pass one run context object, and split shoot.mjs from run.mjs. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### TEST-030

**Kit: the structure and deps scan scripts have no tests**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-TEST |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | No test names structure-scan.py or direct-outdated.py; the test script runs test/*.test.mjs and ledger_test.py; functions() is an untested heuristic, and set(paths) is rebuilt per log line (:149). |
| Why it matters | A regression silently changes what every structure review is told. |
| Suggestion | A fixture-tree test for structure-scan.py, a canned-metadata test for direct-outdated.py, and hoist the set. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### MOD-162

**Kit: lib/board/index.mjs re-exports for the tests only**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-BOIL |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | HEADING and boardProblems are re-exported for two tests while lib callers import the source modules. |
| Why it matters | Two import paths for one symbol. |
| Suggestion | Point the tests at voice.mjs and settings.mjs, and drop the re-exports. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### MOD-161

**Kit: lib/ has 26 top-level code files**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FOLDER |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | 26 lib/*.mjs files; config, logs, and setup groups share a job. |
| Why it matters | More than twice the folder line. |
| Suggestion | config/, logs/, and setup/ subfolders, in a commit of their own. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### MOD-160

**Kit: bin/wf.mjs holds feature logic that belongs in lib**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-BOIL |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | signoffs (269-303), question (243-263), doc:find (67-88), and roles --write (106-131) do their own file and gh work; the build order is read three ways. |
| Why it matters | That logic is reachable only by spawning the CLI. |
| Suggestion | Move each into its lib module and add one readBuildOrder. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### MOD-159

**Kit: two directory locks in driver.mjs, the second untested and swallowing errors**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | lockSeenData (477-495) reimplements withLock with bare catches; a permission error loops 1200 x 100 ms; no test. |
| Why it matters | The untested lock hides the real cause for two minutes. |
| Suggestion | Have lockSeenData use a withLock-style acquire. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### MOD-158

**Kit: small shared helpers copied between modules**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | cell and words in decisions.mjs and questions.mjs (a differing cell in lib/index.mjs); HTML escape twice; quote kept in testdata.mjs and imported by release.mjs; releaseCommand repeats commandFor; decision add dates with toLocaleDateString while others use localToday. |
| Why it matters | A change to escaping or today must be made in several places. |
| Suggestion | A markdown table module, one projectCommand, and localToday everywhere. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### MOD-157

**Kit: runBoard is 119 lines and plan is 99**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | runBoard (469-588) holds setup --create (525-567); plan (262-361) does items, pictures, notes, and questions. |
| Why it matters | Each board feature grows these two bodies. |
| Suggestion | setupBoard, and planItems, planPictures, planNotes, planQuestions. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### MOD-156

**Kit: three DevTools clients, and the design one has no timeout and drops page errors**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | Clients at driver.mjs:263, :316, and design/chromium.mjs:13; the design call (56-60) has no timeout, its socket open (45) no error handler, and evaluate (74-78) ignores exceptionDetails. |
| Why it matters | wf design check and annotate hang on a hung page, and a throwing frame script reads as undefined. |
| Suggestion | One lib/cdp.mjs with a timed call, error handling, and an evaluate that throws. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### MOD-155

**Kit: the web start, server wait, browser flags, and helpers are written two or three times**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | sleep, reachable, sh, the server poll loop, Chromium flags (three copies), the hooks ctx, and the settle-wait loop are repeated across lib/app/driver.mjs, lib/try/open.mjs, lib/try/index.mjs, and lib/design/chromium.mjs. |
| Why it matters | A fix to waiting or a browser flag must be made in each copy. |
| Suggestion | One shared process/web module for wf app, wf try, and wf design, and one waitForStablePage. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### MOD-154

**Kit: lib/app/driver.mjs is 905 lines, and driver() is one 661-line closure**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-SIZE |
| Note | 2026-11-12: fixed in kit v0.43.0 (freeorbit-workflow#57). |
| Found | 2026-11-12 |
| Evidence | driver() (226-887) holds both inspector clients, the web and Tauri starts, a 175-line run interpreter with 17 verbs, page stitching, and db, console, logs, reset. |
| Why it matters | A new step verb or app kind edits inside one closure that shares state with everything. |
| Suggestion | Split into inspector, start, steps (a verb table), and stitch modules, with driver.mjs as wiring. |
| Decision | Accepted, fix in a kit structure session, 2026-11-12 |

### MOD-149

**wf try matched inherited answer keys, and asked cargo for the profiles three times a run**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-STATE |
| Note | Fixed in kit core/k9-try (v0.29.0) and testdata/try-on-kit, before their commits. Fixed in kit core/k9-try (v0.29.0) and testdata/try-on-kit, before their commits. Gap kept: try-hooks.mjs has no unit tests, as it shells out to cargo; real runs covered it. |
| Found | 2026-11-10 |
| Evidence | ask.flag in answers matched keys such as constructor; profileNames ran cargo in asks, plan, and prepare. |
| Why it matters | A flag named like an object key would be skipped, and each run paid three cargo starts. |
| Suggestion | Use Object.hasOwn, and cache the profiles once a run. |
| Decision | accepted 2026-11-10 (Ken) |

### SEC-076

**A relative app.try.home resolved against the current folder**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-SEC |
| Note | Fixed in kit core/k9-try (v0.29.0) and testdata/try-on-kit, before their commits. |
| Found | 2026-11-10 |
| Evidence | tryHome joined a relative home as given, and wf try removes the scenario's folder under it. |
| Why it matters | Run from another folder, wf try would build and delete under that folder. |
| Suggestion | Resolve the home from the project root, and refuse /, ~, and the root. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-055

**An archive for an app scenario with no plugin gave a confusing error**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit core/k9-try (v0.29.0) and testdata/try-on-kit, before their commits. |
| Found | 2026-11-10 |
| Evidence | The old try.mjs said the scenario had no plugin; the new hooks said no profile or fixture by that name, or ran archive app <path>. |
| Why it matters | The person could not tell why the archive was refused. |
| Suggestion | Refuse an archive for the plugin-less set in plan. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-054

**wf try sent SIGTERM to the servers and did not wait**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-STATE |
| Note | Fixed in kit core/k9-try (v0.29.0) and testdata/try-on-kit, before their commits. |
| Found | 2026-11-10 |
| Evidence | stopAll signalled each group once and returned. |
| Why it matters | A server that ignores SIGTERM kept running after the try. |
| Suggestion | Wait up to 3 s, then SIGKILL what is left. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-053

**A web server with no url that failed to start was silent**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit core/k9-try (v0.29.0) and testdata/try-on-kit, before their commits. |
| Found | 2026-11-10 |
| Evidence | A server with no url went on before its spawn error was checked. |
| Why it matters | The browser opened against a server that never ran. |
| Suggestion | Check each server's spawn error, url or not. |
| Decision | accepted 2026-11-10 (Ken) |

### SEC-075

**wf try for a Tauri app would open real data off Linux**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium |
| Rule | CS-SEC |
| Note | Fixed in kit core/k9-try (v0.29.0) and testdata/try-on-kit, before their commits. |
| Found | 2026-11-10 |
| Evidence | The throwaway folder reaches a Tauri app only through XDG_DATA_HOME, which macOS ignores. |
| Why it matters | On a Mac the app would read the person's real data folder and keychain while saying it did not. |
| Suggestion | Refuse a Tauri wf try off Linux. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-052

**A no answer was lost from wf try's repeat command**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit core/k9-try (v0.29.0) and testdata/try-on-kit, before their commits. |
| Found | 2026-11-10 |
| Evidence | againCommand dropped false and null answers, so Read it now? no printed as --archive small alone. |
| Why it matters | The command that should reopen the same run asked again, or read the archive anyway. |
| Suggestion | Print a no or a skip as --no-<flag>, and parse it back as no. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-051

**wf try --keep on a half-built folder opened an empty app**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-STATE |
| Note | Fixed in kit core/k9-try (v0.29.0) and testdata/try-on-kit, before their commits. |
| Found | 2026-11-10 |
| Evidence | --keep checked that the folder existed, and the folder was made before prepare ran. |
| Why it matters | After a failed build, --keep skipped the build and opened an app with no scenario. |
| Suggestion | Write a marker once a build finishes, and keep only a folder that has it. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-050

**Closing a try window stopped an agent's stand-in model and screen GreenMail**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-STATE |
| Note | Fixed in kit core/k9-try (v0.29.0) and testdata/try-on-kit, before their commits. |
| Found | 2026-11-10 |
| Evidence | A try runs as instance 0, so stop ran systemctl stop on the model and podman rm on the screen GreenMail, and a failing first step skipped the rest. |
| Why it matters | An agent's wf app screen review lost its services when a person closed a try. |
| Suggestion | Note which services the try started, stop only those, each step on its own. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-049

**wf try skipped stop when prepare failed, and a signal while starting left servers and GreenMail running**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit core/k9-try (v0.29.0) and testdata/try-on-kit, before their commits. |
| Found | 2026-11-10 |
| Evidence | prepare ran outside the try/finally that called stop, and no signal handler was in place before the browser opened. |
| Why it matters | A failed archive load or a Ctrl-C during the build left the stand-in model, GreenMail, or web servers running. |
| Suggestion | Run prepare inside the cleanup, catch SIGINT, SIGTERM, and SIGHUP from the build on, and give prepare a ctx.state to fill as it goes. |
| Decision | accepted 2026-11-10 (Ken) |

### MOD-147

**An exited unit not yet reaped looked active**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Low |
| Rule | CS-STATE |
| Note | Fixed anyway in kit f65ba01: the stop wait blocks the loop, so a unit stopped in the same run stayed a zombie. Treated as stopped in v0.27.0. |
| Found | 2026-11-10 |
| Evidence | kill(pid, 0) succeeds on a zombie while its parent, the wf process, has not reaped it. |
| Why it matters | A stop in the same run as the start would wait its full time on a process already gone. |
| Suggestion | Treat a process in state Z as stopped. |
| Decision | rejected 2026-11-10 (Ken), on the claim that Node reaps its children; that holds only while its event loop runs |

### STD-014

**app.web.sandbox read as covering every Chromium launch**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | none fits; proposal |
| Note | Fixed in kit stack-web/macos (f65ba01), in v0.27.0. |
| Found | 2026-11-10 |
| Evidence | lib/design/chromium.mjs and render.py keep --no-sandbox; only the driver's chromiumArgs read the setting. |
| Why it matters | The description and skill said a person's machine keeps the sandbox, which was false for the design tools. |
| Suggestion | Say the setting covers the web driver only. |
| Decision | accepted 2026-11-10 (Ken) |

### MOD-148

**wf app stop, status, and logs needed a browser installed**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit stack-web/macos (f65ba01), in v0.27.0. |
| Found | 2026-11-10 |
| Evidence | appSettings called browserFor for every web-kind command, and browserFor throws when none is found. |
| Why it matters | Leftover processes could not be stopped on a machine with no browser. |
| Suggestion | Look the browser up only when Chromium starts. |
| Decision | accepted 2026-11-10 (Ken) |

### TEST-028

**The process runner's stop test passed without the process dying**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit stack-web/macos (f65ba01), in v0.27.0. |
| Found | 2026-11-10 |
| Evidence | stop removes the pid file, so active() was false whatever happened to the process. |
| Why it matters | A wrong or missing signal to the group could not fail the test, and nothing covered a stale pid. |
| Suggestion | Check the group's process is gone, and add a stale-pid test. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-048

**A stale or reused pid file could have the process runner signal an unrelated group**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-STATE |
| Note | Fixed in kit stack-web/macos (f65ba01), in v0.27.0. |
| Found | 2026-11-10 |
| Evidence | pid() trusted any number in the file, alive() was kill(id, 0), and the fallback process.kill was unguarded. |
| Why it matters | After a reboot or an early exit, stop could terminate another process's group, or throw. |
| Suggestion | Signal only a positive pid that leads its own group, and guard the signal. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-047

**The process runner's stop did not wait for the group to exit**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium |
| Rule | CS-STATE |
| Note | Fixed in kit stack-web/macos (f65ba01), in v0.27.0. |
| Found | 2026-11-10 |
| Evidence | stop sent SIGTERM and returned; wf app start --fresh then checked the debugging port at once. |
| Why it matters | The old browser could still hold its port and profile, so a fresh start refused to run, and a server ignoring SIGTERM was never killed. |
| Suggestion | Wait up to 3 s, then SIGKILL the group. |
| Decision | accepted 2026-11-10 (Ken) |

### MOD-146

**The auto runner picked systemd when it was installed but no user manager ran**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit stack-web/macos (f65ba01), in v0.27.0. |
| Found | 2026-11-10 |
| Evidence | The probe ran systemd-run --user --version, which exits 0 without reaching a user manager. |
| Why it matters | A container or an ssh login without lingering would pick systemd, and wf app start would fail to reach the bus. |
| Suggestion | Probe with systemctl --user show-environment. |
| Decision | accepted 2026-11-10 (Ken) |

### CMT-034

**Why an empty screen list skips the storyboard was not said**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in kit design/k8-frame-checks before its commit. |
| Found | 2026-11-10 |
| Evidence | if (!rows.length) continue, with a short comment. |
| Why it matters | A leftover storyboard is kept on purpose. |
| Suggestion | Say so in the comment. |
| Decision | accepted 2026-11-10 (Ken) |

### TEST-027

**The frame checks had no test for a png in the wrong section, a name in two folders, or a storyboard on disk**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit design/k8-frame-checks before its commit. |
| Found | 2026-11-10 |
| Evidence | paths.find took the first of two same-named frames, unreported. |
| Why it matters | A duplicate frame went unseen. |
| Suggestion | Report a name in two folders, and test each case. |
| Decision | accepted 2026-11-10 (Ken) |

### MOD-144

**A frame in the wrong folder was also reported as missing its picture**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in kit design/k8-frame-checks before its commit. |
| Found | 2026-11-10 |
| Evidence | The picture path came from the row's section, not the frame's folder. |
| Why it matters | Two problems for one cause. |
| Suggestion | Report the folder only. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-046

**The kit's storyboard check read only tracked files, where the old extension read the disk**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit design/k8-frame-checks before its commit. |
| Found | 2026-11-10 |
| Evidence | tracked.includes(board) failed a storyboard just written and not yet committed. |
| Why it matters | Running wf design storyboard did not clear the problem until git add. |
| Suggestion | Count a storyboard on disk too. |
| Decision | accepted 2026-11-10 (Ken) |

### TEST-026

**The lane checks had no test through doc:check, nor for the waits skip or a missing contract row**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit core/k5b-lanes before its commit. |
| Found | 2026-11-10 |
| Evidence | checkLanes ran only through laneProblems. |
| Why it matters | A wiring regression would pass. |
| Suggestion | Test each. |
| Decision | accepted 2026-11-10 (Ken) |

### CMT-033

**steps()'s doc comment sat above LANE_ASKS**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in kit core/k5b-lanes before its commit. |
| Found | 2026-11-10 |
| Evidence | The new map went between the comment and its function. |
| Why it matters | steps had no comment. |
| Suggestion | Move it back. |
| Decision | accepted 2026-11-10 (Ken) |

### SEC-074

**--agreed was accepted outside a lane's wf done**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-FAIL |
| Note | Fixed in kit core/k5b-lanes before its commit. |
| Found | 2026-11-10 |
| Evidence | Any phase, track, or chunk took the flag. |
| Why it matters | An agreement could be claimed where nothing checks it. |
| Suggestion | Accept --agreed only with wf done chunk <lane>. |
| Decision | accepted 2026-11-10 (Ken) |

### MOD-143

**Started lanes were the first two build-order groups by position**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in kit core/k5b-lanes before its commit. |
| Found | 2026-11-10 |
| Evidence | groups[0] and groups[1], untested for Waiting. |
| Why it matters | A project's own groups would change the rule silently. |
| Suggestion | Every group but the last, Not started, with a test for Waiting. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-045

**A lane could wait on itself**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit core/k5b-lanes before its commit. |
| Found | 2026-11-10 |
| Evidence | No check compared a wait with the row's own id. |
| Why it matters | The lane could never start, and nothing said why. |
| Suggestion | Fail a lane that waits on itself. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-044

**A Waits on cell of 'None.' or a dash read as a row name**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit core/k5b-lanes before its commit. |
| Found | 2026-11-10 |
| Evidence | The empty test was the exact word None. |
| Why it matters | doc:check said a lane waits on 'None.', which no row has. |
| Suggestion | Strip a trailing full stop, and read none, n/a, and dashes as empty. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-043

**A lane named like an object key, such as 1-constructor, crashed wf ready**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit core/k5b-lanes before its commit. |
| Found | 2026-11-10 |
| Evidence | LANE_ASKS[phase][lane] returned Object's own member, and spreading it threw. |
| Why it matters | A typo in a lane name gave a TypeError instead of usage. |
| Suggestion | Check the lane against lanes.names and use an own-property lookup. |
| Decision | accepted 2026-11-10 (Ken) |

### MOD-142

**The sheet address said localhost while the server binds 127.0.0.1**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in kit design/question-pictures before its commit. |
| Found | 2026-11-10 |
| Evidence | localhost can resolve to IPv6 only. |
| Why it matters | The printed address could fail to load. |
| Suggestion | Print 127.0.0.1. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-042

**A launch.json holding a JSON array or null crashed init with a TypeError**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit design/question-pictures before its commit. |
| Found | 2026-11-10 |
| Evidence | JSON.parse succeeded, then launch.version ??= threw. |
| Why it matters | The error named no file. |
| Suggestion | Refuse a value that is not an object with a configurations list, naming the file. |
| Decision | accepted 2026-11-10 (Ken) |

### TEST-025

**No test showed a bad launch.json stops init before any write**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit design/question-pictures before its commit. |
| Found | 2026-11-10 |
| Evidence | The new launch.json merge had no failure test. |
| Why it matters | A regression could leave a half-written project. |
| Suggestion | Test a malformed launch.json. |
| Decision | accepted 2026-11-10 (Ken) |

### TEST-024

**A top-level $schema had no unknownKeys test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit core/config-schema before its commit. |
| Found | 2026-11-10 |
| Evidence | The skip was untested. |
| Why it matters | A refactor could make every config fail with an unknown $schema. |
| Suggestion | Test it, with a nested $schema still unknown. |
| Decision | accepted 2026-11-10 (Ken) |

### TEST-023

**Nothing checked that real configs pass the schema**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-TEST |
| Note | Fixed in kit core/config-schema before its commit. |
| Found | 2026-11-10 |
| Evidence | An empty {} default not in OPEN would reject every key. |
| Why it matters | A schema that rejects a valid config would show errors in every editor. |
| Suggestion | Validate the defaults and a sample config, and fail on an empty default not in OPEN. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-041

**wf design check passed with no pictures, and read whole files or threw on a folder**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit core/config-schema before its commit. |
| Found | 2026-11-10 |
| Evidence | No match printed All 0 frames and exited 0; readFileSync read the file whole, and a folder named .png threw. |
| Why it matters | An empty import or a typo in a frame name looked like a pass. |
| Suggestion | Fail when nothing matches, and read 24 bytes, a folder reading as no picture. |
| Decision | accepted 2026-11-10 (Ken) |

### ERR-040

**The PNG check read only 'PNG' at bytes 1 to 3**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit core/config-schema before its commit. |
| Found | 2026-11-10 |
| Evidence | Byte 0 and the IHDR tag were not checked. |
| Why it matters | A file starting xPNG passed as a picture. |
| Suggestion | Check the 8-byte signature and IHDR. |
| Decision | accepted 2026-11-10 (Ken) |

### TEST-022

**A short, empty, or non-PNG picture had no test in the PNG frame check**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit core/config-schema before its commit. |
| Found | 2026-11-10 |
| Evidence | Only a valid header and a wrong size were tested. |
| Why it matters | A regression in the null path would pass. |
| Suggestion | Test each, and a non-PNG file through wf design check. |
| Decision | accepted 2026-11-10 (Ken) |

### CMT-032

**plan()'s doc comment omitted what it now returns**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in kit core/opencode-enabled-skills before its commit. |
| Found | 2026-11-09 |
| Evidence | It still said { agents, commands, skillPaths }. |
| Why it matters | A reader would miss kitSkills. |
| Suggestion | Name every field. |
| Decision | accepted 2026-11-09 (Ken) |

### MOD-141

**ai:sync dropped any opencode.json path under the kit's plugins folder**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Low |
| Rule | CS-MOD |
| Note | Fixed in kit core/opencode-enabled-skills before its commit. |
| Found | 2026-11-09 |
| Evidence | The stale test was a prefix match on the plugins folder. |
| Why it matters | A project's own path there could be dropped. |
| Suggestion | Drop only <kit>/plugins/<kit plugin>/skills. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-039

**A malformed .claude/settings.json made ai:sync turn every kit plugin on**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit core/opencode-enabled-skills before its commit. |
| Found | 2026-11-09 |
| Evidence | A bare catch returned all plugins on any error. |
| Why it matters | A typo would silently re-enable plugins the project turned off. |
| Suggestion | Stop sync with the parse error; only a missing file means all. |
| Decision | accepted 2026-11-09 (Ken) |

### TEST-021

**The OpenCode filter had no test for the fallback, a disabled plugin's agent, or a project path**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit core/opencode-enabled-skills before its commit. |
| Found | 2026-11-09 |
| Evidence | Only the plugin-off skill path was tested. |
| Why it matters | A regression in the other paths would pass. |
| Suggestion | Test each. |
| Decision | accepted 2026-11-09 (Ken) |

### TEST-020

**The page picker and db had no test, and phone rendering was lost across commands**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit stack-web/k7b2-adapter before its commit. |
| Found | 2026-11-09 |
| Evidence | The size step set mobile from the width, each new connection set it off. |
| Why it matters | A phone check after size mobile rendered as desktop in the next command. |
| Suggestion | Pure functions with tests, and the same mobile rule on every connection. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-038

**A failed web start left units running, and go swallowed page errors**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit stack-web/k7b2-adapter before its commit. |
| Found | 2026-11-09 |
| Evidence | A throw after starting servers left them up; navigate caught every error; a stopped unit read as NaN MB. |
| Why it matters | Stray units, and a go that hid a thrown page. |
| Suggestion | Stop what a failed start began, keep page errors, and read a stopped unit as 0. |
| Decision | accepted 2026-11-09 (Ken) |

### SEC-073

**The page picker matched an origin by prefix and fell back to any http page**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | SEC-TRUST |
| Note | Fixed in kit stack-web/k7b2-adapter before its commit. |
| Found | 2026-11-09 |
| Evidence | startsWith(origin) matched :51730, and the fallback took any http page. |
| Why it matters | Steps could run on the wrong page or a foreign site. |
| Suggestion | Match the exact origin, with no fallback. |
| Decision | accepted 2026-11-09 (Ken) |

### SEC-072

**The browser profile under /tmp was not checked as the user's own**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-PATH |
| Note | Fixed in kit stack-web/k7b2-adapter before its commit. |
| Found | 2026-11-09 |
| Evidence | mkdirSync accepted an existing folder of any owner or mode. |
| Why it matters | Another user could plant a profile there. |
| Suggestion | Create it owner-only and refuse one another user owns. |
| Decision | accepted 2026-11-09 (Ken) |

### SEC-071

**The driver could attach to another Chromium on the debugging port**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium |
| Rule | SEC-TRUST |
| Note | Fixed in kit stack-web/k7b2-adapter before its commit. |
| Found | 2026-11-09 |
| Evidence | Nothing checked the port was free, and the address was not pinned to loopback. |
| Why it matters | The person's own Chromium on that port would be driven with their real profile. |
| Suggestion | Refuse to start when the port answers, and bind it to 127.0.0.1. |
| Decision | accepted 2026-11-09 (Ken) |

### SEC-070

**The web kind's db ran any SQL and psql backslash commands, with the address in argv**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium |
| Rule | SEC-INJECT |
| Note | Fixed in kit stack-web/k7b2-adapter before its commit. |
| Found | 2026-11-09 |
| Evidence | psql url -c sql: no read-only guard, \! runs a shell, the address showed in the process list. |
| Why it matters | An agent meant to look could change data or run a shell. |
| Suggestion | Read-only transactions, SQL only, the address through PGDATABASE. |
| Decision | accepted 2026-11-09 (Ken) |

### TEST-019

**Init's GitHub sync failing, roles lines with no email or handle, and the solo case had no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit core/k7b-init-fixes before its commit. |
| Found | 2026-11-09 |
| Evidence | Only the PR template path was checked. |
| Why it matters | A failure would pass unseen, and init returned 0 on a GitHub problem. |
| Suggestion | Test each, and make init return 1 on a GitHub problem. |
| Decision | accepted 2026-11-09 (Ken) |

### CMT-031

**The admin bypass did not say it fits only an organization's repository**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Low |
| Rule | CS-CMT |
| Note | Fixed in kit core/k7b-init-fixes before its commit. |
| Found | 2026-11-09 |
| Evidence | The OrganizationAdmin actor exists only for an organization. |
| Why it matters | A user-owned repository would refuse the ruleset without a reason. |
| Suggestion | Say so in the setting's reason. |
| Decision | accepted 2026-11-09 (Ken) |

### SEC-069

**The ruleset's admin bypass was 'always', wider than merging a sole reviewer's pull request**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-MIN |
| Note | Fixed in kit core/k7b-init-fixes before its commit. |
| Found | 2026-11-09 |
| Evidence | bypass_mode always let an org admin push to main and skip every rule. |
| Why it matters | All protection on main dropped for admins, not only the self-approval gap. |
| Suggestion | Use bypass_mode pull_request, and narrow Atlas's live ruleset the same way. |
| Decision | accepted 2026-11-09 (Ken) |

### TEST-018

**The png short-circuit, the fenced-code skip, and init's refusals had no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit design/k7b1-init before its commit. |
| Found | 2026-11-09 |
| Evidence | Only frameFiles and findFrame were tested in png mode. |
| Why it matters | A regression would pass. |
| Suggestion | Test each. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-037

**A detached HEAD passed the tracks' branch check**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit design/k7b1-init before its commit. |
| Found | 2026-11-09 |
| Evidence | git branch --show-current gives an empty name, which is not the base. |
| Why it matters | Work could start with no branch. |
| Suggestion | Fail an empty branch name. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-036

**ai.tools was not checked, and leftover OpenCode files went unreported**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit design/k7b1-init before its commit. |
| Found | 2026-11-09 |
| Evidence | A typo or [] silently turned OpenCode off; switching to claude only left .opencode/ behind. |
| Why it matters | OpenCode would load stale agents, or a team would lose its tool without a word. |
| Suggestion | Check ai.tools in init and the doctor, and fail the doctor on leftover OpenCode files. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-035

**init's starter files followed the answers when the project already had a config, and doubled ignore lines**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit design/k7b1-init before its commit. |
| Found | 2026-11-09 |
| Evidence | A kept config.json was ignored for the starter files; /node_modules did not match node_modules/. |
| Why it matters | The new files could disagree with the kept config, and .gitignore got duplicates. |
| Suggestion | Use the kept config, match ignore lines loosely, and report merges as merged. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-034

**A bad package.json or settings file stopped init after it had written the docs**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit design/k7b1-init before its commit. |
| Found | 2026-11-09 |
| Evidence | JSON.parse ran on existing files after the starter files were written. |
| Why it matters | A failed init left a half-set-up project. |
| Suggestion | Read and parse every existing file before the first write. |
| Decision | accepted 2026-11-09 (Ken) |

### SEC-068

**wf init could write outside the project from a path in the answers**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-PATH |
| Note | Fixed in kit design/k7b1-init before its commit. |
| Found | 2026-11-09 |
| Evidence | Area docs only had to start with docs/, and config paths were joined to the root unchecked. |
| Why it matters | docs/../../x or an absolute log path would be written outside the clone. |
| Suggestion | Refuse any absolute path or .. segment, in the answers and again before the first write. |
| Decision | accepted 2026-11-09 (Ken) |

### TEST-017

**The shim, wf tools, the hooks command, and a bad protected pattern had no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit core/k7a3-scripts before its commit. |
| Found | 2026-11-09 |
| Evidence | The shim never ran in a test, nor did runTools or the hooks dispatch. |
| Why it matters | A broken shim or exit code would pass the tests. |
| Suggestion | Run the shim from a path with spaces with and without wf, and test each path. |
| Decision | accepted 2026-11-09 (Ken) |

### CMT-030

**branches.md did not say a new scope must be in the config before its branch**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in kit core/k7a3-scripts before its commit. |
| Found | 2026-11-09 |
| Evidence | The old hooks read plugin folders as scopes; the kit reads only scopes and area ids. |
| Why it matters | A new plugin's first push would be refused without a reason in the docs. |
| Suggestion | Say a new area or scope goes in the config first. |
| Decision | accepted 2026-11-09 (Ken) |

### SEC-067

**check.logs could point outside the project**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | SEC-PATH |
| Note | Fixed in kit core/k7a3-scripts before its commit. |
| Found | 2026-11-09 |
| Evidence | join(root, config.check.logs) accepted ../x or an absolute path. |
| Why it matters | Check output could be written anywhere the user can write. |
| Suggestion | Refuse a logs folder that resolves outside the project. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-033

**A failing git config in wf hooks install failed the package install**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit core/k7a3-scripts before its commit. |
| Found | 2026-11-09 |
| Evidence | git config core.hooksPath ran outside the try, and prepare runs it. |
| Why it matters | A read-only git config would stop pnpm install. |
| Suggestion | Catch it, say the hooks are off, and let wf tools report it. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-032

**wf tools passed with a list that yielded no tools**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit core/k7a3-scripts before its commit. |
| Found | 2026-11-09 |
| Evidence | The old doctor threw on no rows; the new code printed All 0 tools found and exited 0. |
| Why it matters | A drifted table would stop the required-tool check unseen. |
| Suggestion | Fail when the list yields no rows. |
| Decision | accepted 2026-11-09 (Ken) |

### CMT-029

**A synced doc with no parts said to edit its wf:local parts**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in kit core/k7a2-security before its commit. |
| Found | 2026-11-09 |
| Evidence | CLAUDE.md's header named wf:local lines it does not have. |
| Why it matters | The header misled. |
| Suggestion | Use 'Change it in the kit' wording for a doc without parts. |
| Decision | accepted 2026-11-09 (Ken) |

### MOD-139

**The threat-model template's link only works one folder below docs**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in kit core/k7a2-security before its commit. |
| Found | 2026-11-09 |
| Evidence | ../workflow/code-standards.md breaks at docs/threat-model.md. |
| Why it matters | A project that puts it elsewhere gets a broken link. |
| Suggestion | Say so in the template's first line. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-030

**The threat-model check passed silently with no Architecture column**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit core/k7a2-security before its commit. |
| Found | 2026-11-09 |
| Evidence | row.steps.Architecture ?? '' never matched when the column was missing or renamed. |
| Why it matters | A project could pass doc:check without ever writing a threat model. |
| Suggestion | Report an Areas table that has no Architecture column. |
| Decision | accepted 2026-11-09 (Ken) |

### MOD-138

**Freeorbit's local security part collapsed each SEC rule's date into one sentence**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in kit core/k7a2-security before its commit. |
| Found | 2026-11-09 |
| Evidence | Per-rule (added ...) tags became 'the rest 2026-11-02 and 2026-11-03'. |
| Why it matters | Which rule came in when, and from which finding, was lost. |
| Suggestion | List each rule with its date and finding. |
| Decision | accepted 2026-11-09 (Ken) |

### CMT-028

**The kit's tools table lost the Linux only link on systemd-run, and the picture rule assumed the design plugin**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in kit core/k7a1-docs before its commit. |
| Found | 2026-11-09 |
| Evidence | The row's 'See Linux only' was dropped; AGENTS.md told every project to use wf design annotate. |
| Why it matters | A reader lost the pointer, and a project without the design plugin got a rule it cannot follow. |
| Suggestion | Restore the link, and say 'With the design plugin'. |
| Decision | accepted 2026-11-09 (Ken) |

### NAME-012

**The index's decisions rows gave the closed folder as a repo path**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-NAME |
| Note | Fixed in kit core/k7a1-docs before its commit. |
| Found | 2026-11-09 |
| Evidence | Rows said docs/log/decisions-closed/ inside docs/README.md. |
| Why it matters | The path read wrong from the file it sits in. |
| Suggestion | Write it relative to the index. |
| Decision | accepted 2026-11-09 (Ken) |

### MOD-137

**The roles block was cut with a regex built from unescaped constants**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in kit core/k7a1-docs before its commit. |
| Found | 2026-11-09 |
| Evidence | new RegExp interpolated the marker strings. |
| Why it matters | Safe only while the markers hold no regex characters. |
| Suggestion | Cut it with indexOf and slice, and refuse a start with no end. |
| Decision | accepted 2026-11-09 (Ken) |

### TEST-016

**Several sync and index paths had no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit core/k7a1-docs before its commit. |
| Found | 2026-11-09 |
| Evidence | An unset value, a missing root doc, the other log rows, an unclosed index block, and a roles block with no end were untested. |
| Why it matters | They could break unseen, and an unclosed block passed doc:check. |
| Suggestion | Test each, and flag an index line with no matching end. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-029

**A config value with a line break could write marker lines into a synced doc**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in kit core/k7a1-docs before its commit. |
| Found | 2026-11-09 |
| Evidence | fill ran before slot detection, and a word in docs.words was not escaped. |
| Why it matters | A value could open a wf:local part or close an index table. |
| Suggestion | Refuse a line break in a filled value, and escape both cells of a word row. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-028

**A {{key}} with a digit or dash was left unfilled without an error**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit core/k7a1-docs before its commit. |
| Found | 2026-11-09 |
| Evidence | The value pattern took only letters and dots, so other braces passed through. |
| Why it matters | A typo in a kit doc would ship as literal braces. |
| Suggestion | Match any {{...}}, and fail on a key that is not a plain config path. |
| Decision | accepted 2026-11-09 (Ken) |

### MOD-136

**The kit's AGENTS.md hard-coded log paths the config sets**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in kit core/k7a1-docs before its commit. |
| Found | 2026-11-09 |
| Evidence | open-questions, troubleshooting, decisions, and efficiency-log paths were literal while index.mjs reads them from config.logs. |
| Why it matters | A project that moves a log would get stale links. |
| Suggestion | Fill them with {{logs.*}}; docs/research and the build-order folder stay literal, as no key holds them. |
| Decision | accepted 2026-11-09 (Ken) |

### MOD-135

**steps() holds about 70 lines with chained ternaries**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | Fixed in kit core/k5a-tracks before its commit. |
| Found | 2026-11-09 |
| Evidence | rowFound and screenGate are one-line chains of three or four ternaries. |
| Why it matters | Harder to read and change a check. |
| Suggestion | Hoist each check to a module-level function taking a context; steps() keeps only the per-track lists. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-027

**quickPaths' *.md matched only top-level Markdown**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit core/k5a-tracks before its commit. |
| Found | 2026-11-09 |
| Evidence | globRegex makes * stop at a slash, so plugins/p/README.md was not quick. |
| Why it matters | A nested README fix was sent to the chunk track. |
| Suggestion | Use **/*.md, with a test for a nested file. |
| Decision | accepted 2026-11-09 (Ken) |

### TEST-015

**changedFiles, the area track, and a hostile chunk had no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in kit core/k5a-tracks before its commit. |
| Found | 2026-11-09 |
| Evidence | Every test stubbed git and the shell. |
| Why it matters | The real git path and the argument guard could break unseen. |
| Suggestion | A temp-repo test for changedFiles, and tests for the area track and an unsafe chunk. |
| Decision | accepted 2026-11-09 (Ken) |

### ERR-026

**wf done quick passed committed app code when the merge base was missing**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in kit core/k5a-tracks before its commit. |
| Found | 2026-11-09 |
| Evidence | An empty merge-base gave no committed files, so only untracked ones were checked. |
| Why it matters | The quick-path guard failed open in a shallow clone or with no base ref. |
| Suggestion | Return null and FAIL with 'cannot find the merge base'. |
| Decision | accepted 2026-11-09 (Ken) |

### SEC-066

**The chunk argument reached sh -c unquoted in wf ready and done**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-SEC |
| Note | Fixed in kit core/k5a-tracks before its commit. |
| Found | 2026-11-09 |
| Evidence | wf(`screens --gate ${chunk}`) ran through sh -c, with chunk from the command line. |
| Why it matters | An argument such as `35i; cmd` would run as a command. |
| Suggestion | Run the kit's own steps with no shell, and refuse a chunk that is not a number and letters. |
| Decision | accepted 2026-11-09 (Ken) |

### MOD-134

**captionLines runs twice per brief row, and item is shadowed**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in kit v0.16.0 before its commit. |
| Found | 2026-11-09 |
| Evidence | captionLines(row.caption) is called twice, and the arrow (item) => shadows the loop's item. |
| Why it matters | A reader must check which item is meant. |
| Suggestion | const [lead, ...bullets] = captionLines(row.caption), as storyboard.mjs does. |
| Decision | Accept, fix now, 2026-11-09. |

### TEST-014

**The doc:check wiring of the table-cell check has no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Note | Fixed in kit v0.16.0 before its commit. |
| Found | 2026-11-09 |
| Evidence | checkBlocks reads cellWords, bulletWords, and looseCells and builds two messages; only longCells itself is tested. |
| Why it matters | The opt-out and the messages a user sees could change with no test failing. |
| Suggestion | One doc:check test with a long cell, showing looseCells silences it. |
| Decision | Accept, fix now, 2026-11-09. |

### TEST-013

**The tester cannot list .cache/e2e itself, and Grep, Glob, and WebSearch are untested**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in K4a before its commit (kit v0.12.1). |
| Found | 2026-11-09 |
| Evidence | ls .cache/e2e is denied, since paths must start with .cache/e2e/; no test covers Grep or Glob on a secret path, a Glob call, or WebSearch. |
| Why it matters | An untested limit can block a real walk or let a secret through unnoticed. |
| Suggestion | Allow the folder itself, and add those cases. |
| Decision | Accept, fix now, 2026-11-09. |

### MOD-133

**The secret-file patterns are written three times, and differ**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in K4a before its commit (kit v0.12.1). |
| Found | 2026-11-09 |
| Evidence | The guard covers p12, pfx, and id_ecdsa and allows .env.example; the settings deny none of those three and deny .env.example; OpenCode's READ_GUARDS ask on .env only. The README says OpenCode gets the same. |
| Why it matters | What counts as a secret drifts between the three. |
| Suggestion | One list in the kit, used by the guard, by ai:sync for OpenCode as deny rules, and printed for the settings. |
| Decision | Accept, fix now, 2026-11-09. |

### SEC-065

**The guard's secret check covers Read, not Grep or Glob**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-SECRET |
| Note | Fixed in K4a before its commit (kit v0.12.1). |
| Found | 2026-11-09 |
| Evidence | SECRET is tested only in the Read branch; the code-reviewer may search **, so Grep with path .env gets through the guard. The settings deny rules are all Read(...). |
| Why it matters | A secret file's lines could reach the reviewer, which may fetch github.com. |
| Suggestion | Deny a Grep or Glob whose path is a secret-named file, for every guarded agent. |
| Decision | Accept, fix now, 2026-11-09. |

### SEC-064

**The guard blocks on a crash only through onFailure**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-FAIL |
| Note | Fixed in K4a before its commit (kit v0.12.1). |
| Found | 2026-11-09 |
| Evidence | main() parses stdin and the config with no try/catch, so a crash exits 1, not 2; only onFailure: block in hooks.json turns it into a block, and the README states no minimum Claude Code version. |
| Why it matters | On a build without onFailure, a crash lets a blind agent's call through. |
| Suggestion | Catch every error in main() and exit 2 with the reason, so the guard blocks on its own. |
| Decision | Accept, fix now, 2026-11-09. |

### MOD-129

**freeorbit.code-workspace is gitignored but still tracked**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed: freeorbit.code-workspace is untracked and ignored, so each person keeps their own. |
| Found | 2026-11-09 |
| Evidence | .gitignore lists freeorbit.code-workspace under Editor scratch, yet the file is tracked (git status ` M`) and its uncommitted edit adds the folder ../freeorbit-workflow. |
| Why it matters | Ignoring a tracked file has no effect, so it keeps showing in diffs; the sibling folder exists on one machine only. |
| Suggestion | Either git rm --cached the file and keep the ignore line, or keep it tracked and drop the ignore line and the machine-specific folder. |
| Decision | Untrack it and keep the ignore line, 2026-11-09. |

### MOD-131

**The hooks' prepare builds, caches, and starts services in one untested body**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | medium |
| Rule | CS-FUNC |
| Note | Fixed in K3e3: buildScenario and startServices split out, with four tests (2026-11-09). |
| Found | 2026-11-09 |
| Evidence | prepare holds the cache lookup, the locked build and copy, the day parse, the test-env read, and the stand-in and GreenMail starts; app-hooks.test.mjs covers only scenarioArgs and testEnv. |
| Why it matters | The cache and second-instance copy path has several branches and no test; it moved from app.mjs with the same gap. |
| Suggestion | Split out buildScenario and startServices, and test the cached path with a stub sh. |
| Decision | Defer to K3e3, which touches the parallel screen review that uses the cache path, 2026-11-09. |

### NAME-011

**The kit's test-data-designer template still says plugin in one line**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-NAME |
| Note | Fixed in K3d before its commit (kit v0.6.1 for NAME-011). |
| Found | 2026-11-09 at 7da5ea4 |
| Evidence | Under 'Personal data this area touches' it says 'The kinds of real data the plugin handles in use'; everything around it says area, and the app is an area too. |
| Why it matters | One concept under two words in the agent's prompt. |
| Suggestion | Say the area, then run ai:sync. |
| Decision | Accept, fix now, 2026-11-09. |

### MOD-128

**four-steps' chunk-start part runs the generator directly instead of through wf testdata**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in K3d before its commit (kit v0.6.1 for NAME-011). |
| Found | 2026-11-09 at 7da5ea4 |
| Evidence | The chunk-start wf:local part runs cargo run -p freeorbit-testdata -- stale and journeys, which testdata.commands in .workflow/config.json now defines, while test-data-process.md goes through npx wf testdata. |
| Why it matters | A change to a command in the config would not reach four-steps. |
| Suggestion | Use npx wf testdata stale and journeys with <area>. |
| Decision | Accept, fix now, 2026-11-09. |

### MOD-126

**A helper sits between two imports in the kit's check.mjs**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in K3c before its commit (kit v0.5.0). |
| Found | 2026-11-09 at bec12b1 |
| Evidence | storyPrefixes is declared between the ../roles.mjs and ./shape.mjs imports. |
| Why it matters | The file head is harder to scan. |
| Suggestion | Move it below the imports. |
| Decision | Accept, fix now, 2026-11-09. |

### MOD-125

**docProblems reads the project's copy two ways**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in K3c before its commit (kit v0.5.0). |
| Found | 2026-11-09 at bec12b1 |
| Evidence | planDocs reads the copy from disk with existsSync and readFileSync, while docProblems compares through the doc-check context's files and has, which come from git ls-files. A git-ignored copy is read for its parts but reported missing. |
| Why it matters | Two routes to one file can disagree, and the tests must fake has. |
| Suggestion | Have planDocs take a reader, and pass the context's files and has from docProblems. |
| Decision | Accept, fix now, 2026-11-09. |

### MOD-124

**A bad docs.synced entry stops doc:check instead of being listed with the other problems**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-ERR |
| Note | Verify downgraded it from Low to Info: wf.mjs turns the throw into one clear line. Fixed in K3c before its commit (kit v0.5.0). |
| Found | 2026-11-09 at bec12b1 |
| Evidence | planDocs throws 'docs.synced names X, which the kit does not ship', and docProblems does not catch it, so wf doc:check prints that one line and exits 1 without the other problems. |
| Why it matters | The message names the fix, but the rest of the run's problems are not shown. |
| Suggestion | Return it as a problem in docProblems; keep the throw in syncDocs. |
| Decision | Accept, fix now, 2026-11-09. |

### TEST-012

**The kit's docs check has no test for a synced doc that is missing**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in K3c before its commit (kit v0.5.0). |
| Found | 2026-11-09 at bec12b1 |
| Evidence | test/docsync.test.mjs calls docProblems only with has = () => true, so the 'missing, run wf docs sync' branch never runs. Nothing tests bin/wf.mjs either. |
| Why it matters | A new project's first doc:check fails on exactly that branch. |
| Suggestion | Add a test with a doc not yet written. |
| Decision | Accept, fix now, 2026-11-09. |

### CMT-026

**ledger_test.py's usage line names its old path**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in K3b before its commit (kit v0.4.1). |
| Found | 2026-11-08 at ed13b03 |
| Evidence | Line 4 says python3 -I .claude/skills/code-review-ledger/ledger_test.py; the file is now plugins/review/scripts/ledger_test.py. |
| Why it matters | The documented command fails. |
| Suggestion | Update the line. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-122

**structure-scan.py assumes Freeorbit's Rust and TypeScript layout and does not say so**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-MOD |
| Note | Verify downgraded it from Low to Info: the kit runs no scans by default. Fixed in K3b before its commit (kit v0.4.1). |
| Found | 2026-11-08 at ed13b03 |
| Evidence | Lines 26-27 set CODE to .rs, .ts, .tsx and GENERATED to bindings.ts; 40 skips docs/ and tools/testdata/fixtures/, 49 checks /plugin_tests/, 112 checks tokens.css. A project runs it only by listing it under review.scans.structure. |
| Why it matters | A second project that lists it gets output shaped for Freeorbit with nothing telling it so. |
| Suggestion | Say in its header and in the kit README that it is the Rust and TypeScript default, and take the extensions and skips as arguments when a second stack needs them. |
| Decision | Accept, fix now, 2026-11-08. |

### TEST-011

**The kit's scan failure paths, full mode, and the wf scan arguments have no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in K3b before its commit (kit v0.4.1). |
| Found | 2026-11-08 at ed13b03 |
| Evidence | test/review.test.mjs has inScope, touchesDeps, and one diff run where every scan exits 0; nothing covers ledger(), a missing or failing scanner, full mode, or wf scan argument handling. |
| Why it matters | ERR findings above sit in these untested paths. |
| Suggestion | Add a scan that exits 127, a full-mode run, and a wf scan diff --light case. |
| Decision | Accept, fix now, 2026-11-08. |

### ERR-025

**wf scan diff --light with no commit wipes the scan folder, then fails in git**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in K3b before its commit (kit v0.4.1). |
| Found | 2026-11-08 at ed13b03 |
| Evidence | The usage check is mode === 'diff' && !since, and light is also true when since is '--light'; review.mjs:68 then empties .cache/review-scan before git is handed '--light..HEAD' and throws. |
| Why it matters | The run fails loudly, but only after the earlier scan output is gone. |
| Suggestion | Reject a since that starts with '-', and check it resolves before emptying the folder. |
| Decision | Accept, fix now, 2026-11-08. |

### ERR-024

**wf scan reports a scanner that never ran as one that found something, and always exits 0**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in K3b before its commit (kit v0.4.1). |
| Found | 2026-11-08 at ed13b03 |
| Evidence | The kit's lib/review.mjs:54-55 spawns each scan with stdio ignored and resolves its raw code (127 for a missing command, null on a signal); bin/wf.mjs prints every non-zero code with the same 'non-zero often means found something' hint and returns 0. |
| Why it matters | A scan that never ran can be read as one that ran and found something, and the review can go on as if it had its output. |
| Suggestion | Report 127 and null as 'did not run' and exit non-zero. |
| Decision | Accept, fix now, 2026-11-08. |

### CMT-025

**Three exported functions in the kit's ai.mjs have no doc comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in K3a before its commit (kit v0.3.0). |
| Found | 2026-11-08 at adfff12 |
| Evidence | parseAgent (line 39), renderAgent (79), and renderCommand (110) have no comment, while parseSkill, kitFrom, plan, and reconcile have one-line /** */ comments. |
| Why it matters | parseAgent returns a shape (name, raw description lines, tools, body) that nothing states. |
| Suggestion | Add one-line comments in the style of the others. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-121

**wf.mjs spells the Who decides start marker by hand**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in K3a before its commit (kit v0.3.0). |
| Found | 2026-11-08 at adfff12 |
| Evidence | The kit's bin/wf.mjs:81 writes ${"<!-- wf:roles -->"} in its no-markers message, while lib/roles.mjs:6 exports the same string as BLOCK_START and wf.mjs already imports from roles.mjs. The message also says markers but names only the start one. |
| Why it matters | Changing the marker in roles.mjs would leave this message naming the old one. |
| Suggestion | Import BLOCK_START and BLOCK_END in wf.mjs and name both. |
| Decision | Accept, fix now, 2026-11-08. |

### TEST-010

**Freeorbit's frame checks moved into a kit extension with no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-TEST |
| Note | Fixed in K1 before its commit: tools/docs/freeorbit-docs.test.mjs, in tools:test. |
| Found | 2026-11-08 at ae44f19 |
| Evidence | checks() holds the four frame problems (row in screen list, section folder, PNG, stale storyboard) and status() the reach line. tools:test lists no test for the module. sectionFolder and screens.mjs have their own tests; the messages these two functions build do not. The deleted doc-check tests never covered checkFrames either. |
| Why it matters | These rules now run only through the kit's wf doc:check, so a change in the storyboard or screen-list helpers could break them with nothing failing. |
| Suggestion | Add tools/docs/freeorbit-docs.test.mjs with a fake { root, tracked, files } per problem and the reach line, and list it in tools:test. |
| Decision | Accept, fix now, 2026-11-08. |

### SEC-063

**The kit deploy key stays configured for the rest of each job, and the build header says the job holds no secrets**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | SEC-SECRET |
| Note | Fixed in K1 before its commit: no workflow writes the deploy key now (SEC-061), and build.yml's no-secrets header is true again. |
| Found | 2026-11-08 at ae44f19 |
| Evidence | build.yml:87-96 and release.yml:54-65 write ~/.ssh/workflow_kit and set core.sshCommand and url.insteadOf globally; no later step removes them. build.yml's two pnpm tauri build steps (115, 145) run crate build scripts afterwards. build.yml:3-4 still says the job holds no secrets. |
| Why it matters | Every later step can read a key that reads the kit repo. The damage is small, but the header now misdescribes the job. |
| Suggestion | Remove the key and both git config entries right after pnpm install, in an always-run step, and fix the header. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-120

**Settings styles .address in two blocks**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 35j, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | Two .address rules, at 18 and 22. |
| Why it matters | Two places to change one field. |
| Suggestion | Merge them. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-119

**The controls check walks the frames folder itself**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in chunk 35j, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | checkFrames walks docs/design/frames with its own walk; frameFiles.mjs is the one reader of the section layout. Its test fixtures use the old flat layout. |
| Why it matters | The frame layout is known in two places. |
| Suggestion | Use frameFiles(root) in checkFrames, and move the fixtures to the section layout. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-116

**The catalog JSON shape is read and written by hand**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-BOIL |
| Note | Fixed in chunk 35j, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | models.rs reads Value field by field; tools/testdata/src/stand_in.rs writes the same keys with json!. |
| Why it matters | Each new catalog field touches both hand-written lists. |
| Suggestion | Derive Deserialize, and Serialize for testdata, on the catalog structs. |
| Decision | Accept, fix now, 2026-11-08. |

### CMT-024

**Two comments describe the wrong thing**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in chunk 35j, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | The comment describes a framed bar the .bar rule no longer draws; in stand_in.rs one doc comment covers LOCAL_MODEL and HELD_MODEL, so HELD_MODEL has none. |
| Why it matters | A reader trusts a comment that is wrong. |
| Suggestion | Cut the first to the layout it sets, and give each constant its own line. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-115

**The debug model list is replaced in two places**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in chunk 35j, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | catalog_for uses the FREEORBIT_TEST_CATALOG file; shipped_catalog itself returns the test model when FREEORBIT_TEST_MODEL is set. |
| Why it matters | Which list wins is split across two functions, and shipped_catalog is not the shipped list in a debug build. |
| Suggestion | Let catalog_for choose every override in order, and keep shipped_catalog to the shipped list. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-114

**The plain-file-name check is written twice, with no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 35j, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | The same check is at models.rs:122 and apps/desktop/src-tauri/src/lib.rs:370. Neither has a test. |
| Why it matters | A fix to one, such as refusing a NUL, would miss the other. |
| Suggestion | One plain_file_name in core, used by both, with a test of the refused names. |
| Decision | Accept, fix now, 2026-11-08. |

### MOD-113

**app-testing guesses from test-env values when to start the stand-in, and misses the catalog key**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in chunk 35j, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | The stand-in starts only when a value matches 127.0.0.1:11435 or .lan, or the key is FREEORBIT_TEST_SLOW_IMAP. FREEORBIT_TEST_CATALOG=test-catalog.json matches neither. |
| Why it matters | After stop, a cached gmail-model-download-ready fetches its model from a closed port. |
| Suggestion | Have the scenario write one explicit key, such as FREEORBIT_TEST_STAND_IN, and match on it. |
| Decision | Accept, fix now, 2026-11-08. |

### ERR-023

**The download can stay running after a failed start**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in chunk 35j, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | begin_download sets download.running true, then self.catalog()? (547) and spawn(...)? (553) can return early with no reset; run() returns at 370 before running.store(false) at 392. |
| Why it matters | Until a restart, Download refuses with A download is already running and Remove with Wait for the download to finish. |
| Suggestion | Read the catalog before setting the flag, reset it if spawn fails, and clear it on every path of run(), such as with a drop guard. |
| Decision | Accept, fix now, 2026-11-08. |

### SEC-060

**A debug test catalog puts its model id, file name, and runner build into paths unchecked**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | SEC-PATH |
| Note | Fixed in chunk 35j, 2026-11-08. |
| Found | 2026-11-08 |
| Evidence | catalog_from_json takes id, file_name, build, and url as given. model_path, runner_dir, the runner archive name, and remove_model's remove_dir_all join them. Debug-only, when FREEORBIT_TEST_CATALOG names a file; the file name itself is checked at :122. |
| Why it matters | An id of .. or a file_name holding a path sends the download, the unpack, and Remove's delete outside models/, in a debug build. |
| Suggestion | Refuse an id, file_name, or build that is not a plain name, with the same test as the catalog file name. |
| Decision | Accept, fix now, 2026-11-08. |

### E2E-050

**No late proposal on a finished Proton journey**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Low |
| Rule | DS-GM-09: from gmail-finished-dormant or -deleted, the late batch's third service is proposed |
| Note | Question for Ken, kept without a replay. The spec moves DS-GM-09 to an invented readable provider (2026-11-06). Not built: scenarios can pick only shipped providers. See open-questions.md. DS-GM-09's states moved to Fastmail with a GreenMail watch mailbox (decided 2026-11-06). Replayed: Orbitline proposed after finishing, nothing new while stopped. |
| Found | 2026-11-06 |
| Evidence | Both finished scenarios show Nothing to review, and say a Proton mailbox cannot be read. |
| Why it matters | The DS-GM-09 line cannot hold on Proton, so the data or the scenario is wrong. |
| Suggestion | Say which provider DS-GM-09's late batch applies to, or build the state on an IMAP provider. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-051

**A contact with two emails shows one address in Tell your contacts**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Low |
| Rule | DS-APP-11; GM-20 does not say which address is used |
| Note | Question for Ken, kept without a replay. Settled in the 2026-11-06 test-data refresh, branch uplink/test-data-e2e-1. |
| Found | 2026-11-06 |
| Evidence | Person 0 has person-0@example.com and person-0.work@example.com in the vCard. The list shows only the first. |
| Why it matters | It is unclear who is told. |
| Suggestion | Say which address is used, or let the user pick. The spec's Gaps already ask this. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-049

**DS-DR-19 and DS-DR-20 test data disagree with the scenarios and the shipped catalog**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | DS-DR-19 table, DS-DR-20 passing run |
| Note | Question for Ken, kept without a replay. It goes to the next test-data refresh. Settled in the 2026-11-06 test-data refresh, branch uplink/test-data-e2e-1. |
| Found | 2026-11-06 |
| Evidence | DS-DR-19 says paypal.com has no guide, but the app shows PayPal's shipped guide; City Permits shows No guide yet. DS-DR-20 expects First Harbor Bank's update note, which shows on Netflix. Own guides in the scenario differ from the DS-DR-19 text. |
| Why it matters | Those passing-run lines cannot be checked as written. |
| Suggestion | Refresh DS-DR-19 and DS-DR-20 to the scenarios, or have the scenarios carry the dataset's own catalog. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-048

**There is no advanced mode setting, so the on and off runs cannot be done**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | GM-24, DS-GM-13, DS-DR-19 |
| Note | Question for Ken, kept without a replay. Settled in the 2026-11-06 test-data refresh, branch uplink/test-data-e2e-1. |
| Found | 2026-11-06 |
| Evidence | Settings says 'No advanced settings yet.' The own-domain note shows with its Advanced tag in every state. |
| Why it matters | The data's advanced on and off halves have nothing to switch. |
| Suggestion | Update the test data if advanced mode is no longer a mode. The spec's Gaps already note it. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-047

**Split Takeout parts are picked one file at a time**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Low |
| Rule | DS-GM-02: the split archive is accepted only when all parts are present |
| Note | Question for Ken, kept without a replay. 2ab316a |
| Found | 2026-11-06 |
| Evidence | A stub of parts 1 and 3 together picks nothing. Part 1 alone gives 'Part 2 of 3 is missing.' |
| Why it matters | The test data says parts are picked together, and the screen takes one file. |
| Suggestion | Settle in the story whether the user picks the parts or one file. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-045

**Scan rows show years, while GM-13 says earliest and latest date**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Low |
| Rule | GM-13: each row shows the earliest and latest date |
| Note | Question for Ken, kept without a replay. 2ab316a |
| Found | 2026-11-06 |
| Evidence | 'Netflix 3 messages · 2019–2025 · welcome, receipt'. The flows say the years. |
| Why it matters | A question about the story, not a fault. |
| Suggestion | Settle which the story means. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-044

**Ollama address applies only on leaving the field, and Gemma is still suggested**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | APP-29 and APP-30: connect an Ollama server in AI settings |
| Note | Replayed 2026-11-06. Replay: gmail-guide-assistant-ready › go #/settings › type "Ollama address" › click "Check again"; then pick llama3.2 in the panel. 2ab316a |
| Found | 2026-11-06 |
| Evidence | Typing http://192.168.1.11:11434 and Check again still says 'Ollama is not answering at the address below.' After the field loses focus, Check again finds the model. With llama3.2:latest picked, the panel still shows 'Uplink suggests Gemma 4 E4B' with Download. |
| Why it matters | The address looks unsaved, and the user is told to download a model they do not need. |
| Suggestion | Apply the address on the check, and hide the suggestion once a model is picked. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-043

**Replace dialog promises our guide on a row that has none**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | GM-29: the replace dialog says what is kept |
| Note | Replayed 2026-11-06 with llama3.2; the first check reply could not be read as a guide, the next two could. Replay: North Post › click "Check for newer steps" › click "Save as my guide". 2ab316a |
| Found | 2026-11-06 |
| Evidence | On North Post ('We have no guide, so this note is yours.'), Save as my guide asks 'Replace your guide for North Post?' and says 'Our guide stays, and Use our guide still brings it back.' |
| Why it matters | The user is told something can be restored when it cannot. |
| Suggestion | On a row with no shipped guide, say the note is replaced and cannot be brought back. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-042

**A row with its own sections has no Check for newer steps**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | GM-29: Check is offered on a row with the user's own guide |
| Note | Replayed 2026-11-06 with Ollama. Replay: gmail-guide-assistant-ready › connect Ollama in Settings › click Status › All statuses › click "Greenleaf Clinic" › lines "Check for newer". 2ab316a |
| Found | 2026-11-06 |
| Evidence | With llama3.2 connected on gmail-guide-assistant-ready, Greenleaf Clinic (own sections, Mine) shows Explain why it was flagged but no Check for newer steps. North Post (a pasted note) shows it. |
| Why it matters | A user with their own steps cannot ask for newer ones. |
| Suggestion | Offer Check on rows with own sections, as on rows with a note. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-041

**Calendar IMAP help reads Calendar are saved**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | Wording on the Move calendar step |
| Note | Replayed 2026-11-06. Replay: gmail-imap-ready › connect IMAP on Prepare › go #/plugins/uplink/move › click Calendar. 2ab316a |
| Found | 2026-11-06 |
| Evidence | After an IMAP connect, Move > Calendar reads 'Calendar are saved from a Takeout archive, as iCal files you import at Fastmail.' |
| Why it matters | A grammar slip in a help line. |
| Suggestion | Calendars are saved. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-040

**No-send mode says sent, gives no copy feedback, and loses the edited message**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | GM-20; DS-APP-11: in no-send mode nothing is sent from the app |
| Note | Replayed 2026-11-06. Replay: gmail-notify-guided › click "Tell your contacts" › type Subject and Message › click "Copy the addresses" › click "I sent it to 12 people" › stop › start. 2ab316a. The Copied label is not replayed: test clicks are not trusted, so the clipboard refuses them. |
| Found | 2026-11-06 |
| Evidence | On gmail-notify-guided, Copy the addresses shows no Copied text. After I sent it to 12 people the tab reads '12 of 12 sent'. After a restart the subject and message are back to 'My new address' and 'I have moved...'. |
| Why it matters | The wording is wrong for a message sent by hand, and the edit is lost. |
| Suggestion | Say told, show Copied, and keep the edited message. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-039

**Saved mail file names the data folder, org.freeorbit.desktop**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | The Downlink fix: say where a saved file went |
| Note | Replayed 2026-11-06. Replay: gmail-move-paused › go #/plugins/uplink/move › click Resume. 2ab316a |
| Found | 2026-11-06 |
| Evidence | On gmail-move-paused, Resume ends with 'Saved mail.mbox in org.freeorbit.desktop. 25 messages.' |
| Why it matters | The folder name means nothing to the user, who must find the file for Proton's import. |
| Suggestion | Show the full path, or a way to open the folder. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-038

**The saved mail file is not marked out of date after the folders change**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | GM-07: I can exclude a folder, and the step shows what will be copied |
| Note | Replayed 2026-11-06. Replay: gmail-move-ready › stub save › click "Save the mail file" › click Inbox › click Family. 2ab316a |
| Found | 2026-11-06 |
| Evidence | After saving, unticking Inbox and Family shows 'Save your mail as one file. 4 messages.' beside 'Saved replay.mbox in 2026-11-05-uplink. 25 messages.' with no out-of-date mark. |
| Why it matters | The user may import a file that no longer matches the folders chosen. |
| Suggestion | Mark the saved file out of date and ask to save again. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-037

**A newer Takeout with nothing new says only Nothing to review**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | GM-21; fixtures monitor-takeout-same-as-prepare and monitor-takeout-older |
| Note | Replayed 2026-11-06. Replay: gmail-monitor-unreadable › click "Watch for services you missed" › stub file Takeout-small.zip › click "Choose a newer archive". 2ab316a |
| Found | 2026-11-06 |
| Evidence | On gmail-monitor-unreadable, choosing Takeout-small.zip as a newer archive leaves only 'Nothing to review'. |
| Why it matters | The user cannot tell read and nothing new from nothing done. |
| Suggestion | Add a line such as Read it. No new senders. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-036

**A 64-character domain label is refused as not a full address**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | GM-06; an error says what to do next |
| Note | Replayed 2026-11-06 for the long label. Replay: gmail-setup-paused › click "Set up the new account" › type the address › click "Use this address". 2ab316a |
| Found | 2026-11-06 |
| Evidence | tomas@<64 b>.example.org is refused with 'This is not a full address. It needs a name, an @, and a domain'. The tester saw the same for a trailing dot and an IP literal. |
| Why it matters | The address has all three parts, so the user cannot tell what to fix. |
| Suggestion | Name the real cause: a label too long, a trailing dot, an IP-literal domain. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-035

**The missing-archive error sits far below the Choose button**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | The user can recover from an error |
| Note | Replayed 2026-11-06 for the text. Its place was taken from the tester's screenshot. Replay: gmail-prepare-started › stub file to a missing path › click "Choose the archive". 2ab316a |
| Found | 2026-11-06 |
| Evidence | A picked path that does not exist shows only 'Choose an archive that is on this computer.', at the bottom of the page after the IMAP form. |
| Why it matters | The error is easy to miss, and does not say the file was missing. |
| Suggestion | Show it beside the button and name the cause. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-034

**A typed copy count is taken only on Enter**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | GM-10: I see a count on each side and a plain statement when they differ |
| Note | Replayed 2026-11-06. Replay: gmail-move-ready › save and mark mail, contacts, calendar imported › click "Check the copy" › type "Mail count in Proton" 24 › click "Calendar count in Proton". 2ab316a |
| Found | 2026-11-06 |
| Evidence | On Check the copy, typing 24 and 6 and clicking the next field leaves every row at 'Type the count.' The tester saw '1 fewer in Proton.' only after Enter. |
| Why it matters | The user may think the counts were checked when they were not. |
| Suggestion | Check on change or on leaving the field, or say to press Enter. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-033

**Step tiles are cut off at 800 by 560**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | APP-25: a narrow window shows everything |
| Note | Replayed 2026-11-06. The screen review's narrow look would also catch it. Replay: start --size 800x560 gmail-move-ready › go #/plugins/uplink/move › shot. 2ab316a |
| Found | 2026-11-06 |
| Evidence | At 800x560 on gmail-move-ready the step strip scrolls sideways: the Calendar tile is clipped, and Check the copy, Forward new mail and Filters and labels are out of view, with no cue. |
| Why it matters | The user may not see that later steps exist. |
| Suggestion | Wrap the tiles or show a scroll cue. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-032

**Bring in your mail does not say contacts and calendars are read**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | GM-01: the step names what will be read |
| Note | Replayed 2026-11-06. Replay: gmail-archive-noted › go #/plugins/uplink/prepare › lines "reads your mail". 2ab316a |
| Found | 2026-11-06 |
| Evidence | The help says 'The app reads your mail to measure it, find the services tied to it, and copy it.' Contacts and calendars appear only as what to download. |
| Why it matters | The user is not told the app reads contacts and calendars too. |
| Suggestion | Say it reads messages, contacts, and calendars, and changes none of them. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-031

**An archive with no mail shows counted zeros**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | D03: an archive with no mail says what the mail move cannot do, and shows no zero as if counted |
| Note | Replayed 2026-11-06. Replay: gmail-prepare-started › stub file fixtures/takeout-no-mail.zip › click "Choose the archive" › click "Read this archive". 2ab316a |
| Found | 2026-11-06 |
| Evidence | takeout-no-mail.zip reads as '0 messages. About 0 services, an estimate. A snapshot.' No line says mail cannot be moved from it. |
| Why it matters | The user sees counted zeros and is not told the mail move cannot run. |
| Suggestion | Say mail cannot be moved from this archive, and show not in the archive instead of 0. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-030

**Checklist Export gives no sign that it saved, or where**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | GM-27: Export writes a file I choose; the Downlink fix that says where Export saved |
| Note | Replayed 2026-11-06. Found in three walks. Replay: gmail-checklist-mixed › go #/plugins/uplink/accounts › stub save › click Export › lines aved. 2ab316a |
| Found | 2026-11-06 |
| Evidence | On gmail-checklist-mixed with a save path stubbed, Export wrote the CSV, and the page shows no saved line or file name. |
| Why it matters | The user cannot tell whether the file was written or where. |
| Suggestion | Show a line naming the file and folder, as Move does. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-029

**The city-permits.gov.test row is named Gov**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | GM-13: one row is one organization, named for it |
| Note | Replayed 2026-11-06. Found in two walks. Replay: gmail-scan-complete › go #/plugins/uplink/accounts › lines Gov. 2ab316a |
| Found | 2026-11-06 |
| Evidence | On gmail-scan-complete and gmail-checklist-ready-to-export the row, the detail header and the export read 'Gov'. |
| Why it matters | The user cannot tell which organization it is, and the name lands in the export. |
| Suggestion | Name the row from the organization part of the domain, City Permits. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-028

**The Watch step promises a stop it does not offer**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | GM-21: watching goes on until I stop it on this step |
| Note | Replayed 2026-11-06. Drafted Medium; set Low because watching cannot run on Proton at all. Replay: gmail-finished-dormant › go #/plugins/uplink/finish › lines Watching › click "Watch for services you missed". 2ab316a |
| Found | 2026-11-06 |
| Evidence | On gmail-finished-dormant the Finish page says 'Watching for missed services goes on until you stop it.' The Watch step has no Stop control and says 'This app cannot read a Proton Mail mailbox, so it cannot watch you@proton.example.net.' |
| Why it matters | The screen promises a stop the user cannot find, on a provider where watching cannot run. |
| Suggestion | Drop the line where the mailbox cannot be read, or show Stop watching where it can. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-027

**Retry the 4 asks to send, then says to connect on Move first**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | GM-20; DS-APP-11: the failed recipients are listed and only those are retried |
| Note | Replayed 2026-11-06. Replay: gmail-notify-partial-fail › go #/plugins/uplink/accounts › click "Tell your contacts" › click "Retry the 4" › click "Send 4 messages". 2ab316a |
| Found | 2026-11-06 |
| Evidence | On gmail-notify-partial-fail, Retry the 4 opens 'Send to 4 people?'. After Send 4 messages the tab says 'Connect to the new mailbox on Move first.' and still reads 8 of 12 sent. |
| Why it matters | The user confirms a send that cannot happen. |
| Suggestion | Say Connect on Move first, with a way there, before offering Retry. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-026

**The failed folder is not shown before reconnecting, and the retry offers every folder**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium |
| Rule | GM-10; D08: a failed folder is marked failed and a retry copies only what is missing |
| Note | Replayed 2026-11-06. GreenMail was restarted before connecting, so its target mailbox was empty, which may also explain the five-folder offer. Replay: gmail-move-folder-failed › go #/plugins/uplink/move › lines failed › connect › lines "copies into". 2ab316a |
| Found | 2026-11-06 |
| Evidence | On gmail-move-folder-failed the side list says '1 folder failed. Retry it.' The panel shows only the connect form, and no row names Travel. After connecting it offers '34 copies into 5 folders', with no failed marker. |
| Why it matters | The user cannot see which folder failed, and the retry is not limited to it. |
| Suggestion | Show the folder table with the failed marker before connecting, and offer to retry that folder. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-025

**IMAP summary shows 0 contacts and 0 calendars as if counted**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | GM-26; DS-GM-14: the summary says contacts and calendars need a Takeout archive and shows no zero |
| Note | Replayed 2026-11-06 against GreenMail. Replay: gmail-imap-ready › go #/plugins/uplink/prepare › type Server, Sign in as tomas.okafor@gmail.test, App password › click "Allow and connect" › click "Size of the job". 2ab316a |
| Found | 2026-11-06 |
| Evidence | After connecting Gmail over IMAP on gmail-imap-ready, Size of the job shows '6 messages', '0 contacts', '0 calendars', 'No contacts were in this archive.', 'No calendars were in this archive.', and 'These counts are a snapshot of the archive.' |
| Why it matters | The user is told they have no contacts or calendars when none were read. |
| Suggestion | Say contacts and calendars need a Takeout archive, with no zero, and do not call IMAP an archive. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-024

**Next disappears when the filter leaves one service**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | GM-18: Next opens the next service in the list as filtered, and goes back to the first after the last; DS-DR-19 |
| Note | Replayed 2026-11-06. Replay: gmail-checklist-ready-to-export › go #/plugins/uplink/accounts › click Status › pick Delete account › lines Next. 2ab316a |
| Found | 2026-11-06 |
| Evidence | On gmail-checklist-ready-to-export, Status filter Delete account leaves only Bright Loom, and the detail has no Next. With two rows Next shows and wraps. |
| Why it matters | The user cannot step the list once it is down to one service. |
| Suggestion | Keep Next with one service, and reopen that service. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-023

**A paused scan reads 0 of N while it shows the services it found**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | GM-13: I see progress, and a partial scan keeps what it found |
| Note | Replayed 2026-11-06. Replay: gmail-scan-paused-early › go #/plugins/uplink/accounts › lines "of 35". 2ab316a |
| Found | 2026-11-06 |
| Evidence | gmail-scan-paused-early shows '0 of 35' above Netflix and Amazon. gmail-scan-partial shows '0 of 600' with about 30 rows. |
| Why it matters | The user cannot tell how far the scan got. |
| Suggestion | Show the messages read so far, such as 4 of 35, when paused. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-022

**Old Gmail address is accepted as the new address**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | GM-06; DS-GM-13 refuses the old address mara.lindqvist@gmail.test |
| Note | Replayed 2026-11-06. Replay: gmail-setup-paused › go #/plugins/uplink/prepare › click "Set up the new account" › type "New address" mara.lindqvist@gmail.test › click "Use this address". 2ab316a |
| Found | 2026-11-06 |
| Evidence | On gmail-setup-paused, typing mara.lindqvist@gmail.test and Use this address shows it as the new address. mara@gmail.com is refused as a Gmail address. |
| Why it matters | Forwarding, contacts and the notice would point back at the mailbox being left. |
| Suggestion | Refuse the address of the account being moved, with the Gmail-address message. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-003

**Letter edits are lost when the user leaves the letter step any way but Next**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | DR-07 |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › click "123Greetings.com Inc." › click "A copy of my data" › click "Write the letter" › type "The letter" … › click "1plusX GmbH" › click "123Greetings.com Inc."` The letter is kept 500 ms after typing stops, on Back, and when the step closes. Replayed 2026-11-05: the DLCANARY-D6-2 edit stays after opening 1plusX GmbH and back. A copy is now ticked by default, so the replay no longer clicks it. The letter is kept 500 ms after typing stops, on Back, on Next, and when the step closes; a failed save is retried (ERR-015). Replayed 2026-11-05: the DLCANARY-D6-2 edit stays after opening 1plusX GmbH and back. A copy is now ticked by default, so the replay no longer clicks it. |
| Found | 2026-11-05 |
| Evidence | An edit typed in the letter (DLCANARY-D6-2) was gone after opening another company and coming back; the letter showed the template again. |
| Why it matters | Leaving to look at another company loses the user's words without a warning. |
| Suggestion | Keep the letter as it is typed, as the detail fields are. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-021

**The scenarios use the real shipped company list, not the spec's test list**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | DS-APP-3, DS-APP-4, DS-APP-6 |
| Note | Replayed 2026-11-05. Replay: `downlink-residence-set › … type "Search the list of companies" kettle` The Info is a question for Ken, not a fault. Designer refresh on 2026-11-05 (DR-03, DR-04, DR-06, DR-07): DS-APP-3 and DS-APP-6 say the walk runs on the shipped list, with checks that need the invented list marked unit; DS-APP-6 uses 123Greetings.com Inc., 1plusX GmbH, IONOS Cloud Ltd.; C5, C7, C13 state Ken's outcomes. Three proposed rules wait for Ken. |
| Found | 2026-11-05 |
| Evidence | "kettle" finds nothing, and the picked companies are 123Greetings.com Inc., 1plusX GmbH, and IONOS Cloud Ltd., not the spec's Bright Kettle, Zalando, and Fjordline. |
| Why it matters | DS-APP-3's search counts and DS-APP-6's companies cannot be checked as written. |
| Suggestion | Say in test-data.md which list the scenarios use, or seed the spec's list. |
| Decision | Accept: a designer refresh says DS-APP-3 and DS-APP-6 run on the shipped list, 2026-11-05. |

### E2E-020

**Copy the letter fails with a raw browser error, and the long letter's draft does not open**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | DR-08, L1, L3 |
| Note | Replayed 2026-11-05. Replay: `downlink-letter-drafted › click "Bright Kettle" › click "Next: send it" › click "Copy the letter"` A refused copy says plainly what to do; a too-long draft still opens subject-only and says the copy failed. Replayed on downlink-letter-drafted with a 20,400-character letter. |
| Found | 2026-11-05 |
| Evidence | "The request is not allowed by the user agent or the platform…" after Copy the letter. The copy may fail only because a script drives the window, but the long-letter draft then opens nothing. |
| Why it matters | When the copy fails, the user gets no draft and no plain next step. |
| Suggestion | Open the subject-only draft even if the copy fails, and say plainly what happened. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-019

**A double full stop, and Write a reminder shown twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | Wording |
| Note | Replayed 2026-11-05. Replay: `downlink-deadlines › click "Dune Insurance" › click "Go to Wait"` The help drops the doubled stop after a name ending '.'; an extended request that is late shows one Write a reminder, and a late part answer keeps only its own. Replayed on 123Greetings.com Inc. and Dune Insurance (one button). |
| Found | 2026-11-05 |
| Evidence | The help says "filled in for 123Greetings.com Inc.."; Dune Insurance at Wait shows two "Write a reminder" buttons. |
| Why it matters | Rough edges a user notices. |
| Suggestion | Drop the doubled stop and the second button. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-013

**The Requests header says "Nothing needs you" while a check is due**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | DR-01, DR-15 |
| Note | Replayed 2026-11-05. Replay: `downlink-closed-check-due › go #/plugins/downlink/requests` The header also counts '<n> to follow up' and '<n> check(s) due'. Replayed on downlink-closed-check-due: '1 check due'. |
| Found | 2026-11-05 |
| Evidence | On downlink-closed-check-due the header reads "Nothing needs you" while the overview lists the check as due. |
| Why it matters | Mixed signals about what to do next. |
| Suggestion | Count a due check, and a suggested complaint, as needing the user. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-012

**A paused request's history still says "Due 2 Apr"**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | DS-APP-9: neither shows a due date counted from the sent date |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Lumen Ferry"` Once ID is asked the first history line reads 'Was due 2 Apr, paused.' (frame redrawn). Replayed on Lumen Ferry. |
| Found | 2026-11-05 |
| Evidence | Lumen Ferry's first history line reads "Sent by email. Due 2 Apr." while paused. |
| Why it matters | A person may read a passed date as the live deadline. |
| Suggestion | Qualify it once ID is asked, such as "was due 2 Apr, paused". |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

