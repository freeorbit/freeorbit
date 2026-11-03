# Review findings

Last reviewed: 07595ee on 2026-11-03, diff, plus uncommitted changes.
Deep reviewed: 14fa2e9 on 2026-11-03.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `c2975d1..07595ee` and uncommitted | 2026-11-03 | diff |
| `14fa2e9..c2975d1` and uncommitted | 2026-11-03 | diff |

Rubric: [code-standards.md](code-standards.md). Process: the `code-review-ledger` skill.

Findings from the `code-reviewer` agent, with Ken's verdict on each one. Only the skill writes this file. A finding keeps its ID for good.

Three groups, by what is left to do:

- **Open**: still needs work. Statuses proposed, accepted, deferred.
- **Fixed, waiting for review**: the fix is in, and the next review checks it is gone. Status fixed. The review moves it to Closed as verified, or back to Open as accepted if it is still there.
- **Closed**: nothing left to do, kept so it is not raised again. Statuses verified, rejected, accepted-risk, superseded. Each has a row here, and its details are in [review-findings-closed.md](review-findings-closed.md). Prefixes: `SEC-` code security, `DEP-` dependency advisory, `ARCH-` boundary or dependency rule, `MOD-` modularity and size, `NAME-` naming, `CMT-` comments, `STD-` a proposed standard.

## Summary

