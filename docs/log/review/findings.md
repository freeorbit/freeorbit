# Review findings

Last reviewed: cc97dced on 2026-12-03, diff, plus uncommitted changes.
Deep reviewed: ded6a385 on 2026-12-02, plus uncommitted changes.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `3d8d006c..cc97dced` and uncommitted | 2026-12-03 | diff |
| `d7f12a5e..3d8d006c` and uncommitted | 2026-12-03 | diff |
| `6552b002..d7f12a5e` and uncommitted | 2026-12-02 | diff |
| `5585a88d..6552b002` and uncommitted, then Prepare and Move | 2026-12-02 | diff |
| `8cfb3687..04432d31` and uncommitted | 2026-12-02 | diff |
| `ded6a385..8cfb3687` and uncommitted | 2026-12-02 | diff |

Rubric: [code-standards.md](../../workflow/code-standards.md). Process: the `code-review-ledger` skill.

Findings from the `code-reviewer` agent, with Ken's verdict on each one. Only the skill writes this file. A finding keeps its ID for good.

Three groups, by what is left to do:

- **Open**: still needs work. Statuses proposed, accepted, deferred.
- **Fixed, waiting for review**: the fix is in, and the next review checks it is gone. Status fixed. The review moves it to Closed as verified, or back to Open as accepted if it is still there.
- **Closed**: nothing left to do, kept so it is not raised again. Statuses verified, rejected, accepted-risk, superseded. Its row and its details are in [review-findings-closed.md](closed.md), so this file holds only what is left to do. Prefixes: `SEC-` code security, `DEP-` dependency advisory, `ARCH-` boundary or dependency rule, `MOD-` modularity and size, `NAME-` naming, `CMT-` comments, `STD-` a proposed standard.

## Summary

