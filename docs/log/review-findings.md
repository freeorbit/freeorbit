# Review findings

Last reviewed: 8114e1f on 2026-11-05, diff, plus uncommitted changes.
Deep reviewed: 8114e1f on 2026-11-05.
Deferred: 2 times, last at e227bb4 on 2026-11-05.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

None.

Rubric: [code-standards.md](../workflow/code-standards.md). Process: the `code-review-ledger` skill.

Findings from the `code-reviewer` agent, with Ken's verdict on each one. Only the skill writes this file. A finding keeps its ID for good.

Three groups, by what is left to do:

- **Open**: still needs work. Statuses proposed, accepted, deferred.
- **Fixed, waiting for review**: the fix is in, and the next review checks it is gone. Status fixed. The review moves it to Closed as verified, or back to Open as accepted if it is still there.
- **Closed**: nothing left to do, kept so it is not raised again. Statuses verified, rejected, accepted-risk, superseded. Its row and its details are in [review-findings-closed.md](review-findings-closed.md), so this file holds only what is left to do. Prefixes: `SEC-` code security, `DEP-` dependency advisory, `ARCH-` boundary or dependency rule, `MOD-` modularity and size, `NAME-` naming, `CMT-` comments, `STD-` a proposed standard.

## Summary

### Open

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [MOD-065](#mod-065) | Low | deferred | requests/ has 18 code files, and the Wait pieces form a group | plugins/downlink/ui/src/pages/requests |
| [MOD-051](#mod-051) | Low | deferred | A new plugin in test data also touches the stamp list and writes four stub entry points | tools/testdata/src/stamp.rs:16 |
| [MOD-043](#mod-043) | Low | deferred | tools/catalog/src has 20 files of three kinds | tools/catalog/src/check.rs:1 |
| [MOD-044](#mod-044) | Low | deferred | The catalog TUI's app.rs is 898 lines and holds four jobs | tools/catalog/src/tui/app.rs:1 |
| [NAME-004](#name-004) | Low | accepted | Ask has four meanings in the assistant code | crates/core/src/ai/proposal.rs:71 |
| [MOD-054](#mod-054) | Low | deferred | FinishRetire holds three screens in one 142-line body | plugins/uplink/ui/src/pages/finish/FinishRetire.tsx:12 |
| [MOD-046](#mod-046) | Low | deferred | Settings keeps Appearance and Storage inline while its other groups are their own files | apps/desktop/src/routes/settings/Settings.tsx:92 |
| [DEP-010](#dep-010) | Info | deferred | More packages behind their newest release, beyond DEP-007's list | `direct-outdated.txt` |
| [MOD-041](#mod-041) | Low | deferred | copy_pass is 136 lines | plugins/uplink/backend/src/moving/copy/run.rs:41 |
| [MOD-042](#mod-042) | Low | deferred | Prepare and Move are over the line | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:43 |
| [ARCH-008](#arch-008) | Medium | deferred | The shell and core carry the Gmail plugin's guide wording | `ProposalCard.tsx:29` |
| [SEC-007](#sec-007) | Low | deferred | The app's backup and data-folder commands take raw paths from the webview | `data.rs:47` |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [CMT-016](#cmt-016) | Low | fixed | Store helpers whose names do not say what they do have no comment | plugins/downlink/backend/src/requests/store.rs:95 |
| [ERR-011](#err-011) | Low | fixed | The company import tool's public functions return a bare String | plugins/downlink/tools/companies/src/lib.rs:72 |
| [MOD-068](#mod-068) | Low | fixed | Ask keeps its own hand list of rights | plugins/downlink/ui/src/pages/requests/AskStep.tsx:10 |
| [MOD-067](#mod-067) | Low | fixed | The received day is worked out twice in Rust | plugins/downlink/backend/src/requests/view.rs:29 |
| [MOD-066](#mod-066) | Low | fixed | The Requests list filters every request for each company, with two queries per request | plugins/downlink/backend/src/requests/view.rs:206 |
| [MOD-064](#mod-064) | Low | fixed | Two new Wait components and the overview are over 100 lines | plugins/downlink/ui/src/pages/requests/IdBox.tsx:15 |
| [ERR-010](#err-010) | Low | fixed | Ask drops a failed choices load and shows Loading for good | plugins/downlink/ui/src/pages/requests/AskStep.tsx:36 |
| [TEST-006](#test-006) | Low | fixed | Wait-step decisions in the UI have no test | plugins/downlink/ui/src/pages/requests/DueBox.tsx:12 |
| [MOD-063](#mod-063) | Low | fixed | The deadline rule is written into the Wait screens while the law files hold it | plugins/downlink/ui/src/pages/requests/WaitStep.tsx:86 |
| [UI-008](#ui-008) | Low | fixed | Letter ready in the list does not match the panel's check for a request kept by hand | plugins/downlink/backend/src/requests/view.rs:242 |
| [MOD-062](#mod-062) | Low | fixed | Open <company> on the overview opens the Requests page on its first row, not that company | plugins/downlink/ui/src/pages/overviewParts.ts:21 |
| [MOD-061](#mod-061) | Low | fixed | The overview and the Requests list group and label rows separately, and small helpers are copied | plugins/downlink/ui/src/pages/overviewParts.ts:30 |
| [MOD-060](#mod-060) | Low | fixed | The UI works out a request's status rules again, and picks the last answer in a different order from Rust | plugins/downlink/ui/src/pages/requests/DueBox.tsx:59 |
| [CMT-015](#cmt-015) | Low | fixed | Two comments say the opener allows only http and https, but it now allows mailto | apps/desktop/src-tauri/capabilities/default.json:4 |
| [SEC-047](#sec-047) | Low | fixed | Nothing checks that a shipped company's request form is https | plugins/downlink/tools/companies/src/lib.rs:55 |

## Open

### MOD-065

**requests/ has 18 code files, and the Wait pieces form a group**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FOLDER |
| Found | 2026-11-05 |
| Evidence | structure.txt: `plugins/downlink/ui/src/pages/requests: 18 code files`. Seven belong to Wait and five to Send; chunk 31 adds Follow up. |
| Why it matters | The folder is past the line and still growing. |
| Suggestion | Move them to `requests/wait/` and `requests/send/` in their own commit. |
| Decision | Defer to chunk 31: move into wait/ and send/ in its own commit, 2026-11-05. |

### MOD-051

**A new plugin in test data also touches the stamp list and writes four stub entry points**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-ADD |
| Note | 2026-11-05: chunk 30 adds scenario_today, another field every plugin row writes (tools/testdata/src/lib.rs:62). |
| Found | 2026-11-04 |
| Evidence | `stamp.rs` keeps its own plugin list apart from the registry. `downlink/mod.rs` writes `generate`, `write_fixtures`, `shape_check`, and `choose_archive` only to return `Err`, because `TestDataPlugin` requires them. |
| Why it matters | `project-structure.md` says a new plugin adds one registry row. |
| Suggestion | Carry the stamp values on `TestDataPlugin`, and make the archive, fixture, and profile entry points `Option<fn>`. |
| Decision | Defer, 2026-11-05 |

### MOD-043

**tools/catalog/src has 20 files of three kinds**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FOLDER |
| Note | 2026-11-05: now plugins/uplink/tools/catalog/src, 21 code files. |
| Found | 2026-11-03 at c2975d1 |
| Evidence | 20 direct code files. check.rs next to checks.rs is a real trap for a reader. |
| Why it matters | A reader cannot tell a command from shared plumbing. |
| Suggestion | Group the commands in a commands folder. |
| Decision | Defer, 2026-11-03: do when those files next change. |

### MOD-044

**The catalog TUI's app.rs is 898 lines and holds four jobs**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-SIZE |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. 2026-11-03: split into picker.rs, mouse.rs, review.rs and work.rs, but tui/app.rs is 602 lines, just over the 600 flag. The ticks (:520-543) and typing (:544-595) could go into one more impl App file. 2026-11-05: now plugins/uplink/tools/catalog/src/tui/app.rs, 602 lines, still over 600. |
| Found | 2026-11-03 |
| Evidence | `tools/catalog/src/tui/app.rs` is 898 lines, over the 600 flag. It holds the file picker (`:61-117`, `picker_key` at `:847-882`), the mouse (`:525-592`), the model and apply steps (`:418-481`), and the screen state with its keys. `tools/catalog/tests/tui.rs` tests it through `App::new`. |
| Why it matters | A change to the picker, the mouse, or the work steps means reading the whole file. |
| Suggestion | Move the picker to `picker.rs` and the mouse to `mouse.rs`, each as its own `impl App` block, since `picker_key` changes `App`. Keep the state and keys in `app.rs`. |
| Decision | Defer, two lines over in a maintainer tool, 2026-11-03. |

### NAME-004

**Ask has four meanings in the assistant code**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: the type is ModelRequest (chat.rs:129), but proposal.rs:71, :86 and :107 still name the value ask, against the word list (project-structure.md:179). Fixed in chunk 19g, 2026-11-03. 2026-11-04: still present at crates/core/src/ai/chat.rs:421, fn ask for a model request. The proposal.rs lines are gone. Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. 2026-11-05: still present. actions.rs:140 names a ModelRequest closure `ask` (chat.rs:144), also in the test at chat.rs:469. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | Ask (chat.rs:118), ProposalAsk (assistant.rs:31), ToolAsk and asking (types.rs:56, :65), PlannedTool.ask and ToolPermission::Ask. |
| Why it matters | A reader works out from context which is meant, in code that decides what is sent where. |
| Suggestion | Name the request ModelRequest, and add a line to the word list. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### MOD-054

**FinishRetire holds three screens in one 142-line body**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Found | 2026-11-04 |
| Evidence | `FinishRetire.tsx:12-154` renders the finished summary, the choice, and the delete confirmation. |
| Why it matters | A reader has to hold three states at once to change one. |
| Suggestion | Split into `Retired`, `RetireChoice`, and `RetireDialog`. |
| Decision | Defer, 2026-11-05 |

### MOD-046

**Settings keeps Appearance and Storage inline while its other groups are their own files**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Found | 2026-11-03 |
| Evidence | Settings at Settings.tsx:92 is 160 lines (structure.txt), in a 285-line file. Updates, Assistant, and Tool servers are their own components (:166, :218, :222). Appearance (:168-216) and Storage (:137-164) are inline. |
| Why it matters | A change to the look settings means reading the folder and backup state too, while the split already exists for the other groups. |
| Suggestion | Move Appearance to AppearanceGroup.tsx, with its constants and Segmented, and optionally Storage to StorageGroup.tsx. |
| Decision | Defer, split when Settings next changes for its own reason, 2026-11-03. |

### DEP-010

**More packages behind their newest release, beyond DEP-007's list**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Info |
| Confidence | High |
| Rule | SEC-DEP |
| Note | 2026-11-03: zip is locked at 9.1.3 with 9.3.0 out (was 9.2.2), and rustls 0.23.46 sits beside 0.24.0-dev.2, a dev release that does not count. No advisory. direct-outdated.txt:5, :14. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `direct-outdated.txt`: quick-xml 0.41.0 to 0.42.0, zip 9.1.3 to 9.2.2, psl 2.1.245 to 2.1.246, sha2 0.10.9 to 0.11.1. `pnpm-outdated.json`: @tauri-apps/plugin-dialog and lucide-react. None has an advisory. |
| Why it matters | No fix asked for. quick-xml and zip parse untrusted archives, and both had advisories before. |
| Suggestion | None required. Take them at the next dependency pass. |
| Decision | Defer to the next dependency pass, 2026-11-02. |

### MOD-041

**copy_pass is 136 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | 2026-11-03: the folder moved to plugins/uplink in chunk 19g. copy/run.rs:41-176 still present. |
| Found | 2026-11-03 at c2975d1 |
| Evidence | run.rs:41-176 holds setup, a save closure, a 50-line copy_one closure, two source arms, and the finish. The ? at :142, :147, :161, and :164 skips a best-effort sign out. |
| Why it matters | A reader has to hold every closure capture at once. |
| Suggestion | Move copy_one into a small struct with a method for a message and one for a checkpoint. |
| Decision | Defer, 2026-11-03: do when those files next change. |

### MOD-042

**Prepare and Move are over the line**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | 2026-11-03: the folder moved to plugins/uplink in chunk 19g. Prepare.tsx:43-209 and Move.tsx:28-142 still over the line. |
| Found | 2026-11-03 at c2975d1 |
| Evidence | Prepare.tsx:44-208 is 165 lines, and Move.tsx:29-141 is 113. |
| Why it matters | Prepare holds loading, polling, five handlers, and the render. |
| Suggestion | Split Prepare by its sections, and move status logic into a pure helper. |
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

### CMT-016

**Store helpers whose names do not say what they do have no comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-CMT |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `store.rs:95` `offer_for`, `:44` `read`, and `view.rs:117` `choices` (falls back to the first law) have no comment. |
| Why it matters | Their rules cannot be seen from their names. |
| Suggestion | Add one line to each. |
| Decision | Accept, fix now, 2026-11-05. |

### ERR-011

**The company import tool's public functions return a bare String**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `lib.rs:72` `import` and `:111` `write` return `Result<_, String>`. Uplink's catalog tool has `CatalogError` (from ERR-007). |
| Why it matters | The two plugin tools now differ, and CS-ERR asks for the crate's error type. |
| Suggestion | Add a small error type, as the catalog tool does. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-068

**Ask keeps its own hand list of rights**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `AskStep.tsx:10` `const ORDER: RightId[]`, used by `toggle` (`:51-53`). Rust already orders rights (`RightId::ALL`). |
| Why it matters | A right added to a law file and `RightId` would show, and toggling it would drop it silently. |
| Suggestion | Order by `choices.map(c => c.id)`. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-067

**The received day is worked out twice in Rust**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `view.rs:29-39` `due_for` repeats `progress.rs:100-106` `received`. `due_preview` uses the first and `deadline` the second. |
| Why it matters | The preview and the saved due date come from two copies of one rule. |
| Suggestion | Have `due_for` call `received(law, sent, by, None)`. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-066

**The Requests list filters every request for each company, with two queries per request**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-LIST |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `view.rs:206-210` filters stored rows inside the loop over companies; `:198-201` runs `details_for` and `events_for` per request; `request()` loads every company to find one. The overview polls every 5 s. |
| Why it matters | The work grows faster than the data. Same case as MOD-056. |
| Suggestion | Group by company once, read details and events in one query each, and have `request()` read one company. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-064

**Two new Wait components and the overview are over 100 lines**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `DueBox.tsx:20` is 121 lines, `IdBox.tsx:15` 129, `Overview.tsx:49` 155 (structure.txt). Each holds two jobs. |
| Why it matters | A reader has to hold two jobs to change one. |
| Suggestion | Split DueBox into DueSummary and ChangeDates, IdBox into ProofBox and ReplyBox, and give Overview a LateAndSoon component. |
| Decision | Accept, fix now, 2026-11-05. |

### ERR-010

**Ask drops a failed choices load and shows Loading for good**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `AskStep.tsx:36-38` sets empty choices on failure with no error; `:65` shows "Loading the choices…" whenever `choices` is empty. |
| Why it matters | The user waits on a load that already failed. Same pattern as ERR-008. |
| Suggestion | Keep the error and show it with `ErrorLine`; show Loading only while the call runs. |
| Decision | Accept, fix now, 2026-11-05. |

### TEST-006

**Wait-step decisions in the UI have no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | No tests for `DueBox.tsx:12-17` `dayOne`, `:59-68`, the `:88` replaces, `WaitStep.tsx:15-26` `marksFor`, `:69`, or `:82` `capped`. |
| Why it matters | These lines decide what the user is told about lateness and which marks they may make. |
| Suggestion | Move them into pure functions with tests, and pass the due box bare numbers. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-063

**The deadline rule is written into the Wait screens while the law files hold it**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | "one month" and "two more months" are fixed text in `WaitStep.tsx:86-87`, `:114`, `MarkForm.tsx:88`, `IdBox.tsx:122`, `:130`. The law files hold `months`, `extension_months`, `extension_words`; `RequestView` carries only `rule_words`, and `DueBox.tsx:12-17` string-replaces them. |
| Why it matters | A law with another period would show wrong deadlines, and a rewording in a law file breaks `dayOne`. Same case as MOD-053. |
| Suggestion | Carry `extension_words` and a due-box line or the month numbers on `RequestView`. |
| Decision | Accept, fix now, 2026-11-05. |

### UI-008

**Letter ready in the list does not match the panel's check for a request kept by hand**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-STATUS |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `view.rs:242-244` sets `letter_ready` from rights, name, and account. For a by-hand request `blanks` is empty (`view.rs:292-302`) and `LetterStep.tsx:99` checks only that the text is not empty. |
| Why it matters | A by-hand request with its letter written shows Not sent while the panel counts it ready. |
| Suggestion | Work out `letter_ready` as blanks empty and letter not empty, shared by `requests()` and `request()`. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-062

**Open <company> on the overview opens the Requests page on its first row, not that company**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-DEAD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `overviewParts.ts:21,23,25` sets `Suggestion.row`, read only by its test. Every overview button calls `openPart(PLUGIN, "requests")`, and `Requests.tsx:25` opens the first row. |
| Why it matters | The button names one company and the click shows another. |
| Suggestion | Pass the request key through the part link and select it, or drop `row` and name no company. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-061

**The overview and the Requests list group and label rows separately, and small helpers are copied**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `rows.ts:51-61` `groupRows` and `overviewParts.ts:30-38` `blocks` use the same filters. `Overview.tsx:34-36` says "Not started" where `rows.ts:34-37` says "Not sent". The way is worded twice (`DueBox.tsx:60`, `progressLines.ts:78`), the day count three times, and `Overview.tsx:88` can read "1 companies". |
| Why it matters | A change to a group rule or phrase has to be made in two places, and the two pages already differ. |
| Suggestion | Build `blocks` from `groupRows`'s filters; one unsent label, one `wayWords`, one `daysBetween`; use `companiesLine` in the lead. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-060

**The UI works out a request's status rules again, and picks the last answer in a different order from Rust**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `DueBox.tsx:59` repeats `owes_answer` (`progress.rs:203-208`). `WhatCame.tsx:8-10`, `progressLines.ts:123-124`, and `WaitStep.tsx:53` take the last answer by entry order; Rust `status()` uses `ordered()`, date order. `eventLine` decides full or part again. |
| Why it matters | An older-dated answer entered after a newer one would make the status and the missing box disagree. |
| Suggestion | Have `RequestView` carry `owesAnswer`, the last answer's ticks, and `missing`, worked out in Rust from `ordered()`. |
| Decision | Accept, fix now, 2026-11-05. |

### CMT-015

**Two comments say the opener allows only http and https, but it now allows mailto**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `default.json:4` says "http and https only" while `:12` allows `mailto:*`. `desktop.ts:40` says only http and https leave the app; `openMailDraft` (`:52-60`) opens `mailto:`. |
| Why it matters | The next reviewer of what the webview may open would read the wrong scope. |
| Suggestion | Reword both comments to name the `mailto:` drafts. |
| Decision | Accept, fix now, 2026-11-05. |

### SEC-047

**Nothing checks that a shipped company's request form is https**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | SEC-NET |
| Note | Fixed in the chunk 30 commit, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `lib.rs:55` copies `form: text(record.webform)` with no scheme check. `list.rs:95-101` checks only that a contact exists. `Ways.tsx:115` opens `form` with `openWebAddress`, which accepts `http://` (`format.ts:34`), and `capabilities/default.json:12` allows `http://*`. No shipped `form =` line is `http://` today. |
| Why it matters | The next import could ship a plain-http form. The user would paste a letter with their name and account into a page someone on the network could read or change. The regulator pages had the same gap, closed by a test requiring `https://`. |
| Suggestion | Have the importer refuse or flag a `webform` that is not `https://`, and test that every shipped `form` starts with `https://`. A form the user adds stays as entered. |
| Decision | Accept, fix now, 2026-11-05. |

