# Review findings

Last reviewed: c9b16fd on 2026-11-07, diff, plus uncommitted changes.
Deep reviewed: 36cd27f on 2026-11-06.
Deferred: 1 times, last at ad8bbf4 on 2026-11-07.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `67978e5..c9b16fd` and uncommitted | 2026-11-07 | diff |
| `36cd27f..67978e5` and uncommitted | 2026-11-06 | diff |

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
| [MOD-081](#mod-081) | Low | accepted | Date and list wording helpers are rewritten per package | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:31 |
| [E2E-046](#e2e-046) | Info | deferred | A localized Takeout is read as having no mail | uplink-prepare |
| [MOD-071](#mod-071) | Low | deferred | FollowStep holds two screens, and RequestPanel holds the path | plugins/downlink/ui/src/pages/requests/follow/FollowStep.tsx:35 |
| [DEP-010](#dep-010) | Info | deferred | More packages behind their newest release, beyond DEP-007's list | `direct-outdated.txt` |
| [MOD-051](#mod-051) | Low | deferred | A new plugin in test data also touches the stamp list and writes four stub entry points | tools/testdata/src/stamp.rs:16 |
| [MOD-043](#mod-043) | Low | deferred | tools/catalog/src has 20 files of three kinds | tools/catalog/src/check.rs:1 |
| [MOD-044](#mod-044) | Low | deferred | The catalog TUI's app.rs is 898 lines and holds four jobs | tools/catalog/src/tui/app.rs:1 |
| [NAME-004](#name-004) | Low | accepted | Ask has four meanings in the assistant code | crates/core/src/ai/proposal.rs:71 |
| [MOD-054](#mod-054) | Low | deferred | FinishRetire holds three screens in one 142-line body | plugins/uplink/ui/src/pages/finish/FinishRetire.tsx:12 |
| [MOD-046](#mod-046) | Low | deferred | Settings keeps Appearance and Storage inline while its other groups are their own files | apps/desktop/src/routes/settings/Settings.tsx:92 |
| [MOD-041](#mod-041) | Low | deferred | copy_pass is 136 lines | plugins/uplink/backend/src/moving/copy/run.rs:41 |
| [MOD-042](#mod-042) | Low | deferred | Prepare and Move are over the line | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:43 |
| [ARCH-008](#arch-008) | Medium | deferred | The shell and core carry the Gmail plugin's guide wording | `ProposalCard.tsx:29` |
| [SEC-007](#sec-007) | Low | deferred | The app's backup and data-folder commands take raw paths from the webview | `data.rs:47` |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [MOD-089](#mod-089) | Info | fixed | The task names are copied into the checklist tag | plugins/uplink/ui/src/pages/accounts/suggestedTag.ts:3 |
| [ERR-020](#err-020) | Info | fixed | Every tab mounts its own Find and Check, so leaving a service clears the topic once per tab | plugins/uplink/ui/src/pages/accounts/ServiceGuide.tsx:335 |
| [ERR-019](#err-019) | Low | fixed | A refused task rename looks like success, and a failed save leaves the rename done | plugins/uplink/ui/src/pages/accounts/GuideEditor.tsx:166 |
| [ERR-018](#err-018) | Low | fixed | The guide loads twice, and a late answer can blank the open service | plugins/uplink/ui/src/pages/accounts/ServiceGuide.tsx:138 |
| [MOD-087](#mod-087) | Low | fixed | guide.rs holds six jobs in 718 lines | plugins/uplink/backend/src/services/guide.rs:1 |
| [MOD-086](#mod-086) | Low | fixed | The row's suggested task and the tab a service opens on come from two category rules | plugins/uplink/backend/src/services/guide.rs:659 |
| [ERR-017](#err-017) | Low | fixed | The assistant reads every `PluginError::Other` from `request()` as gone | plugins/downlink/backend/src/assistant.rs:94 |
| [CMT-020](#cmt-020) | Low | fixed | `requests::view::request` has no comment | plugins/downlink/backend/src/requests/view.rs:479 |
| [MOD-085](#mod-085) | Low | fixed | LetterStep holds the reword flow beside the letter form | plugins/downlink/ui/src/pages/requests/LetterStep.tsx:35 |
| [NAME-007](#name-007) | Low | fixed | sends means two things in the manifest | crates/plugin-api/src/manifest.rs:39 |
| [MOD-084](#mod-084) | Low | fixed | Companies and Accounts grew past 100 lines with the hand-over | plugins/downlink/ui/src/pages/prepare/Companies.tsx:24 |
| [MOD-083](#mod-083) | Low | fixed | The already-on-the-list sets are built twice in Downlink | plugins/downlink/backend/src/companies/handover.rs:85 |
| [MOD-082](#mod-082) | Low | fixed | Whether an Uplink company can be edited is decided in SQL and again in the UI | plugins/downlink/backend/src/companies/mine.rs:219 |
| [MOD-080](#mod-080) | Low | fixed | The shell copies Downlink's tested today() without its test | apps/desktop/src/shell/HandoverDialog.tsx:19 |
| [UI-010](#ui-010) | Low | fixed | The hand-over dialog shows no loading state | apps/desktop/src/shell/HandoverDialog.tsx:102 |
| [ERR-016](#err-016) | Low | fixed | The hand-over dialog mixes the page's request with an offer that may be stale | apps/desktop/src/shell/HandoverDialog.tsx:45 |
| [MOD-079](#mod-079) | Low | fixed | handover_targets offers a target that handover_offer then refuses | crates/core/src/handover.rs:91 |
| [MOD-078](#mod-078) | Low | fixed | Downlink accepts a hand-over only from Uplink, while its manifest and core offer it to any sender | plugins/downlink/backend/src/companies/handover.rs:25 |
| [SEC-051](#sec-051) | Low | fixed | A plugin update that adds sends or receives is never shown to an existing install | crates/core/src/updates.rs:15 |
| [SEC-050](#sec-050) | Low | fixed | The hand-over dialog names the receiver from the page's event, not from core | apps/desktop/src/shell/HandoverDialog.tsx:80 |
| [SEC-049](#sec-049) | Low | fixed | Send re-reads the items, so the copy can hold fields the user never saw | crates/core/src/handover.rs:143 |
| [E2E-050](#e2e-050) | Info | fixed | No late proposal on a finished Proton journey | uplink-finish-watch |
| [E2E-051](#e2e-051) | Info | fixed | A contact with two emails shows one address in Tell your contacts | uplink-notify |
| [E2E-049](#e2e-049) | Info | fixed | D19 and D20 test data disagree with the scenarios and the shipped catalog | uplink test data |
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
| [MOD-060](#mod-060) | Low | fixed | The UI works out a request's status rules again, and picks the last answer in a different order from Rust | plugins/downlink/ui/src/pages/requests/DueBox.tsx:59 |

## Open

### MOD-081

**Date and list wording helpers are rewritten per package**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | SentLine uses ui-kit's shortDate (chunk 26). The Downlink dates.ts move is still to do. Done: Downlink's dates are in pages/dates.ts, built on ui-kit's shortDate ("4 Nov 2026"), with dayMonth ("4 Nov") and monthYear ("Nov 2026"). |
| Found | 2026-11-06 |
| Evidence | Accounts adds a dayLabel with its own MONTHS that matches ui-kit's shortDate. Uplink's format.ts has a different dayLabel. Downlink's companyLines.ts has a third MONTHS, and 14 Downlink files outside companies import its dates. The list join is in handoverLines.ts and LetterStep.tsx. |
| Why it matters | One date format has three versions, names mean two formats, one helper is untested, and a shared piece sits in a feature file. |
| Suggestion | Use ui-kit's shortDate in SentLine, and move Downlink's date helpers into a dates.ts built on ui-kit's. |
| Decision | Accept. SentLine uses ui-kit's shortDate now; the Downlink dates.ts move is its own task, 2026-11-06. |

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
| Decision | Defer until the shape check of a real export, 2026-11-06. |

### MOD-071

**FollowStep holds two screens, and RequestPanel holds the path**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | Confidence would be settled by Ken's view on two modes in one component, as ForwardMail was. |
| Found | 2026-11-05 |
| Evidence | `FollowStep.tsx:35-218` is 183 lines: shared state, four handlers, the reminder screen (`:116-151`) and the complaint screen (`:153-217`), sharing only `letter` and `copy`. `RequestPanel.tsx:68-213` is 145 lines, and the path `<ol>` (`:132-162`) has its own target logic (`:112-119`). |
| Why it matters | To change the complaint screen a reader has to hold the reminder's draft and mail state too. |
| Suggestion | Split into `ReminderStep` and `ComplaintStep` around a shared letter editor, and move the path to `RequestPath`. |
| Decision | Defer: split when one of the screens next changes, 2026-11-05. |

### DEP-010

**More packages behind their newest release, beyond DEP-007's list**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Info |
| Confidence | High |
| Rule | SEC-DEP |
| Note | 2026-11-03: zip is locked at 9.1.3 with 9.3.0 out (was 9.2.2), and rustls 0.23.46 sits beside 0.24.0-dev.2, a dev release that does not count. No advisory. direct-outdated.txt:5, :14. 2026-11-05 at 4d59535: psl locked at 2.1.245 with 2.1.247 out; @vitejs/plugin-react 6.1.2 to 6.2.1; zip 9.1.3 to 9.3.0 and quick-xml 0.41.0 to 0.42.0 still behind. No advisory. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `direct-outdated.txt`: quick-xml 0.41.0 to 0.42.0, zip 9.1.3 to 9.2.2, psl 2.1.245 to 2.1.246, sha2 0.10.9 to 0.11.1. `pnpm-outdated.json`: @tauri-apps/plugin-dialog and lucide-react. None has an advisory. |
| Why it matters | No fix asked for. quick-xml and zip parse untrusted archives, and both had advisories before. |
| Suggestion | None required. Take them at the next dependency pass. |
| Decision | Defer to the next dependency pass, 2026-11-02. |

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

### MOD-089

**The task names are copied into the checklist tag**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in the chunk 34 commit: FoundService carries suggestedLabel from TaskId::label. |
| Found | 2026-11-07 |
| Evidence | `suggestedTag.ts:3-8` repeats `TaskId::label()` from `catalog/types.rs:142-149`. Rust sends labels on `GuideTab` but not on `FoundService`. |
| Why it matters | A renamed task drifts on the checklist tag. |
| Suggestion | Send the suggested task's label on the row from Rust. |
| Decision | Accept, fix now, 2026-11-07. |

### ERR-020

**Every tab mounts its own Find and Check, so leaving a service clears the topic once per tab**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in the chunk 34 commit: GuideView sets up Find and Check once and passes them to each tab. |
| Found | 2026-11-07 |
| Evidence | `GuideView` mounts a `TabGuide` per tab (`:311-315`). Each calls `useProposalAsk`, whose cleanup calls `commands.clearAssistantTopic` (`:267-270`). `WhyLine` adds one more. |
| Why it matters | Extra calls, and a separate busy and error state per tab for one panel topic. |
| Suggestion | Call useProposalAsk once and pass its buttons down. |
| Decision | Accept, fix now, 2026-11-07. |

### ERR-019

**A refused task rename looks like success, and a failed save leaves the rename done**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-ERR |
| Note | Fixed in the chunk 34 commit: the guide saves first, then the rename, and a refused name returns a message. |
| Found | 2026-11-07 |
| Evidence | `GuideEditor.tsx:166-169` awaits `uplinkRenameTask`, then `uplinkSaveGuide`. `rename_task_with` (`guide.rs:362-371`) skips a blank or taken name and still returns Ok. |
| Why it matters | The user sees Save succeed while the name stayed, and a save refused on a link address keeps the new name. |
| Suggestion | Save the guide first, then rename, and return a message when a name is refused. |
| Decision | Accept, fix now, 2026-11-07. |

### ERR-018

**The guide loads twice, and a late answer can blank the open service**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in the chunk 34 commit: one guarded load keyed on organization, guide, and category, with errors shown. |
| Found | 2026-11-07 |
| Evidence | Lines 120-135 load with a `gone` guard. Lines 138-140 load again on organization, guide, and category, with no guard and the error swallowed (`() => undefined`). Both fire on every row change. |
| Why it matters | A late answer for the last service leaves `current` null and the detail blank, silently. |
| Suggestion | One effect with the guard and a key of organization, guide, and category, reporting errors through setError. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-087

**guide.rs holds six jobs in 718 lines**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SIZE |
| Note | Fixed in the chunk 34 commit: guide/ holds mod.rs (406 lines before tests), tasks.rs, stored.rs, and tidy.rs. |
| Found | 2026-11-07 |
| Evidence | Tests start at line 719. It holds the tab view (100-227), save and clear (229-299), own tasks (301-465), row marking (467-490), export reads (492-557), and link and section tidying (559-654). |
| Why it matters | A change to own tasks and a change to link rules land in one file past the size line. |
| Suggestion | Split into guide/mod.rs for the view and save, tasks.rs for own tasks, tidy.rs for web_address and tidying, and put the export reads beside the export. |
| Decision | Accept, fix now, 2026-11-07. |

### MOD-086

**The row's suggested task and the tab a service opens on come from two category rules**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in the chunk 34 commit: placement::placed_category and one service lookup serve the list and the open service; a test compares each row's tag with its opening tab. |
| Found | 2026-11-07 |
| Evidence | The list places a row with `placement::classify` and the user's choice (`placement.rs:130-138`, `:183-186`), and `mark_rows` reads that `category_id`. `shipped_service` (`guide.rs:659-680`) settles the category again its own way, and forces Unsorted for an added row. For an added row, `FoundService.suggested` and `ServiceGuide.opens` can already disagree. No test compares them. |
| Why it matters | GM-34 says the row tag and the tab that opens first name the same task. |
| Suggestion | Settle a row's category in one placement function that both use, and test that the two values agree. |
| Decision | Accept, fix now, 2026-11-07. |

### ERR-017

**The assistant reads every `PluginError::Other` from `request()` as gone**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ERR |
| Note | Fixed in the chunk 33 commit: the assistant asks request_exists first and passes every other error on. A D16 test covers a request that is not there. |
| Found | 2026-11-06 |
| Evidence | `assistant.rs:94` maps any `PluginError::Other(_)` to `Ok(None)`. Today the `Other` errors `request()` can reach are both gone cases: `store.rs:76` (request) and `companies/mine.rs:133` (company). `Other` is built from any `String` (`crates/plugin-api/src/error.rs:32`). |
| Why it matters | A new `Other` added inside `request()` would be swallowed, and the panel would show no topic instead of the error. |
| Suggestion | Return a distinct not-found error, or an Option, for a missing request or company, and match on that. |
| Decision | Accept, fix now, 2026-11-06. |

### CMT-020

**`requests::view::request` has no comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in the chunk 33 commit: request() says what it returns and when it fails. |
| Found | 2026-11-06 |
| Evidence | `pub fn request` has no comment above it, while `letter_check` above it does. `assistant.rs:92` now depends on its failure when a request or company has gone. |
| Why it matters | The contract the assistant relies on, which errors mean gone, is written nowhere. |
| Suggestion | Add a one-line comment saying what it returns and when it fails. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-085

**LetterStep holds the reword flow beside the letter form**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | Fixed in the chunk 33 commit: the reword flow moved to useReword.ts and RewordChoice.tsx. LetterStep is 186 lines, the letter form it had before the chunk. |
| Found | 2026-11-06 |
| Evidence | `LetterStep` runs from line 35 to 249. Lines 49-59, 109-135 and 164-169 hold the reword job: the `canReword` gate, the draft poll, the check effect, `endReword`, `useReworded`, and the reworded textarea, next to the letter form and its actions. |
| Why it matters | The reword is a separate job from the letter form, so a change to either means reading about 200 lines. |
| Suggestion | Move the reword state, the check effect, and the reworded view into a `useReword` hook or `RewordLetter` component next to `reword.ts`. |
| Decision | Accept, fix now, 2026-11-06. |

### NAME-007

**sends means two things in the manifest**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-NAME |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | Manifest.sends is the lists handed to a plugin, and ToolUse.sends (:98) is plain words about what goes to a tool server. Both sit in plugins/uplink/manifest.toml. |
| Why it matters | Two meanings in one hand-edited file and in permissionLines.ts. |
| Suggestion | Rename one, such as hands_over and takes for the hand-over, or ToolUse.what_goes. |
| Decision | Accept, rename the hand-over keys to hands_over and takes, 2026-11-06. |

### MOD-084

**Companies and Accounts grew past 100 lines with the hand-over**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | The scanner gives Companies 143 lines and Accounts.tsx:124 127 lines. The hand-over added targets, sent state, a listener, and buttons. |
| Why it matters | Each body mixes jobs that change for different reasons. |
| Suggestion | Split Companies into SearchPanel and CompanyLists, and move Accounts' hand-over into a SendTo component. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-083

**The already-on-the-list sets are built twice in Downlink**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | mine.rs pick and handover.rs receive both build slug and folded-name sets from the company table. |
| Why it matters | The duplicate rule (DR-03, DR-05) lives in two copies. |
| Suggestion | Add one existing(tx) helper in companies/, used by pick and receive. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-082

**Whether an Uplink company can be edited is decided in SQL and again in the UI**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | SQL allows an edit on origin = 'own' OR (origin = 'uplink' AND slug IS NULL). Companies.tsx:332 uses checked === null, and companyLines.ts groups on checked. |
| Why it matters | The UI works the rule out again, as MOD-060 and MOD-069 fixed elsewhere. It agrees only because slug and checked are written together. |
| Suggestion | Add editable, and matched, to MyCompany from Rust, and read them in the UI. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-080

**The shell copies Downlink's tested today() without its test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | It repeats plugins/downlink/ui/src/pages/today.ts. Only the Downlink copy has today.test.ts. |
| Why it matters | Two packages read the test-day hook, and the shell copy is unchecked. |
| Suggestion | Move today() to a pure plugin-client subpath, import it in both, and keep one test. |
| Decision | Accept, fix now, 2026-11-06. |

### UI-010

**The hand-over dialog shows no loading state**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-UI |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | The list renders only once offer is set. Until then there is a disabled Send and no line saying the list is loading. |
| Why it matters | With a long checklist the dialog looks empty and Send looks broken. |
| Suggestion | Show a short "Loading the list" line while offer and error are both null. |
| Decision | Accept, fix now, 2026-11-06. |

### ERR-016

**The hand-over dialog mixes the page's request with an offer that may be stale**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | The offer is set when handoverOffer resolves, with no check that the request is still the same or open. The title uses request.toName, and Send goes to offer.to (:66). |
| Why it matters | Open for one target, cancel, open another: a late first offer names the second plugin but sends to the first. It needs two targets, and today there is one. |
| Suggestion | Ignore a reply for an older request, with an id or a gone flag, and show only the offer's names. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-079

**handover_targets offers a target that handover_offer then refuses**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | handover_targets adds a target when the receiver declares the kind. handover_fields also refuses when the pair shares no field. tests/handover.rs has no such case. |
| Why it matters | The rule is written twice and the copies disagree. A pair with no shared field gets a button whose dialog only shows an error. |
| Suggestion | Have handover_targets call shared_fields and skip a pair with none, and add the test. |
| Decision | Accept, fix now, 2026-11-06. |

### MOD-078

**Downlink accepts a hand-over only from Uplink, while its manifest and core offer it to any sender**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | FROM = "uplink" refuses any other sender at :73. The manifest says "Services you send from another plugin", and core's handover_targets lists Downlink for any plugin that sends services. |
| Why it matters | Two places decide who may send. A second sender would get a button that always fails, and the approved line says something the code does not do. |
| Suggestion | Pick one owner: drop the from check, or let receives name its senders and have core filter on it. |
| Decision | Accept, fix now, 2026-11-06. |

### SEC-051

**A plugin update that adds sends or receives is never shown to an existing install**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-CMD |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | required_lines holds only accounts and hosts, so new_lines never reports a new [[sends]] or [[receives]]. This chunk adds both. The install prompt shows them as required (permissionLines.ts, optional: false). |
| Why it matters | An existing install gets a new way for data to move between plugins without the line a new install shows. Each send still needs approval, and nothing leaves the computer. The module header says only lines reaching outside the computer count, so this may be intended. |
| Suggestion | Add sends:<kind> and receives:<kind> to required_lines, or record in decisions.md that hand-over lines, like storage, do not hold an update back. |
| Decision | Accept, fix now, 2026-11-06. |

### SEC-050

**The hand-over dialog names the receiver from the page's event, not from core**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | SEC-CLAIM |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | const toName = request.toName comes from the CustomEvent a plugin page sends (plugin-client/src/handover.ts). It builds the title, the lead, and the list's label. Core's HandoverOffer.toName is loaded but not used for them. |
| Why it matters | The words naming where the data goes come from the sending page, while core picks the receiver from to. A sandboxed plugin would control this line. |
| Suggestion | Use offer.toName and offer.kind once the offer loads. Trust only to and kind from the event. |
| Decision | Accept, fix now, 2026-11-06. |

### SEC-049

**Send re-reads the items, so the copy can hold fields the user never saw**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-CLAIM |
| Note | Fixed in chunk 26, uncommitted on app/chunk-26-handover. |
| Found | 2026-11-06 |
| Evidence | handover_send calls handover_offer again and keeps a ticked item by its key only. It refuses only when a key is gone, and never compares the fields with what the dialog showed. The dialog says "Only what is shown goes" (HandoverDialog.tsx:126). |
| Why it matters | If the checklist changes while the dialog is open, Downlink gets the new name or domains, not the ones the user approved. |
| Suggestion | Have the dialog send back the field values it showed, or a hash per key, and refuse with "The list changed since you opened it" when they differ. |
| Decision | Accept, fix now, 2026-11-06. |

### E2E-050

**No late proposal on a finished Proton journey**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Low |
| Rule | D09: from gmail-finished-dormant or -deleted, the late batch's third service is proposed |
| Note | Question for Ken, kept without a replay. The spec moves D09 to an invented readable provider (2026-11-06). Not built: scenarios can pick only shipped providers. See open-questions.md. D09's states moved to Fastmail with a GreenMail watch mailbox (decided 2026-11-06). Replayed: Orbitline proposed after finishing, nothing new while stopped. |
| Found | 2026-11-06 |
| Evidence | Both finished scenarios show Nothing to review, and say a Proton mailbox cannot be read. |
| Why it matters | The D09 line cannot hold on Proton, so the data or the scenario is wrong. |
| Suggestion | Say which provider D09's late batch applies to, or build the state on an IMAP provider. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-051

**A contact with two emails shows one address in Tell your contacts**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Low |
| Rule | D11; GM-20 does not say which address is used |
| Note | Question for Ken, kept without a replay. Settled in the 2026-11-06 test-data refresh, branch uplink/test-data-e2e-1. |
| Found | 2026-11-06 |
| Evidence | Person 0 has person-0@example.com and person-0.work@example.com in the vCard. The list shows only the first. |
| Why it matters | It is unclear who is told. |
| Suggestion | Say which address is used, or let the user pick. The spec's Gaps already ask this. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-049

**D19 and D20 test data disagree with the scenarios and the shipped catalog**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | D19 table, D20 passing run |
| Note | Question for Ken, kept without a replay. It goes to the next test-data refresh. Settled in the 2026-11-06 test-data refresh, branch uplink/test-data-e2e-1. |
| Found | 2026-11-06 |
| Evidence | D19 says paypal.com has no guide, but the app shows PayPal's shipped guide; City Permits shows No guide yet. D20 expects First Harbor Bank's update note, which shows on Netflix. Own guides in the scenario differ from the D19 text. |
| Why it matters | Those passing-run lines cannot be checked as written. |
| Suggestion | Refresh D19 and D20 to the scenarios, or have the scenarios carry the dataset's own catalog. |
| Decision | Accept, fix later, 2026-11-06. |

### E2E-048

**There is no advanced mode setting, so the on and off runs cannot be done**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | GM-24, D13, D19 |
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
| Rule | D02: the split archive is accepted only when all parts are present |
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
| Rule | GM-20; D11: in no-send mode nothing is sent from the app |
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
| Rule | GM-20; D11: the failed recipients are listed and only those are retried |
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
| Rule | GM-26; D14: the summary says contacts and calendars need a Takeout archive and shows no zero |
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
| Rule | GM-18: Next opens the next service in the list as filtered, and goes back to the first after the last; D19 |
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
| Rule | GM-06; D13 refuses the old address mara.lindqvist@gmail.test |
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
| Rule | D3, D4, D6 |
| Note | Replayed 2026-11-05. Replay: `downlink-residence-set › … type "Search the list of companies" kettle` The Info is a question for Ken, not a fault. Designer refresh on 2026-11-05 (DR-03, DR-04, DR-06, DR-07): D3 and D6 say the walk runs on the shipped list, with checks that need the invented list marked unit; D6 uses 123Greetings.com Inc., 1plusX GmbH, IONOS Cloud Ltd.; C5, C7, C13 state Ken's outcomes. Three proposed rules wait for Ken. |
| Found | 2026-11-05 |
| Evidence | "kettle" finds nothing, and the picked companies are 123Greetings.com Inc., 1plusX GmbH, and IONOS Cloud Ltd., not the spec's Bright Kettle, Zalando, and Fjordline. |
| Why it matters | D3's search counts and D6's companies cannot be checked as written. |
| Suggestion | Say in test-data.md which list the scenarios use, or seed the spec's list. |
| Decision | Accept: a designer refresh says D3 and D6 run on the shipped list, 2026-11-05. |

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
| Rule | D9: neither shows a due date counted from the sent date |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Lumen Ferry"` Once ID is asked the first history line reads 'Was due 2 Apr, paused.' (frame redrawn). Replayed on Lumen Ferry. |
| Found | 2026-11-05 |
| Evidence | Lumen Ferry's first history line reads "Sent by email. Due 2 Apr." while paused. |
| Why it matters | A person may read a passed date as the live deadline. |
| Suggestion | Qualify it once ID is asked, such as "was due 2 Apr, paused". |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### MOD-060

**The UI works out a request's status rules again, and picks the last answer in a different order from Rust**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. 2026-11-05 at 4d59535: mostly fixed. RequestView carries owes_answer and last_answer (view.rs:130-133, :242-259). Left: eventLine (progressLines.ts:62-65) still decides full or part itself and disagrees with Rust, see UI-009. Fixed in f8bf0e1. |
| Found | 2026-11-05 |
| Evidence | `DueBox.tsx:59` repeats `owes_answer` (`progress.rs:203-208`). `WhatCame.tsx:8-10`, `progressLines.ts:123-124`, and `WaitStep.tsx:53` take the last answer by entry order; Rust `status()` uses `ordered()`, date order. `eventLine` decides full or part again. |
| Why it matters | An older-dated answer entered after a newer one would make the status and the missing box disagree. |
| Suggestion | Have `RequestView` carry `owesAnswer`, the last answer's ticks, and `missing`, worked out in Rust from `ordered()`. |
| Decision | Accept, fix now, 2026-11-05. |

