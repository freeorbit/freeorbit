# Review findings

Last reviewed: 7984e1b on 2026-11-05, diff, plus uncommitted changes.
Deep reviewed: dcf7cfa on 2026-11-05.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `b38b89d..7984e1b` and uncommitted | 2026-11-05 | diff |
| `dcf7cfa..b38b89d` and uncommitted | 2026-11-05 | diff |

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
| [MOD-054](#mod-054) | Low | deferred | FinishRetire holds three screens in one 142-line body | plugins/uplink/ui/src/pages/finish/FinishRetire.tsx:12 |
| [MOD-051](#mod-051) | Low | deferred | A new plugin in test data also touches the stamp list and writes four stub entry points | tools/testdata/src/stamp.rs:16 |
| [MOD-044](#mod-044) | Low | deferred | The catalog TUI's app.rs is 898 lines and holds four jobs | tools/catalog/src/tui/app.rs:1 |
| [MOD-046](#mod-046) | Low | deferred | Settings keeps Appearance and Storage inline while its other groups are their own files | apps/desktop/src/routes/settings/Settings.tsx:92 |
| [DEP-010](#dep-010) | Info | deferred | More packages behind their newest release, beyond DEP-007's list | `direct-outdated.txt` |
| [MOD-041](#mod-041) | Low | deferred | copy_pass is 136 lines | plugins/uplink/backend/src/moving/copy/run.rs:41 |
| [MOD-042](#mod-042) | Low | deferred | Prepare and Move are over the line | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:43 |
| [MOD-043](#mod-043) | Low | deferred | tools/catalog/src has 20 files of three kinds | tools/catalog/src/check.rs:1 |
| [ARCH-008](#arch-008) | Medium | deferred | The shell and core carry the Gmail plugin's guide wording | `ProposalCard.tsx:29` |
| [SEC-007](#sec-007) | Low | deferred | The app's backup and data-folder commands take raw paths from the webview | `data.rs:47` |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [MOD-059](#mod-059) | Low | fixed | requests/mod.rs is 783 lines, with types, storage, views, and the save file | plugins/downlink/backend/src/requests/mod.rs:1 |
| [ERR-009](#err-009) | Info | fixed | mark_sent checks 'already sent' outside the write | plugins/downlink/backend/src/requests/mod.rs:460 |
| [MOD-058](#mod-058) | Low | fixed | SendStep and LetterStep are over 100 lines each | plugins/downlink/ui/src/pages/requests/SendStep.tsx:30 |
| [MOD-057](#mod-057) | Low | fixed | The ways a company takes requests are worked out twice | plugins/downlink/backend/src/requests/mod.rs:584 |
| [MOD-056](#mod-056) | Low | fixed | pick folds every name on the list once per picked company | plugins/downlink/backend/src/companies/mine.rs:303 |
| [ERR-008](#err-008) | Low | fixed | Two company-screen calls drop a failure without a message | plugins/downlink/ui/src/pages/prepare/AddCompany.tsx:40 |
| [MOD-055](#mod-055) | Low | fixed | companies/mine.rs holds validation, search, and storage in one 657-line file | plugins/downlink/backend/src/companies/mine.rs:1 |
| [MOD-048](#mod-048) | Medium | fixed | Journey status is copied into each plugin | plugins/downlink/backend/src/lib.rs:27 |
| [NAME-004](#name-004) | Low | fixed | Ask has four meanings in the assistant code | crates/core/src/ai/proposal.rs:71 |
| [UI-007](#ui-007) | Low | fixed | AppLogo uses an inline style for a fixed value | apps/desktop/src/shell/AppLogo.tsx:6 |
| [CMT-014](#cmt-014) | Low | fixed | Two comments disagree on which chunk brings the overview's counts | plugins/downlink/backend/src/lib.rs:37 |
| [MOD-053](#mod-053) | Low | fixed | Which country names take "the" is a hand list in the UI | plugins/downlink/ui/src/pages/places.ts:4 |
| [MOD-052](#mod-052) | Low | fixed | Laws::law has no caller | plugins/downlink/backend/src/laws.rs:122 |
| [TEST-005](#test-005) | Low | fixed | The committed coverage check reads only Uplink's file | tools/testdata/src/coverage.rs:280 |
| [NAME-006](#name-006) | Low | fixed | "Place" means a journey position in core and a country in Downlink | plugins/downlink/backend/src/residence.rs:43 |
| [MOD-050](#mod-050) | Low | fixed | Where you live's status is worked out twice, and Prepare's Companies note is fixed text | plugins/downlink/ui/src/pages/prepare/Prepare.tsx:20 |
| [MOD-049](#mod-049) | Medium | fixed | StepHelp is copied byte for byte into each plugin UI | plugins/downlink/ui/src/StepHelp.tsx:1 |

## Open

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

### MOD-051

**A new plugin in test data also touches the stamp list and writes four stub entry points**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-ADD |
| Found | 2026-11-04 |
| Evidence | `stamp.rs` keeps its own plugin list apart from the registry. `downlink/mod.rs` writes `generate`, `write_fixtures`, `shape_check`, and `choose_archive` only to return `Err`, because `TestDataPlugin` requires them. |
| Why it matters | `project-structure.md` says a new plugin adds one registry row. |
| Suggestion | Carry the stamp values on `TestDataPlugin`, and make the archive, fixture, and profile entry points `Option<fn>`. |
| Decision | Defer, 2026-11-05 |

### MOD-044

**The catalog TUI's app.rs is 898 lines and holds four jobs**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-SIZE |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. 2026-11-03: split into picker.rs, mouse.rs, review.rs and work.rs, but tui/app.rs is 602 lines, just over the 600 flag. The ticks (:520-543) and typing (:544-595) could go into one more impl App file. |
| Found | 2026-11-03 |
| Evidence | `tools/catalog/src/tui/app.rs` is 898 lines, over the 600 flag. It holds the file picker (`:61-117`, `picker_key` at `:847-882`), the mouse (`:525-592`), the model and apply steps (`:418-481`), and the screen state with its keys. `tools/catalog/tests/tui.rs` tests it through `App::new`. |
| Why it matters | A change to the picker, the mouse, or the work steps means reading the whole file. |
| Suggestion | Move the picker to `picker.rs` and the mouse to `mouse.rs`, each as its own `impl App` block, since `picker_key` changes `App`. Keep the state and keys in `app.rs`. |
| Decision | Defer, two lines over in a maintainer tool, 2026-11-03. |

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

### MOD-059

**requests/mod.rs is 783 lines, with types, storage, views, and the save file**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-SIZE |
| Note | Fixed in chunk 29's commit on downlink/chunk-29-ask-send, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | 595 lines of code before the inline tests at 596, and 783 in all. |
| Why it matters | Past the 600-line flag, and chunks 30 to 32 add to this module. |
| Suggestion | Split into `requests/store.rs` (the stored row and SQL) and `requests/view.rs` (RequestView and request). |
| Decision | Accept, fix now in chunk 29, 2026-11-05 |

### ERR-009

**mark_sent checks 'already sent' outside the write**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-STATE |
| Note | Fixed in chunk 29's commit on downlink/chunk-29-ask-send, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `mark_sent` checks `sent_on` through `request()`, then updates in a second `with_db` with no `AND sent_on IS NULL`. The other setters check and write in one `with_db`. The commands are synchronous today, so they cannot interleave. |
| Why it matters | The guard is not where the write is, which a later async command or second writer would expose. |
| Suggestion | Add `AND sent_on IS NULL` to the UPDATE and treat 0 rows changed as already sent. |
| Decision | Accept, fix now in chunk 29, 2026-11-05 |

### MOD-058

**SendStep and LetterStep are over 100 lines each**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in chunk 29's commit on downlink/chunk-29-ask-send, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `SendStep` runs about 188 lines (30-218): the due preview, three handlers, three near-identical way rows, and a nested due-line expression with no test. `LetterStep` runs about 143 lines. |
| Why it matters | A reader has to hold four jobs to change one. |
| Suggestion | A `WayRow` component, a tested `dueLine` helper, and LetterStep's details form split out. |
| Decision | Accept, fix now in chunk 29, 2026-11-05 |

### MOD-057

**The ways a company takes requests are worked out twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 29's commit on downlink/chunk-29-ask-send, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `requests::ways` is called only from its own test. `SendStep.tsx:24-27` works out the same email, form, post order from the contact, and repeats the labels at lines 124, 138, 158, and 195. |
| Why it matters | The tested rule is not the one that runs, and a fourth way would touch both. |
| Suggestion | Send the ways in `RequestView`, worked out by the Rust `ways`, and have the UI read them. |
| Decision | Accept, fix now in chunk 29, 2026-11-05 |

### MOD-056

**pick folds every name on the list once per picked company**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-LIST |
| Note | Fixed in chunk 28's commit on downlink/chunk-28-companies, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `pick` (`mine.rs:303-315`) calls `by_name` for each slug, and `by_name` (`:208-223`) reads and folds every row each time: about k times n folds. |
| Why it matters | Work grows with the list for each new item, which CS-LIST rules out. |
| Suggestion | Build the set of folded names once before the loop in `pick`, and add each new name to it. |
| Decision | Accept, fix now in chunk 28, 2026-11-05 |

### ERR-008

**Two company-screen calls drop a failure without a message**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in chunk 28's commit on downlink/chunk-28-companies, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `AddCompany.tsx:40` calls `downlinkCheckOwn` and `Companies.tsx:77` calls `downlinkMyCompanies`, each with `.then` and no `catch`. After startup the global handler drops the rejection. |
| Why it matters | In AddCompany, Save stays disabled with no reason given. In Companies, the list stays stale with no error. |
| Suggestion | Catch both and show the message with `setError` and `ErrorLine`, as the search effect does. |
| Decision | Accept, fix now in chunk 28, 2026-11-05 |

### MOD-055

**companies/mine.rs holds validation, search, and storage in one 657-line file**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-SIZE |
| Note | Fixed in chunk 28's commit on downlink/chunk-28-companies, 2026-11-05. |
| Found | 2026-11-05 |
| Evidence | `mine.rs` has 432 lines of code before its tests at line 434, and 657 in all: wire types (16-124), own-company validation (126-178), the shipped-list search (225-291), and storage (180-223, 293-432). |
| Why it matters | The code alone is past the ~400-line target and the file is past the 600-line flag. A change to the email rule, the search order, or removal opens the same file. |
| Suggestion | Move `check_own`, `email_ok`, `form_ok`, and `OwnProblems` to `companies/own.rs`, and `search`, `search_in`, `ListMatch`, and `ListSearch` to `companies/search.rs`. Leave storage in `mine.rs`. |
| Decision | Accept, fix now in chunk 28, 2026-11-05 |

### MOD-048

**Journey status is copied into each plugin**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed on app/shared-journey-status: JourneyStatus and PluginContext::journey_status/start_journey are in plugin-api with one test; both plugins re-export the enum, bindings hold one JourneyStatus, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `JourneyStatus`, `journey_status`, and `start_journey` in `downlink/backend/src/lib.rs` match `uplink/backend/src/lib.rs:134-138` and `:264-291`. Both migrations create the same `journey` table. Downlink needs a serde rename, and `bindings.ts` holds two identical union types. |
| Why it matters | APP-09 is an app story. Each new plugin copies the table, enum, functions, and rename. |
| Suggestion | Put `JourneyStatus` and the journey read and start in `plugin-api`, with one test, and have the plugins call it. |
| Decision | Accept, fix in a session of its own, 2026-11-05 |

### NAME-004

**Ask has four meanings in the assistant code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: the type is ModelRequest (chat.rs:129), but proposal.rs:71, :86 and :107 still name the value ask, against the word list (project-structure.md:179). Fixed in chunk 19g, 2026-11-03. 2026-11-04: still present at crates/core/src/ai/chat.rs:421, fn ask for a model request. The proposal.rs lines are gone. Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | Ask (chat.rs:118), ProposalAsk (assistant.rs:31), ToolAsk and asking (types.rs:56, :65), PlannedTool.ask and ToolPermission::Ask. |
| Why it matters | A reader works out from context which is meant, in code that decides what is sent where. |
| Suggestion | Name the request ModelRequest, and add a line to the word list. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### UI-007

**AppLogo uses an inline style for a fixed value**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `style={{ flex: "none" }}` is not computed. |
| Why it matters | CS-UI allows an inline style only for a computed value. |
| Suggestion | Use a class in a module. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### CMT-014

**Two comments disagree on which chunk brings the overview's counts**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `lib.rs:37` says chunks 28 to 31. `Overview.tsx:36` says 29 to 31. |
| Why it matters | One of them no longer holds. |
| Suggestion | Make them agree. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### MOD-053

**Which country names take "the" is a hand list in the UI**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-LIST |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `const WITH_THE = new Set(["NL", "GB"])` in the UI, while names live in `data/countries.toml`. |
| Why it matters | A new law covering such a country would not prompt a UI change. |
| Suggestion | Add an optional field per country in `countries.toml`, carried on the view. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### MOD-052

**Laws::law has no caller**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-DEAD |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `pub fn law(&self, id)` has no caller. The `pub use` of `Laws` hides the dead-code warning. |
| Why it matters | Unused public surface. |
| Suggestion | Drop it until chunk 29 needs it. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### TEST-005

**The committed coverage check reads only Uplink's file**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `the_committed_gmail_coverage_parses_and_names_real_stories` opens only `coverage_path(freeorbit_uplink::ID)`. Downlink's coverage file is not checked. |
| Why it matters | A Downlink coverage row naming a removed story, or failing to parse, goes unnoticed. |
| Suggestion | Loop over `test_data_plugins()`, skip a plugin with no coverage file, and rename the test. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### NAME-006

**"Place" means a journey position in core and a country in Downlink**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | Core has `JourneyPlace` and `set_journey_place`. Downlink adds `Place` (a country), `downlink_places`, `places.ts`, and `placeLine`, in the same bindings namespace. |
| Why it matters | The word list gives each word one meaning. |
| Suggestion | Rename Downlink's type to a country word and the command to `downlink_countries`, and add Downlink's words to the word list. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### MOD-050

**Where you live's status is worked out twice, and Prepare's Companies note is fixed text**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `Prepare.tsx:20-21` and `Overview.tsx:88-89` repeat the residence status expression, and disagree before a pick (`progress` against `none`). `Prepare.tsx:27` shows fixed "None yet". The chunk 28 comment is at `:90`, not `:27`. |
| Why it matters | One status decided in two components, with no test. |
| Suggestion | Add a tested `residenceStep(residence)` in `places.ts`, use it in both pages, and put the chunk 28 comment at the Companies note. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### MOD-049

**StepHelp is copied byte for byte into each plugin UI**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. |
| Found | 2026-11-04 |
| Evidence | `plugins/downlink/ui/src/StepHelp.tsx` and `plugins/uplink/ui/src/StepHelp.tsx` are identical except for `PLUGIN`. |
| Why it matters | The hide and show logic, with its rollback, lives in two places, and a third plugin makes a third copy. |
| Suggestion | Move it to `packages/plugin-client` as a `StepHelp` that takes `pluginId`, or a hook. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

