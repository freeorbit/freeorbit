# Review findings

Last reviewed: 729717d on 2026-11-04, diff, plus uncommitted changes.
Deep reviewed: df0b4bd on 2026-11-03.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `a685e8a..729717d` and uncommitted | 2026-11-04 | diff |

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
| [SEC-044](#sec-044) | Low | fixed | The Windows SDK tree hash covers the real files but not where the links point | .github/workflows/build.yml:121 |
| [SEC-043](#sec-043) | Low | fixed | Nothing checks that the bundler used the pre-checked AppImage tools | .github/workflows/build.yml:94 |
| [SEC-042](#sec-042) | Medium | fixed | The release build runs downloads nobody checks, and then signs the installers | .github/workflows/build.yml:82 |
| [MOD-030](#mod-030) | Medium | fixed | The same status is worked out in several places, some from display text | plugins/uplink/ui/src/pages/move/Copy.tsx:292 |
| [NAME-004](#name-004) | Low | fixed | Ask has four meanings in the assistant code | crates/core/src/ai/proposal.rs:71 |
| [ERR-002](#err-002) | Medium | fixed | Library and storage text reaches the user as it is | plugins/uplink/backend/src/moving/save.rs:115 |
| [TEST-003](#test-003) | Medium | fixed | New limits and a UI rule have no test | crates/core/src/ai/proposal.rs:16 |
| [UI-001](#ui-001) | Low | fixed | Raw shadows and radii in stylesheets | packages/ui-kit/src/Switch.module.css:7 |
| [CMT-013](#cmt-013) | Low | fixed | The job gate's public pieces have no comment | crates/core/src/jobs.rs:18 |
| [UI-006](#ui-006) | Low | fixed | Accent swatches hard-code the dark-scheme colors | apps/desktop/src/routes/settings/Settings.tsx:26 |
| [UI-005](#ui-005) | Low | fixed | The Cloud service group disappears when its load fails, and shows nothing while it waits | apps/desktop/src/routes/settings/CloudGroup.tsx:37 |
| [NAME-005](#name-005) | Low | fixed | Commands and constants still say gmail for the plugin whose id is uplink | docs/app/architecture.md:102 |
| [MOD-045](#mod-045) | Low | fixed | The plugin id is a string literal in many places | apps/desktop/src-tauri/src/commands/gmail/mod.rs:14 |

## Open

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

### SEC-044

**The Windows SDK tree hash covers the real files but not where the links point**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Low |
| Rule | SEC-SUPPLY |
| Note | Fixed in chunk 19h, 2026-11-04. Tested on sample folders; the first build on main proves it in CI. |
| Found | 2026-11-04 |
| Evidence | build.yml:121 hashes find crt sdk -type f, and :123 only counts the links. The cache step comment at :83-84 says the whole tree is checked. Some links point at a parent folder (troubleshooting.md, the Windows SDK tree hash entry). |
| Why it matters | A changed link in a restored cache could point the linker outside the hashed files. Only this workflow writes that cache. |
| Suggestion | Fail when any link resolves outside .cache/xwin/xwin, with realpath and a prefix test, since link targets themselves differ between downloads. Or reword the comment to say the real files. |
| Decision | Accept, fix now in chunk 19h, 2026-11-04. |

### SEC-043

**Nothing checks that the bundler used the pre-checked AppImage tools**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | SEC-SUPPLY |
| Note | Fixed in chunk 19h, 2026-11-04. Tested on sample folders; the first build on main proves it in CI. |
| Found | 2026-11-04 |
| Evidence | build.yml:94-104 checks each tool once, before Build the AppImage (:106-107), and places it in $HOME/.cache/tauri. The bundler skips a download only when a file of that exact name is in its tools folder, which follows XDG_CACHE_HOME. After the build nothing checks the folder again or fails when the bundler fetched a file itself. tools/release/build-tools.txt:3-5 says a CLI update may need new rows. |
| Why it matters | After a CLI update that renames a tool, or a moved cache folder, the bundler would quietly fetch the unchecked file again, including the continuous plugin, and the build would stay green. The CLI is locked at 2.12.4, so this needs a reviewed lockfile change first. |
| Suggestion | After Build the AppImage, run sha256sum -c on the tools folder again, and fail if it holds a file build-tools.txt does not list. |
| Decision | Accept, fix now in chunk 19h, 2026-11-04. |

### SEC-042

**The release build runs downloads nobody checks, and then signs the installers**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | SEC-SUPPLY |
| Note | Also listed as Unpinned build downloads under the chunk 19c to 19e open questions in build-order.md. Fixed in chunk 19h on branch chunk-19h (729717d), 2026-11-04. The AppImage tools are checked against recorded hashes and the Windows SDK tree hash held on two fresh downloads and a cache hit. |
| Found | 2026-11-03 |
| Evidence | build.yml:82-85 says Tauri downloads linuxdeploy and its AppImage plugin from the plugin's continuous release, not pinned, then runs pnpm tauri build --bundles appimage. build.yml:73-74 says the Windows SDK and CRT that cargo-xwin downloads are not pinned by hash, and the cache at :75-78 is keyed only on the cargo-xwin version. release.yml:87-98 signs what that build uploaded with TAURI_SIGNING_PRIVATE_KEY. Only cargo-xwin is pinned (:70). |
| Why it matters | SEC-SUPPLY asks that a download is checked against its hash or signature before use. A changed upstream file would go into the installer, and our key would sign it, so the signature check in tools/release/feed.mjs:52 cannot tell. Not under Known gaps in the threat model. |
| Suggestion | Download linuxdeploy and its plugin at fixed releases, check them against SHA-256 values kept in the workflow, and place them where the bundler looks. Check the cached xwin SDK against a recorded hash. Or add both to Known gaps as an accepted risk with its reason. |
| Decision | Accept, fix in its own chunk before 19e, 2026-11-03. |

### MOD-030

**The same status is worked out in several places, some from display text**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in 386110e, with `CopyPhase` and one rule for who is still to tell. Reviewed 2026-11-03 at 14fa2e9, deep: still there. Overview.tsx:179 compares display text, and Still to tell is written twice. Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: one branch on display text left, copyResult(folder, site) === 'Same.' at Copy.tsx:292. Every other status comes from phase or state. Fixed in chunk 19g, 2026-11-03. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | Copy state: `view.rs:173-183`, `Copy.tsx:38-48`, `Move.tsx:324-334`. `Copy.tsx:56-67` branches on a pill's text, and `Move.tsx:315` tests `note.startsWith("Ready.")`. "Still to tell" is at `TellContacts.tsx:34`, `:134`, `:382`, `:428`, and `tell.rs:322`, `:348`. |
| Why it matters | A new state or a change of words needs every copy changed by hand. |
| Suggestion | Return the phase and pending count from the backend, and map a phase to words in one function. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### NAME-004

**Ask has four meanings in the assistant code**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: the type is ModelRequest (chat.rs:129), but proposal.rs:71, :86 and :107 still name the value ask, against the word list (project-structure.md:179). Fixed in chunk 19g, 2026-11-03. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | Ask (chat.rs:118), ProposalAsk (assistant.rs:31), ToolAsk and asking (types.rs:56, :65), PlannedTool.ask and ToolPermission::Ask. |
| Why it matters | A reader works out from context which is meant, in code that decides what is sent where. |
| Suggestion | Name the request ModelRequest, and add a line to the word list. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### ERR-002

**Library and storage text reaches the user as it is**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in ca4e2b4. Reviewed 2026-11-03 at 14fa2e9, deep: still there. tell.rs:411 passes lettre text, and placement.rs:392 shows no service. Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: storage and IO errors are plain sentences now. Three paths still pass library text: save.rs:115, :146, :149, :151, :186, :197 map io errors to strings, so a full disk reads 'No space left on device (os error 28)' on MoveItemStep.tsx:103; plugin-api/src/secrets.rs:3, :5 'keychain error: {0}'; core/src/error.rs:31-37 'plugin x is turned off'. Fixed in chunk 19g, 2026-11-03. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `commands/mod.rs:30-35` turns any `Display` into the message. `plugin-api/src/error.rs:17-22`, `core/src/error.rs:5-12`, and `imap.rs:106` give library text. `run.rs:231-238` has plain sentences on the copy path only. `tell.rs:370`, `:377-380`, and `jobs.rs:190` pass raw text. |
| Why it matters | A mistyped server shows a resolver error with nothing to do next. |
| Suggestion | One mapping from `ImapError` to a sentence on all paths. A plain sentence in `CommandError` for storage and IO errors. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### TEST-003

**New limits and a UI rule have no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: the guide limits are tested (guide_proposal.rs:469-493) and usesNote has a test. Core's MAX_SEARCH_CHARS and MAX_PAGE_CHARS (crates/core/src/ai/proposal.rs:16-17, used at :127 and :141) still have no test that sends text past them. Fixed in chunk 19g, 2026-11-03. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | MAX_SECTIONS, MAX_ITEMS, MAX_PROMPT_DOMAINS (guide_proposal.rs), and MAX_SEARCH_CHARS, MAX_PAGE_CHARS (proposal.rs) have no test. usesNote and hostOf are logic inside ToolUses.tsx. |
| Why it matters | These limits bound model output and outside text. |
| Suggestion | One small test per limit, and move the line functions to a tested file. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### UI-001

**Raw shadows and radii in stylesheets**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed: `--shadow-menu`, radius tokens, and 50% for circles. Reviewed 2026-11-03 at 14fa2e9, deep: still there. ServiceGuide.module.css:36 has border-radius 999px. Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: two raw radii left, border-radius: 999px in packages/ui-kit/src/Switch.module.css:7 and apps/desktop/src/routes/settings/Settings.module.css:44, against design-system.md:60. Circles use 50%, but there is no token or rule for a pill. Fixed in chunk 19g, 2026-11-03. |
| Found | 2026-11-02 at 4c38bdf |
| Evidence | `Select.module.css:61`, `ChecklistControls.module.css:131`, and raw radii in `GuideEditor`, `TellContacts`, `ServiceGuide`, `MoveSteps`, `Guide`, and others. `design-system.md:60` says no raw radius or shadow. |
| Why it matters | Those corners ignore the user's Corners choice. |
| Suggestion | Add `--shadow-menu`, and use the radius tokens. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### CMT-013

**The job gate's public pieces have no comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in chunk 19g, 2026-11-03. |
| Found | 2026-11-03 |
| Evidence | jobs.rs:18 pub struct Gate, :30 pub fn new, :41 pub fn wake, and :117 pub struct JobEnv have no doc comment. The other public items in the file do. |
| Why it matters | A reader of Core cannot tell what the gate guards or when wake should be called. |
| Suggestion | One line each, such as: pauses, quit, and which job runs, shared by core and the job thread. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### UI-006

**Accent swatches hard-code the dark-scheme colors**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed in chunk 19g, 2026-11-03. |
| Found | 2026-11-03 |
| Evidence | Settings.tsx:26-31 has swatch hex values that copy tokens.css:27, :119, :128 and :135, and :194 applies them as an inline style. The light-scheme accents differ (tokens.css:101, :142, :151, :158). |
| Why it matters | A token change leaves the swatch on the old color, and in Light mode the swatches show the dark colors. |
| Suggestion | Add a swatch token per accent, or a data-accent class that reads the accent's token, and drop the inline style. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### UI-005

**The Cloud service group disappears when its load fails, and shows nothing while it waits**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-UI |
| Note | Fixed in chunk 19g, 2026-11-03. |
| Found | 2026-11-03 |
| Evidence | CloudGroup.tsx:27 sets error when cloudService() fails, and :37 returns null while service is null. ErrorLine is only inside the group bodies (:68, :116). ToolServerRows.tsx:23-28 handles the same case with a waiting note and the error. |
| Why it matters | A failed load hides the whole group, so the user gets no sentence and nothing to retry. |
| Suggestion | Render the GroupBox with a waiting note, or the ErrorLine, while service is null. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### NAME-005

**Commands and constants still say gmail for the plugin whose id is uplink**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | The 19g decision says the folders, crate, package, routes, and keychain service follow the id, and does not name the commands. Fixed in chunk 19g, 2026-11-03. |
| Found | 2026-11-03 |
| Evidence | architecture.md:102 says plugin commands are namespaced by plugin id (gmail_journey_status). The id is uplink (plugins/uplink/manifest.toml:1), but the plugin commands in src-tauri/src/lib.rs:87-145 are gmail_*, in commands/gmail/, with the constant GMAIL. |
| Why it matters | Gmail now means both the mail source (gmail_imap, mailFromGmail) and the plugin, and the architecture line contradicts the code. |
| Suggestion | Rename the commands to uplink_*, the folder to commands/uplink/, and the constant to UPLINK, or reword architecture.md:102 to say the prefix is gmail_. Add a line to the word list either way. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

### MOD-045

**The plugin id is a string literal in many places**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in chunk 19g, 2026-11-03. |
| Found | 2026-11-03 |
| Evidence | commands/gmail/mod.rs:14 has const GMAIL = "uplink". plugins/uplink/ui/src/plugin.ts:2 has PLUGIN = "uplink". tools/testdata/src/uplink has 30 copies of const GMAIL or "uplink" in 17 files, for example scenarios.rs:10 and takeout.rs:551. Many backend tests call core.context("uplink"). plugins/uplink/backend/src/lib.rs exports no id constant. src-tauri/src/lib.rs:10 says it is the only place, with apps/desktop/src/plugins.ts, that names plugins. |
| Why it matters | The rename had to touch each one. A copy that drifts from the manifest fails at run time with no plugin with the id, not at compile time, and the lib.rs:10 comment no longer holds. |
| Suggestion | Export pub const ID from freeorbit_uplink, checked against the manifest in manifest_is_valid, and use it in the shell and tools/testdata. Give backend tests one helper for the context, and fix the lib.rs:10 comment. |
| Decision | Accept, fix now in chunk 19g, 2026-11-03. |

