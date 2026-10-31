# Review findings

Last reviewed: be1c00e on 2026-10-31, diff, plus uncommitted changes.
Deep reviewed: be1c00e on 2026-10-31.
Deferred: 2 times, last at db7a95d on 2026-11-01.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |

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
| [SEC-007](#sec-007) | Low | deferred | The app's backup and data-folder commands take raw paths from the webview | `data.rs:47` |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [SEC-002](#sec-002) | Medium | fixed | Archive entries, lines, and messages are read into memory with no size cap | `contacts.rs` |
| [SEC-009](#sec-009) | Medium | fixed | A .tgz member's long name or PAX block has no size cap | `tar_records.rs` |
| [SEC-015](#sec-015) | Low | fixed | One vCard can hold unlimited addresses, and the duplicate check is quadratic | `contacts.rs` |
| [SEC-016](#sec-016) | Low | fixed | IMAP limits trust the server's stated size, or apply after the data is in memory | `pass.rs` |
| [SEC-017](#sec-017) | Low | fixed | A Date header's zone can put a quote into the APPEND command | `mbox.rs` |
| [SEC-008](#sec-008) | Medium | fixed | A chat reply has no total size limit | `chat.rs:167` |
| [SEC-010](#sec-010) | Medium | fixed | The panel can say "Nothing is sent anywhere" while the question goes to Ollama | `panel.rs:80` |
| [MOD-014](#mod-014) | Medium | fixed | The runner's process code sits in the download file, and a starting model holds a lock | `runner.rs:46` |
| [SEC-011](#sec-011) | Low | fixed | The runner takes requests from anything that can reach its loopback port | `fetch.rs:219` |
| [SEC-012](#sec-012) | Low | fixed | Chat sends to the saved address without checking it again | `chat.rs:146` |
| [SEC-013](#sec-013) | Low | fixed | Conversations travel in plain http on the local network | `assistant.rs:88` |
| [SEC-014](#sec-014) | Low | fixed | Three assistant commands do not check the plugin is installed and on | `chat.rs:236` |
| [MOD-012](#mod-012) | Medium | fixed | Small UI pieces are copied, or kept inside one page | `Shell.tsx:166` |
| [MOD-015](#mod-015) | Low | fixed | jobs.rs keeps its own copy of opening a plugin's database | `jobs.rs:377` |
| [MOD-016](#mod-016) | Low | fixed | Pieces of the job list are kept in feature modules | `models.rs:23` |
| [ARCH-007](#arch-007) | Low | fixed | Starting the watch again still decides in the shell | `finish.rs:64` |
| [CMT-003](#cmt-003) | Low | fixed | Comments that no longer hold, and a field no screen reads | `settings.rs:50` |
| [CMT-004](#cmt-004) | Low | fixed | Working functions in the assistant files have no one-line comment | `chat.rs:126` |
| [MOD-017](#mod-017) | Low | fixed | The Gmail UI has a second size format | `format.ts:12` |
| [MOD-018](#mod-018) | Low | fixed | Core's integration tests repeat the sample plugin and the stand-in server | `tests/stand_ins/mod.rs` |
| [MOD-019](#mod-019) | Low | fixed | The test-data plugin folder is past the CS-FOLDER line | `degoogle_gmail/` |

### Closed

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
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

### SEC-002

**Archive entries, lines, and messages are read into memory with no size cap**

| Field | Value |
| --- | --- |
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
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
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-PARSE |
| Found | 2026-10-31 at be1c00e |
| Evidence | `zone_ok` tests length and sign only, and `imap.rs:336` wraps the date in quotes with no escaping. A split on whitespace means no space or line break can arrive. |
| Why it matters | The impact is limited to a malformed command for that message. |
| Suggestion | Check the zone's digits. |
| Decision | Accepted, in the parsing session, 2026-10-31. |
| Fixed | 2026-10-31, in the parsing session's commit. `zone_ok` now needs a sign and four digits, so a quote cannot reach the APPEND command. Test: `a_date_zone_must_be_a_sign_and_four_digits`. |

### SEC-008

**A chat reply has no total size limit**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-PARSE |
| Found | 2026-10-31 at be1c00e |
| Evidence | `crates/core/src/ai/chat.rs:167` caps each line, and `append` grows the reply with no total. `REPLY_LIMIT`, 10 minutes, is the only other bound. `chat_state` clones the whole conversation, and the panel polls every 200 ms. |
| Why it matters | A faulty or hostile server at the Ollama address can stream gigabytes and crash the app. |
| Suggestion | Keep a running total, and end the reply with the "stopped early" line past it. |
| Decision | Accepted, fix now, in chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. A reply past 256 KB stops with the "stopped early" line and keeps what came. |

### SEC-010

**The panel can say "Nothing is sent anywhere" while the question goes to Ollama**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-NET |
| Found | 2026-10-31 at be1c00e |
| Evidence | `panel.rs:80-90` falls through to `Target::Ollama` when `downloaded_paths` finds no runner. `runs_here` looks only at `ready_models`, so it says local. A new pinned runner build leaves the old folder empty, so this is reachable after an app update. |
| Why it matters | With Ollama on another computer, the user's words leave the machine under a screen that says they do not. |
| Suggestion | A ready model with no runner refuses. Never fall through to Ollama for a listed id, and use one function for both answers. |
| Decision | Accepted, fix now, in chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `model_home` is the one answer for chat and the panel. A listed model with no runner refuses, and nothing goes to Ollama. |

### SEC-011

**The runner takes requests from anything that can reach its loopback port**

| Field | Value |
| --- | --- |
| Status | fixed |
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
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | SEC-NET |
| Found | 2026-10-31 at be1c00e |
| Evidence | `list_models` runs `check_address`, and chat uses the stored string directly. A restore replaces `app.sqlite`, so an address can arrive without `set_ollama_address`. |
| Why it matters | A crafted backup can set a plain http public address that chat would use. |
| Suggestion | Call `check_address` when the URL is built. |
| Decision | Accepted, fix now, in chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `chat_target` runs `check_address`, so a restored address is refused before anything is sent. |

### SEC-013

**Conversations travel in plain http on the local network**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | SEC-NET |
| Found | 2026-10-31 at be1c00e |
| Evidence | `check_address` allows http for private hosts. Before 20c that carried a model list, and now it carries the conversation. The panel names the server, not that the link is unencrypted. |
| Why it matters | Someone on the same network can read text that may quote mail. Ollama has no TLS of its own. |
| Suggestion | Record the exception, and say "not encrypted" in the panel for an http address. |
| Decision | Accepted, fix now. Plain http on the user's own network is an allowed exception, and the panel says the link is not encrypted, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. The panel says "and is not encrypted" for an http server. The exception is in decisions.md. |

### SEC-014

**Three assistant commands do not check the plugin is installed and on**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | SEC-CMD |
| Found | 2026-10-31 at be1c00e |
| Evidence | `chat_state`, `set_plugin_model`, and `dismiss_model_tip` call `self.plugin` only, where `send_chat` and `assistant_panel` call `require_on`. |
| Why it matters | A plugin that is off can have its conversation read and its settings written. The impact is small today. |
| Suggestion | Use `require_on` in all three. |
| Decision | Accepted, fix now, in chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `chat_state`, `set_plugin_model`, and `dismiss_model_tip` use `require_on`. |

### MOD-014

**The runner's process code sits in the download file, and a starting model holds a lock**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-10-31 at be1c00e |
| Evidence | `ai/fetch.rs` holds the process code, and `runner.rs:46` builds a throwaway `DownloadControl`. `Runner::address` holds its mutex through the start, up to ten minutes, and `stop`, `touch`, and `stop_if_idle` take the same mutex. |
| Why it matters | A model that is starting cannot be stopped, so quit, restart, Remove, and the shell's one timer can each wait up to ten minutes. |
| Suggestion | Move the process code to `runner.rs` with its own stop flag, and start outside the lock. |
| Decision | Accepted, fix now, in chunk 20c, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. The process code is in `runner.rs`. A start holds its own lock, and a counter of stops ends it. `stop` waits for that, so no process outlives the app. |

### MOD-012

**Small UI pieces are copied, or kept inside one page**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-10-31: `UpdatesGroup.tsx:6` still takes its dialog styles from `DataDialogs.module.css`. |
| Found | 2026-10-31 at f7e848e |
| Evidence | `Shell.tsx:166` matches `format.ts:24`. `Overview.tsx:286-290` repeats `Finish.tsx:160-163`. `ChecklistControls.tsx:56` repeats `Select.tsx:38-46`. `const PLUGIN` is in 9 files. `TAKEOUT_PAGE` is in two. `UpdatesGroup.tsx:6-7` takes a date helper and a stylesheet from DataDialogs. |
| Why it matters | The same text and rules drift apart, and a second plugin cannot reuse what sits in Gmail pages. |
| Suggestion | `percent` in plugin-client, a close-on-outside hook in ui-kit, one constants file, and a neutral date helper. |
| Decision | Accepted, with MOD-010, 2026-10-31. Accepted again, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that shares the UI pieces. `percent` and `longDate` (was `backupDate`) are in packages/plugin-client/src/format.ts, with `errorText`, and Shell uses `percent`. `useCloseOnOutside` is in ui-kit, used by Select and by ChecklistControls, which keeps its own Escape. `PLUGIN` and `TAKEOUT_PAGE` are in plugins/degoogle-gmail/ui/src/constants.ts. `watchState` is one function in the plugin's format.ts, for Overview and Finish. Left: UpdatesGroup still imports DataDialogs.module.css for its dialog text. Checked in the app: Select and the filter menu close on an outside click, and the menu on Escape. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `UpdatesGroup` and `DataDialogs` share `DialogText.module.css`. |

### MOD-015

**jobs.rs keeps its own copy of opening a plugin's database**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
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
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-10-31 at be1c00e |
| Evidence | `APP_JOBS` is in `ai/models.rs`, and `Shell.tsx` repeats it. `pause_all_jobs` is in `data_folder/location.rs`, and updates call it. `Manifest::validate` accepts the id `app`. |
| Why it matters | A plugin with the id `app` would have jobs that never run. |
| Suggestion | Move both, and refuse `app` as a plugin id. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `APP_JOBS` is in `jobs.rs`, `pause_all_jobs` is in `lib.rs`, and the manifest refuses the id `app` as `RESERVED_ID`. |

### ARCH-007

**Starting the watch again still decides in the shell**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | project-structure.md, apps/desktop |
| Found | 2026-10-31 at be1c00e |
| Evidence | `commands/gmail/finish.rs:64-67` decides on `!stopped`, ticks, and applies. |
| Why it matters | It is a journey rule the plugin's tests cannot reach. |
| Suggestion | Have `watch_set_stopped` return `CoreStep`s. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. `watch_set_stopped` takes the jobs and returns `CoreStep`s. |

### CMT-003

**Comments that no longer hold, and a field no screen reads**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Found | 2026-10-31 at be1c00e |
| Evidence | `settings.rs:42` and `:50` mention the sidebar note, and `assistant_ready` is read only by tests. `provider/setup.rs:5` says advanced mode. `jobs.rs:400` and `ticks.rs:25-29` no longer match. |
| Why it matters | The comments send a reader to code that is gone. |
| Suggestion | Correct the lines, and drop `assistant_ready`. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. The comments are corrected and `assistant_ready` is gone. |

### CMT-004

**Working functions in the assistant files have no one-line comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-CMT |
| Found | 2026-10-31 at be1c00e |
| Evidence | `chat.rs:75`, `:126`, `assistant.rs:153`, and functions in `fetch.rs`, `models.rs`, and `Shell.tsx`. |
| Why it matters | STD-002 narrowed the rule to this kind of function. |
| Suggestion | Add the line to each. |
| Decision | Accepted, fix now, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that finishes chunk 20c. The working functions have their one-line comment. |

### MOD-018

**Core's integration tests repeat the sample plugin and the stand-in server**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-10-31 at be1c00e |
| Evidence | Sample plugins at `core.rs:11`, `data_folder.rs:16`, `plugin_update.rs:10`, and `chat.rs:21`, and stand-ins at `assistant.rs:17`, `chat.rs:68`, and `model_download.rs:63`. |
| Why it matters | Chunk 20d adds more chat tests. |
| Suggestion | A `crates/core/tests/common/mod.rs`. |
| Decision | Accepted, with MOD-017 and MOD-019, 2026-10-31. |
| Fixed | 2026-10-31, in f2925a1 and the commit that moves `data_folder.rs` onto the shared module. `crates/core/tests/stand_ins/mod.rs` holds the sample plugin, the server loop, the file server, `sha`, and `runner_archive`. The name is `stand_ins`, not `common`, because CS-NAME rules out `common`. `plugin_ticks.rs` keeps its `Ticker`, which does a different job. |

### MOD-019

**The test-data plugin folder is past the CS-FOLDER line**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FOLDER |
| Found | 2026-10-31 at be1c00e |
| Evidence | `tools/testdata/src/degoogle_gmail` has 17 code files, and `d17.rs` is named for a spec row. |
| Why it matters | A listing does not separate what writes data from what tests the plugin. |
| Suggestion | Group the test modules, and rename `d17.rs`, as a commit of its own. |
| Decision | Accepted, with MOD-017 and MOD-018, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that groups the Gmail test modules. The six test modules moved to `plugin_tests/`, and `d17.rs` is now `scan_mailbox.rs`. The folder holds 10 code files and `mod.rs`. |

### MOD-017

**The Gmail UI has a second size format**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Found | 2026-10-31 at be1c00e |
| Evidence | `plugins/degoogle-gmail/ui/src/format.ts:12-17` divides by 1024, and core counts in thousands. |
| Why it matters | The same size reads 5.15 GB in one place and 4.8 GB in another. |
| Suggestion | One rule, from a shared helper or the backend. |
| Decision | Accepted, in a session of their own with MOD-018 and MOD-019, 2026-10-31. |
| Fixed | 2026-10-31, in the commit that shares the size format and core's test stand-ins. `formatBytes` lives in `plugin-client`, counts in thousands with the same steps as core's `format_bytes`, and the Gmail copy is gone. It says "0 B" where core returns nothing, because Gmail shows a size for an empty mailbox. |
