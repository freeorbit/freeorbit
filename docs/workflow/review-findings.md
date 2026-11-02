# Review findings

Last reviewed: fa95b45 on 2026-11-02, full, security mode only.
Deep reviewed: fa95b45 on 2026-11-02.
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
| [DEP-010](#dep-010) | Info | deferred | More packages behind their newest release, beyond DEP-007's list | `direct-outdated.txt` |
| [ARCH-008](#arch-008) | Medium | deferred | The shell and core carry the Gmail plugin's guide wording | `ProposalCard.tsx:29` |
| [SEC-007](#sec-007) | Low | deferred | The app's backup and data-folder commands take raw paths from the webview | `data.rs:47` |

### Fixed, waiting for review

### SEC-021

**A Takeout read keeps every distinct header value, and re-copies the sets every 32 messages**

| Field | Value |
| --- | --- |
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
| Severity | Low |
| Confidence | Medium: checking the panel with a tool and a remote model would settle it |
| Rule | SEC-CLAIM |
| Note | Fixed: all three panel lines name the tool, and Settings says when a tool is not encrypted. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `AssistantPanel.tsx:272-279`: only the local branch names the tool, though `proposal.rs:17` calls it in all cases. `check_address` allows a tool over plain http on the private network, and no screen says it is not encrypted. |
| Why it matters | A service name goes to a third server without being mentioned, and possibly in clear text on the network. |
| Suggestion | Add the tool to all three lines, and show the not-encrypted wording in `ToolServerRows`. |
| Decision | Accept, fix now, 2026-11-02. |

### NAME-002

**"Tool" means two different things in the assistant code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed: a plugin's kind is an action, and `ai/tools.rs` is `ai/actions.rs`. The table `declined_ai_tool` keeps its name, since a released migration may not change. Fixed 2026-11-02 before the commit of chunk 12b. 2026-11-02: code is renamed, but `lib.rs:411` and `:422` keep `_tool_id` for an action, and comments at `assistant.rs:1` and `proposal.rs:44` still say tool. Fixed the remaining names and comments. Fixed 2026-11-02 after fa95b45. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | In `proposal.rs`, `tool_id` and `require_tool` (`:51`) mean a plugin's assistant tool. `ToolCall`, `tool_call` (`:62`), `tool_text`, and `ProposalState.tool` mean the user's server tool. `assistant_read_proposal` takes both `tool_id` and `tool_text` (`plugin-api/src/lib.rs:109-112`). |
| Why it matters | A reader works out from context which one a name means, in code that decides what is sent where. |
| Suggestion | Keep "tool" for the user's server and name the plugin's kind "action" or "helper tool", or the reverse. |
| Decision | Accept, the plugin's kind becomes action, 2026-11-02. |

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [SEC-021](#sec-021) | Medium | fixed | A Takeout read keeps every distinct header value, and re-copies the sets every 32 messages | `mail_pass.rs:81` |
| [SEC-023](#sec-023) | High | fixed | A restored backup decides where the keychain's mail passwords go, and the watch sends one with no click | `imap.rs:71` |
| [SEC-024](#sec-024) | Medium | fixed | A paused job in a backup runs on Resume, with restored paths and recipients, and skips the send confirmation | `jobs.rs:274` |
| [SEC-026](#sec-026) | Medium | fixed | The service scan has no limit on rows, and rewrites all of them every 32 messages | `scan.rs:160` |
| [SEC-027](#sec-027) | Medium | fixed | The mailbox watch holds every INBOX header block in memory, unattended | `imap.rs:287` |
| [SEC-028](#sec-028) | Medium | fixed | Service names go into the Markdown table unescaped | `export.rs:185` |
| [SEC-029](#sec-029) | Medium | fixed | The sender topic sends a stranger's name to the model with no length limit | `assistant.rs:107` |
| [SEC-030](#sec-030) | Low | fixed | A draft sends mail-derived text and earlier model output as the user's own words | `actions.rs:133` |
| [SEC-031](#sec-031) | Low | fixed | A restored Ollama address gets questions and topic data with no new consent | `panel.rs:101` |
| [SEC-032](#sec-032) | Low | fixed | Saved mail files use default permissions, and a failed save leaves its part | `files.rs:71` |
| [SEC-033](#sec-033) | Low | fixed | HTTP clients follow a system proxy, including for this computer | `net.rs:25` |
| [SEC-034](#sec-034) | Low | fixed | The panel leaves the tool out when the model is not local | `AssistantPanel.tsx:272` |
| [NAME-002](#name-002) | Low | fixed | "Tool" means two different things in the assistant code | `proposal.rs:51` |
| [CMT-004](#cmt-004) | Low | fixed | Working functions in the assistant files have no one-line comment | `Shell.tsx:169` |
| [CMT-007](#cmt-007) | Low | fixed | Working functions in files in this change have no one-line comment | `guide.rs:67` |

### Closed

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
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

