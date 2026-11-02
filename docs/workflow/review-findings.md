# Review findings

Last reviewed: b4dc2ec on 2026-11-02, diff, plus uncommitted changes.
Deep reviewed: b4dc2ec on 2026-11-02, plus uncommitted changes.
Deferred: none.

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
| [ARCH-008](#arch-008) | Medium | deferred | The shell and core carry the Gmail plugin's guide wording | `ProposalCard.tsx:29` |
| [SEC-007](#sec-007) | Low | deferred | The app's backup and data-folder commands take raw paths from the webview | `data.rs:47` |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [SEC-020](#sec-020) | High | fixed | A restored backup decides where the keychain's cloud key goes | `cloud.rs:271` |
| [SEC-021](#sec-021) | Medium | fixed | A Takeout read keeps every distinct header value, and re-copies the sets every 32 messages | `mail_pass.rs:81` |
| [SEC-022](#sec-022) | Low | fixed | The mark that keeps local messages from a cloud service can be cleared on a move back | `chat.rs:412` |
| [MOD-020](#mod-020) | Info | fixed | The https scheme check is repeated in one file | `guide_proposal.rs:168` |
| [MOD-021](#mod-021) | Low | fixed | chat.rs keeps the assistant's shared types above its logic | `chat.rs:25` |
| [MOD-022](#mod-022) | Low | fixed | The Gmail UI has a file named constants.ts, holding a third hand copy of the tool ids | `constants.ts` |
| [MOD-023](#mod-023) | Low | fixed | The no-redirect HTTP client is written by hand at each call | `chat.rs:274` |
| [MOD-024](#mod-024) | Low | fixed | A proposal's state is three fields reset in three places, and starting a question is written three times | `proposal.rs:70` |
| [MOD-025](#mod-025) | Info | fixed | read_with and save_with are test seams with no test | `guide_proposal.rs:253` |
| [MOD-026](#mod-026) | Low | fixed | "A blank label becomes the address" is written three times | `guide_proposal.rs:321` |
| [MOD-027](#mod-027) | Low | fixed | apps/desktop/src/routes is past the CS-FOLDER line, with a Settings group in it | `routes/` |
| [NAME-002](#name-002) | Low | fixed | "Tool" means two different things in the assistant code | `proposal.rs:51` |
| [CMT-004](#cmt-004) | Low | fixed | Working functions in the assistant files have no one-line comment | `Shell.tsx:169` |
| [CMT-007](#cmt-007) | Low | fixed | Working functions in files in this change have no one-line comment | `guide.rs:67` |

### Closed

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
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
| [ARCH-004](review-findings-closed.md#arch-004) | Medium | verified | Journey rules are back in the shell's Gmail commands and start-up | `prepare.rs:157` |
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

### SEC-020

**A restored backup decides where the keychain's cloud key goes**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | High |
| Rule | SEC-NET |
| Note | Takes over the rest of SEC-019. Fixed by tying the key to its address inside the keychain entry, so a restored address never gets it and a same-address restore keeps working. `cloud_target` and `check_cloud` check the scheme, and `tool_call` and `tool_server` run `check_address`. A restored tool address is not cleared: it passes those checks, and it gets only the service names of the restored data. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `cloud.rs:271-282` reads the address from `app.sqlite` and the key from the keychain, with no `check_address` or https check. `check_cloud` (`:197-204`) is the same. Consent is `cloud_confirmed:<address>`, also in `app.sqlite`. A restore replaces that file, and nothing in `data_folder` touches `cloud_` settings. There is one key entry, `cloud_api_key`. `tool_server.rs:264-275` uses a saved `TOOL_ADDRESS` with no check. |
| Why it matters | A backup that sets the address, its consent flag, and the default model sends the saved key and the user's questions there on the next question, with no confirmation, even over plain http. It also happens without an attacker: connect A, back up, reconnect to B, restore. B's key goes to A. SEC-012 fixed this class for Ollama only, and the cloud branch at `panel.rs:86-88` returns before that check. |
| Suggestion | Clear `cloud_address`, `cloud_model`, `cloud_confirmed:*`, and any `cloud:` model choice on restore, or bind the key to its address in the keychain entry. Run the `connect_cloud` scheme check in `cloud_target` and `check_cloud`, and `check_address` in `tool_call`. Add a test that restores a changed address. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-021

**A Takeout read keeps every distinct header value, and re-copies the sets every 32 messages**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | Medium |
| Rule | SEC-PARSE |
| Note | Fixed by merging once per mailbox, and `MAX_DISTINCT` in `limits.rs`. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `mbox.rs:124-167`: `record` adds to `folder_sets`, `delivered_to`, `to`, `header_names`, `domains`, `charsets`, and `encodings` with no count limit, and `limits.rs` has no constant for them. `mail_pass.rs:60` calls `merge` after every 32 messages, and `:80-84` clones each whole cumulative set. |
| Why it matters | Memory grows with distinct values in the decompressed mail, and time is quadratic. A crafted archive of about a million messages with unique senders means billions of string clones on the read job. One fixture with a million distinct senders would settle the severity. |
| Suggestion | Merge once at the end of a mailbox, or add only what is new. Add a limit in `limits.rs` for distinct values kept. |
| Decision | Accept, fix now, 2026-11-02. |

### SEC-022

**The mark that keeps local messages from a cloud service can be cleared on a move back**

| Field | Value |
| --- | --- |
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FOLDER |
| Note | Fixed: `routes/settings/`. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `routes/` has 12 code files. Six belong to Settings: `Settings`, `AssistantGroup`, `CloudGroup`, `ToolServerRows`, `UpdatesGroup`, and `DataDialogs`. `Shell.tsx:9` imports `RestoredNote` from `routes/DataDialogs.tsx`. |
| Why it matters | The rule applies when a change adds a file past the line, and six files share one job. |
| Suggestion | Move the Settings pieces to `routes/settings/` as a commit of its own. |
| Decision | Accept, fix now, 2026-11-02. |

### NAME-002

**"Tool" means two different things in the assistant code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed: a plugin's kind is an action, and `ai/tools.rs` is `ai/actions.rs`. The table `declined_ai_tool` keeps its name, since a released migration may not change. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | In `proposal.rs`, `tool_id` and `require_tool` (`:51`) mean a plugin's assistant tool. `ToolCall`, `tool_call` (`:62`), `tool_text`, and `ProposalState.tool` mean the user's server tool. `assistant_read_proposal` takes both `tool_id` and `tool_text` (`plugin-api/src/lib.rs:109-112`). |
| Why it matters | A reader works out from context which one a name means, in code that decides what is sent where. |
| Suggestion | Keep "tool" for the user's server and name the plugin's kind "action" or "helper tool", or the reverse. |
| Decision | Accept, the plugin's kind becomes action, 2026-11-02. |

### CMT-004

**Working functions in the assistant files have no one-line comment**

| Field | Value |
| --- | --- |
| Status | fixed |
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
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed. Fixed 2026-11-02 before the commit of chunk 12b. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `guide.rs:67,71,108,137,214,235,280,289,302,319`, `guide_proposal.rs:321`, `ui/src/format.ts:13,19,24,41,53,65,71,90,95`, `GuideEditor.tsx:47,51,55,67,71,77,92`, `runner.rs:57`, `tool_server.rs:147`, `cloud.rs:136`. |
| Why it matters | `tidy_section` drops blank rows and refuses bad addresses, and `start_server` starts a process. A reader has to infer both from the body. |
| Suggestion | Add one line to each as the file is next changed. |
| Decision | Accept, fix now, 2026-11-02. |

