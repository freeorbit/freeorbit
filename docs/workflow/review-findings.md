# Review findings

Last reviewed: 76fa728 on 2026-10-30, full, plus uncommitted changes.
Deferred: 8 times, last at b80261d on 2026-10-31.

Rubric: [code-standards.md](code-standards.md). Process: the `code-review-ledger` skill.

Findings from the `code-reviewer` agent, with Ken's verdict on each one. Only the skill writes this file. A finding keeps its ID for good.

Three groups, by what is left to do:

- **Open**: still needs work. Statuses proposed, accepted, deferred.
- **Fixed, waiting for review**: the fix is in, and the next review checks it is gone. Status fixed. The review moves it to Closed as verified, or back to Open as accepted if it is still there.
- **Closed**: nothing left to do, kept so it is not raised again. Statuses verified, rejected, accepted-risk, superseded. Prefixes: `SEC-` code security, `DEP-` dependency advisory, `ARCH-` boundary or dependency rule, `MOD-` modularity and size, `NAME-` naming, `CMT-` comments, `STD-` a proposed standard.

## Summary

### Open

None.

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [SEC-001](#sec-001) | High | fixed | A non-ASCII Date or Subject header panics the scan and stops every job | `scan.rs:802` |
| [SEC-002](#sec-002) | Medium | fixed | Archive entries, lines, and messages are read into memory with no size cap | `archive.rs:323` |
| [SEC-003](#sec-003) | Low | fixed | The checklist export writes to a path from the webview, outside save targets | `commands.rs:799` |
| [DEP-001](#dep-001) | High | fixed | quick-xml 0.38.4 has two advisories, one reachable from a filter file | `Cargo.toml:45` |
| [DEP-002](#dep-002) | High | fixed | zip 2.6.1 has six advisories, none reachable by how the app reads archives | `Cargo.toml:35` |
| [ARCH-001](#arch-001) | High | fixed | The Gmail plugin UI depends on Tauri plugin packages directly | `package.json:18` |
| [ARCH-002](#arch-002) | Medium | fixed | The shell's commands.rs holds Gmail workflow logic | `commands.rs:251` |
| [ARCH-003](#arch-003) | Medium | fixed | The test-data CLI's archive command is Gmail-only | `main.rs:16` |
| [MOD-001](#mod-001) | Medium | fixed | commands.rs is 850 lines, and one plugin command touches four hand-edited files | `commands.rs` |
| [MOD-002](#mod-002) | Medium | fixed | The multi-part archive finder is copied between core and the plugin | `files.rs:292` |
| [MOD-003](#mod-003) | Medium | fixed | The polling loop and error-text code are repeated across the UI | `TellContacts.tsx:53` |
| [MOD-004](#mod-004) | Medium | fixed | Accounts.tsx is 1146 lines and Move.tsx is 761 | `Accounts.tsx`, `Move.tsx` |
| [MOD-005](#mod-005) | Medium | fixed | Four Rust files are above 600 lines without their tests | `scan.rs`, `moving.rs`, `archive.rs`, core `lib.rs` |
| [MOD-006](#mod-006) | Medium | fixed | The part-page breadcrumb and title are copied, and Move borrows Prepare's stylesheet | `Prepare.tsx:195` |
| [MOD-007](#mod-007) | Medium | fixed | Three copies of the web-address rule and of `counted` | `catalog.rs:374` |

### Closed

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [DEP-003](#dep-003) | High | accepted-risk | block-buffer 0.10.4 can corrupt its cursor after a caught panic, with no fix on Tauri 2 | `GHSA-qwgh-2vcv-g2f7` |
| [DEP-004](#dep-004) | Low | accepted-risk | glib 0.18.5 is marked unsound | `RUSTSEC-2024-0429` |
| [DEP-005](#dep-005) | Low | accepted-risk | paste and proc-macro-error are unmaintained build-time macros | `RUSTSEC-2024-0436` |
| [DEP-006](#dep-006) | Low | accepted-risk | zbus_names, zvariant, and zvariant_derive are unmaintained, on the keychain path | `RUSTSEC-2026-0371` |
| [DEP-007](#dep-007) | Info | accepted-risk | Direct dependencies behind their newest release, with no advisory | `direct-outdated.py` |
| [STD-001](#std-001) | Info | verified | Look at grouping a folder with more than 10 code files | `docs/workflow/code-standards.md` |

## Open

None.

## Fixed, waiting for review

### SEC-001

**A non-ASCII Date or Subject header panics the scan and stops every job**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | high |
| Rule | SEC-PARSE |
| Found | 2026-10-30 at 76fa728 |
| Evidence | plugins/degoogle-gmail/backend/src/scan.rs:802 `parse_date` slices `&value[i..i + 10]` on byte offsets, so a Date such as `... +0100 (Mitteleuropäische Zeit)` panics; it is called at scan.rs:413. `decode_q` at scan.rs:739 slices `&input[i + 1..i + 3]` the same way, reached through `decode_subject` (scan.rs:505), for example `=?utf-8?q?=aé?=`. crates/core/src/jobs.rs:160 calls `plugin.run_job` on the single `dealphabet-jobs` thread with no `catch_unwind` anywhere in the repo. |
| Why it matters | Anyone who mails the user controls these headers, and some mail clients write such dates on their own. The job thread dies, so no later job runs until a restart, and resuming panics again at the same message. |
| Suggestion | Parse on bytes or check `is_char_boundary` in both functions, with tests for both headers. Separately, wrap `run_job` in `catch_unwind`, so one plugin bug fails one job. |
| Decision | Accepted, 2026-10-30. |
| Fixed | 2026-10-30, in 11c38ea. `parse_date` and `decode_q` moved to plugins/degoogle-gmail/backend/src/headers.rs and now parse on bytes, with tests for both headers (`a_date_with_a_non_ascii_zone_name_does_not_panic`, `a_q_word_with_a_non_ascii_byte_after_equals_does_not_panic`). crates/core/src/jobs.rs wraps `run_job` in `catch_unwind`, so a panic fails that job, tested by `a_panicking_job_fails_alone_and_the_next_job_still_runs` in crates/core/tests/core.rs. `cargo test --workspace` passes. |

### SEC-002

**Archive entries, lines, and messages are read into memory with no size cap**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-PARSE |
| Found | 2026-10-30 at 76fa728 |
| Evidence | Whole-entry reads: archive.rs:323-326 (vCard), archive.rs:363-366 (filter XML), moving.rs:680-684 (contacts, all held at once), moving.rs:734-737 (calendars). Unbounded lines and blocks: mbox.rs:207-208 (`read_until`), mbox.rs:163-172 (a message with no blank line puts its body in the header lines), mbox.rs:381-408 (one whole message for the IMAP copy), archive.rs:712-713 (calendar lines). No `.take(` on any reader. |
| Why it matters | Deflate can expand about 1000 to 1, so a small crafted entry or a one-line mbox can force gigabytes of allocation and crash the app during the Takeout read. |
| Suggestion | `Read::take(MAX)` per kind of entry, returning the existing "could not be read" error. Cap line and header-block length in the mbox reader, and skip and count an oversized message in the copy. |
| Decision | Accepted, 2026-10-30. |
| Fixed | 2026-10-30, in 11c38ea. New backend/src/limits.rs: vCard and calendar entries are capped at 128 MiB and filter XML at 16 MiB through `read_entry` (archive.rs, moving/save.rs), returning the "could not be read" error. mbox and calendar lines are cut at 64 KiB and still counted in full, and a header block keeps at most 256 KiB. `each_message` visits a message over 64 MiB with `too_big` and no bytes, and copy.rs counts it as turned away. Tests: `a_long_line_is_cut_and_keeps_its_ending`, `an_entry_past_its_cap_is_refused`, `long_lines_are_cut_but_counted_in_full`, `a_message_too_big_to_hold_is_visited_without_bytes`. Not covered: `copy_messages` (the move's mail file) still holds one whole message and reads unbounded lines, because cutting would change the copied bytes. |

### SEC-003

**The checklist export writes to a path from the webview, outside save targets**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low (downgraded from Medium by verify) |
| Confidence | medium |
| Rule | SEC-PATH |
| Note | Conflicts with decision 2026-10-30, "Plugins write files through save targets". Fixed 2026-10-30, in 21ece82: `gmail_export_checklist` (apps/desktop/src-tauri/src/commands/gmail/accounts.rs) records the path with `note_save_target` under `EXPORT_TARGET`, and the plugin's `write_checklist` (backend/src/export.rs) opens it with `create_file`. Test `writes_only_to_the_picked_save_target`; checked in the app with app-testing. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | apps/desktop/src-tauri/src/commands.rs:799-807 `gmail_export_checklist` takes `path: String` and calls `std::fs::write(Path::new(&path), text)`. `gmail_move_save` (commands.rs:386-397) and `gmail_note_archive` (264-269) go through `note_save_target` and `note_file`, but crates/core/src/files.rs:160-193 and 213-244 only check that the folder exists. The paths come from `@tauri-apps/plugin-dialog` calls in the plugin UI. Today there are no `innerHTML` sinks, and the production CSP has no inline script (tauri.conf.json:24). |
| Why it matters | A script-injection bug in the UI would become a file write anywhere the user can write. Verify downgraded it because no such bug exists today. |
| Suggestion | Send the export through `note_save_target` and `create_file` like the other saves. Later, open the dialogs from Rust so a path never comes from JS, and drop `dialog:allow-open` and `dialog:allow-save` from capabilities/default.json. |
| Decision | Accepted, 2026-10-30. |

### DEP-001

**quick-xml 0.38.4 has two advisories, one reachable from a filter file**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | high |
| Rule | SEC-DEP |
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
| Status | fixed |
| Severity | High (the rubric rates a known advisory High) |
| Confidence | high |
| Rule | SEC-DEP |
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
| Status | fixed |
| Severity | High |
| Confidence | high |
| Rule | project-structure.md dependency rules ("A plugin UI depends only on `ui-kit` and `plugin-client`") |
| Note | Fixed 2026-10-30, in d5c05f7: `pickFile`, `pickFolder`, `pickSaveTarget`, `isWebAddress`, and `openWebAddress` (http or https only) are in packages/plugin-client/src/desktop.ts. The two Tauri plugin packages moved from plugins/degoogle-gmail/ui/package.json to packages/plugin-client/package.json, and no file under plugins/ imports `@tauri-apps`. Checked 2026-10-30 in the app at 1280×800 and 800×560 against gm-accounts, gm-move-guided, gm-move-check, gm-move-connect, and gm-prepare, with `fits` passing on every touched screen. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | plugins/degoogle-gmail/ui/package.json:18-19 declares `@tauri-apps/plugin-dialog` and `@tauri-apps/plugin-opener`. Eight pages import them: TellContacts, Prepare, Copy, ServiceGuide, Setup, Move, Accounts, and Followup, under plugins/degoogle-gmail/ui/src/pages/. Only ServiceGuide.tsx:14-15 checks for http or https before `openUrl`. |
| Why it matters | A second plugin would copy the pattern, and the scheme check and the dialog calls would spread across plugins instead of living in one place. |
| Suggestion | Put "pick a file", "pick a save target", and "open a web address" behind plugin-client or ui-kit, and drop the two dependencies. |
| Decision | Accepted, 2026-10-30. |

### ARCH-002

**The shell's commands.rs holds Gmail workflow logic**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | project-structure.md, apps/desktop ("It stays thin") |
| Note | Fixed 2026-10-30, in 21ece82: backend/src/shell.rs holds `archive_jobs`, `move_view`, `copy_folders`, and `ticked_folders`, with a test. tell.rs has `JOB_PART` (`TELL_JOB_PART`). The shell uses `GMAIL` everywhere and `std::fs` nowhere. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | apps/desktop/src-tauri/src/commands.rs: 251-259 `drop_archive_jobs` decides which Gmail jobs a new archive cancels. 341-359 builds the move view. 498-504 works out the ticked folders. 643 hard-codes the job part `"accounts"` where others use plugin constants. 806 writes the export with `std::fs::write` (see SEC-003). 162, 170, 178, and 304 use the literal `"degoogle-gmail"`, though `const GMAIL` is at 182. |
| Why it matters | Journey rules in the shell cannot be reached by the plugin's tests or the test-data scenarios, and a second plugin would add its own here. |
| Suggestion | Move those rules into the Gmail backend as functions the command calls, and use `GMAIL` everywhere. |
| Decision | Accepted, 2026-10-30. |

### ARCH-003

**The test-data CLI's archive command is Gmail-only**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | project-structure.md, tools/testdata ("so adding a plugin does not grow the CLI's Gmail-specific logic") |
| Note | Fixed 2026-10-30, in 21ece82: `TestDataPlugin` has `choose_archive`, the usage is `archive <plugin> <file> --data <folder> [--read]`, the Gmail lines are in tools/testdata/src/degoogle_gmail/mod.rs, and `pnpm try` passes the plugin. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | tools/testdata/src/main.rs:16 usage is `archive <file> --data <app data folder> [--read]`, with no plugin. Lines 168-187 hard-code `let gmail = "degoogle-gmail";` (173) and call the Gmail crate directly. The other per-plugin commands go through `test_data_plugin(id)`. |
| Why it matters | It goes against decision 2026-10-29, that test-data generation selects one plugin first. |
| Suggestion | Add an archive entry to `TestDataPlugin`, make it `archive <plugin> <file> ...`, and move lines 173-185 into `degoogle_gmail/`. |
| Decision | Accepted, 2026-10-30. |

### MOD-001

**commands.rs is 850 lines, and one plugin command touches four hand-edited files**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium (whether one wrapper per plugin action is the intended shape is Ken's call) |
| Rule | CS-SIZE, CS-ADD |
| Note | Fixed 2026-10-30, in 21ece82: commands.rs is split into commands/mod.rs (22 lines), app.rs (185), and gmail/prepare.rs (128), moving.rs (214), tell.rs (83), accounts.rs (193). One wrapper per action is kept. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | apps/desktop/src-tauri/src/commands.rs is 850 lines, with about 210 lines of app commands (19-228) and 51 Gmail commands (230-850). Adding `gmail_tell_told` touched backend/src/tell.rs, backend/src/lib.rs:77-82 (re-export), commands.rs:649-657 (wrapper), and src-tauri/src/lib.rs:17-78 (`collect_commands!`), then regenerated bindings. |
| Why it matters | The file grows by one wrapper per plugin action, and a second plugin lands in the same file. |
| Suggestion | Split it into `commands/app.rs` and `commands/gmail/*.rs` by part, each under 400 lines. Whether to replace per-action wrappers with a plugin-api dispatch is a separate architecture choice. |
| Decision | Accepted the split into commands/app.rs and commands/gmail/*.rs. Keep one wrapper per action for now, 2026-10-30. |

### MOD-002

**The multi-part archive finder is copied between core and the plugin**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-10-30 at 76fa728 |
| Evidence | crates/core/src/files.rs:292-347 (`parts_of`, `split_part`) and plugins/degoogle-gmail/backend/src/archive.rs:767-821 (`sibling_paths`, `split_part`) are the same algorithm. The plugin copy is reached only through `inspect_takeout` (lib.rs:30), called only from tools/testdata/src/degoogle_gmail/takeout.rs. |
| Why it matters | The app splits archives with core's copy while the shape check and fixture tests use the plugin's, so the tested path is not the shipped path. The plugin copy also opens a raw path. |
| Suggestion | Delete the plugin copy and have testdata go through core's approved file. |
| Decision | Accepted, 2026-10-30. |
| Fixed | 2026-10-30, in 11c38ea. `sibling_paths`, `split_part`, and `read_path` are gone from archive.rs. `inspect_takeout` now takes a `PluginContext` and reads the approved file (takeout.rs `inspect`). The testdata shape check opens a throwaway data folder, approves the archive through `Core::note_file` (core's `parts_of`), and reads it there. `fixtures_fail_or_read_as_their_names_say` still sees "Part 2 of 3 is missing". |

### MOD-003

**The polling loop and error-text code are repeated across the UI**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed 2026-10-30, in d5c05f7: `usePolled(command, ms, { onData, onError })` in packages/plugin-client/src/polling.ts runs the six loops (TellContacts, Prepare, Overview, Move, Accounts, Shell Activity). `errorText(err)` in packages/plugin-client/src/index.ts replaces every `err instanceof Error ? err.message : String(err)`. TellContacts now keeps polling after a failed poll, at 3 s, where before it stopped. The busy and error wrapper in Move.tsx:60-70 is unchanged. Checked 2026-10-30 in the app at 1280×800 and 800×560 against gm-accounts, gm-move-guided, gm-move-check, gm-move-connect, and gm-prepare, with `fits` passing on every touched screen. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | The same polling `useEffect` (a `gone` flag, a timer, `window.setTimeout(() => void tick(), …)`) is in TellContacts.tsx:53, Prepare.tsx:91, Overview.tsx:87, Move.tsx:40-58, Accounts.tsx:142, and apps/desktop/src/shell/Shell.tsx:98. `err instanceof Error ? err.message : String(err)` appears 38 times in 15 `.tsx` files. Move.tsx:60-70 has a busy and error wrapper other pages repeat. |
| Why it matters | Each new page copies the loop, and a timing or cleanup fix needs six edits. |
| Suggestion | A `usePolled(command, ms)` hook and an `errorText(err)` helper in ui-kit or plugin-client. |
| Decision | Accepted, 2026-10-30. |

### MOD-004

**Accounts.tsx is 1146 lines and Move.tsx is 761**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-SIZE |
| Note | Fixed 2026-10-30, in d5c05f7: Accounts.tsx is 321 lines, with Checklist.tsx (334), ChecklistControls.tsx (215), OpenService.tsx (141), ScanTab.tsx (127), and the service text helpers in format.ts. Move.tsx is 328 lines, with MoveItemStep.tsx (235) and MoveCheck.tsx (202). Accounts.module.css is split into Accounts, ScanTab, Checklist, ChecklistControls, and OpenService stylesheets, the largest 275 lines. Checked 2026-10-30 in the app at 1280×800 and 800×560 against gm-accounts, gm-move-guided, gm-move-check, gm-move-connect, and gm-prepare, with `fits` passing on every touched screen. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | plugins/degoogle-gmail/ui/src/pages/Accounts.tsx: text helpers 36-79, the page 81-449, `Checklist` 450-794, `OpenService` 795-877, list controls 878-1131, `ServiceList` 1132-1146. Move.tsx: the page 34-311, note helpers 312-360, item steps 362-571, the check 573-761. Accounts.module.css is 694 lines. |
| Why it matters | Both are well past 600, and Accounts mixes three tabs, the list controls, and the open service. |
| Suggestion | Accounts into `Checklist.tsx`, `ChecklistControls.tsx`, `OpenService.tsx`, `ScanTab.tsx`, and `format.ts`. Move into `MoveCheck.tsx` and `MoveItemStep.tsx`. |
| Decision | Accepted, 2026-10-30. |

### MOD-005

**Four Rust files are above 600 lines without their tests**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-SIZE |
| Found | 2026-10-30 at 76fa728 |
| Evidence | plugins/degoogle-gmail/backend/src/scan.rs is 837 lines, with no tests: jobs and storage 136-405, organization rules 407-689, header decoding 515-620 and 690-837. moving.rs is 825 before its tests, archive.rs 822 before its tests, and crates/core/src/lib.rs 740, with the plugin lifecycle at 203-298 and 599-740 and the journey place at 462-523. |
| Why it matters | Each holds two or three separate jobs. Header decoding is general mail parsing that belongs beside mbox.rs. |
| Suggestion | `scan.rs` → `headers.rs`. `moving.rs` → `moving/save.rs`. `archive.rs` → `mail_pass.rs` (and drop the copy in MOD-002). Core `lib.rs` → `lifecycle.rs` and `journey.rs`. |
| Decision | Accepted, 2026-10-30. |
| Fixed | 2026-10-30, in 11c38ea. Header decoding moved to backend/src/headers.rs (315 lines with tests), and scan.rs is 590. The mail header pass moved to backend/src/mail_pass.rs (221), and archive.rs is 661 with its tests. The save jobs moved to backend/src/moving/save.rs (260), and moving.rs is 640 with its tests. The core plugin lifecycle moved to crates/core/src/lifecycle.rs (236) and the journey place to journey.rs (84), and core lib.rs is 454. |

### MOD-006

**The part-page breadcrumb and title are copied, and Move borrows Prepare's stylesheet**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed 2026-10-30, in d5c05f7: packages/ui-kit/src/PartHeader.tsx draws the breadcrumb back, the title, an optional pill, and the lead. Prepare, Move, and Accounts use it, and `.crumb`, `.titleRow`, and `.title` are gone from Prepare.module.css and Accounts.module.css. Move.module.css became MoveSteps.module.css, the stylesheet of the Move part's steps, which Move, MoveItemStep, MoveCheck, Copy, and Followup import. No page imports Prepare.module.css but Prepare. Checked 2026-10-30 in the app at 1280×800 and 800×560 against gm-accounts, gm-move-guided, gm-move-check, gm-move-connect, and gm-prepare, with `fits` passing on every touched screen. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | The same breadcrumb markup is at Prepare.tsx:195-199, Move.tsx:96-100, and Accounts.tsx:158-162. `.crumb`, `.titleRow`, and `.title` are the same in Prepare.module.css:1-27 and Accounts.module.css:8-35. Move.tsx:22 imports `./Prepare.module.css`, and Copy.tsx and Followup.tsx use Move.module.css. packages/ui-kit/src/PageHeader.tsx has no breadcrumb. |
| Why it matters | Every part page in every plugin has this header (decision 2026-10-27), so it is a shared piece kept inside one feature. |
| Suggestion | A part-page header in ui-kit with a breadcrumb back, title, optional pill, and lead, or an extended `PageHeader`. |
| Decision | Accepted, 2026-10-30. |

### MOD-007

**Three copies of the web-address rule and of `counted`**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed 2026-10-30 for the UI, in d5c05f7: the one `isWebAddress` is in packages/plugin-client/src/desktop.ts, with the backend's rule (no whitespace anywhere). GuideEditor imports it, and ServiceGuide opens links through `openWebAddress`. GuideEditor and Move use format.ts's `counted`. The backend copies in catalog.rs and guide.rs are left to the backend session. Checked 2026-10-30 in the app at 1280×800 and 800×560 against gm-accounts, gm-move-guided, gm-move-check, gm-move-connect, and gm-prepare, with `fits` passing on every touched screen. |
| Found | 2026-10-30 at 76fa728 |
| Evidence | The http/https rule is in backend catalog.rs:374-386 and guide.rs:171-190, in ui GuideEditor.tsx:35-47, and in ServiceGuide.tsx:11 as `/^https?:\/\/[^\s/?#]+/i`, which unlike the others does not reject whitespace later in the address. `counted` is in ui/src/format.ts:7, GuideEditor.tsx:93, and Move.tsx:329, and they format numbers differently. |
| Why it matters | The two UI copies of the rule already differ. |
| Suggestion | One `isWebAddress` module both pages import (or the shared opener from ARCH-001), and `format.ts`'s `counted` everywhere. |
| Decision | Accepted, 2026-10-30. |

## Closed

### DEP-003

**block-buffer 0.10.4 can corrupt its cursor after a caught panic, with no fix on Tauri 2**

| Field | Value |
| --- | --- |
| Status | accepted-risk |
| Severity | High (by the rubric) |
| Confidence | high |
| Rule | SEC-DEP |
| Found | 2026-10-30 at 76fa728 |
| Evidence | GHSA-qwgh-2vcv-g2f7, fixed in 0.12.1. Path: block-buffer ← digest 0.10.7 ← sha2 0.10.9 ← tauri-codegen (build time) and wry 0.57.1. Needs a panic inside a digest callback that is then caught. |
| Why it matters | Hard to reach here, and digest 0.10 pins block-buffer 0.10 until Tauri moves to sha2 0.11. |
| Suggestion | Track it, and recheck when Tauri is next bumped. A candidate for accepted-risk. |
| Decision | Accepted risk. Recheck at the next Tauri bump, 2026-10-30. |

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