### Open

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [MOD-043](#mod-043) | Low | deferred | tools/catalog/src has 20 files of three kinds | tools/catalog/src/check.rs:1 |
| [MOD-042](#mod-042) | Low | deferred | Prepare and Move are over the line | plugins/degoogle-gmail/ui/src/pages/prepare/Prepare.tsx:44 |
| [MOD-041](#mod-041) | Low | deferred | copy_pass is 136 lines | plugins/degoogle-gmail/backend/src/moving/copy/run.rs:41 |
| [ARCH-008](#arch-008) | Medium | deferred | The shell and core carry the Gmail plugin's guide wording | `ProposalCard.tsx:29` |
| [DEP-010](#dep-010) | Info | deferred | More packages behind their newest release, beyond DEP-007's list | `direct-outdated.txt` |
| [SEC-007](#sec-007) | Low | deferred | The app's backup and data-folder commands take raw paths from the webview | `data.rs:47` |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [TEST-004](#test-004) | Low | fixed | page_addresses drops a real page when a picture word is earlier on its line | crates/core/src/ai/tool_uses.rs:336 |
| [ERR-007](#err-007) | Low | fixed | The catalog model step returns a bare String error | tools/catalog/src/model_step.rs:35 |
| [CMT-012](#cmt-012) | Low | fixed | Five public functions in the catalog TUI have no comment | tools/catalog/src/tui/app.rs:74 |
| [MOD-044](#mod-044) | Medium | fixed | The catalog TUI's app.rs is 898 lines and holds four jobs | tools/catalog/src/tui/app.rs:1 |
| [SEC-041](#sec-041) | Low | fixed | The catalog model step runs in a temp folder with a name anyone can guess | tools/catalog/src/model_step.rs:138 |
| [DEP-011](#dep-011) | Low | fixed | async-executor 1.14.0 is yanked | Cargo.lock:236 |
| [UI-001](#ui-001) | Low | fixed | Raw shadows and radii in stylesheets | `Select.module.css:61` |
| [NAME-003](#name-003) | Low | fixed | Three words in the list have a second meaning in code | `watch.rs:50` |
| [NAME-002](#name-002) | Low | fixed | "Tool" means two different things in the assistant code | `proposal.rs:51` |
| [ERR-002](#err-002) | Medium | fixed | Library and storage text reaches the user as it is | `commands/mod.rs:30` |
| [ERR-001](#err-001) | Medium | fixed | A failed copy, send, or archive job shows no reason, and a failed copy can stick | `copy/run.rs:72` |
| [MOD-030](#mod-030) | Medium | fixed | The same status is worked out in several places, some from display text | `Copy.tsx:56` |
| [STD-004](#std-004) | Medium | fixed | The Overview shows fixed statuses, and a rule against that | `Overview.tsx:116` |
| [MOD-040](#mod-040) | Low | fixed | The test helper installed is copied five times in one crate | plugins/degoogle-gmail/backend/src/lib.rs:320 |
| [MOD-039](#mod-039) | Low | fixed | Long components that MOD-031 did not cover | plugins/degoogle-gmail/ui/src/pages/accounts/Accounts.tsx:37 |
| [NAME-004](#name-004) | Low | fixed | Ask has four meanings in the assistant code | crates/core/src/ai/chat.rs:118 |
| [CMT-010](#cmt-010) | Low | fixed | A comment sits on the wrong function, and three lines no longer hold | plugins/degoogle-gmail/backend/src/services/guide_proposal.rs:151 |
| [UI-004](#ui-004) | Low | fixed | The tool lists show nothing while they wait | apps/desktop/src/routes/settings/ToolServerRows.tsx:23 |
| [UI-003](#ui-003) | Low | fixed | A tool line says no tool fits when the server was not asked or did not answer | apps/desktop/src/routes/ToolUses.tsx:36 |
| [ERR-005](#err-005) | Low | fixed | Changing a line permission while its server is down erases the pick | crates/core/src/ai/tool_uses.rs:162 |
| [TEST-003](#test-003) | Medium | fixed | New limits and a UI rule have no test | crates/core/src/ai/proposal.rs:16 |
| [MOD-038](#mod-038) | Low | fixed | A shown proposal rebuilds the whole checklist on every poll, and Move polls each second with nothing running | crates/core/src/ai/chat.rs:355 |
| [MOD-037](#mod-037) | Medium | fixed | On the checklist is defined three times, and a service accepted from the watch cannot be moved | plugins/degoogle-gmail/backend/src/services/placement.rs:446 |
| [ERR-004](#err-004) | Medium | fixed | One failed mailbox check stops the watch for good | plugins/degoogle-gmail/backend/src/finish/watch.rs:282 |

### Closed

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [CMT-011](review-findings-closed.md#cmt-011) | Low | verified | public_https says it keeps the tool off this computer, and it does not | tools/catalog/src/checks.rs:146 |
| [ERR-006](review-findings-closed.md#err-006) | Low | verified | The catalog screens hide a read failure, and every spawn error says not installed | tools/catalog/src/tui/app.rs:124 |
| [STD-006](review-findings-closed.md#std-006) | Medium | verified | The catalog model step can read and write any file while it reads web pages | tools/catalog/src/tui/model.rs:7 |
| [UI-002](review-findings-closed.md#ui-002) | Low | verified | Inline styles with fixed values | `appState.tsx:90` |
| [SEC-040](review-findings-closed.md#sec-040) | Low | verified | The panel says nothing is sent while a search on Allow is on its way | apps/desktop/src/shell/panelNotes.ts:5 |
| [SEC-039](review-findings-closed.md#sec-039) | Low | verified | A line on Allow moves to another server tool when its pick is not listed | crates/core/src/ai/tool_uses.rs:114 |
| [SEC-038](review-findings-closed.md#sec-038) | Low | verified | Uninstall keeps Allow, while a reinstall says it asks each time | crates/core/src/lifecycle.rs:96 |
| [SEC-037](review-findings-closed.md#sec-037) | Low | verified | A restored backup brings Allow, so a service name goes to a restored server with no question | crates/core/src/data_folder/backup.rs:255 |
| [SEC-036](review-findings-closed.md#sec-036) | Low | verified | answer_tool_ask checks neither the plugin nor the assistant setting | crates/core/src/ai/proposal.rs:223 |
| [SEC-035](review-findings-closed.md#sec-035) | Medium | verified | A proposal waiting on Ask each time keeps the model it started with | crates/core/src/ai/proposal.rs:99 |
| [STD-005](review-findings-closed.md#std-005) | Low | verified | The advisory scans leave out fuzz/Cargo.lock, which resolves a different zip from the app | .claude/skills/code-review-ledger/SKILL.md:66 |
| [CMT-009](review-findings-closed.md#cmt-009) | Low | verified | Comments that no longer hold | `tell.rs:215` |
| [CMT-008](review-findings-closed.md#cmt-008) | Low | verified | Public functions with no one-line comment | `structure.txt` |
| [MOD-032](review-findings-closed.md#mod-032) | Low | verified | Three backend functions hold several jobs | `copy/run.rs:19` |
| [ARCH-004](review-findings-closed.md#arch-004) | Low | verified | Journey rules are back in the shell's Gmail commands and start-up | `prepare.rs:157` |
| [MOD-036](review-findings-closed.md#mod-036) | Low | verified | The plugin's most-changed file is mostly migrations and re-exports | `lib.rs:122` |
| [MOD-035](review-findings-closed.md#mod-035) | Low | verified | Moving between parts is written by hand in seven places, in two forms | `Overview.tsx:26` |
| [MOD-033](review-findings-closed.md#mod-033) | Low | verified | Unused types, a state nothing writes, and an unused dependency | `jobs.rs:8` |
| [MOD-029](review-findings-closed.md#mod-029) | Medium | verified | Checklist order scans the list inside a sort, and runs every second | `placement.rs:223` |
| [TEST-002](review-findings-closed.md#test-002) | Medium | verified | UI logic has no test, and the test command covers only the ui-kit | `package.json:12` |
| [TEST-001](review-findings-closed.md#test-001) | Medium | verified | Limits and fixes with no test | `chat.rs:28` |
| [ERR-003](review-findings-closed.md#err-003) | Low | verified | Public archive functions return a bare String | `archive.rs:80` |
| [MOD-034](review-findings-closed.md#mod-034) | Low | verified | Opening the picked archive is written six times | `takeout.rs:211` |
| [MOD-028](review-findings-closed.md#mod-028) | Medium | verified | The archive walk is written three times, and the tgz copy lost its progress | `archive.rs:120` |
| [MOD-031](review-findings-closed.md#mod-031) | Medium | verified | Page components hold their state, rules, and every branch in one body | `Checklist.tsx:23` |
| [SEC-021](review-findings-closed.md#sec-021) | Medium | verified | A Takeout read keeps every distinct header value, and re-copies the sets every 32 messages | `mail_pass.rs:81` |
| [SEC-023](review-findings-closed.md#sec-023) | High | verified | A restored backup decides where the keychain's mail passwords go, and the watch sends one with no click | `imap.rs:71` |
| [SEC-024](review-findings-closed.md#sec-024) | Medium | verified | A paused job in a backup runs on Resume, with restored paths and recipients, and skips the send confirmation | `jobs.rs:274` |
| [SEC-026](review-findings-closed.md#sec-026) | Medium | verified | The service scan has no limit on rows, and rewrites all of them every 32 messages | `scan.rs:160` |
| [SEC-027](review-findings-closed.md#sec-027) | Medium | verified | The mailbox watch holds every INBOX header block in memory, unattended | `imap.rs:287` |
| [SEC-028](review-findings-closed.md#sec-028) | Medium | verified | Service names go into the Markdown table unescaped | `export.rs:185` |
| [SEC-029](review-findings-closed.md#sec-029) | Medium | verified | The sender topic sends a stranger's name to the model with no length limit | `assistant.rs:107` |
| [SEC-030](review-findings-closed.md#sec-030) | Low | verified | A draft sends mail-derived text and earlier model output as the user's own words | `actions.rs:133` |
| [SEC-031](review-findings-closed.md#sec-031) | Low | verified | A restored Ollama address gets questions and topic data with no new consent | `panel.rs:101` |
| [SEC-032](review-findings-closed.md#sec-032) | Low | verified | Saved mail files use default permissions, and a failed save leaves its part | `files.rs:71` |
| [SEC-033](review-findings-closed.md#sec-033) | Low | verified | HTTP clients follow a system proxy, including for this computer | `net.rs:25` |
| [SEC-034](review-findings-closed.md#sec-034) | Low | verified | The panel leaves the tool out when the model is not local | `AssistantPanel.tsx:272` |
| [CMT-004](review-findings-closed.md#cmt-004) | Low | verified | Working functions in the assistant files have no one-line comment | `Shell.tsx:169` |
| [CMT-007](review-findings-closed.md#cmt-007) | Low | verified | Working functions in files in this change have no one-line comment | `guide.rs:67` |
| [SEC-025](review-findings-closed.md#sec-025) | Low | accepted-risk | The runner program is never checked after its first unpack, and a chosen data folder brings its own | `models.rs:386` |
| [SEC-020](review-findings-closed.md#sec-020) | High | verified | A restored backup decides where the keychain's cloud key goes | `cloud.rs:271` |
| [SEC-022](review-findings-closed.md#sec-022) | Low | verified | The mark that keeps local messages from a cloud service can be cleared on a move back | `chat.rs:412` |
| [MOD-020](review-findings-closed.md#mod-020) | Info | verified | The https scheme check is repeated in one file | `guide_proposal.rs:168` |
| [MOD-021](review-findings-closed.md#mod-021) | Low | verified | chat.rs keeps the assistant's shared types above its logic | `chat.rs:25` |
| [MOD-022](review-findings-closed.md#mod-022) | Low | verified | The Gmail UI has a file named constants.ts, holding a third hand copy of the tool ids | `constants.ts` |
| [MOD-023](review-findings-closed.md#mod-023) | Low | verified | The no-redirect HTTP client is written by hand at each call | `chat.rs:274` |
| [MOD-024](review-findings-closed.md#mod-024) | Low | verified | A proposal's state is three fields reset in three places, and starting a question is written three times | `proposal.rs:70` |
| [MOD-025](review-findings-closed.md#mod-025) | Info | verified | read_with and save_with are test seams with no test | `guide_proposal.rs:253` |
| [MOD-026](review-findings-closed.md#mod-026) | Low | verified | "A blank label becomes the address" is written three times | `guide_proposal.rs:321` |
| [MOD-027](review-findings-closed.md#mod-027) | Low | verified | apps/desktop/src/routes is past the CS-FOLDER line, with a Settings group in it | `routes/` |
| [STD-003](review-findings-closed.md#std-003) | Low | verified | Add a rule that text from mail reaching a model is marked as data | `guide_proposal.rs:125` |
| [CMT-006](review-findings-closed.md#cmt-006) | Info | verified | Two cloud helpers have no one-line comment | `cloud.rs:45` |
| [SEC-019](review-findings-closed.md#sec-019) | Medium | verified | A cloud key could go over plain http on a private network | `cloud.rs:111` |
| [SEC-002](review-findings-closed.md#sec-002) | Medium | verified | Archive entries, lines, and messages are read into memory with no size cap | `contacts.rs` |
| [SEC-009](review-findings-closed.md#sec-009) | Medium | verified | A .tgz member's long name or PAX block has no size cap | `tar_records.rs` |
| [SEC-015](review-findings-closed.md#sec-015) | Low | verified | One vCard can hold unlimited addresses, and the duplicate check is quadratic | `contacts.rs` |
| [SEC-016](review-findings-closed.md#sec-016) | Low | verified | IMAP limits trust the server's stated size, or apply after the data is in memory | `pass.rs` |
| [SEC-017](review-findings-closed.md#sec-017) | Low | verified | A Date header's zone can put a quote into the APPEND command | `mbox.rs` |
| [SEC-010](review-findings-closed.md#sec-010) | Medium | verified | The panel can say "Nothing is sent anywhere" while the question goes to Ollama | `panel.rs:80` |
| [MOD-014](review-findings-closed.md#mod-014) | Medium | verified | The runner's process code sits in the download file, and a starting model holds a lock | `runner.rs:46` |
| [SEC-011](review-findings-closed.md#sec-011) | Low | verified | The runner takes requests from anything that can reach its loopback port | `fetch.rs:219` |
| [SEC-012](review-findings-closed.md#sec-012) | Low | verified | Chat sends to the saved address without checking it again | `chat.rs:146` |
| [SEC-014](review-findings-closed.md#sec-014) | Low | verified | Three assistant commands do not check the plugin is installed and on | `chat.rs:236` |
| [MOD-018](review-findings-closed.md#mod-018) | Low | verified | Core's integration tests repeat the sample plugin and the stand-in server | `tests/stand_ins/mod.rs` |
| [NAME-001](review-findings-closed.md#name-001) | Low | verified | A test-data function is named for a spec row | `scenarios.rs:287` |
| [CMT-005](review-findings-closed.md#cmt-005) | Low | verified | New assistant functions have no one-line comment | `tools.rs:28` |
| [SEC-008](review-findings-closed.md#sec-008) | Medium | verified | A chat reply has no total size limit | `chat.rs:167` |
| [SEC-013](review-findings-closed.md#sec-013) | Low | verified | Conversations travel in plain http on the local network | `assistant.rs:88` |
| [SEC-018](review-findings-closed.md#sec-018) | Low | accepted-risk | A tool server's JSON reply has no size limit | `tool_server.rs:126` |
| [ARCH-007](review-findings-closed.md#arch-007) | Low | verified | Starting the watch again still decides in the shell | `finish.rs:64` |
| [MOD-015](review-findings-closed.md#mod-015) | Low | verified | jobs.rs keeps its own copy of opening a plugin's database | `jobs.rs:377` |
| [MOD-016](review-findings-closed.md#mod-016) | Low | verified | Pieces of the job list are kept in feature modules | `models.rs:23` |
| [CMT-003](review-findings-closed.md#cmt-003) | Low | verified | Comments that no longer hold, and a field no screen reads | `settings.rs:50` |
| [MOD-012](review-findings-closed.md#mod-012) | Medium | verified | Small UI pieces are copied, or kept inside one page | `Shell.tsx:166` |
| [MOD-017](review-findings-closed.md#mod-017) | Low | verified | The Gmail UI has a second size format | `format.ts:12` |
| [MOD-019](review-findings-closed.md#mod-019) | Low | verified | The test-data plugin folder is past the CS-FOLDER line | `degoogle_gmail/` |
| [MOD-013](review-findings-closed.md#mod-013) | Low | verified | Mixed folders are past the CS-FOLDER line | `crates/core/src` |
| [SEC-004](review-findings-closed.md#sec-004) | High | verified | A crafted backup can put a program in the runner folder, and the next launch starts it | `backup.rs:213` |
| [ARCH-005](review-findings-closed.md#arch-005) | Medium | verified | The test-data CLI's GreenMail command, scenario list, and `pnpm try` name Gmail | `main.rs:120` |
| [ARCH-006](review-findings-closed.md#arch-006) | Medium | verified | Plugin tests write their own mailboxes and open no fixture file | `lib.rs:532` |
| [MOD-008](review-findings-closed.md#mod-008) | Medium | verified | mbox.rs and copy.rs are above 600 lines without their tests | `mail/mbox.rs`, `moving/copy.rs` |
| [MOD-009](review-findings-closed.md#mod-009) | Medium | verified | The two mail sources repeat their passes and their stored summary | `takeout/mail_pass.rs` |
| [MOD-005](review-findings-closed.md#mod-005) | Medium | verified | Four Rust files are above 600 lines without their tests | `services/scan.rs`, `moving.rs` |
| [SEC-005](review-findings-closed.md#sec-005) | Medium | verified | The backup limit counts compressed bytes, so a small backup can unpack without limit | `backup.rs:172` |
| [SEC-006](review-findings-closed.md#sec-006) | Medium | verified | A .tgz Takeout has no limit on how many entries are listed | `archive.rs:457` |
| [MOD-011](review-findings-closed.md#mod-011) | Medium | verified | Core copies small pieces, or keeps a shared one in a feature module | `models.rs:235` |
| [MOD-010](review-findings-closed.md#mod-010) | Medium | verified | The busy and error wrapper is written 30 times across the UI | `Accounts.tsx:155` |
| [MOD-003](review-findings-closed.md#mod-003) | Medium | verified | The polling loop and error-text code are repeated across the UI | `TellContacts.tsx:53` |
| [MOD-007](review-findings-closed.md#mod-007) | Medium | verified | Three copies of the web-address rule and of `counted` | `catalog.rs:374` |
| [CMT-001](review-findings-closed.md#cmt-001) | Low | verified | Comments and one permission line say things that are no longer true | `manifest.toml:26` |
| [DEP-008](review-findings-closed.md#dep-008) | Low | accepted-risk | crypto-bigint 0.5.5 has a timing advisory, with no fix on the age path | `RUSTSEC-2026-0387` |
| [DEP-009](review-findings-closed.md#dep-009) | Low | accepted-risk | basic-toml is unmaintained, through age's translation macros | `RUSTSEC-2026-0374` |
| [CMT-002](review-findings-closed.md#cmt-002) | Info | superseded | Many functions have no one-line comment | `jobs.rs` |
| [SEC-001](review-findings-closed.md#sec-001) | High | verified | A non-ASCII Date or Subject header panics the scan and stops every job | `scan.rs:802` |
| [SEC-003](review-findings-closed.md#sec-003) | Low | verified | The checklist export writes to a path from the webview, outside save targets | `commands.rs:799` |
| [DEP-001](review-findings-closed.md#dep-001) | High | verified | quick-xml 0.38.4 has two advisories, one reachable from a filter file | `Cargo.toml:45` |
| [DEP-002](review-findings-closed.md#dep-002) | High | verified | zip 2.6.1 has six advisories, none reachable by how the app reads archives | `Cargo.toml:35` |
| [ARCH-001](review-findings-closed.md#arch-001) | High | verified | The Gmail plugin UI depends on Tauri plugin packages directly | `package.json:18` |
| [ARCH-002](review-findings-closed.md#arch-002) | Medium | verified | The shell's commands.rs holds Gmail workflow logic | `commands.rs:251` |
| [ARCH-003](review-findings-closed.md#arch-003) | Medium | verified | The test-data CLI's archive command is Gmail-only | `main.rs:16` |
| [MOD-001](review-findings-closed.md#mod-001) | Medium | verified | commands.rs is 850 lines, and one plugin command touches four hand-edited files | `commands.rs` |
| [MOD-002](review-findings-closed.md#mod-002) | Medium | verified | The multi-part archive finder is copied between core and the plugin | `files.rs:292` |
| [MOD-004](review-findings-closed.md#mod-004) | Medium | verified | Accounts.tsx is 1146 lines and Move.tsx is 761 | `Accounts.tsx`, `Move.tsx` |
| [MOD-006](review-findings-closed.md#mod-006) | Medium | verified | The part-page breadcrumb and title are copied, and Move borrows Prepare's stylesheet | `Prepare.tsx:195` |
| [DEP-003](review-findings-closed.md#dep-003) | High | accepted-risk | block-buffer 0.10.4 can corrupt its cursor after a caught panic, with no fix on Tauri 2 | `GHSA-qwgh-2vcv-g2f7` |
| [DEP-004](review-findings-closed.md#dep-004) | Low | accepted-risk | glib 0.18.5 is marked unsound | `RUSTSEC-2024-0429` |
| [DEP-005](review-findings-closed.md#dep-005) | Low | accepted-risk | paste and proc-macro-error are unmaintained build-time macros | `RUSTSEC-2024-0436` |
| [DEP-006](review-findings-closed.md#dep-006) | Low | accepted-risk | zbus_names, zvariant, and zvariant_derive are unmaintained, on the keychain path | `RUSTSEC-2026-0371` |
| [DEP-007](review-findings-closed.md#dep-007) | Info | accepted-risk | Direct dependencies behind their newest release, with no advisory | `direct-outdated.py` |
| [STD-001](review-findings-closed.md#std-001) | Info | verified | Look at grouping a folder with more than 10 code files | `docs/workflow/code-standards.md` |
| [STD-002](review-findings-closed.md#std-002) | Info | verified | Exempt tests, plain getters, and one-line trait methods from CS-CMT | `docs/workflow/code-standards.md` |

## Open

### MOD-043

**tools/catalog/src has 20 files of three kinds**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FOLDER |
| Found | 2026-11-03 at c2975d1 |
| Evidence | 20 direct code files. check.rs next to checks.rs is a real trap for a reader. |
| Why it matters | A reader cannot tell a command from shared plumbing. |
| Suggestion | Group the commands in a commands folder. |
| Decision | Defer, 2026-11-03: do when those files next change. |

### MOD-042

**Prepare and Move are over the line**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Found | 2026-11-03 at c2975d1 |
| Evidence | Prepare.tsx:44-208 is 165 lines, and Move.tsx:29-141 is 113. |
| Why it matters | Prepare holds loading, polling, five handlers, and the render. |
| Suggestion | Split Prepare by its sections, and move status logic into a pure helper. |
| Decision | Defer, 2026-11-03: do when those files next change. |

### MOD-041

**copy_pass is 136 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Found | 2026-11-03 at c2975d1 |
| Evidence | run.rs:41-176 holds setup, a save closure, a 50-line copy_one closure, two source arms, and the finish. The ? at :142, :147, :161, and :164 skips a best-effort sign out. |
| Why it matters | A reader has to hold every closure capture at once. |
| Suggestion | Move copy_one into a small struct with a method for a message and one for a checkpoint. |
| Decision | Defer, 2026-11-03: do when those files next change. |

### ARCH-008

**The shell and core carry the Gmail plugin's guide wording**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Medium |
| Confidence | High |
| Rule | project-structure.md, apps/desktop and crates/core |
| Note | Reviewed 2026-11-03 at 14fa2e9, deep: evidence moved to panelNotes.ts:5 and ProposalCard.tsx:70-71. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `ProposalCard.tsx:29` names `gm-accounts-ai` and GM-29, and the file has fixed plugin text at `:40`, `:87`, `:95`, `:105`, and `:113-114`. `proposal.rs:164` says "Confirm that this replaces your guide." `tool_server.rs:22` has `DEFAULT_TOOL_TEXT` about changing the email address. `AssistantPanel.tsx:264` falls back to "Ask about this move". `ToolServerRows.tsx:88` says "such as Find a guide". |
| Why it matters | A second plugin that uses proposals would show "Save as my guide", or the shell and core would need per-plugin branches. The rest of the panel already takes its words from the plugin. |
| Suggestion | Have the plugin supply the proposal's wording in `AssistantProposal`, the default tool text from the plugin or manifest, and a generic panel fallback. |
| Decision | Defer, 2026-11-02. |

### DEP-010

**More packages behind their newest release, beyond DEP-007's list**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Info |
| Confidence | High |
| Rule | SEC-DEP |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `direct-outdated.txt`: quick-xml 0.41.0 to 0.42.0, zip 9.1.3 to 9.2.2, psl 2.1.245 to 2.1.246, sha2 0.10.9 to 0.11.1. `pnpm-outdated.json`: @tauri-apps/plugin-dialog and lucide-react. None has an advisory. |
| Why it matters | No fix asked for. quick-xml and zip parse untrusted archives, and both had advisories before. |
| Suggestion | None required. Take them at the next dependency pass. |
| Decision | Defer to the next dependency pass, 2026-11-02. |

### SEC-007

**The app's backup and data-folder commands take raw paths from the webview**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-PATH |
| Found | 2026-10-31 at f7e848e |
| Evidence | `apps/desktop/src-tauri/src/commands/data.rs:35`, `:47`, `:60`, and `:86` pass `Path::new(&path)` to core. `Core::back_up` writes `<path>.part` and renames it. No `innerHTML` sink exists, and the CSP allows no inline script. |
| Why it matters | A script-injection bug in the UI would become a file write. No such bug exists today. |
| Suggestion | Open these dialogs from Rust when SEC-003's later step is done. |
| Decision | Deferred, to go with the later step of SEC-003, 2026-10-31. |

## Fixed, waiting for review

### TEST-004

**page_addresses drops a real page when a picture word is earlier on its line**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-TEST |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. |
| Found | 2026-11-03 |
| Evidence | `label` gathers every word on the line since the last address (`tool_uses.rs:336`), and `:341` tests `label.contains(name)` for each of `PICTURE_LABELS` (`:317`). In `{"title": "Change profile image", "url": "https://help.x.test/p"}` the help page is dropped. "logout" and "logon" contain "logo". The test at `:415-434` puts its JSON picture field right before the address, so it never has a title. |
| Why it matters | Find takes its 3 pages from this list, so a dropped help page is one fewer useful read. |
| Suggestion | Match only the label right before the address, as the decision of 2026-11-03 says, and add a test with a one-line JSON result whose title says image or logout. |
| Decision | Accept, fix now, 2026-11-03. |

### ERR-007

**The catalog model step returns a bare String error**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. |
| Found | 2026-11-03 |
| Evidence | `ModelStep::ask` (`model_step.rs:35`) and `ClaudeCode::ask` (`:137`) are public and return `std::result::Result<String, String>`. `run_batch` wraps the error at `:97` with `.map_err(CatalogError::new)`. |
| Why it matters | A second error type sits beside `CatalogError` across a public function. |
| Suggestion | Return the crate's `Result<String>` from `ask`, and drop the `map_err` at `:97`. |
| Decision | Accept, fix now, 2026-11-03. |

### CMT-012

**Five public functions in the catalog TUI have no comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. |
| Found | 2026-11-03 |
| Evidence | No doc comment on `Picker::open` (tui/app.rs:74), `App::new` (tui/app.rs:197, which also runs `refresh`), `screen` (tui/draw.rs:58), `Move::from_key` (tui/scroll.rs:20), or `Scroll::go` (tui/scroll.rs:55). `open` also skips dotfiles, puts folders first, and filters on mail endings. |
| Why it matters | A reader cannot tell what these do from the name, especially `open` and `go`. |
| Suggestion | Add a one-line comment to each. |
| Decision | Accept, fix now, 2026-11-03. |

### MOD-044

**The catalog TUI's app.rs is 898 lines and holds four jobs**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-SIZE |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. |
| Found | 2026-11-03 |
| Evidence | `tools/catalog/src/tui/app.rs` is 898 lines, over the 600 flag. It holds the file picker (`:61-117`, `picker_key` at `:847-882`), the mouse (`:525-592`), the model and apply steps (`:418-481`), and the screen state with its keys. `tools/catalog/tests/tui.rs` tests it through `App::new`. |
| Why it matters | A change to the picker, the mouse, or the work steps means reading the whole file. |
| Suggestion | Move the picker to `picker.rs` and the mouse to `mouse.rs`, each as its own `impl App` block, since `picker_key` changes `App`. Keep the state and keys in `app.rs`. |
| Decision | Accept, fix now, 2026-11-03. |

### SEC-041

**The catalog model step runs in a temp folder with a name anyone can guess**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-MODEL |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. |
| Found | 2026-11-03 |
| Evidence | `model_step.rs:138-141` builds `temp_dir().join(format!("dealphabet-catalog-{}", std::process::id()))` and calls `fs::create_dir_all`, which accepts a folder that already exists, with no owner check and no mode. `:151` calls only `remove_dir`, which does nothing on a folder that holds files. threat-model.md:43 says the model runs in an empty folder. |
| Why it matters | Another account on the computer can make that folder first and put a `CLAUDE.md` in it. Whether `--setting-sources ""` stops `claude` reading it is not settled. The model holds only web search and web fetch, so the reach is small. |
| Suggestion | Make the folder with `tempfile::tempdir()`, which gives a unique folder only this account can open, or use `create_dir` and fail when it exists. Check once whether `claude` reads a `CLAUDE.md` there. |
| Decision | Accept, fix now, 2026-11-03. |

### DEP-011

**async-executor 1.14.0 is yanked**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | SEC-DEP |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. |
| Found | 2026-11-03 |
| Evidence | `cargo deny check advisories` gives `warning[yanked]` for async-executor 1.14.0, and `Cargo.lock:236-237` pins it. It comes in through zbus 5.19.0, by secret-service 5.2.0, zbus-secret-service-keyring-store 1.0.1, and keyring 4.2.0 to dealphabet-core, and by tauri-plugin-opener 2.7.2 to dealphabet-desktop. It has no RustSec advisory. |
| Why it matters | A yanked version is one its author withdrew, usually for a defect, and this one sits on the keychain path. |
| Suggestion | Run `cargo update -p async-executor`, then scan again. If no other version resolves, accept the risk and say why. |
| Decision | Accept, fix now, 2026-11-03. |

### UI-001

**Raw shadows and radii in stylesheets**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed: `--shadow-menu`, radius tokens, and 50% for circles. Reviewed 2026-11-03 at 14fa2e9, deep: still there. ServiceGuide.module.css:36 has border-radius 999px. Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Select.module.css:61`, `ChecklistControls.module.css:131`, and raw radii in `GuideEditor`, `TellContacts`, `ServiceGuide`, `MoveSteps`, `Guide`, and others. `design-system.md:60` says no raw radius or shadow. |
| Why it matters | Those corners ignore the user's Corners choice. |
| Suggestion | Add `--shadow-menu`, and use the radius tokens. |
| Decision | Accept, fix now, 2026-11-03. |

### NAME-003

**Three words in the list have a second meaning in code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-NAME |
| Note | Fixed: `WatchSender`, `mail_is_from_gmail`, and "cloud service" as a fixed phrase. Reviewed 2026-11-03 at 14fa2e9, deep: still there. was_source, mail source, and Proposals for watch senders remain. Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `watch.rs:50` `Proposal`, `gmail_imap.rs:54`, `:63`, `:191` source, `commands::app::cloud_service` and `cloud.rs:87`. |
| Why it matters | `FinishWatch.tsx:3` imports a `Proposal` that is not the word list's proposal. |
| Suggestion | `WatchSender` and `mail_origin`, and `cloud_model`, or an exception in the list. |
| Decision | Accept, fix now, 2026-11-03. |

### NAME-002

**"Tool" means two different things in the assistant code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed: a plugin's kind is an action, and `ai/tools.rs` is `ai/actions.rs`. The table `declined_ai_tool` keeps its name, since a released migration may not change. Fixed 2026-11-02 before the commit of chunk 12b. 2026-11-02: code is renamed, but `lib.rs:411` and `:422` keep `_tool_id` for an action, and comments at `assistant.rs:1` and `proposal.rs:44` still say tool. Fixed the remaining names and comments. Fixed 2026-11-02 after fa95b45. 2026-11-02: the old word remains at `permissionLines.ts:15`, `:68`, `commands/app.rs:213`, `project-structure.md:35`, `:82`, and `architecture.md:62`, `:66`, `:178`. Fixed the remaining words in code and docs. Reviewed 2026-11-03 at 14fa2e9, deep: still there. Old word in commands/assistant.rs:47, :79, ai/types.rs:86. Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | In `proposal.rs`, `tool_id` and `require_tool` (`:51`) mean a plugin's assistant tool. `ToolCall`, `tool_call` (`:62`), `tool_text`, and `ProposalState.tool` mean the user's server tool. `assistant_read_proposal` takes both `tool_id` and `tool_text` (`plugin-api/src/lib.rs:109-112`). |
| Why it matters | A reader works out from context which one a name means, in code that decides what is sent where. |
| Suggestion | Keep "tool" for the user's server and name the plugin's kind "action" or "helper tool", or the reverse. |
| Decision | Accept, fix now, 2026-11-03. |

| ID | Severity | Status | fixed | Where |
| --- | --- | --- | --- | --- |

### ERR-002

**Library and storage text reaches the user as it is**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in ca4e2b4. Reviewed 2026-11-03 at 14fa2e9, deep: still there. tell.rs:411 passes lettre text, and placement.rs:392 shows no service. Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `commands/mod.rs:30-35` turns any `Display` into the message. `plugin-api/src/error.rs:17-22`, `core/src/error.rs:5-12`, and `imap.rs:106` give library text. `run.rs:231-238` has plain sentences on the copy path only. `tell.rs:370`, `:377-380`, and `jobs.rs:190` pass raw text. |
| Why it matters | A mistyped server shows a resolver error with nothing to do next. |
| Suggestion | One mapping from `ImapError` to a sentence on all paths. A plain sentence in `CommandError` for storage and IO errors. |
| Decision | Accept, fix now, 2026-11-03. |

### ERR-001

**A failed copy, send, or archive job shows no reason, and a failed copy can stick**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in ca4e2b4, with a test. Reviewed 2026-11-03 at 14fa2e9, deep: still there. A failure at moving/copy/run.rs:40-44 leaves folders Pending with no reason. Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Shell.tsx:140` shows only running and paused jobs. In `copy/run.rs`, after `set_states(..Copying)` at `:72`, `?` exits at `:145`, `:154`, `:161`, `:177`, and `:180` skip `fail_all`. `view.rs:168-192` sets an empty message. `tell.rs:182-202`, `watch.rs:100-103`, and `takeout.rs:175` drop the job's message. |
| Why it matters | A removed drive leaves folders on Copying with no reason. Picking a non-Takeout file on Finish looks as if nothing happened. |
| Suggestion | Add the failed job's message to `CopyView`, `Tell`, `Watch`, and the extras status. Turn any copy error into `fail_all`. |
| Decision | Accept, fix now, 2026-11-03. |

### MOD-030

**The same status is worked out in several places, some from display text**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 386110e, with `CopyPhase` and one rule for who is still to tell. Reviewed 2026-11-03 at 14fa2e9, deep: still there. Overview.tsx:179 compares display text, and Still to tell is written twice. Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | Copy state: `view.rs:173-183`, `Copy.tsx:38-48`, `Move.tsx:324-334`. `Copy.tsx:56-67` branches on a pill's text, and `Move.tsx:315` tests `note.startsWith("Ready.")`. "Still to tell" is at `TellContacts.tsx:34`, `:134`, `:382`, `:428`, and `tell.rs:322`, `:348`. |
| Why it matters | A new state or a change of words needs every copy changed by hand. |
| Suggestion | Return the phase and pending count from the backend, and map a phase to words in one function. |
| Decision | Accept, fix now, 2026-11-03. |

### STD-004

**The Overview shows fixed statuses, and a rule against that**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium: a frame could intend this |
| Rule | Proposed |
| Note | Fixed in bdeffe9, and CS-STATUS is added. Reviewed 2026-11-03 at 14fa2e9, deep: still there. Overview.tsx:228-229 and MoveCheck.tsx:44-48 still do not read the state. Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Overview.tsx:116` counts only Prepare and Finish, `:135` prints "of 4 parts done", `:230` fixes Accounts at Not started, and `:203` shows "After an import" for an IMAP copy. |
| Why it matters | At the end of the journey the Overview says 2 of 4 parts done and Accounts not started. |
| Suggestion | Add "A status on a screen comes from the state it names, and a placeholder has a comment and a chunk." Compute the Accounts and Move parts. |
| Decision | Accept, fix now, 2026-11-03. |

### MOD-040

**The test helper installed is copied five times in one crate**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | fn installed at lib.rs:320, guide.rs:377, placement.rs:539, checklist.rs:216, export.rs:320. |
| Why it matters | A change to how a test opens core means five edits. |
| Suggestion | One shared cfg(test) helper beside fixture. |
| Decision | Accept, fix now, 2026-11-03. |

### MOD-039

**Long components that MOD-031 did not cover**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | Accounts.tsx:37 is 199 lines, MoveItemStep.tsx:41 is 151, MoveCheck.tsx:13 is 134. |
| Why it matters | Actions hide the page, and each step repeats its markup. |
| Suggestion | Move Accounts actions into a hook, and split the two move components. |
| Decision | Accept, fix now, 2026-11-03. |

### NAME-004

**Ask has four meanings in the assistant code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | Ask (chat.rs:118), ProposalAsk (assistant.rs:31), ToolAsk and asking (types.rs:56, :65), PlannedTool.ask and ToolPermission::Ask. |
| Why it matters | A reader works out from context which is meant, in code that decides what is sent where. |
| Suggestion | Name the request ModelRequest, and add a line to the word list. |
| Decision | Accept, fix now, 2026-11-03. |

### CMT-010

**A comment sits on the wrong function, and three lines no longer hold**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | guide_proposal.rs:151 sits above broken_step. :1-2 and :78 say nothing else goes to the assistant, while proposal.rs:143-146 adds search and page text. docs/app/project-structure.md:83 is out of date. |
| Why it matters | A wrong line about what a model receives misleads the next reader. |
| Suggestion | Move the comment and reword the lines. |
| Decision | Accept, fix now, 2026-11-03. |

### UI-004

**The tool lists show nothing while they wait**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | ToolServerRows.tsx:23 and ToolUses.tsx:51 render only an empty ErrorLine until the first reply, and tool_server.rs:24 allows 10 seconds per step per server. |
| Why it matters | With a server down the section stays blank for 20 seconds or more. |
| Suggestion | Show a short waiting line while the list is null. |
| Decision | Accept, fix now, 2026-11-03. |

### UI-003

**A tool line says no tool fits when the server was not asked or did not answer**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATUS |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | tool_server.rs:203-207 gives an empty list with the assistant off and for a server that does not answer. tool_uses.rs:272-275 reports NotAllowed for a server that is down. |
| Why it matters | The status names the wrong state and sends the user to the wrong place. |
| Suggestion | Carry not answering and assistant off as their own states. |
| Decision | Accept, fix now, 2026-11-03. |

### ERR-005

**Changing a line permission while its server is down erases the pick**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATE |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | tool_uses.rs:115-116 drops a saved pick that is not listed, ToolUses.tsx:93 sends null, and :162 overwrites server and tool. |
| Why it matters | A briefly down server plus one change loses the user choice. |
| Suggestion | Keep the saved pick when only the permission changed. |
| Decision | Accept, fix now, 2026-11-03. |

### TEST-003

**New limits and a UI rule have no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | MAX_SECTIONS, MAX_ITEMS, MAX_PROMPT_DOMAINS (guide_proposal.rs), and MAX_SEARCH_CHARS, MAX_PAGE_CHARS (proposal.rs) have no test. usesNote and hostOf are logic inside ToolUses.tsx. |
| Why it matters | These limits bound model output and outside text. |
| Suggestion | One small test per limit, and move the line functions to a tested file. |
| Decision | Accept, fix now, 2026-11-03. |

### MOD-038

**A shown proposal rebuilds the whole checklist on every poll, and Move polls each second with nothing running**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-LIST |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | chat_state runs read_proposal on every poll (chat.rs:353-355), and guide_row calls scan::status then .find (guide_proposal.rs:66). Move.tsx:35 and Prepare.tsx:74 poll at a fixed 1000ms. Downgraded by verify: no user-visible slowdown shown. |
| Why it matters | Work is repeated while nothing changes, the pattern MOD-029 stopped elsewhere. |
| Suggestion | Build guide_row on scan::visible_row, and poll fast only while a job runs. |
| Decision | Accept, fix now, 2026-11-03. |

### MOD-037

**On the checklist is defined three times, and a service accepted from the watch cannot be moved**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | scan.rs:322-345 and checklist.rs:174-200 count scanned, accepted, and added rows. placement.rs:446-460 leaves out accepted rows, and require_service and require_in use it. |
| Why it matters | Moving an accepted service fails with raw text naming no service. |
| Suggestion | Have read_bare and require_visible use scan::visible_orgs, and keep the count rule in one place. |
| Decision | Accept, fix now, 2026-11-03. |

### ERR-004

**One failed mailbox check stops the watch for good**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | save_check is the only writer of watch_state.problem (watch.rs:282, :287). view (:96-102) turns a stored problem into Takeout mode, should_check (:136-139) goes false, and run returns at :248-250 before it signs in, so nothing clears it. FinishWatch.tsx:45 hides Check now. |
| Why it matters | One start with no network ends mailbox watching permanently. |
| Suggestion | Keep trying while the problem is unreachable, clear refused when the sign-in changes, and keep Check now. Test that a later good check clears it. |
| Decision | Accept, fix now, 2026-11-03. |