### Open

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [UI-044](#ui-044) | Low | deferred | On macOS the title bar row would always say a change waits for the next launch | apps/desktop/src/app/lookRules.ts:20 |
| [E2E-046](#e2e-046) | Info | deferred | A localized Takeout is read as having no mail | uplink-prepare |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [UI-056](#ui-056) | Info | fixed | The film caption's text-shadow is a literal colour | site/src/styles/sections.css:174 |
| [MOD-403](#mod-403) | Low | fixed | Download.astro keeps an unused links import | site/src/components/Download.astro:2 |
| [SEC-128](#sec-128) | Low | fixed | A person's web.de mail keys the shipped WEB.DE service; the GMX guide is unreachable | plugins/uplink/data/services/web-de.toml:4 |
| [CMT-110](#cmt-110) | Info | fixed | Profile::parse and Profile::name in the checklist mailbox have no comment | plugins/uplink/tools/testdata/src/checklist_mailbox/mod.rs:54 |
| [ERR-102](#err-102) | Low | fixed | The authoring targets loader returns a bare String error | plugins/uplink/tools/testdata/src/authoring.rs:58 |
| [MOD-402](#mod-402) | Low | fixed | Move's openStep guarded a race Move cannot have | `plugins/uplink/ui/src/pages/move/Move.tsx:38` |
| [MOD-262](#mod-262) | Low | fixed | Uplink's Prepare is 114 lines and wires the archive actions twice | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:45 |
| [MOD-311](#mod-311) | Low | fixed | Call-the-latest-callback is written three ways, two writing a ref in render | plugins/uplink/ui/src/pages/accounts/guides/FindNew.tsx:58 |
| [CMT-109](#cmt-109) | Low | fixed | DetailsForm's doc comment sits above the new SAVE_PAUSE_MS constant | plugins/downlink/ui/src/pages/requests/letter/DetailsForm.tsx:10 |
| [TEST-080](#test-080) | Low | fixed | The APP-45 test of Settings' sections was overwritten by MOD-373's new test | apps/desktop/src/routes/settings/sections.test.ts |
| [MOD-401](#mod-401) | Low | fixed | Three settings groups each draw the same error line and Try again row | apps/desktop/src/routes/settings/SignInsGroup.tsx:48 |
| [PERF-081](#perf-081) | Low | fixed | The checklist's grouped list rebuilds its entries on every render | plugins/uplink/ui/src/pages/accounts/checklist/Checklist.tsx:330 |
| [ERR-100](#err-100) | Low | fixed | Add a company keeps a failed check's error after a later check succeeds | plugins/downlink/ui/src/pages/prepare/AddCompany.tsx:48 |
| [MOD-395](#mod-395) | Low | fixed | Downlink writes call-the-backend-once-typing-pauses three times | plugins/downlink/ui/src/pages/prepare/AddCompany.tsx:26 |
| [UI-055](#ui-055) | Low | fixed | After a failed read, Sign-ins still says it is reading, and neither Sign-ins nor Updates offers Try again | apps/desktop/src/routes/settings/SignInsGroup.tsx:19 |
| [PERF-102](#perf-102) | Low | fixed | uplinkGroups finds the rest with includes over two arrays, twice a render | plugins/downlink/ui/src/text/companyLines.ts:53 |
| [PERF-101](#perf-101) | Low | fixed | Downlink's matched list draws every matched row once expanded | plugins/downlink/ui/src/pages/prepare/CompanyLists.tsx:152 |
| [PERF-070](#perf-070) | Low | fixed | A change to one request redraws all Requests rows | plugins/downlink/ui/src/pages/requests/Requests.tsx:92 |
| [PERF-068](#perf-068) | Low | fixed | Review redraws and regroups every found guide on one tick | plugins/uplink/ui/src/pages/accounts/guides/Review.tsx:197 |
| [PERF-080](#perf-080) | Low | fixed | The shipping list builds and redraws every row on each tick | plugins/uplink/ui/src/pages/accounts/guide/ship/ShipRows.tsx:50 |
| [NAME-020](#name-020) | Low | fixed | Core and the shell still call a web task a task | crates/core/src/ai/claude/task.rs:37 |
| [NAME-023](#name-023) | Low | fixed | Progress names three different things in Uplink's UI | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.tsx:21 |
| [NAME-024](#name-024) | Low | fixed | Choices names both a ui-kit piece and Move's table of ticks | plugins/uplink/ui/src/pages/move/MoveItemStep.tsx:214 |
| [MOD-324](#mod-324) | Low | fixed | Checklist and Requests keep their own shut-groups state beside useShutGroups | plugins/uplink/ui/src/pages/accounts/checklist/useChecklistView.ts:18 |
| [MOD-325](#mod-325) | Low | fixed | Grouping rows into runs of one key is written three times in Uplink | plugins/uplink/ui/src/pages/accounts/checklist/checklistRows.ts:40 |
| [ARCH-014](#arch-014) | Medium | fixed | Plugin pages type the shell's routes by hand | plugins/uplink/ui/src/pages/accounts/guides/NoClaude.tsx:24 |
| [MOD-373](#mod-373) | Low | fixed | Messages naming a Settings section type its label by hand in seven places | apps/desktop/src/shell/assistant/ProposalCard.tsx:21 |
| [MOD-375](#mod-375) | Low | fixed | Both overviews open the journey and read it live with the same retry rule, one as a hook and one inline in eight states | plugins/uplink/ui/src/pages/overview/Overview.tsx:78 |
| [MOD-400](#mod-400) | Low | fixed | use_template still builds the whole Tell state, and use_draft reads the saved message twice | plugins/uplink/backend/src/tell/mod.rs:447 |
| [MOD-399](#mod-399) | Low | fixed | guide_store/store.rs is 623 lines, past the 600 flag | plugins/uplink/backend/src/services/guide_store/store.rs |
| [MOD-274](#mod-274) | Low | fixed | Resuming by UIDVALIDITY and last UID is written twice, and resumes differently | plugins/uplink/backend/src/gmail_imap/mod.rs:365 |
| [MOD-398](#mod-398) | Low | fixed | The app-menu commands leave the UI thread a different way from every other command | apps/desktop/src-tauri/src/commands/app_menu.rs:201 |
| [MOD-397](#mod-397) | Low | fixed | FREEORBIT_TODAY is checked by two rules | apps/desktop/src-tauri/src/lib.rs:428 |
| [MOD-396](#mod-396) | Low | fixed | on_this_computer is written twice in core | crates/core/src/data_folder/backup.rs:399 |
| [PERF-100](#perf-100) | Low | fixed | A finished Gmail read counts every message's folder set while holding the database lock | plugins/uplink/backend/src/gmail_imap/mod.rs:532 |
| [PERF-099](#perf-099) | Low | fixed | Each web-task round builds a new runtime, HTTP client, and TLS connection | crates/core/src/ai/claude/client.rs:132 |
| [SEC-127](#sec-127) | Info | fixed | After a restore, Sign-ins counts the backup's notes as in this computer's keychain | crates/core/src/app/sign_ins.rs:67 |
| [SEC-126](#sec-126) | Low | fixed | After Use this folder, Remove all misses the sign-ins the first folder saved | crates/core/src/data_folder/location.rs:92 |
| [SEC-125](#sec-125) | Medium | fixed | After a restore, the app's own keys are listed as a plugin called app, and Claude is never named | crates/core/src/data_folder/backup.rs:165 |
| [PERF-045](#perf-045) | Low | fixed | The scan works out every seen host's organization again for each key a message counts toward | plugins/uplink/backend/src/services/scan/organizations/mod.rs:100 |
| [MOD-266](#mod-266) | Low | fixed | mark_value is 89 lines and both refuses and builds the value | plugins/downlink/backend/src/requests/mod.rs:400 |
| [MOD-271](#mod-271) | Low | fixed | Uplink keeps one-line forwarders that only convert a store's error | plugins/uplink/backend/src/finish/watch/kept.rs:73 |
| [MOD-288](#mod-288) | Low | fixed | A finished Gmail read adds Unread to the labels in two places | plugins/uplink/backend/src/gmail_imap/mod.rs:534 |
| [MOD-289](#mod-289) | Low | fixed | Two request builders for Claude's /v1/messages | crates/core/src/ai/claude/client.rs:55 |
| [MOD-315](#mod-315) | Low | fixed | The launch choice maps its words by hand while look.rs has a macro for it | crates/core/src/storage/settings.rs:286 |
| [MOD-316](#mod-316) | Low | fixed | The Tell message commands build the whole Tell tab to answer three fields | apps/desktop/src-tauri/src/commands/uplink/tell.rs:69 |
| [MOD-346](#mod-346) | Low | fixed | The Claude stand-in's messages is 109 lines and repeats its JSON shapes | tools/testdata-base/src/stand_in/claude.rs:216 |
| [MOD-345](#mod-345) | Low | fixed | Which tasks a guide run can pick is written in five places | plugins/uplink/backend/src/services/guide_store/store.rs:454 |
| [MOD-377](#mod-377) | Low | fixed | Live scenarios number their GreenMail users from a pool sized by hand in another crate | tools/testdata-base/src/greenmail.rs:27 |
| [MOD-383](#mod-383) | Low | fixed | The video script starts its own headless Chromium beside the design tools' shared one | tools/capture/video.mjs:195 |
| [MOD-323](#mod-323) | Low | fixed | Each page that draws Rows on a ul repeats the list reset, a tighter row gap, and a name-and-detail column | packages/ui-kit/src/layout/Box/Box.module.css:29 |
| [MOD-322](#mod-322) | Low | fixed | SectionLabel's look is restyled in about 20 stylesheets | packages/ui-kit/src/content/SectionLabel/SectionLabel.module.css:1 |
| [CMT-108](#cmt-108) | Low | fixed | The structure doc's list of core's top-level files misses changes.rs and real_path.rs | docs/app/project-structure.md:112 |
| [CMT-107](#cmt-107) | Low | fixed | A comment in Wait's stylesheet has no rule under it, and other leftovers from CH-75's edits | plugins/downlink/ui/src/pages/requests/wait/Wait.module.css:85 |
| [ERR-101](#err-101) | Low | fixed | A cloud model whose client cannot be built is told to check the local model | crates/core/src/ai/chat.rs:278 |
| [NAME-032](#name-032) | Low | fixed | UpdatesGroup imports the app's dialog text as accountsText | apps/desktop/src/routes/settings/UpdatesGroup.tsx:6 |
| [UI-054](#ui-054) | Low | fixed | Finish's lists are spans in an Inset, so a screen reader hears no list | plugins/uplink/ui/src/pages/finish/FinishBackup.tsx:56 |
| [MOD-394](#mod-394) | Low | fixed | The guide editor's step list redraws NumberedSteps | plugins/uplink/ui/src/pages/accounts/guide/GuideEditor.tsx:460 |
| [UI-053](#ui-053) | Low | fixed | Uplink's ConnectForm draws its own labelled form grid beside FormRow | plugins/uplink/ui/src/parts/ConnectForm.module.css:6 |
| [UI-052](#ui-052) | Low | fixed | Add a company's note is indented by a hard-coded 152px to line up with FormRow | plugins/downlink/ui/src/pages/prepare/Companies.module.css:97 |
| [UI-051](#ui-051) | Low | fixed | Two app pages resize a ui-kit control with their own class | apps/desktop/src/routes/catalog/Catalog.module.css:96 |
| [UI-050](#ui-050) | Low | fixed | Uplink's overview restyles Panel and Progress from its stylesheet | plugins/uplink/ui/src/pages/overview/Overview.module.css:9 |
| [UI-049](#ui-049) | Low | fixed | The assistant panel's notes redraw the Inset well by hand | apps/desktop/src/shell/assistant/AssistantPanel.module.css:179 |
| [UI-048](#ui-048) | Low | fixed | Plugin stylesheets read or set ui-kit pieces' own tokens | plugins/uplink/ui/src/pages/accounts/guide/ship/Ship.module.css:18 |
| [SEC-124](#sec-124) | Low | fixed | The Windows uninstall line may claim it removes data it keeps | site/src/pages/download.astro:35 |

## Open

### UI-044

**On macOS the title bar row would always say a change waits for the next launch**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATUS |
| Note | 2026-11-30: the setup reads the same rule; on macOS its last step would always offer Finish and restart (Setup.tsx:52). |
| Found | 2026-11-29 |
| Evidence | window.rs:24 frames macOS always; lookRules.ts:20 reports waiting when framed differs from the saved choice, whose default is own (look.rs:117); AppearanceSection shows Restart now. |
| Why it matters | A Mac install would always show a waiting change and a Restart that changes nothing; the macOS rule lives only in window.rs. |
| Suggestion | Decide in one place whether the platform can draw its own title bar, read by open_main and titleBarNote; on macOS show the row as the system's frame with no Restart; add the row to lookRules.test.ts. |
| Decision | Defer to the macOS port, with Q-154, 2026-12-02. |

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
| Decision | Stays deferred: Needs a real localized Takeout to know the folder names; nothing to fix without it. Ken's triage, 2026-11-19. |

## Fixed, waiting for review

### UI-056

**The film caption's text-shadow is a literal colour**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | Medium |
| Rule | CS-UI |
| Note | 2026-12-03: --caption-shadow token in site tokens. |
| Found | 2026-12-03 |
| Evidence | `text-shadow: 0 1px 3px rgb(0 0 0 / 0.8);` beside a caption box that uses the tokens --caption-box and --caption-glow. Old code, not in this diff. |
| Why it matters | CS-UI allows no hard-coded colour. The film is dark in both themes, so the literal may be intended. |
| Suggestion | Add a --caption-shadow token, or keep the literal with a comment saying why. |
| Decision | Accept, fix now, 2026-12-03. |

### MOD-403

**Download.astro keeps an unused links import**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-DEAD |
| Note | 2026-12-03: the import is gone. |
| Found | 2026-12-03 |
| Evidence | `import * as links from "../links";` stays after its only use, links.prerelease, was removed in this change. |
| Why it matters | A removed feature takes its helpers with it; the import suggests the component reads site links. |
| Suggestion | Delete the import. |
| Decision | Accept, fix now, 2026-12-03. |

### SEC-128

**A person's web.de mail keys the shipped WEB.DE service; the GMX guide is unreachable**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | SEC-PARSE |
| Note | 2026-12-03: web.de is freemail in the scan; gmx.toml and web-de.toml removed; org_key test covers both. |
| Found | 2026-12-03 |
| Evidence | web-de.toml lists `web.de`, but `PERSONAL` and `PERSONAL_BRANDS` in scan/organizations/mod.rs:21-43 do not hold web.de, so mail from any person's web.de address forms an organization row that the catalog names WEB.DE. `gmx` is in PERSONAL_BRANDS, so gmx.toml can never match a scan. |
| Why it matters | A stranger's mail keys a known service's row (SEC-112). The guide shown is genuine, but the row says you use WEB.DE. The GMX guide is dead data. |
| Suggestion | Add web.de to PERSONAL, so a WEB.DE mailbox is a person like gmx.de, and drop gmx.toml and web-de.toml, which no scan can reach. |
| Decision | Accept, fix now, 2026-12-03. |

### CMT-110

**Profile::parse and Profile::name in the checklist mailbox have no comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | 2026-12-02: one-line comments added. |
| Found | 2026-12-02 |
| Evidence | `Profile::parse` (line 54) and `Profile::name` (line 60) are public and have no doc comment. Both are listed in structure.txt. They were already there before this change; the diff only touches the re-export on line 19. |
| Why it matters | Small. Both are self-explanatory accessors on an enum, but the rule asks for a one-line comment. |
| Suggestion | Add a one-line comment to each. |
| Decision | Accept, fix now, 2026-12-02. |

### ERR-102

**The authoring targets loader returns a bare String error**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | 2026-12-02: targets() returns CoreError and the helper is gone. |
| Found | 2026-12-02 |
| Evidence | `pub fn targets() -> Result<Vec<Target>, String>` formats the TOML error into a String, and `authoring` wraps it again through `other(...)` into `PluginError::Other`. |
| Why it matters | The caller turns the String into a typed error and adds nothing. The structure scan does not catch it. The code is dev tooling in a testdata crate, so the impact is small. |
| Suggestion | Return `toml::de::Error`, or `CoreError` directly, and drop the `other` helper. |
| Decision | Accept, fix now, 2026-12-02. |

### MOD-402

**Move's openStep guarded a race Move cannot have**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-DEAD |
| Note | 2026-12-02: Move.tsx reverted to onOpen={setStep} in CH-78, before commit. |
| Found | 2026-12-02 |
| Evidence | Move.tsx:38-42, 72: PartLayout renders only after the first ready load, which already sets placed, so openStep's setPlaced(true) never mattered. |
| Why it matters | A reader would think it guards a race that does not exist in Move. |
| Suggestion | Revert to onOpen={setStep}. |
| Decision |  |

### MOD-262

**Uplink's Prepare is 114 lines and wires the archive actions twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-23: still holds, now 121 lines (Prepare.tsx:45). 2026-11-24, 39d light review: Prepare is now 120 lines (structure.txt, Prepare.tsx:44); 39d's change made it 3 lines shorter, the growth came before. Fixed in CH-77, 2026-12-02. 2026-12-02 review: the actions are wired once; Prepare stays 118 lines, a size-only remainder, closed as fixed (Ken, as the size-only findings were rejected). |
| Found | 2026-11-21 |
| Evidence | Lines 104-126 pass onChoose, onRead and onForget to BringMail and again as `actions` to Bring; lines 103-154 are a four-step switch. |
| Why it matters | A new archive action is wired in two places, and one body holds header, aside and four steps. |
| Suggestion | Pass `archive` once; move the step switch into a PrepareStep component. |
| Decision | Keep deferred, 2026-11-24. |

### MOD-311

**Call-the-latest-callback is written three ways, two writing a ref in render**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-25: WindowedList no longer writes refs in render; FindNew.tsx:58 still does, and useStable is private to Checklist. Fixed in CH-77, 2026-12-02. 2026-12-02 review: plugin-client wrote it twice more; it now has one internal useLatest for live.ts and afterPause.ts (Ken: fix now). |
| Found | 2026-11-24 |
| Evidence | Checklist's useStable sets its ref in a layout effect; FindNew, live.ts and WindowedRows assign refs in the render body. |
| Why it matters | The pattern ERR-089 fixed stays elsewhere, and the safe helper is private to Checklist. |
| Suggestion | A shared useLatest in the ui-kit's hooks, used by the others. |
| Decision | Defer, 2026-11-24: MOD-311 until a page next needs a shared latest-callback helper; ERR-090 to the next kit bump. |

### CMT-109

**DetailsForm's doc comment sits above the new SAVE_PAUSE_MS constant**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in CH-77. |
| Found | 2026-12-02 |
| Evidence | The MOD-395 edit put SAVE_PAUSE_MS and its comment between the component's doc block and the component. |
| Why it matters | The component reads as undocumented and the doc block as orphaned. |
| Suggestion | Move the constant above the component's doc block. |
| Decision | Accept, fix now, 2026-12-02. |

### TEST-080

**The APP-45 test of Settings' sections was overwritten by MOD-373's new test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in CH-77: the APP-45 test is back beside MOD-373's. |
| Found | 2026-12-02 |
| Evidence | The CH-77 change wrote sections.test.ts anew and dropped the test of the six sections' order and the unknown-address fallback to General (APP-45); sectionOf had no test left. |
| Why it matters | An acceptance line lost its test. |
| Suggestion | Put the APP-45 test back beside the new one. |
| Decision | Accept, fix now, 2026-12-02. |

### MOD-401

**Three settings groups each draw the same error line and Try again row**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-77: TryAgainRow in the settings folder. |
| Found | 2026-12-02 |
| Evidence | SignInsGroup.tsx:48-54, UpdatesGroup.tsx:66-76, and Settings.tsx:239-245 each draw an ErrorLine then a FormRow label="" with a small Try again button; UI-055 added the first two. |
| Why it matters | The Try again wording and layout live in three places. |
| Suggestion | One settings-local RetryRow({ error, onRetry }) used by all three. |
| Decision | Accept, fix now, 2026-12-02. |

### PERF-081

**The checklist's grouped list rebuilds its entries on every render**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | low |
| Rule | PERF-011 |
| Note | 2026-11-26: the 39g2b run saw it again, with Requests' new Set(collapsed) each render; still within budget. Fixed in CH-77, 2026-12-02: the groups' build is memoized on the groups and the reorder mode. Not profiled first: the memo costs nothing and stops the rebuild whatever a profile showed. |
| Found | 2026-11-25 |
| Evidence | ServiceGroups replaces the memoized ServiceGroup; it builds new groups, items and renderRow on every render, and ListGroup rebuilds its entries (about 650 small objects at 600 rows) on each tick, open or keystroke. ServiceRow stays memoized and only a screenful is drawn. |
| Why it matters | A fixed O(n) allocation per render, well within the open and tick budgets. |
| Suggestion | Profile a 600-row tick first; if it shows, useMemo the groups or the entries build. |
| Decision | Defer: measure a 600-row tick first, 2026-11-25. |

### ERR-100

**Add a company keeps a failed check's error after a later check succeeds**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-ERR |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | A failed downlinkCheckOwn calls setError; a later success only sets problems; useAction clears the error only in run, used by Save. |
| Why it matters | The page shows a failure that no longer holds, and Save can stay disabled with no way out but editing a field. |
| Suggestion | Clear the error when a check succeeds. |
| Decision | Accept, fix in CH-77, 2026-12-02. |

### MOD-395

**Downlink writes call-the-backend-once-typing-pauses three times**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | AddCompany.tsx:26-60 (150 ms), CompanyLists.tsx:10-44 useListSearch (150 ms), DetailsForm.tsx:21-30 (500 ms) each repeat the timer, gone flag and clear. |
| Why it matters | The pause and the stale-reply guard are kept in step by a comment. |
| Suggestion | One useAfterPause(value, ms, read) hook used by all three. |
| Decision | Accept, fix in CH-77, 2026-12-02. |

### UI-055

**After a failed read, Sign-ins still says it is reading, and neither Sign-ins nor Updates offers Try again**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-STATUS |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | On failure signIns stays null, so :39 shows 'Reading the keychain list…' beside the error with no retry; UpdatesGroup.tsx:65-71 shows only an ErrorLine; SupportGroup has Try again. |
| Why it matters | The status names a read that has ended; a refused keychain can be left only by leaving the section. |
| Suggestion | On failure show the error with Try again calling load; show Reading only while busy. |
| Decision | Accept, fix in CH-77, 2026-12-02. |

### PERF-102

**uplinkGroups finds the rest with includes over two arrays, twice a render**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-LIST |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | companies.filter(c => !matched.includes(c) && !needContact.includes(c)) is O(companies x (matched+needContact)), called from CompanyLists.tsx:70 and :151 each render. |
| Why it matters | At 500 companies and a 600-service hand-over that is about a million comparisons per call, twice per render; within budget but growing faster than the data. |
| Suggestion | Mark each company once, or use Sets, and call uplinkGroups once per render. |
| Decision | Accept, fix in CH-77, 2026-12-02. |

### PERF-101

**Downlink's matched list draws every matched row once expanded**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-WINDOW |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | shown = allMatched ? matched : matched.slice(0, MATCHED_SHOWN), mapped into a plain ul; the sibling lists use WindowedList for up to 600 services. |
| Why it matters | A hand-over of up to 600 services, mostly matched, builds past PERF-WINDOW's 500-row line. |
| Suggestion | Draw the expanded list with WindowedList, as No contact yet does. |
| Decision | Accept, fix in CH-77, 2026-12-02. |

### PERF-070

**A change to one request redraws all Requests rows**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Note | 2026-11-24, 39e2a deep review: Requests' groups are windowed, so a reload redraws only the rows built; headerLine and the companies Set still run over every row on each render (Requests.tsx:59, 147). Fixed in CH-77, 2026-12-02. |
| Found | 2026-11-23 |
| Evidence | A reload makes new row objects, so each shallow memo fails, up to 1,200; the header line is worked out each render. |
| Why it matters | One mark redraws the whole list. |
| Suggestion | Compare what a row shows, and memoize the header line. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### PERF-068

**Review redraws and regroups every found guide on one tick**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Note | 2026-11-25: rows windowed per run (Review.tsx:307); rows.filter and byRun still run on every render. Fixed in CH-77, 2026-12-02. |
| Found | 2026-11-23 |
| Evidence | Each tick filters, groups, and redraws all rows, none memoized. |
| Why it matters | A tick costs the whole list against 100 ms. |
| Suggestion | Memoize the groups and the rows. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### PERF-080

**The shipping list builds and redraws every row on each tick**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-WINDOW |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-11-25 |
| Evidence | ShipRows.tsx:50 maps every row into a plain Table; Row is not memoized; ShipView.tsx:31-39 makes a new onTick and ticked Set on each tick. With Show them on, the rows are every checked found guide. |
| Why it matters | One tick costs the whole list. Developer build only, and no size is recorded for it. |
| Suggestion | If the count can pass 500, window it with useRowWindow and TableGap as TellResults does, and add the count to the hot-paths data table. |
| Decision | Defer, 2026-11-25. |

### NAME-020

**Core and the shell still call a web task a task**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-NAME |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-11-20 |
| Evidence | ClaudeTasks, TASK_LIMIT, MAX_RUNNING tasks, allow_claude_tasks (called from commands/uplink/guides.rs:98); the word list says Task is a guide's tab. |
| Why it matters | One word, one meaning, and the cap is counted in these units. |
| Suggestion | web_task naming in core: WebTaskRunner, allow_web_tasks, WEB_TASK_LIMIT. |
| Decision | Defer, 2026-11-20. |

### NAME-023

**Progress names three different things in Uplink's UI**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-11-22 |
| Evidence | The ui-kit's Progress is the bar. ChecklistControls.tsx:21 exports its own Progress, the counts panel, and imports the bar as ProgressBar. Copy.tsx:200 has a third Progress, the copy's running state. |
| Why it matters | One word means one thing. A search for Progress lands on three pieces, and each file renames the ui-kit import to avoid a clash. |
| Suggestion | Name them ChecklistCounts and CopyRunning, and import the ui-kit's Progress under its own name. |
| Decision | Defer, 2026-11-22. |

### NAME-024

**Choices names both a ui-kit piece and Move's table of ticks**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-11-23 |
| Evidence | Move exports Choices, as the ui-kit does. |
| Why it matters | An import of Choices in Uplink means one of two things. |
| Suggestion | Rename Move's to IncludeTable. |
| Decision | Defer to the next chunk that changes its page, 2026-11-23. |

### MOD-324

**Checklist and Requests keep their own shut-groups state beside useShutGroups**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-11-26 |
| Evidence | useChecklistView.ts:18 and :55-62 hold their own Set and toggle; Requests.tsx:21, :181-182 hold a string[] and build new Set(collapsed) each render; useShutGroups (ListGroup.tsx:124-136) is used only by FindNew.tsx:71 and Review.tsx:291. |
| Why it matters | The grouped list's open and closed state is written three ways, so a change to it is made three times. |
| Suggestion | Have useShutGroups also return open(id), and use it in Requests and useChecklistView. |
| Decision | Defer, 2026-11-26. |

### MOD-325

**Grouping rows into runs of one key is written three times in Uplink**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-11-26 |
| Evidence | checklistRows.ts:40-51 groupRows, FindNew.tsx:10-18 groups, and Review.tsx:33-41 byRun each push onto the last group while the key matches. |
| Why it matters | Three copies of one rule feed the same ListGroup. |
| Suggestion | One runsBy(rows, keyOf, labelOf), beside ListGroup since it yields RowGroups, called from all three. |
| Decision | Defer, 2026-11-26. |

### ARCH-014

**Plugin pages type the shell's routes by hand**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | project-structure.md:292 (a plugin never depends on the shell) |
| Note | 2026-11-29 deep review: NoClaude.tsx:25 and GuidesTab.tsx:374 now also hard-code the section id, #/settings/assistant; a renamed id lands on General without an error. 2026-11-29 CH-63: unchanged; GuidesTab.tsx:374 and NoClaude.tsx:25 still type #/settings/assistant. Fixed in CH-77, 2026-12-02. |
| Found | 2026-11-26 |
| Evidence | NoClaude.tsx:24 and GuidesTab.tsx:368 set window.location.hash = "#/settings"; SendTo.tsx:57 sets `#/plugins/${sent.to}`; seven page headers pass pluginHref={`#/plugins/${PLUGIN}`} (Downlink Requests.tsx:58, Prepare.tsx:102; Uplink Accounts.tsx:273, Finish.tsx:79, Move.tsx:183, Prepare.tsx:78). plugin-client offers only partHref, openPart and openAssistantPanel. |
| Why it matters | A rename of /settings or the plugin route breaks these links silently, and a third-party plugin must copy the strings. |
| Suggestion | Add openSettings() and pluginHref(id) beside partHref in plugin-client and use them at the nine call sites. |
| Decision | Defer, 2026-11-26. |

### MOD-373

**Messages naming a Settings section type its label by hand in seven places**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-11-29 |
| Evidence | 'Settings, under Assistant' or 'under Data' is typed in passphrase.ts, CatalogDialogs, AssistantPanel, ProposalCard twice, and core's panel.rs; the labels live in SECTIONS. |
| Why it matters | A renamed section fails no build or test, and seven sentences send the user nowhere. |
| Suggestion | A test that the sections named in these messages are SECTIONS labels. |
| Decision | Defer: sections rarely change, 2026-11-29. |

### MOD-375

**Both overviews open the journey and read it live with the same retry rule, one as a hook and one inline in eight states**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in CH-77, 2026-12-02. |
| Found | 2026-11-29 |
| Evidence | Downlink's useOverviewData (Overview.tsx:24-53) and Uplink's inline code (:78-112, eight useStates set together) both start the journey, run useLive, and retry with journeyOpen ? reload : openJourney; both render LoadFailed, Placeholder, then blocks. Uplink's Overview is 102 lines. |
| Why it matters | UI-043's fix was written twice; a third plugin copies one; eight states that change together break CS-STATE. |
| Suggestion | A useJourneyLive(start, load, topics) hook in plugin-client returning { view, error, retry }, used by both pages. |
| Decision | Defer, 2026-11-29. |

### MOD-400

**use_template still builds the whole Tell state, and use_draft reads the saved message twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | use_draft calls message(ctx)?.subject, then reads store::message again to prefer the saved subject; use_template calls state(ctx, &[]) for two addresses. |
| Why it matters | The same decision is made twice, and use_template keeps the full read MOD-316 removed from the other commands. |
| Suggestion | In use_draft read the saved message once; in use_template take the addresses as message() does. |
| Decision | Accept, fix now, 2026-12-02. |

### MOD-399

**guide_store/store.rs is 623 lines, past the 600 flag**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SIZE |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | 623 lines after RunTask was added; lines 1-387 hold runs, picks and ticks, lines 389-622 found guides, flags and checked guides, sharing nothing but PluginError. |
| Why it matters | A flagged size holding two parts. |
| Suggestion | Move found guides, flags and checked rows into guide_store/found.rs and keep runs, picks and ticks in store.rs. |
| Decision | Accept, fix now, 2026-12-02. |

### MOD-274

**Resuming by UIDVALIDITY and last UID is written twice, and resumes differently**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in CH-76, 2026-12-02: Gmail's Place holds an imap::ReadTo, so where a folder's read got to is one type. The two reads keep their own ways on: the watch takes new mail by UID in one fetch, the Gmail read pages by number with checkpoints so a stop resumes within a page; one shared paging helper would change how the watch reads. |
| Found | 2026-11-22 |
| Evidence | imap::each_new_header resumes with ReadTo and one UID FETCH n:*; read_folders resumes with its own Place, counting uids_after then paging by number. |
| Why it matters | When a saved place still holds lives in two types and two loops that already differ. |
| Suggestion | One imap helper turning a ReadTo into the first message number to page from, used by both, with Place holding a ReadTo. |
| Decision | Defer, 2026-11-22: not this chunk's; see its reason on the 38s review page. |

### MOD-398

**The app-menu commands leave the UI thread a different way from every other command**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | command(async) on plain fns with sync file writes runs them on an async runtime worker; commands/mod.rs:44-48 says bodies go through blocking or blocking_app (D-APP-078); commands-async.test.mjs only checks commands that take State. |
| Why it matters | The rule is followed two ways, and this one puts file I/O on a runtime worker. |
| Suggestion | Make them async fns whose body goes through blocking_app, and widen the check to any command touching std::fs. |
| Decision | Accept, fix in CH-76, 2026-12-02. |

### MOD-397

**FREEORBIT_TODAY is checked by two rules**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | core's start_day checks month and day ranges (ERR-072); test_today checks only the shape, so a day such as month 13, day 40 reaches the page while the backend uses the clock. |
| Why it matters | Page and backend disagree on the day in a test run; debug-only. |
| Suggestion | Export core's is_day or a test_day() and use it in test_today. |
| Decision | Accept, fix in CH-76, 2026-12-02. |

### MOD-396

**on_this_computer is written twice in core**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | backup.rs:399-403 and net.rs:118-122 have the same body. |
| Why it matters | It decides proxy bypass and a backup's address handling; a fix to one misses the other. |
| Suggestion | Make net.rs's pub(crate) and call it from backup.rs. |
| Decision | Accept, fix in CH-76, 2026-12-02. |

### PERF-100

**A finished Gmail read counts every message's folder set while holding the database lock**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-HOLD |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | Inside ctx.with_tx the loop over seen.values() builds and parses each message's labels, folder key and domain, none of which needs the transaction; writes start at :553. |
| Why it matters | At 250,000 messages the plugin's database lock is held through the whole loop, so an Uplink page opening then waits past its 200 ms budget. |
| Suggestion | Work out sets, domains, and bytes before with_tx and keep only the writes inside; settle by timing save_read on d27-huge. |
| Decision | Accept, fix in CH-76, 2026-12-02. |

### PERF-099

**Each web-task round builds a new runtime, HTTP client, and TLS connection**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | PERF-CONN |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | send_until builds a current-thread runtime and calls no_redirect_async_client (net.rs:80) on every call; task.rs calls it once per round, up to 4 per task. net.rs:53's comment says Claude's rounds reuse a connection; only the blocking post path does. |
| Why it matters | A guide run over a 600-row checklist can make up to 2,400 client builds and handshakes; within budget, but against PERF-CONN and the comment. |
| Suggestion | Keep one async client per address and one runtime, reused across rounds and tasks; or correct the comment. |
| Decision | Accept, fix in CH-76, 2026-12-02. |

### SEC-127

**After a restore, Sign-ins counts the backup's notes as in this computer's keychain**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | SEC-CLAIM |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | The restored app.sqlite keeps its keychain_entry rows (backup.rs:341); sign_ins names every row without checking the key exists; deleting a missing key returns Ok, so remove_sign_ins counts it as removed. |
| Why it matters | The row and the result count sign-ins this keychain never held. |
| Suggestion | In take_restored, drop the notes of keys the keychain answers Ok(None) for; keep a note when the keychain cannot be read. |
| Decision | Accept, fix in CH-76, 2026-12-02. |

### SEC-126

**After Use this folder, Remove all misses the sign-ins the first folder saved**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-CLAIM |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | use_folder points the app at another folder's app.sqlite and carries over none of its keychain notes; Remove all lists only the open database's keychain_entry rows (sign_ins.rs:97); keychain service names follow the start folder (src-tauri lib.rs:466), so the first folder's keys stay. A restore keeps them with keep_secret_list (backup.rs:412); use_folder has nothing like it. |
| Why it matters | After APP-18.7 the first folder's Gmail app password or Claude key stays in the keychain after the uninstall the site describes, and Sign-ins can say nothing is saved. |
| Suggestion | On the launch after use_folder, merge the previous folder's keychain notes into the chosen folder, as keep_secret_list does; settle with a test. |
| Decision | Accept, fix in CH-76, 2026-12-02. |

### SEC-125

**After a restore, the app's own keys are listed as a plugin called app, and Claude is never named**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | SEC-CLAIM |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-12-02 |
| Evidence | keychain_entries returns the app's own entries under ifnull(plugin_id,'app') (storage/plugins.rs:165); plugins_to_sign_in looks the key up under service_name(app), and with no plugin of that id pushes the bare id app; passphrase.ts:12 then shows 'Sign in again in app.' cloud_to_connect adds a second line for the cloud key. sign_ins.rs names the same entries properly. The restore test seeds only a plugin key (tests/data_folder.rs:121). |
| Why it matters | Someone restoring onto a new computer with Claude connected is told to sign in to a plugin called app, and never that the Claude key must be entered again, which the backup dialog promises. |
| Suggestion | Skip RESERVED_ID in plugins_to_sign_in, report the Claude key in its own field of Restored as cloud_host does, share the naming with sign_ins.rs, and add a restore test that seeds the Claude key. |
| Decision | Accept, fix in CH-76, 2026-12-02. |

### PERF-045

**The scan works out every seen host's organization again for each key a message counts toward**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-LIST |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-11-20 |
| Evidence | Inside `for key in keys`, `for (address, host) in &seen` calls org_key(host) (:113), which parses, runs the suffix lookup and the catalog; R recipients make R² calls. |
| Why it matters | Runs once per message on the scan path (250,000 at d27-huge), meant to be disk-bound. |
| Suggestion | Work out org_key once per host per message and match on it. |
| Decision | Defer, 2026-11-20. |

### MOD-266

**mark_value is 89 lines and both refuses and builds the value**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-11-21 |
| Evidence | Eight arms only refuse; three build the stored value. |
| Why it matters | A reader holds the refusals and the value rules together. |
| Suggestion | Split into refuse() and value_of(). |
| Decision | Defer, 2026-11-21. |

### MOD-271

**Uplink keeps one-line forwarders that only convert a store's error**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-BOIL |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-11-22 |
| Evidence | Eight functions in kept.rs are Ok(crate::<part>::store::x(conn, ..)?), as are gmail_imap/mod.rs:175, :191, :254 and takeout/mod.rs:152. |
| Why it matters | Each new store function gets a wrapper per caller, the pattern MOD-264 removed from core. |
| Suggestion | Call the store inside the caller's closure, or have Uplink's stores return PluginError as core's return CoreError. |
| Decision | Defer, 2026-11-22: not this chunk's; see its reason on the 38s review page. |

### MOD-288

**A finished Gmail read adds Unread to the labels in two places**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-11-22 |
| Evidence | mod.rs:534-537 clones message.labels and inserts Unread when unread, for the folder sets. store.rs:100-103 in save_messages, called in the same transaction, does the same before writing gmail_imap_message. |
| Why it matters | The folder sets and the stored labels must agree on Unread. The rule is in two files, so a change to one splits the scan's folder sets from the labels the copy reads. |
| Suggestion | Build each message's final label set once in save_read and pass it to both, or give Seen one labels_with_unread(). |
| Decision | Defer, 2026-11-22. |

### MOD-289

**Two request builders for Claude's /v1/messages**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-11-22 |
| Evidence | post (:55-83, blocking) and send_async (:148-175) each set the same headers and each handle the reply size their own way: take(MAX_REPLY_BYTES) in one, a chunk loop in the other. |
| Why it matters | A header, beta flag, or reply-limit change is made twice. They already differ: the async one always sends FALLBACK_BETA, and an oversized reply is cut in one and refused in the other. |
| Suggestion | One helper for the headers and one reply-size rule, used by both, or move chat and the key check to the async path. PERF-057's kept client could land there. |
| Decision | Defer, 2026-11-22. |

### MOD-315

**The launch choice maps its words by hand while look.rs has a macro for it**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-11-25 |
| Evidence | launch_when_paused_name and launch_when_paused each match ask/resume/catalog; Appearance and Accent do the same (settings.rs:268-317). look.rs:14-41 has a choice! macro making the enum, key, name() and read() from one list. |
| Why it matters | Two ways to store an enum choice in app_setting; each word is written twice in Rust. |
| Suggestion | Move choice! into storage/settings.rs and declare LaunchWhenPaused, Appearance and Accent with it. |
| Decision | Defer, 2026-11-25. |

### MOD-316

**The Tell message commands build the whole Tell tab to answer three fields**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ONCE |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-11-25 |
| Evidence | tell.rs:69, 84, 97 answer with tell_view(core)?.into(); tell::state (tell/mod.rs:270-362) reads every contact, the picks, results, takeout summary and the keychain password; From<Tell> for TellMessage keeps only subject, body and drafted. |
| Why it matters | Each save builds the full contact list twice (command and refetch) and touches the keychain. |
| Suggestion | Add tell::message(ctx) returning the stored message or the template; state and the three commands use it. |
| Decision | Defer, 2026-11-25. |

### MOD-346

**The Claude stand-in's messages is 109 lines and repeats its JSON shapes**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC, CS-MOD |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-11-28 |
| Evidence | `claude.rs:216-325`: the error body is written three times (227, 237, 275) and the success body twice (283, 315). |
| Why it matters | A change to the error shape or the usage block has to be made in each copy. |
| Suggestion | Add `error(kind, status, message)` and `reply(model, content, usage)` helpers, and move the stream branch into its own function. |
| Decision | Defer to the next chunk that touches that code, 2026-11-28. |

### MOD-345

**Which tasks a guide run can pick is written in five places**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-29: TaskPicks::get/set now at guide_store/store.rs:239-255, still None for Unsubscribe (:246). Fixed in CH-76, 2026-12-02. |
| Found | 2026-11-28 |
| Evidence | `store.rs:454-470` `TaskPicks::get`/`set` match all four `TaskId`s, `get` gives `None` for Unsubscribe; `store.rs:505` filters on it; `view.rs:820` `pick_task` rejects Unsubscribe again; `tasks.rs:771` `picked` reads `get(..).unwrap_or(true)`; migration `0008-guide-task-pick.sql` CHECK lists the three ids; `FindNew.tsx:127` `ASK_FOR` lists them again. |
| Why it matters | A fourth run task means touching all of these, and `unwrap_or(true)` quietly disagrees with `pick_task`'s error. |
| Suggestion | One small type or const list of a run's tasks that `get`, `set`, `pick_task`, the SQL, and the UI list derive from, so the command cannot receive Unsubscribe. |
| Decision | Defer to the next chunk that touches that code, 2026-11-28. |

### MOD-377

**Live scenarios number their GreenMail users from a pool sized by hand in another crate**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | 2026-11-29: CH-66 added MEDIA_COPY_USER = 32 and raised TEST_USERS to 33 by hand again. Fixed in CH-76, 2026-12-02. |
| Found | 2026-11-29 |
| Evidence | live_states.rs:16-21 picks users 28 to 32; greenmail.rs:27 creates exactly TEST_USERS = 33; only live_states calls test_user; two WATCH_USERs differ (lib.rs:191 a &str, live_states.rs:18 a usize). |
| Why it matters | A new live scenario must raise a count in another crate or its sign-in fails; one name means two things (CS-NAME). |
| Suggestion | Declare the live scenarios' users in the plugin's seed users list and work the pool out from it; rename one WATCH_USER. |
| Decision | Defer, 2026-11-29. |

### MOD-383

**The video script starts its own headless Chromium beside the design tools' shared one**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-MOD |
| Note | Fixed in CH-76, 2026-12-02. |
| Found | 2026-11-29 |
| Evidence | video.mjs spawns the literal 'chromium' with --headless --screenshot, no --user-data-dir, no font wait. tools/design/browser.mjs:20-31 withBrowser finds the configured browser and waits for document.fonts.ready. |
| Why it matters | With only Chrome, design.browser set, or in the agent sandbox, media:video fails while the design tools work, and a fix to finding Chromium is made twice. |
| Suggestion | Draw the overlays with withBrowser, one clipped captureScreenshot per frame with a transparent background, which also drops the tall picture and crop loop. |
| Decision | Defer: works on this machine; move to the design tools' browser next time video.mjs changes, 2026-11-29. |

### MOD-323

**Each page that draws Rows on a ul repeats the list reset, a tighter row gap, and a name-and-detail column**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SHARE |
| Note | Fixed in CH-75, 2026-12-02 (D-DS-194). 2026-12-02 deep review: name-and-detail and hand-drawn rows remain in Ways.tsx:23 (Requests .grow/.choiceTitle/.detail), FinishWatch.tsx:164 (Finish .row/.name/.meta/.acts), and Followup.tsx:322 (.markRow with a br). Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-11-26 |
| Evidence | Box.tsx:41 documents rowsClass for a ul, but .rows (Box.module.css:29-34) sets no list reset. The reset is redone in Companies.module.css:45-49, HandoverDialog.module.css:38-44, Requests.module.css:151-155 and Gallery.module.css:46-50, :82-86; the tighter gap in Companies.module.css:55-58, HandoverDialog.module.css:46-50, Send.module.css:3-7; the name-and-detail column in Companies.module.css:68-85, HandoverDialog.module.css:52-69, Requests.module.css:191-206. |
| Why it matters | Each new framed list on a ul copies three rules, against D-DS-140's pages use the pieces. |
| Suggestion | Have .rows reset list styles, give rowClass/Row a gap size, and give Row a title-and-detail slot as SelectableRow has. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### MOD-322

**SectionLabel's look is restyled in about 20 stylesheets**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SHARE |
| Note | 2026-11-29: one more copy of the SectionLabel look in plugins/uplink/ui/src/pages/accounts/dialogText.module.css:2-8 (.label). Fixed in CH-75, 2026-12-02 (D-DS-194). 2026-12-02 deep review: Finish still restyles the label: FinishWatch.tsx:115 puts a count inside SectionLabel, and Finish.module.css:51-62 un-uppercases it; HandoverDialog's flush span beside a separate span is the form. Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-11-26 |
| Evidence | SectionLabel draws muted small uppercase text with --letter-spacing-label; the same declarations are repeated in HandoverDialog.module.css:24-29, Companies.module.css:36-42, Requests.module.css:317-322, Ship.module.css:13-19, Guides.module.css:115-121, TellContacts.module.css:89-94, Finish.module.css:51-58, MoveSteps.module.css:61-67 and :247-253, and outside scope in Resume, AssistantPanel, Wait, Overview, BringMail, Setup, Prepare, ConnectForm. Guides already drifted to secondary text. |
| Why it matters | A change to the label look must be made in each copy, and copies drift. |
| Suggestion | Give SectionLabel a margin-free form and an `as` prop, and replace the page rules with it. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### CMT-108

**The structure doc's list of core's top-level files misses changes.rs and real_path.rs**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | It lists lib.rs, error.rs, net.rs, and updates.rs; changes.rs and real_path.rs also sit there. |
| Why it matters | Someone looking for the path rule is not told where it lives. |
| Suggestion | Add both with a few words each. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### CMT-107

**A comment in Wait's stylesheet has no rule under it, and other leftovers from CH-75's edits**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | Wait.module.css:85 comment with no rule; rule first lines run onto braces at MoveSteps.module.css:172, uplink Overview.module.css:48, Shell.module.css:268; blank lines at Requests.module.css:219; a stale stacked comment at HandoverDialog.module.css:29. |
| Why it matters | The comment reads as describing .duePreview; the rest is untidy. |
| Suggestion | Remove the stray comment and blank lines, and put each rule's first line on its own line. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### ERR-101

**A cloud model whose client cannot be built is told to check the local model**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-ERR |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | silent is chosen as CLOUD_SILENT for a cloud target, but the next line maps a failed kept_client to SILENT. |
| Why it matters | A cloud user gets the local model's instruction. |
| Suggestion | Use silent at :278. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### NAME-032

**UpdatesGroup imports the app's dialog text as accountsText**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | import accountsText from ../../parts/DialogText.module.css; every other importer calls it text, and accountsText is an Uplink stylesheet's name. |
| Why it matters | The name points at another package's file. |
| Suggestion | Rename the import to text. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### UI-054

**Finish's lists are spans in an Inset, so a screen reader hears no list**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-UI |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | Not backed up by this plugin is a label then an Inset of spans; FinishWatch.tsx:136-140 lists dismissed services the same way. |
| Why it matters | Lists read as run-on text; the dialogs' copies became ConsequenceList. |
| Suggestion | Use a ul with insetClass and li, or ConsequenceList tone=plain. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### MOD-394

**The guide editor's step list redraws NumberedSteps**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-SHARE |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | An ol of li with StepNumber, a field and a remove button; GuideEditor.module.css:112-125 copies the list and inline step rules. |
| Why it matters | The last numbered step row after MOD-306; a change to the look misses it. |
| Suggestion | Use NumberedSteps and NumberedStep inline. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### UI-053

**Uplink's ConnectForm draws its own labelled form grid beside FormRow**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-SHARE |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | A 120px grid with right-aligned label spans that stack below 1100px, FormRow's layout; it uses a span, so each field needs its own aria-label. |
| Why it matters | The same control is drawn two ways; a FormRow change misses the mail sign-in forms. |
| Suggestion | Build the fields with FormRow htmlFor stack and keep only the field width. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### UI-052

**Add a company's note is indented by a hard-coded 152px to line up with FormRow**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-SHARE |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | .contactNeeded and .form > .muted set margin-left 152px under FormRows; FormRow's label column is minmax(120px,200px) plus a gap, and stacks below 1100px. |
| Why it matters | The note's place depends on FormRow's inner widths and is wrong when narrow. |
| Suggestion | Put the line in FormRow label="", as Settings does, and drop the offset. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### UI-051

**Two app pages resize a ui-kit control with their own class**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SHARE |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | PluginDetail.tsx:143 passes size=small and className=styles.decline, which sets padding and font size again; AssistantPanel.module.css:40-48 reaches into Select to make it fill its row. |
| Why it matters | CS-SHARE: a page does not resize a piece; a missing size goes in the ui-kit. |
| Suggestion | Drop .decline; give Select a full-width option in the ui-kit. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### UI-050

**Uplink's overview restyles Panel and Progress from its stylesheet**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SHARE |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | Overview.tsx:143 renders Panel inner, then Overview.module.css:9-18 puts back the border, corner, padding, fill and shadow inner removes; :79-81 sets Progress's track fill though tone=progress is passed. |
| Why it matters | The summary box does not follow Panel's tokens, and the Progress rule does nothing now but would override another tone later. |
| Suggestion | Use Panel tight with only layout rules, and drop the .progressLine .track > span rule. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### UI-049

**The assistant panel's notes redraw the Inset well by hand**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SHARE |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | .fresh sets Inset's radius, padding and tint fill; CloudConfirm.module.css:4-8 does the same; neither is on the boxes allow list. |
| Why it matters | A look that sets --inset-fill or --inset-radius changes every well but these two. |
| Suggestion | Render them as Inset, or insetClass() on the p. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### UI-048

**Plugin stylesheets read or set ui-kit pieces' own tokens**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-THEME |
| Note | Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | Ship.module.css:18-20 draws the Inset well with --inset-* tokens; TellContacts.module.css:64,68 draws a Panel with --panel-border and --panel-shadow but a fixed radius; Finish.module.css:106-110 sets OptionCard's --card-* tokens. |
| Why it matters | theming.md says only a piece reads its component tokens; a look that sets --panel-radius leaves Tell's panel behind, and Finish's cards stop following the look. |
| Suggestion | Use insetClass on Ship's pre and Panel for Tell's message; give OptionCard the form Finish needs in the ui-kit, or use the standard card. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

### SEC-124

**The Windows uninstall line may claim it removes data it keeps**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-CLAIM |
| Note | Fixed in CH-74, 2026-12-02. Fixed in CH-74, 2026-12-02: the pages say to tick Delete the application data; not yet seen on Windows, check it at the next Windows pass. 2026-12-02 deep review: Delete the application data removes only the folders keyed by the app's identifier; a data folder moved in Settings (APP-18) stays, so the line is still not true for it. Fixed in CH-75 after the deep review, 2026-12-02 (D-DS-195). |
| Found | 2026-12-02 |
| Evidence | download.astro:35 and getting-started.md:13 say Uninstall `also removes your data`. tauri.conf.json's nsis block sets only icons, and Tauri's NSIS uninstaller removes the app data only when its `Delete the application data` box is ticked, which is unticked by default. Not checked against a Windows uninstall. |
| Why it matters | A user who trusts the page leaves their mail data and archives on disk after uninstalling. |
| Suggestion | Say to tick Delete the application data in the uninstaller, after checking it on the Windows VM, or drop the claim. |
| Decision | Accept, fix in CH-75, 2026-12-02. |

