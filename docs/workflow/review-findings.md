# Review findings

Last reviewed: 4c38bdf on 2026-11-02, full, plus uncommitted changes.
Deep reviewed: 4c38bdf on 2026-11-02.
Deferred: 1 times, last at 503c81f on 2026-11-03.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

None.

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
| [DEP-010](#dep-010) | Info | deferred | More packages behind their newest release, beyond DEP-007's list | `direct-outdated.txt` |
| [ARCH-008](#arch-008) | Medium | deferred | The shell and core carry the Gmail plugin's guide wording | `ProposalCard.tsx:29` |
| [SEC-007](#sec-007) | Low | deferred | The app's backup and data-folder commands take raw paths from the webview | `data.rs:47` |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [MOD-031](#mod-031) | Medium | fixed | Page components hold their state, rules, and every branch in one body | `Checklist.tsx:23` |
| [ERR-001](#err-001) | Medium | fixed | A failed copy, send, or archive job shows no reason, and a failed copy can stick | `copy/run.rs:72` |
| [ERR-002](#err-002) | Medium | fixed | Library and storage text reaches the user as it is | `commands/mod.rs:30` |
| [MOD-028](#mod-028) | Medium | fixed | The archive walk is written three times, and the tgz copy lost its progress | `archive.rs:120` |
| [MOD-034](#mod-034) | Low | fixed | Opening the picked archive is written six times | `takeout.rs:211` |
| [ERR-003](#err-003) | Low | fixed | Public archive functions return a bare String | `archive.rs:80` |
| [TEST-001](#test-001) | Medium | fixed | Limits and fixes with no test | `chat.rs:28` |
| [TEST-002](#test-002) | Medium | fixed | UI logic has no test, and the test command covers only the ui-kit | `package.json:12` |
| [MOD-029](#mod-029) | Medium | fixed | Checklist order scans the list inside a sort, and runs every second | `placement.rs:223` |
| [MOD-030](#mod-030) | Medium | fixed | The same status is worked out in several places, some from display text | `Copy.tsx:56` |
| [MOD-033](#mod-033) | Low | fixed | Unused types, a state nothing writes, and an unused dependency | `jobs.rs:8` |
| [MOD-035](#mod-035) | Low | fixed | Moving between parts is written by hand in seven places, in two forms | `Overview.tsx:26` |
| [MOD-036](#mod-036) | Low | fixed | The plugin's most-changed file is mostly migrations and re-exports | `lib.rs:122` |
| [ARCH-004](#arch-004) | Low | fixed | Journey rules are back in the shell's Gmail commands and start-up | `prepare.rs:157` |
| [MOD-032](#mod-032) | Low | fixed | Three backend functions hold several jobs | `copy/run.rs:19` |
| [STD-004](#std-004) | Medium | fixed | The Overview shows fixed statuses, and a rule against that | `Overview.tsx:116` |
| [NAME-002](#name-002) | Low | fixed | "Tool" means two different things in the assistant code | `proposal.rs:51` |
| [NAME-003](#name-003) | Low | fixed | Three words in the list have a second meaning in code | `watch.rs:50` |
| [CMT-008](#cmt-008) | Low | fixed | Public functions with no one-line comment | `structure.txt` |
| [CMT-009](#cmt-009) | Low | fixed | Comments that no longer hold | `tell.rs:215` |
| [UI-001](#ui-001) | Low | fixed | Raw shadows and radii in stylesheets | `Select.module.css:61` |
| [UI-002](#ui-002) | Low | fixed | Inline styles with fixed values | `appState.tsx:90` |

### Closed

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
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

### ARCH-008

**The shell and core carry the Gmail plugin's guide wording**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Medium |
| Confidence | High |
| Rule | project-structure.md, apps/desktop and crates/core |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `ProposalCard.tsx:29` names `gm-accounts-ai` and GM-29, and the file has fixed plugin text at `:40`, `:87`, `:95`, `:105`, and `:113-114`. `proposal.rs:164` says "Confirm that this replaces your guide." `tool_server.rs:22` has `DEFAULT_TOOL_TEXT` about changing the email address. `AssistantPanel.tsx:264` falls back to "Ask about this move". `ToolServerRows.tsx:88` says "such as Find a guide". |
| Why it matters | A second plugin that uses proposals would show "Save as my guide", or the shell and core would need per-plugin branches. The rest of the panel already takes its words from the plugin. |
| Suggestion | Have the plugin supply the proposal's wording in `AssistantProposal`, the default tool text from the plugin or manifest, and a generic panel fallback. |
| Decision | Defer, 2026-11-02. |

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

### MOD-031

**Page components hold their state, rules, and every branch in one body**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in c31b7c2 to 6f5a7fa, a commit per screen, with pure functions out first and tests beside them. Nothing changed on screen: the text and control names of 29 screen states and 97 states through dialogs, reorder mode, each Move step, and the panel match a capture from before the split. What stayed long: `SectionEditor` 186, with no state of its own, only fields bound to one section. `Catalog` 171, `Prepare` 165, `Checklist` 157, and `AssistantPanel` 140 hold their state and small named actions, and pass the rest down, so about a third is the prop list. `ForwardMail` 125, three steps in order. `useTell` 122, one owner for what the tab keeps across a visit to the results. `Move` 114, `AddressStep` 104, `TellContacts` 104, and `PluginDetail` 101 run straight through. `Accounts` 191 and `GuideEditor` 163 were not part of this finding. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Checklist.tsx:23` 311 lines, `TellContacts.tsx:44` 307, `Catalog.tsx:43` 289, `Move.tsx:31` 280, `AssistantGroup.tsx:46` 225, `Prepare.tsx:44` 205, `Overview.tsx:80` 199, `AssistantPanel.tsx:102` 188, `SectionEditor` 186, `Setup.tsx:11` 180, `Followup.tsx:47` 172. |
| Why it matters | Each screen change means reading 200 to 300 lines, and logic in a component cannot be tested alone. |
| Suggestion | Split into named pieces and hooks, with pure functions out first. |
| Decision | Accept, fix last and on its own, since it is the riskiest, 2026-11-02. |

### ERR-001

**A failed copy, send, or archive job shows no reason, and a failed copy can stick**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in ca4e2b4, with a test. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Shell.tsx:140` shows only running and paused jobs. In `copy/run.rs`, after `set_states(..Copying)` at `:72`, `?` exits at `:145`, `:154`, `:161`, `:177`, and `:180` skip `fail_all`. `view.rs:168-192` sets an empty message. `tell.rs:182-202`, `watch.rs:100-103`, and `takeout.rs:175` drop the job's message. |
| Why it matters | A removed drive leaves folders on Copying with no reason. Picking a non-Takeout file on Finish looks as if nothing happened. |
| Suggestion | Add the failed job's message to `CopyView`, `Tell`, `Watch`, and the extras status. Turn any copy error into `fail_all`. |
| Decision | Accept, fix now, 2026-11-02. |

### ERR-002

**Library and storage text reaches the user as it is**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in ca4e2b4. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `commands/mod.rs:30-35` turns any `Display` into the message. `plugin-api/src/error.rs:17-22`, `core/src/error.rs:5-12`, and `imap.rs:106` give library text. `run.rs:231-238` has plain sentences on the copy path only. `tell.rs:370`, `:377-380`, and `jobs.rs:190` pass raw text. |
| Why it matters | A mistyped server shows a resolver error with nothing to do next. |
| Suggestion | One mapping from `ImapError` to a sentence on all paths. A plain sentence in `CommandError` for storage and IO errors. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-028

**The archive walk is written three times, and the tgz copy lost its progress**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 19239db. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `takeout/archive.rs:120-148` and `:337-347` are one listing pass. `:171-206`, `:207-245`, and `:355-389` are one class match. `progress(` is only at `:152` and `:198`, so tgz at `:233-238` never reports. `kind` is a string. |
| Why it matters | A .tgz read stays at 0% until it ends, and a new class means editing both branches. |
| Suggestion | One `walk(files, kind, visit)`, with `kind` an enum. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-034

**Opening the picked archive is written six times**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 19239db. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `save.rs:25-28`, `copy/run.rs:158-162`, `watch.rs:284-288`, `takeout.rs:211-215`, `:247-254`, `scan.rs:181-188`. Only two check for an empty list. |
| Why it matters | The checks already differ between copies. |
| Suggestion | `archive::open(ctx, key)`. |
| Decision | Accept, fix now, 2026-11-02. |

### ERR-003

**Public archive functions return a bare String**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in 19239db for the archive. `filters::parse`, `providers::parse`, and `check_address` keep a bare String, since that text is the sentence shown under a field or a shipped-file check. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `archive.rs:80`, `:92-98`, `:331-336`, `:417`, `:496`, `tgz.rs:14`, `filters.rs:22`, `providers.rs:81`, `setup.rs:138`. |
| Why it matters | Callers wrap each with `.map_err(PluginError::Other)`. |
| Suggestion | Return `PluginError`. |
| Decision | Accept, fix now, 2026-11-02. |

### TEST-001

**Limits and fixes with no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in 2872fc4. The proxy test fails without the fix. Pause is tested, and the batch size is not. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `MAX_QUESTION_CHARS`, `MAX_DATA_CHARS`, `MAX_NAME` and `MAX_DISTINCT` in `organizations.rs`, `.no_proxy()`, `HEADER_BATCH` and pause, and the tgz progress. |
| Why it matters | A limit nobody tests can go quietly, and these guard against crafted input. |
| Suggestion | One small test per limit, at limit + 1, and a loopback test with `HTTP_PROXY` set. |
| Decision | Accept, fix now, 2026-11-02. |

### TEST-002

**UI logic has no test, and the test command covers only the ui-kit**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in 2872fc4, with pure logic moved out of components. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `replyBlocks.test.ts` is the only UI test file. Untested: `permissionLines.ts`, `tellStatus`, `copyResult`, `copyNote`, `fromGmail`, `itemNote`, `splitServer`, `dayLabel`, `kindsLine`, `webAddress`, `formatBytes`, `percent`. |
| Why it matters | `webAddress` claims the same rule as the backend with nothing to hold it there. |
| Suggestion | Widen the test command and start with the pure functions. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-029

**Checklist order scans the list inside a sort, and runs every second**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium: a timing at 2,000 rows would settle it |
| Rule | CS-LIST |
| Note | Fixed in 386110e. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `placement.rs:223-228` and `:289-293` run `.find` inside a sort. `Accounts.tsx:69` and `Overview.tsx:90` poll every second, `Overview.tsx:65` writes each time, and `guide.rs:306-310` loads the whole list to find one row. |
| Why it matters | Work grows faster than the data, on a timer, while nothing has changed. |
| Suggestion | A name map before the sort, a direct lookup in `shipped_service`, and fast polling only while a job runs. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-030

**The same status is worked out in several places, some from display text**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 386110e, with `CopyPhase` and one rule for who is still to tell. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | Copy state: `view.rs:173-183`, `Copy.tsx:38-48`, `Move.tsx:324-334`. `Copy.tsx:56-67` branches on a pill's text, and `Move.tsx:315` tests `note.startsWith("Ready.")`. "Still to tell" is at `TellContacts.tsx:34`, `:134`, `:382`, `:428`, and `tell.rs:322`, `:348`. |
| Why it matters | A new state or a change of words needs every copy changed by hand. |
| Suggestion | Return the phase and pending count from the backend, and map a phase to words in one function. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-033

**Unused types, a state nothing writes, and an unused dependency**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-DEAD |
| Note | Fixed in 386110e. `serde_json` was a false report, since `tauri::generate_context!` uses it, so it is listed as ignored. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Checkpoint` and `JobId` in `plugin-api/src/jobs.rs`. `JobState::Queued` is never written. `Move.tsx:180-184` cannot happen. `Tell.done` and `Tell.total` are unread. `serde_json` in `src-tauri/Cargo.toml:20`. |
| Why it matters | Each `Queued` arm suggests a state that does not exist. |
| Suggestion | Remove them. Add `JobState::is_active()` if a check stays. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-035

**Moving between parts is written by hand in seven places, in two forms**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 386110e. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `TellContacts.tsx:124`, `:196`, `Move.tsx:96`, `Finish.tsx:124`, `Overview.tsx:26`, `ScanTab.tsx:14`, `MoveItemStep.tsx:277`. |
| Why it matters | Any plugin UI will need it. |
| Suggestion | `openPart(pluginId, part)` in `plugin-client`. |
| Decision | Accept, fix now, 2026-11-02. |

### MOD-036

**The plugin's most-changed file is mostly migrations and re-exports**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-TYPES |
| Note | Fixed in 386110e. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `backend/src/lib.rs:122-351` is `MIGRATIONS`, 230 of 509 lines. |
| Why it matters | The `Plugin` impl is hard to find. |
| Suggestion | Move the constant to `migrations.rs`. |
| Decision | Accept, fix now, 2026-11-02. |

### ARCH-004

**Journey rules are back in the shell's Gmail commands and start-up**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | project-structure.md, apps/desktop |
| Found | 2026-10-31 at f7e848e |
| Evidence | `commands/gmail/prepare.rs:157-170` decides a new Gmail source drops archive jobs and forgets the file. `commands/gmail/finish.rs:22-31` holds a queueing rule. `src-tauri/src/lib.rs:161-170` holds the watch's 15-minute timer. `commands/mod.rs:3` says the rules live in core or the plugin. |
| Why it matters | The plugin's tests cannot reach these rules, and a second plugin would add its own timer to the shell. |
| Suggestion | Have the plugin return what the shell should do, and give the plugin API a periodic hook. That may need a plugin-api change. |
| Decision | Accept, fix now, 2026-11-02. |
| Note | Fixed 2026-10-31, in the commit that sets this status. The plugin returns `CoreStep`s, and `Core::apply` carries them out: `gmail_imap_connect` returns them with its problem line, and `finish/watch.rs` holds the queueing rule and the 15 minutes. `Plugin::tick_every` and `Plugin::tick` are the periodic hook, `Core::tick` runs whichever plugin is on and due, and the shell's one timer names no plugin. Ken chose this shape on 2026-10-31. Plain delete-then-start pairs in the commands stay. Verified 2026-10-31 by the review at be1c00e. 2026-11-02: reopened and lowered to Low by verify. `prepare.rs:72-75`, `:83-86`, `:94-97`, `accounts.rs:33-36`, `moving.rs:55-64`, `:150-154`, and `tell.rs:79-81` order drops, clears, and starts in the shell, while `prepare.rs:161` and `finish.rs` take `CoreStep`s from the plugin. Fixed in 7e9511f, with `CoreStep::Plugin`. |

### MOD-032

**Three backend functions hold several jobs**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in 7e9511f. `copy_pass` (135 lines) and `moving::view::state` (132) stay long, since they run straight through one job. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `moving/copy/run.rs:19` 187 lines, `moving/view.rs:20` 146, `tell.rs:95` 110. |
| Why it matters | `run` mixes control flow with the failure handling in ERR-001. |
| Suggestion | A `CopyPass` with `prepare`, `copy_one`, and `finish`, `check_done()`, and `load_tell(conn)`. |
| Decision | Accept, fix now, 2026-11-02. |

### STD-004

**The Overview shows fixed statuses, and a rule against that**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium: a frame could intend this |
| Rule | Proposed |
| Note | Fixed in bdeffe9, and CS-STATUS is added. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Overview.tsx:116` counts only Prepare and Finish, `:135` prints "of 4 parts done", `:230` fixes Accounts at Not started, and `:203` shows "After an import" for an IMAP copy. |
| Why it matters | At the end of the journey the Overview says 2 of 4 parts done and Accounts not started. |
| Suggestion | Add "A status on a screen comes from the state it names, and a placeholder has a comment and a chunk." Compute the Accounts and Move parts. |
| Decision | Accept, fix now, 2026-11-02. |

### NAME-002

**"Tool" means two different things in the assistant code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed: a plugin's kind is an action, and `ai/tools.rs` is `ai/actions.rs`. The table `declined_ai_tool` keeps its name, since a released migration may not change. Fixed 2026-11-02 before the commit of chunk 12b. 2026-11-02: code is renamed, but `lib.rs:411` and `:422` keep `_tool_id` for an action, and comments at `assistant.rs:1` and `proposal.rs:44` still say tool. Fixed the remaining names and comments. Fixed 2026-11-02 after fa95b45. 2026-11-02: the old word remains at `permissionLines.ts:15`, `:68`, `commands/app.rs:213`, `project-structure.md:35`, `:82`, and `architecture.md:62`, `:66`, `:178`. Fixed the remaining words in code and docs. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | In `proposal.rs`, `tool_id` and `require_tool` (`:51`) mean a plugin's assistant tool. `ToolCall`, `tool_call` (`:62`), `tool_text`, and `ProposalState.tool` mean the user's server tool. `assistant_read_proposal` takes both `tool_id` and `tool_text` (`plugin-api/src/lib.rs:109-112`). |
| Why it matters | A reader works out from context which one a name means, in code that decides what is sent where. |
| Suggestion | Keep "tool" for the user's server and name the plugin's kind "action" or "helper tool", or the reverse. |
| Decision | Accept, the plugin's kind becomes action, 2026-11-02. |

| ID | Severity | Status | fixed | Where |
| --- | --- | --- | --- | --- |

### NAME-003

**Three words in the list have a second meaning in code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-NAME |
| Note | Fixed: `WatchSender`, `mail_is_from_gmail`, and "cloud service" as a fixed phrase. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `watch.rs:50` `Proposal`, `gmail_imap.rs:54`, `:63`, `:191` source, `commands::app::cloud_service` and `cloud.rs:87`. |
| Why it matters | `FinishWatch.tsx:3` imports a `Proposal` that is not the word list's proposal. |
| Suggestion | `WatchSender` and `mail_origin`, and `cloud_model`, or an exception in the list. |
| Decision | Accept, with "cloud service" allowed as a fixed phrase, 2026-11-02. |

### CMT-008

**Public functions with no one-line comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium: the scan counts plain getters |
| Rule | CS-CMT |
| Note | Fixed: the scan lists 11 left, all plain getters or constructors. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | 109 in `structure.txt`, such as `jobs.rs:123`, `core/lib.rs:94`, `view.rs:20`, `tell.rs:95`. |
| Why it matters | `state` and `view` do much more than their names say. |
| Suggestion | Add the line, file by file. |
| Decision | Accept, fix now, 2026-11-02. |

### CMT-009

**Comments that no longer hold**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed, and the SMTP port moved into `Tell`. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `tell.rs:215-216`, `Move.tsx:29-30`, `chat.rs:46`, `project-structure.md:82`. Verify lowered `TellContacts.tsx:21`, which describes the test server, but the SMTP port is decided in the UI while `tell.rs:375` branches on it. |
| Why it matters | A wrong comment misleads the next reader. |
| Suggestion | Correct the lines, and move the port into `Tell`. |
| Decision | Accept, fix now, 2026-11-02. |

### UI-001

**Raw shadows and radii in stylesheets**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed: `--shadow-menu`, radius tokens, and 50% for circles. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Select.module.css:61`, `ChecklistControls.module.css:131`, and raw radii in `GuideEditor`, `TellContacts`, `ServiceGuide`, `MoveSteps`, `Guide`, and others. `design-system.md:60` says no raw radius or shadow. |
| Why it matters | Those corners ignore the user's Corners choice. |
| Suggestion | Add `--shadow-menu`, and use the radius tokens. |
| Decision | Accept, fix now, 2026-11-02. |

### UI-002

**Inline styles with fixed values**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium: a boundary may keep them so it works if the CSS fails |
| Rule | CS-UI |
| Note | Fixed with tokens and a class. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `appState.tsx:90`, `ErrorBoundary.tsx:21`, `Icon.tsx:115`. |
| Why it matters | 13px is a banned size. |
| Suggestion | Use a class, or say why the boundary needs it. |
| Decision | Accept, fix now, 2026-11-02. |
