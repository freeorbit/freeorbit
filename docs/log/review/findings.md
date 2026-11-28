# Review findings

Last reviewed: 11e2f709 on 2026-11-28, diff, plus uncommitted changes.
Deep reviewed: 092745a4 on 2026-11-28.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `092745a4..11e2f709` and uncommitted | 2026-11-28 | diff |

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
| [MOD-249](#mod-249) | Low | deferred | Ten more changed components are over 100 lines | apps/desktop/src/shell/assistant/AssistantPanel.tsx:124 |
| [UI-040](#ui-040) | Low | deferred | A Review row is role=button and holds a checkbox | plugins/uplink/ui/src/pages/accounts/guides/Review.tsx:380 |
| [MOD-346](#mod-346) | Low | deferred | The Claude stand-in's messages is 109 lines and repeats its JSON shapes | tools/testdata-base/src/stand_in/claude.rs:216 |
| [MOD-345](#mod-345) | Low | deferred | Which tasks a guide run can pick is written in five places | plugins/uplink/backend/src/services/guide_store/store.rs:454 |
| [MOD-279](#mod-279) | Low | deferred | specta_builder is 201 lines | apps/desktop/src-tauri/src/lib.rs |
| [MOD-344](#mod-344) | Low | deferred | find_row and check_reply keep growing | plugins/uplink/backend/src/services/guides/list.rs:375 |
| [TEST-066](#test-066) | Low | deferred | The Tooltip's close and placement rules (MOD-341's fix) have no test | packages/ui-kit/src/content/Tooltip/Tooltip.tsx:121 |
| [PERF-083](#perf-083) | Low | accepted | The startup script has grown past the figure under Known costs | docs/app/hot-paths.md:67; .cache/review-scan/bundle-size.txt:12 |
| [MOD-325](#mod-325) | Low | deferred | Grouping rows into runs of one key is written three times in Uplink | plugins/uplink/ui/src/pages/accounts/checklist/checklistRows.ts:40 |
| [MOD-324](#mod-324) | Low | deferred | Checklist and Requests keep their own shut-groups state beside useShutGroups | plugins/uplink/ui/src/pages/accounts/checklist/useChecklistView.ts:18 |
| [UI-038](#ui-038) | Low | deferred | Downlink's Late and due soon draws its own box around its Rows frame | plugins/downlink/ui/src/pages/overview/Overview.module.css:9 |
| [MOD-323](#mod-323) | Low | deferred | Each page that draws Rows on a ul repeats the list reset, a tighter row gap, and a name-and-detail column | packages/ui-kit/src/layout/Box/Box.module.css:29 |
| [UI-037](#ui-037) | Low | deferred | A confirm dialog's labelled consequence list is drawn two ways, and the app's copy lives in the catalog's stylesheet | apps/desktop/src/parts/DialogText.module.css:1 |
| [MOD-322](#mod-322) | Low | deferred | SectionLabel's look is restyled in about 20 stylesheets | packages/ui-kit/src/content/SectionLabel/SectionLabel.module.css:1 |
| [ARCH-014](#arch-014) | Medium | deferred | Plugin pages type the shell's routes by hand | plugins/uplink/ui/src/pages/accounts/guides/NoClaude.tsx:24 |
| [MOD-306](#mod-306) | Low | deferred | The numbered step row is written in three files and two stylesheets | plugins/uplink/ui/src/pages/move/MoveItemStep.tsx:188 |
| [PERF-081](#perf-081) | Low | deferred | The checklist's grouped list rebuilds its entries on every render | plugins/uplink/ui/src/pages/accounts/checklist/Checklist.tsx:330 |
| [MOD-316](#mod-316) | Low | deferred | The Tell message commands build the whole Tell tab to answer three fields | apps/desktop/src-tauri/src/commands/uplink/tell.rs:69 |
| [MOD-315](#mod-315) | Low | deferred | The launch choice maps its words by hand while look.rs has a macro for it | crates/core/src/storage/settings.rs:286 |
| [PERF-080](#perf-080) | Low | deferred | The shipping list builds and redraws every row on each tick | plugins/uplink/ui/src/pages/accounts/guide/ship/ShipRows.tsx:50 |
| [MOD-311](#mod-311) | Low | deferred | Call-the-latest-callback is written three ways, two writing a ref in render | plugins/uplink/ui/src/pages/accounts/guides/FindNew.tsx:58 |
| [PERF-068](#perf-068) | Low | deferred | Review redraws and regroups every found guide on one tick | plugins/uplink/ui/src/pages/accounts/guides/Review.tsx:197 |
| [UI-033](#ui-033) | Low | deferred | Four panes are blank while loading or cannot retry a failed load | plugins/downlink/ui/src/pages/requests/Requests.tsx:143 |
| [ERR-090](#err-090) | Low | deferred | A kit:bump that fails after pinning leaves a state a re-run cannot leave | tools/workflow/kit-bump.mjs:129 |
| [PERF-070](#perf-070) | Low | deferred | A change to one request redraws all Requests rows | plugins/downlink/ui/src/pages/requests/Requests.tsx:92 |
| [MOD-262](#mod-262) | Low | deferred | Uplink's Prepare is 114 lines and wires the archive actions twice | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:45 |
| [NAME-024](#name-024) | Low | deferred | Choices names both a ui-kit piece and Move's table of ticks | plugins/uplink/ui/src/pages/move/MoveItemStep.tsx:214 |
| [MOD-307](#mod-307) | Low | deferred | Downlink copies a labelled form row between two pages, beside FormRow | plugins/downlink/ui/src/pages/prepare/Companies.module.css:122 |
| [PERF-072](#perf-072) | Low | deferred | Add a company calls the backend on every keystroke | plugins/downlink/ui/src/pages/prepare/AddCompany.tsx:40 |
| [MOD-295](#mod-295) | Low | deferred | ChosenFiles' stylesheet holds BringTakeout's and Prepare's styles, exported as chosenStyles | plugins/uplink/ui/src/pages/prepare/ChosenFiles.tsx:86 |
| [MOD-293](#mod-293) | Low | deferred | styles.input is named in two forms and no rule defines it | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.tsx |
| [UI-025](#ui-025) | Low | deferred | Tell results: the failed count sits mid-row, not beside the sent count | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.module.css |
| [NAME-023](#name-023) | Low | deferred | Progress names three different things in Uplink's UI | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.tsx:21 |
| [MOD-290](#mod-290) | Low | deferred | Downlink's Ways is 114 lines and changed since MOD-206 left it for its next change | plugins/downlink/ui/src/pages/requests/send/Ways.tsx:33 |
| [MOD-289](#mod-289) | Low | deferred | Two request builders for Claude's /v1/messages | crates/core/src/ai/claude/client.rs:55 |
| [MOD-288](#mod-288) | Low | deferred | A finished Gmail read adds Unread to the labels in two places | plugins/uplink/backend/src/gmail_imap/mod.rs:534 |
| [MOD-287](#mod-287) | Low | deferred | read_folders is 134 lines | plugins/uplink/backend/src/gmail_imap/mod.rs:374 |
| [PERF-062](#perf-062) | Low | deferred | A finished Gmail read writes every message a second time, one insert each, under the plugin's lock | plugins/uplink/backend/src/gmail_imap/mod.rs:532 |
| [MOD-274](#mod-274) | Low | deferred | Resuming by UIDVALIDITY and last UID is written twice, and resumes differently | plugins/uplink/backend/src/gmail_imap/mod.rs:365 |
| [MOD-271](#mod-271) | Low | deferred | Uplink keeps one-line forwarders that only convert a store's error | plugins/uplink/backend/src/finish/watch/kept.rs:73 |
| [PERF-057](#perf-057) | Low | deferred | Each Claude round and chat question builds a new HTTP client and connection | crates/core/src/ai/claude/client.rs:61 |
| [MOD-266](#mod-266) | Low | deferred | mark_value is 89 lines and both refuses and builds the value | plugins/downlink/backend/src/requests/mod.rs:400 |
| [ERR-082](#err-082) | Low | deferred | Downlink's mark checks a read view, then writes in a separate lock | plugins/downlink/backend/src/requests/mod.rs:248 |
| [PERF-046](#perf-046) | Low | deferred | Gmail sign-in and the copy's count send one STATUS per folder | plugins/uplink/backend/src/gmail_imap/mod.rs:260 |
| [PERF-045](#perf-045) | Low | deferred | The scan works out every seen host's organization again for each key a message counts toward | plugins/uplink/backend/src/services/scan/organizations/mod.rs:100 |
| [NAME-020](#name-020) | Low | deferred | Core and the shell still call a web task a task | crates/core/src/ai/claude/task.rs:37 |
| [CMT-024](#cmt-024) | Low | accepted | Two comments describe the wrong thing | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.module.css:11 |
| [NAME-012](#name-012) | Low | accepted | The index's decisions rows gave the closed folder as a repo path | kit lib/index.mjs logRows |
| [MOD-237](#mod-237) | Low | deferred | Three Uplink test-data tests run past 100 lines, checking many states in turn | plugins/uplink/tools/testdata/src/move_mail/tests.rs:388 |
| [E2E-046](#e2e-046) | Info | deferred | A localized Takeout is read as having no mail | uplink-prepare |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [CMT-094](#cmt-094) | Low | fixed | Comments left describing what PERF-086 and MOD-354 moved | plugins/uplink/ui/src/pages/accounts/guides/Guides.module.css:136 |
| [MOD-357](#mod-357) | Low | fixed | The confirmation dialogs' text styles were copied into two new stylesheets | plugins/uplink/ui/src/pages/accounts/SentList.module.css:32 |
| [MOD-337](#mod-337) | Low | fixed | Every open-row action is passed by hand through four files | plugins/uplink/ui/src/pages/accounts/checklist/Checklist.tsx:24 |
| [MOD-355](#mod-355) | Low | fixed | Suggest categories takes its date from the guides' store | plugins/uplink/backend/src/services/suggest/mod.rs:137 |
| [CMT-093](#cmt-093) | Low | fixed | Uplink's data-model index is stale after 0008 | docs/plugins/uplink/data-model.md:8 |
| [CMT-092](#cmt-092) | Low | fixed | A stale doc line sits above Choices, and choices() has none | plugins/uplink/backend/src/services/placement/mod.rs:416 |
| [TEST-069](#test-069) | Low | fixed | Three merge tests differ only in their rows | plugins/uplink/backend/src/services/store/parts/tests.rs:103 |
| [ERR-094](#err-094) | Low | fixed | Suggest categories checks for a running job, then starts one, with no lock | apps/desktop/src-tauri/src/commands/uplink/accounts.rs:170 |
| [MOD-354](#mod-354) | Low | fixed | SuggestDialog lives in guides/ and copies FetchDialog's sent list | plugins/uplink/ui/src/pages/accounts/guides/SuggestDialog.tsx:59 |
| [PERF-089](#perf-089) | Low | fixed | Moving a service to a category reads and places the whole checklist to check one key, then reads it again | plugins/uplink/backend/src/services/placement/moves.rs:125 |
| [PERF-088](#perf-088) | Low | fixed | Confirm all prepares set_category's statement again for each service, three statements a service | plugins/uplink/backend/src/services/store/order.rs:72 |
| [PERF-087](#perf-087) | Low | fixed | Find new reads every finished run service's cost on each open, and sums them again for each row | plugins/uplink/backend/src/services/guides/list.rs:146 |
| [PERF-086](#perf-086) | High | fixed | Each scan save rewrites every stored organization, about 3.4 s at 100,000, every 5 s and on pause | plugins/uplink/backend/src/services/store/mod.rs:264 |
| [SEC-117](#sec-117) | Medium | fixed | Suggest categories sends the services waiting when the run starts, not the ones its confirmation listed | plugins/uplink/ui/src/pages/accounts/guides/SuggestDialog.tsx:26 |
| [MOD-356](#mod-356) | Low | fixed | Pushing to the site repo is written twice, with different retries | .github/workflows/site.yml:48 |
| [MOD-353](#mod-353) | Low | fixed | Unused names on the site | site/src/links.ts:6 |
| [MOD-352](#mod-352) | Low | fixed | The site's light theme is written twice in tokens.css | site/src/styles/tokens.css:28 |
| [CMT-091](#cmt-091) | Low | fixed | site.css says every value is a token, but several are not | site/src/styles/site.css:1 |
| [MOD-351](#mod-351) | Low | fixed | site.css is 1031 lines in one file | site/src/styles/site.css:1 |
| [TEST-068](#test-068) | Low | fixed | The site's download logic has no test, and no check type-checks site/ | site/src/scripts/site.ts:123 |
| [MOD-350](#mod-350) | Low | fixed | The site retypes the release address and the feed's platform names, with nothing checking them | site/src/scripts/site.ts:114 |
| [MOD-349](#mod-349) | Low | fixed | The release version tools list the workspace folders by hand and miss site/ | tools/release/version.mjs:15 |
| [STD-023](#std-023) | Info | fixed | hot-paths.md lists no path or budget for the new freeorbit.org pages | docs/app/hot-paths.md |
| [STD-022](#std-022) | Low | fixed | The update check waits on the network with no timeout, so a hung freeorbit.org never falls back to GitHub | apps/desktop/src-tauri/src/commands/update.rs:92 |
| [STD-021](#std-021) | Low | fixed | The site build runs its dependencies' code in the job that then holds the site deploy key | .github/workflows/site.yml:43 |
| [SEC-118](#sec-118) | Low | fixed | The feed push skips its rollback check when it cannot read freeorbit.org's feed | .github/workflows/publish.yml:88 |
| [MOD-332](#mod-332) | Low | fixed | assistant_account is always false outside tests | plugins/uplink/backend/src/services/placement.rs:254; plugins/uplink/backend/src/services/guides/list.rs:421 |

## Open

### MOD-249

**Ten more changed components are over 100 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-24, 39e2a deep review: ScanTab grew from 102 to 111 lines (ScanTab.tsx:18). 2026-11-25: MoveItemStep 124 lines, ScanTab 111, BringMail 121, FetchDialog 101. 2026-11-26: more components over 100 lines: TellContacts 102, FinishBackup 111, RequestPanel 104, ScanTab 110, FetchDialog 100. 2026-11-28: two more components over 100 lines: Accounts (Accounts.tsx:254, 115 lines) and Checklist (Checklist.tsx:18, 101). |
| Found | 2026-11-20 |
| Evidence | structure.txt: AssistantPanel 115, WaitStep 112, CloudGroup 115, Followup ForwardMail 134, MoveItemStep 134, BringMail 121, BringTakeout Bring 113, PluginDetail 102, RequestPanel 102, ScanTab 102. MOD-206 deferred AssistantPanel and WaitStep to their next change. |
| Why it matters | Each body holds several screens or states at once. |
| Suggestion | One split per component along the states it branches on (the review lists each). |
| Decision | Defer, 2026-11-20. |

### UI-040

**A Review row is role=button and holds a checkbox**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-UI |
| Found | 2026-11-28 |
| Evidence | `Review.tsx:380-440`: `ServiceItem` makes the whole `Row` `role="button"` with `aria-pressed` and a key handler, with a `Checkbox` inside. It is the only `role="button"` in the repo; the old row had a visible Open `Button` in `trail`. |
| Why it matters | ARIA treats a button's children as presentational, so a screen reader may not announce the tick box. |
| Suggestion | Keep a real Open button in the row, or give ui-kit `Row` a selectable form with the box a sibling of the button. A screen-reader check of the row settles it. |
| Decision | Defer to the next chunk that touches that code, 2026-11-28. |

### MOD-346

**The Claude stand-in's messages is 109 lines and repeats its JSON shapes**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC, CS-MOD |
| Found | 2026-11-28 |
| Evidence | `claude.rs:216-325`: the error body is written three times (227, 237, 275) and the success body twice (283, 315). |
| Why it matters | A change to the error shape or the usage block has to be made in each copy. |
| Suggestion | Add `error(kind, status, message)` and `reply(model, content, usage)` helpers, and move the stream branch into its own function. |
| Decision | Defer to the next chunk that touches that code, 2026-11-28. |

### MOD-345

**Which tasks a guide run can pick is written in five places**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Found | 2026-11-28 |
| Evidence | `store.rs:454-470` `TaskPicks::get`/`set` match all four `TaskId`s, `get` gives `None` for Unsubscribe; `store.rs:505` filters on it; `view.rs:820` `pick_task` rejects Unsubscribe again; `tasks.rs:771` `picked` reads `get(..).unwrap_or(true)`; migration `0008-guide-task-pick.sql` CHECK lists the three ids; `FindNew.tsx:127` `ASK_FOR` lists them again. |
| Why it matters | A fourth run task means touching all of these, and `unwrap_or(true)` quietly disagrees with `pick_task`'s error. |
| Suggestion | One small type or const list of a run's tasks that `get`, `set`, `pick_task`, the SQL, and the UI list derive from, so the command cannot receive Unsubscribe. |
| Decision | Defer to the next chunk that touches that code, 2026-11-28. |

### MOD-279

**specta_builder is 201 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | low |
| Rule | CS-FUNC |
| Note | 2026-11-28: specta_builder is now 207 lines, with uplink_pick_guide_task added (lib.rs:235). |
| Found | 2026-11-22 |
| Evidence | lib.rs:30, 193 lines when last noted; never its own finding; the file is 479 lines. |
| Why it matters | It grows with each command. |
| Suggestion | Each area exports its command list and specta_builder joins them; settles whether a flat list is fine. |
| Decision | Defer, 2026-11-22. |

### MOD-344

**find_row and check_reply keep growing**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Found | 2026-11-27 |
| Evidence | list.rs:375 find_row is 68 lines, with needed, missing, delete_all and three exits (Covered, NotPicked, Listed); reply.rs:187 check_reply is 85 lines after the gap branch. |
| Why it matters | The Covered, NotPicked and Listed decision is spread over three separately derived sets, which is hard to follow. |
| Suggestion | Pull what a row still asks out of find_row as one step returning the asked, picked and missing sets, and move check_reply's Change email branch into its own function. |
| Decision | Defer to the next guide chunk that touches them, 2026-11-27. |

### TEST-066

**The Tooltip's close and placement rules (MOD-341's fix) have no test**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Found | 2026-11-27 |
| Evidence | Tooltip.tsx:121 adds close on scroll, resize and Escape, and places the tip by window half; the Tooltip folder has no test, while ui-kit tests its other logic (useScrollFade.test.ts, paneWidth.test.ts). |
| Why it matters | Placement and the close rules are logic, and a regression in them would not be caught. |
| Suggestion | Move the spot calculation into a pure function (box, window size, place to style) and test it as paneWidth is tested. |
| Decision | Defer to a ui-kit chunk, 2026-11-27. |

### PERF-083

**The startup script has grown past the figure under Known costs**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | Medium |
| Rule | PERF-START |
| Found | 2026-11-26 |
| Evidence | index.js is 770.7 KB raw, 228.5 KB gzipped; Known costs says 718 KB, parsed in 12 ms cold, ready at 93 ms. The ui-kit changes add one glyph and one small piece, too small for the 52.7 KB growth. |
| Why it matters | The Known cost's trigger, lazy routes if startup nears its budget, is judged against an old number. |
| Suggestion | Measure cold parse and time to ready on the current build and update the Known costs line; keep a per-chunk size in the bundle measure. |
| Decision | Accept, measure in chunk 36, 2026-11-26. |

### MOD-325

**Grouping rows into runs of one key is written three times in Uplink**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-26 |
| Evidence | checklistRows.ts:40-51 groupRows, FindNew.tsx:10-18 groups, and Review.tsx:33-41 byRun each push onto the last group while the key matches. |
| Why it matters | Three copies of one rule feed the same ListGroup. |
| Suggestion | One runsBy(rows, keyOf, labelOf), beside ListGroup since it yields RowGroups, called from all three. |
| Decision | Defer, 2026-11-26. |

### MOD-324

**Checklist and Requests keep their own shut-groups state beside useShutGroups**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-26 |
| Evidence | useChecklistView.ts:18 and :55-62 hold their own Set and toggle; Requests.tsx:21, :181-182 hold a string[] and build new Set(collapsed) each render; useShutGroups (ListGroup.tsx:124-136) is used only by FindNew.tsx:71 and Review.tsx:291. |
| Why it matters | The grouped list's open and closed state is written three ways, so a change to it is made three times. |
| Suggestion | Have useShutGroups also return open(id), and use it in Requests and useChecklistView. |
| Decision | Defer, 2026-11-26. |

### UI-038

**Downlink's Late and due soon draws its own box around its Rows frame**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-SHARE |
| Found | 2026-11-26 |
| Evidence | .soon (Overview.module.css:9-15) draws a strong border, large corners, padding and fill around a Rows frame (LateAndSoon.tsx:17-48); .soonRow (:31-36) redraws Row's flex row; controls-allow.json:32-34 keeps .soon on the boxes allow list. |
| Why it matters | D-DS-142 drops the outer box around a framed list; Scan was fixed for the same (UI-035). |
| Suggestion | Drop .soon: a Rows frame with a RowsHead (label, date at rowsEnd), a RowsFoot (the more line), Row compact for each line; take .soon off the allow list. |
| Decision | Defer, 2026-11-26. |

### MOD-323

**Each page that draws Rows on a ul repeats the list reset, a tighter row gap, and a name-and-detail column**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-SHARE |
| Found | 2026-11-26 |
| Evidence | Box.tsx:41 documents rowsClass for a ul, but .rows (Box.module.css:29-34) sets no list reset. The reset is redone in Companies.module.css:45-49, HandoverDialog.module.css:38-44, Requests.module.css:151-155 and Gallery.module.css:46-50, :82-86; the tighter gap in Companies.module.css:55-58, HandoverDialog.module.css:46-50, Send.module.css:3-7; the name-and-detail column in Companies.module.css:68-85, HandoverDialog.module.css:52-69, Requests.module.css:191-206. |
| Why it matters | Each new framed list on a ul copies three rules, against D-DS-140's pages use the pieces. |
| Suggestion | Have .rows reset list styles, give rowClass/Row a gap size, and give Row a title-and-detail slot as SelectableRow has. |
| Decision | Defer, 2026-11-26. |

### UI-037

**A confirm dialog's labelled consequence list is drawn two ways, and the app's copy lives in the catalog's stylesheet**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-SHARE |
| Found | 2026-11-26 |
| Evidence | The app draws a keptLabel/removedLabel/plainLabel p and an Inset ul (DataDialogs.tsx:79-87 and four more, UpdatesGroup.tsx:117-125, CatalogDialogs.tsx:69-80, PluginDetail.tsx:257-262), with DialogText.module.css composing from Catalog.module.css:173-220. Uplink's FinishBackup.tsx:111-121 and FinishRetire.tsx:214-233 draw the same block with spans in an Inset, and Finish.module.css:167-189 repeats the label rules with another margin. |
| Why it matters | One dialog block written twice has drifted; in Uplink the lines are spans, so a screen reader hears no list; shared dialog text depends on one route's stylesheet. |
| Suggestion | One ui-kit piece for a labelled consequence list (tone danger, kept or plain; items as the Inset well on a ul, D-DS-144), used in both places; drop DialogText's composes. |
| Decision | Defer, 2026-11-26. |

### MOD-322

**SectionLabel's look is restyled in about 20 stylesheets**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-SHARE |
| Found | 2026-11-26 |
| Evidence | SectionLabel draws muted small uppercase text with --letter-spacing-label; the same declarations are repeated in HandoverDialog.module.css:24-29, Companies.module.css:36-42, Requests.module.css:317-322, Ship.module.css:13-19, Guides.module.css:115-121, TellContacts.module.css:89-94, Finish.module.css:51-58, MoveSteps.module.css:61-67 and :247-253, and outside scope in Resume, AssistantPanel, Wait, Overview, BringMail, Setup, Prepare, ConnectForm. Guides already drifted to secondary text. |
| Why it matters | A change to the label look must be made in each copy, and copies drift. |
| Suggestion | Give SectionLabel a margin-free form and an `as` prop, and replace the page rules with it. |
| Decision | Defer, 2026-11-26. |

### ARCH-014

**Plugin pages type the shell's routes by hand**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Medium |
| Confidence | medium |
| Rule | project-structure.md:292 (a plugin never depends on the shell) |
| Found | 2026-11-26 |
| Evidence | NoClaude.tsx:24 and GuidesTab.tsx:368 set window.location.hash = "#/settings"; SendTo.tsx:57 sets `#/plugins/${sent.to}`; seven page headers pass pluginHref={`#/plugins/${PLUGIN}`} (Downlink Requests.tsx:58, Prepare.tsx:102; Uplink Accounts.tsx:273, Finish.tsx:79, Move.tsx:183, Prepare.tsx:78). plugin-client offers only partHref, openPart and openAssistantPanel. |
| Why it matters | A rename of /settings or the plugin route breaks these links silently, and a third-party plugin must copy the strings. |
| Suggestion | Add openSettings() and pluginHref(id) beside partHref in plugin-client and use them at the nine call sites. |
| Decision | Defer, 2026-11-26. |

### MOD-306

**The numbered step row is written in three files and two stylesheets**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-26: the numbered step row is also drawn in FinishBackup.tsx:40-59, FinishWatch.tsx:79-102 and TellContacts' GuidedSteps (:429-458). |
| Found | 2026-11-23 |
| Evidence | NumberedStep, Setup.tsx:57, and Followup.tsx:73, with `.step` and `.body` copied. |
| Why it matters | A change to a numbered step is made in each copy. |
| Suggestion | One piece, in Uplink's parts or the ui-kit. |
| Decision | Defer to the next chunk that changes its page, 2026-11-23. |

### PERF-081

**The checklist's grouped list rebuilds its entries on every render**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | low |
| Rule | PERF-011 |
| Note | 2026-11-26: the 39g2b run saw it again, with Requests' new Set(collapsed) each render; still within budget. |
| Found | 2026-11-25 |
| Evidence | ServiceGroups replaces the memoized ServiceGroup; it builds new groups, items and renderRow on every render, and ListGroup rebuilds its entries (about 650 small objects at 600 rows) on each tick, open or keystroke. ServiceRow stays memoized and only a screenful is drawn. |
| Why it matters | A fixed O(n) allocation per render, well within the open and tick budgets. |
| Suggestion | Profile a 600-row tick first; if it shows, useMemo the groups or the entries build. |
| Decision | Defer: measure a 600-row tick first, 2026-11-25. |

### MOD-316

**The Tell message commands build the whole Tell tab to answer three fields**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ONCE |
| Found | 2026-11-25 |
| Evidence | tell.rs:69, 84, 97 answer with tell_view(core)?.into(); tell::state (tell/mod.rs:270-362) reads every contact, the picks, results, takeout summary and the keychain password; From<Tell> for TellMessage keeps only subject, body and drafted. |
| Why it matters | Each save builds the full contact list twice (command and refetch) and touches the keychain. |
| Suggestion | Add tell::message(ctx) returning the stored message or the template; state and the three commands use it. |
| Decision | Defer, 2026-11-25. |

### MOD-315

**The launch choice maps its words by hand while look.rs has a macro for it**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-25 |
| Evidence | launch_when_paused_name and launch_when_paused each match ask/resume/catalog; Appearance and Accent do the same (settings.rs:268-317). look.rs:14-41 has a choice! macro making the enum, key, name() and read() from one list. |
| Why it matters | Two ways to store an enum choice in app_setting; each word is written twice in Rust. |
| Suggestion | Move choice! into storage/settings.rs and declare LaunchWhenPaused, Appearance and Accent with it. |
| Decision | Defer, 2026-11-25. |

### PERF-080

**The shipping list builds and redraws every row on each tick**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-WINDOW |
| Found | 2026-11-25 |
| Evidence | ShipRows.tsx:50 maps every row into a plain Table; Row is not memoized; ShipView.tsx:31-39 makes a new onTick and ticked Set on each tick. With Show them on, the rows are every checked found guide. |
| Why it matters | One tick costs the whole list. Developer build only, and no size is recorded for it. |
| Suggestion | If the count can pass 500, window it with useRowWindow and TableGap as TellResults does, and add the count to the hot-paths data table. |
| Decision | Defer, 2026-11-25. |

### MOD-311

**Call-the-latest-callback is written three ways, two writing a ref in render**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-25: WindowedList no longer writes refs in render; FindNew.tsx:58 still does, and useStable is private to Checklist. |
| Found | 2026-11-24 |
| Evidence | Checklist's useStable sets its ref in a layout effect; FindNew, live.ts and WindowedRows assign refs in the render body. |
| Why it matters | The pattern ERR-089 fixed stays elsewhere, and the safe helper is private to Checklist. |
| Suggestion | A shared useLatest in the ui-kit's hooks, used by the others. |
| Decision | Defer, 2026-11-24: MOD-311 until a page next needs a shared latest-callback helper; ERR-090 to the next kit bump. |

### PERF-068

**Review redraws and regroups every found guide on one tick**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Note | 2026-11-25: rows windowed per run (Review.tsx:307); rows.filter and byRun still run on every render. |
| Found | 2026-11-23 |
| Evidence | Each tick filters, groups, and redraws all rows, none memoized. |
| Why it matters | A tick costs the whole list against 100 ms. |
| Suggestion | Memoize the groups and the rows. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### UI-033

**Four panes are blank while loading or cannot retry a failed load**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-UI |
| Note | 2026-11-24, 39e2a: Requests fixed: loading Placeholder, and LoadFailed with Try again (Requests.tsx). Finish, Prepare's providers, and the assistant panel are left. |
| Found | 2026-11-23 |
| Evidence | Requests, Finish, Prepare's providers, and the assistant panel. Gap 45 left the blank ones out of 39c (Ken, 2026-11-22); the retry half is new. |
| Why it matters | Requests and the providers can be left only by leaving the page. |
| Suggestion | Use the loading Placeholder, and LoadFailed where the load can run again. |
| Decision | Accept, fix Requests' loading state in 39e2a (its revisit trigger held), 2026-11-24. |

### ERR-090

**A kit:bump that fails after pinning leaves a state a re-run cannot leave**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-ERR |
| Found | 2026-11-24 |
| Evidence | It writes the new tag into package.json and settings, then a failed install throws with only '<cmd> failed'; a re-run reads the new tag and says nothing to do. |
| Why it matters | After a failed install the sync and checks never run, and nothing says to restore the files. |
| Suggestion | Pin after install succeeds, or print the steps left and how to restore. |
| Decision | Defer, 2026-11-24: MOD-311 until a page next needs a shared latest-callback helper; ERR-090 to the next kit bump. |

### PERF-070

**A change to one request redraws all Requests rows**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-RENDER |
| Note | 2026-11-24, 39e2a deep review: Requests' groups are windowed, so a reload redraws only the rows built; headerLine and the companies Set still run over every row on each render (Requests.tsx:59, 147). |
| Found | 2026-11-23 |
| Evidence | A reload makes new row objects, so each shallow memo fails, up to 1,200; the header line is worked out each render. |
| Why it matters | One mark redraws the whole list. |
| Suggestion | Compare what a row shows, and memoize the header line. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### MOD-262

**Uplink's Prepare is 114 lines and wires the archive actions twice**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-23: still holds, now 121 lines (Prepare.tsx:45). 2026-11-24, 39d light review: Prepare is now 120 lines (structure.txt, Prepare.tsx:44); 39d's change made it 3 lines shorter, the growth came before. |
| Found | 2026-11-21 |
| Evidence | Lines 104-126 pass onChoose, onRead and onForget to BringMail and again as `actions` to Bring; lines 103-154 are a four-step switch. |
| Why it matters | A new archive action is wired in two places, and one body holds header, aside and four steps. |
| Suggestion | Pass `archive` once; move the step switch into a PrepareStep component. |
| Decision | Keep deferred, 2026-11-24. |

### NAME-024

**Choices names both a ui-kit piece and Move's table of ticks**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Found | 2026-11-23 |
| Evidence | Move exports Choices, as the ui-kit does. |
| Why it matters | An import of Choices in Uplink means one of two things. |
| Suggestion | Rename Move's to IncludeTable. |
| Decision | Defer to the next chunk that changes its page, 2026-11-23. |

### MOD-307

**Downlink copies a labelled form row between two pages, beside FormRow**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-SHARE |
| Found | 2026-11-23 |
| Evidence | formRow, formLabel, and formField here and in Requests.module.css:225, with other widths. |
| Why it matters | The copies do not follow a change to the piece. |
| Suggestion | Give FormRow htmlFor and the width it lacks. |
| Decision | Defer to the next chunk that changes its page, 2026-11-23. |

### PERF-072

**Add a company calls the backend on every keystroke**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | PERF-INPUT |
| Found | 2026-11-23 |
| Evidence | downlinkCheckOwn runs on each character with no pause, each reading flags from the app database. |
| Why it matters | A 200-character address is 200 calls and queries. |
| Suggestion | Wait for a pause, as useListSearch does. |
| Decision | Defer until a list that long shows it, 2026-11-23. |

### MOD-295

**ChosenFiles' stylesheet holds BringTakeout's and Prepare's styles, exported as chosenStyles**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-22 |
| Evidence | ChosenFiles.tsx exports its styles as chosenStyles. It never uses .buttons, .foot, or .asideActions itself; BringTakeout uses .buttons and .foot eight times, and Prepare uses .asideActions. |
| Why it matters | Three components share one component's stylesheet, so a file name does not say where Prepare's aside layout lives. |
| Suggestion | Move .buttons, .foot, and .asideActions into Prepare.module.css and drop the re-export. |
| Decision | Defer, 2026-11-22. |

### MOD-293

**styles.input is named in two forms and no rule defines it**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Found | 2026-11-22 |
| Evidence | TellContacts passes styles.input to its search and subject fields, and ConnectForm passes styles.input to its fields. Neither module.css has an .input rule, so pages.css has no gm-TellContacts-input or gm-ConnectForm-input and the class is undefined at run time. |
| Why it matters | A reader expects a rule behind the name, and the fields' width comes from elsewhere. |
| Suggestion | Remove the class from both, or add the rule each was meant to have. |
| Decision | Defer, 2026-11-22. |

### UI-025

**Tell results: the failed count sits mid-row, not beside the sent count**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-UI |
| Found | 2026-11-22 |
| Evidence | In the results head, .listHead > :nth-child(2) and .push both take margin-left: auto, so the '2 failed' status floats to the middle of the row between '10 of 12 sent' and the button. The app's screen gm-accounts-tell-sent shows it there. |
| Why it matters | The count reads as detached from the result it qualifies. The frame before 39a5 drew it beside the sent count. |
| Suggestion | Give the status no auto margin, so it sits after the title, and keep the button pushed to the end. |
| Decision | Defer, 2026-11-22. |

### NAME-023

**Progress names three different things in Uplink's UI**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Found | 2026-11-22 |
| Evidence | The ui-kit's Progress is the bar. ChecklistControls.tsx:21 exports its own Progress, the counts panel, and imports the bar as ProgressBar. Copy.tsx:200 has a third Progress, the copy's running state. |
| Why it matters | One word means one thing. A search for Progress lands on three pieces, and each file renames the ui-kit import to avoid a clash. |
| Suggestion | Name them ChecklistCounts and CopyRunning, and import the ui-kit's Progress under its own name. |
| Decision | Defer, 2026-11-22. |

### MOD-290

**Downlink's Ways is 114 lines and changed since MOD-206 left it for its next change**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Found | 2026-11-22 |
| Evidence | structure.txt measures 114 lines: copy (39-48), draft (50-66), save (68-80), the copy-button rule (82-90), and the render. 38r changed an icon line in it. |
| Why it matters | Each action's wording and the render sit in one body, and the blanks check is computed twice (98, 100). |
| Suggestion | Move copy, draft, and save, with note, into a useWays(view, onUsed) hook beside it. |
| Decision | Defer, 2026-11-22. |

### MOD-289

**Two request builders for Claude's /v1/messages**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Found | 2026-11-22 |
| Evidence | post (:55-83, blocking) and send_async (:148-175) each set the same headers and each handle the reply size their own way: take(MAX_REPLY_BYTES) in one, a chunk loop in the other. |
| Why it matters | A header, beta flag, or reply-limit change is made twice. They already differ: the async one always sends FALLBACK_BETA, and an oversized reply is cut in one and refused in the other. |
| Suggestion | One helper for the headers and one reply-size rule, used by both, or move chat and the key check to the async path. PERF-057's kept client could land there. |
| Decision | Defer, 2026-11-22. |

### MOD-288

**A finished Gmail read adds Unread to the labels in two places**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Found | 2026-11-22 |
| Evidence | mod.rs:534-537 clones message.labels and inserts Unread when unread, for the folder sets. store.rs:100-103 in save_messages, called in the same transaction, does the same before writing gmail_imap_message. |
| Why it matters | The folder sets and the stored labels must agree on Unread. The rule is in two files, so a change to one splits the scan's folder sets from the labels the copy reads. |
| Suggestion | Build each message's final label set once in save_read and pass it to both, or give Seen one labels_with_unread(). |
| Decision | Defer, 2026-11-22. |

### MOD-287

**read_folders is 134 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Found | 2026-11-22 |
| Evidence | structure.txt measures 134 lines. It signs in and totals (383-395), filters the place (396-401), works out a resumed folder's start (422-441), merges each header into seen (465-484), and saves each page (487-503). |
| Why it matters | It is the Gmail read's hot loop, grown by the PERF-055 and PERF-058 fixes. A reader holds the resume rules and the page checkpoint at once. |
| Suggestion | Split out resume_start for 422-441 and merge_header for 467-480, leaving the folder loop and the checkpoint. |
| Decision | Defer, 2026-11-22. |

### PERF-062

**A finished Gmail read writes every message a second time, one insert each, under the plugin's lock**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | low |
| Rule | PERF-LOOP |
| Found | 2026-11-22 |
| Evidence | save_read runs in one with_tx, which holds the plugin's database mutex (context.rs:222). It clones each label set (:534), then store::save_messages (store.rs:95-106) deletes gmail_imap_message, inserts one row a message, and clear_read deletes every gmail_imap_read row. Since 38s the rows are already in gmail_imap_read. |
| Why it matters | On d27-huge the finish inserts 250,000 rows one statement at a time and deletes 250,000 more while every Uplink command waits on the lock. Not measured against the 1 s lock budget. |
| Suggestion | Build gmail_imap_message from gmail_imap_read in SQL, adding Unread with json_insert, and count folder sets without cloning. Then time the finish on d27-huge. |
| Decision | Defer, 2026-11-22. |

### MOD-274

**Resuming by UIDVALIDITY and last UID is written twice, and resumes differently**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Found | 2026-11-22 |
| Evidence | imap::each_new_header resumes with ReadTo and one UID FETCH n:*; read_folders resumes with its own Place, counting uids_after then paging by number. |
| Why it matters | When a saved place still holds lives in two types and two loops that already differ. |
| Suggestion | One imap helper turning a ReadTo into the first message number to page from, used by both, with Place holding a ReadTo. |
| Decision | Defer, 2026-11-22: not this chunk's; see its reason on the 38s review page. |

### MOD-271

**Uplink keeps one-line forwarders that only convert a store's error**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-BOIL |
| Found | 2026-11-22 |
| Evidence | Eight functions in kept.rs are Ok(crate::<part>::store::x(conn, ..)?), as are gmail_imap/mod.rs:175, :191, :254 and takeout/mod.rs:152. |
| Why it matters | Each new store function gets a wrapper per caller, the pattern MOD-264 removed from core. |
| Suggestion | Call the store inside the caller's closure, or have Uplink's stores return PluginError as core's return CoreError. |
| Decision | Defer, 2026-11-22: not this chunk's; see its reason on the 38s review page. |

### PERF-057

**Each Claude round and chat question builds a new HTTP client and connection**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-CONN |
| Found | 2026-11-22 |
| Evidence | post builds no_redirect_client per call (new reqwest blocking client and rustls config), per round from task.rs and per question from chat.rs:113. |
| Why it matters | Each call pays DNS, TCP, and TLS again; small against long rounds, but may eat into the chat's 100 ms first-token budget; not measured. |
| Suggestion | Keep one client per base address (OnceLock or on ClaudeTasks), with the timeout per request; time a chat's first byte with a kept client. |
| Decision | Defer, 2026-11-22: not this chunk's; see its reason on the 38s review page. |

### MOD-266

**mark_value is 89 lines and both refuses and builds the value**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Found | 2026-11-21 |
| Evidence | Eight arms only refuse; three build the stored value. |
| Why it matters | A reader holds the refusals and the value rules together. |
| Suggestion | Split into refuse() and value_of(). |
| Decision | Defer, 2026-11-21. |

### ERR-082

**Downlink's mark checks a read view, then writes in a separate lock**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Found | 2026-11-21 |
| Evidence | mark reads the view, runs its refusals (complaint or ID reply already sent), then inserts in a later with_tx; mark_sent guards in the write too (ERR-009), mark does not. |
| Why it matters | Two overlapping marks could both pass the check and write two events. |
| Suggestion | Check and insert in one transaction, or guard the insert. |
| Decision | Defer, 2026-11-21. |

### PERF-046

**Gmail sign-in and the copy's count send one STATUS per folder**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | low |
| Rule | PERF-LOOP |
| Found | 2026-11-20 |
| Evidence | count_folders awaits imap::count per folder on Connect and Recount; copy/mod.rs:289-295 per copied folder. |
| Why it matters | About 130 round trips with 120 labels, 4-13 s at 30-100 ms, while the person waits. Not measured. |
| Suggestion | Use LIST-STATUS (RFC 5819) when advertised, with the loop as fallback. |
| Decision | Defer, 2026-11-20. |

### PERF-045

**The scan works out every seen host's organization again for each key a message counts toward**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-LIST |
| Found | 2026-11-20 |
| Evidence | Inside `for key in keys`, `for (address, host) in &seen` calls org_key(host) (:113), which parses, runs the suffix lookup and the catalog; R recipients make R² calls. |
| Why it matters | Runs once per message on the scan path (250,000 at d27-huge), meant to be disk-bound. |
| Suggestion | Work out org_key once per host per message and match on it. |
| Decision | Defer, 2026-11-20. |

### NAME-020

**Core and the shell still call a web task a task**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-NAME |
| Found | 2026-11-20 |
| Evidence | ClaudeTasks, TASK_LIMIT, MAX_RUNNING tasks, allow_claude_tasks (called from commands/uplink/guides.rs:98); the word list says Task is a guide's tab. |
| Why it matters | One word, one meaning, and the cap is counted in these units. |
| Suggestion | web_task naming in core: WebTaskRunner, allow_web_tasks, WEB_TASK_LIMIT. |
| Decision | Defer, 2026-11-20. |

### CMT-024

**Two comments describe the wrong thing**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in chunk 35j, 2026-11-08. 2026-11-20 check at 1e865405: the HELD_MODEL half is fixed (stand_in/files.rs:14-17); Overview.module.css:54 still says a framed bar on .track, which draws no bar. |
| Found | 2026-11-08 |
| Evidence | The comment describes a framed bar the .bar rule no longer draws; in stand_in.rs one doc comment covers LOCAL_MODEL and HELD_MODEL, so HELD_MODEL has none. |
| Why it matters | A reader trusts a comment that is wrong. |
| Suggestion | Cut the first to the layout it sets, and give each constant its own line. |
| Decision | Accept, fix now, 2026-11-08. |

### NAME-012

**The index's decisions rows gave the closed folder as a repo path**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | CS-NAME |
| Note | Fixed in kit core/k7a1-docs before its commit. 2026-11-20 check at 1e865405: docs/README.md:85-87 still give log/decisions-closed/ as a repo path; the index rows may come from the kit. |
| Found | 2026-11-09 |
| Evidence | Rows said docs/log/decisions-closed/ inside docs/README.md. |
| Why it matters | The path read wrong from the file it sits in. |
| Suggestion | Write it relative to the index. |
| Decision | accepted 2026-11-09 (Ken) |

### MOD-237

**Three Uplink test-data tests run past 100 lines, checking many states in turn**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-FUNC |
| Found | 2026-11-19 |
| Evidence | `each_move_message_class_is_copied_as_its_expect` (move_mail/tests.rs:388, 144 lines), `the_assess_states_hold_what_they_say_and_leave_the_archive_alone` (assess/tests.rs:217, 110 lines), `the_watch_and_retire_states_hold_what_they_say` (retire/tests.rs:95, 112 lines). |
| Why it matters | A failure in one block hides the later blocks, and the name no longer says which state broke. |
| Suggestion | Split along the states, one test per build_state call, unless the blocks share setup. |
| Decision | Defer, 2026-11-19: the tests were only renamed in 37w. |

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

### CMT-094

**Comments left describing what PERF-086 and MOD-354 moved**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in CH-56, 2026-11-28: the orphan comment and blank line are gone; SAVE_EVERY says a save writes what changed since the last. |
| Found | 2026-11-28 |
| Evidence | The sent rows' comment sat above .review after .sentRows moved, with a stray blank line at :86; SAVE_EVERY's comment (scan/mod.rs:19-20) still said a save rewrites every row. |
| Why it matters | The comments describe code that is no longer there, and mislabel .review. |
| Suggestion | Delete the orphan comment and blank line; say a save writes what changed since the last. |
| Decision | Accept, fix now, 2026-11-28. |

### MOD-357

**The confirmation dialogs' text styles were copied into two new stylesheets**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in CH-56, 2026-11-28: one accounts/dialogText.module.css for SentList and SuggestDialog; SentList.module.css keeps only its sent rows. |
| Found | 2026-11-28 |
| Evidence | MOD-354's move gave SentList.module.css and checklist/SuggestDialog.module.css their own .label, .strong, .secondary, .muted, and .field, which Guides.module.css:72-152 also has. |
| Why it matters | A change to the dialogs' secondary or muted look is made in three places, and the copies drift, as MOD-322 and MOD-307 did. |
| Suggestion | One stylesheet for the confirmation dialogs' text, used by SentList and SuggestDialog; SentList.module.css keeps only its sent rows. |
| Decision | Accept, fix now, 2026-11-28. |

### MOD-337

**Every open-row action is passed by hand through four files**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ADD |
| Note | 2026-11-28: CH-42's Confirm took the same open-row path (Accounts.tsx:227 to Checklist.tsx:26,44,97 to OpenService.tsx:38,51,99); Checklist now takes 15 props. Its deferral trigger has passed. Fixed in CH-56, 2026-11-28: OpenService takes one OpenServiceActions object, built in Accounts and passed through Checklist. |
| Found | 2026-11-27 |
| Evidence | Split touched useChecklistActions, Accounts, Checklist, OpenService, and ServiceGuide; Checklist passes onCategory, onStatus, onSplit and onGuideChanged through unused, and takes 14 props. |
| Why it matters | Each new action on the open service costs a prop in three signatures and a wrapper. |
| Suggestion | Give OpenService the actions object, or an OpenServiceActions type. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### MOD-355

**Suggest categories takes its date from the guides' store**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-56, 2026-11-28: suggest calls Clock::today_text, as placement does (suggest/mod.rs). |
| Found | 2026-11-28 |
| Evidence | suggest/mod.rs:137 calls guide_store::today(ctx), a one-line forwarder to Clock::today_text; placement/mod.rs:280 calls Clock::today_text directly. |
| Why it matters | Suggest depends on the guides feature for a shared clock, and the same day is reached two ways. |
| Suggestion | Call Clock::today_text in suggest, as placement does. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### CMT-093

**Uplink's data-model index is stale after 0008**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in CH-56, 2026-11-28: data-model.md says 58 tables with 0009, lists 0008 and 0009 under Since, and says merged row. |
| Found | 2026-11-28 |
| Evidence | data-model.md:8 says 56 tables; the migrations create 57 and the parts table lists 57; the Since list at :146 stops at 0007; :66 says 'joins each row's company', which NAME-030 gave back to Downlink. |
| Why it matters | The index is what the CS-DATA check and readers start from. |
| Suggestion | Say 57, add 0008 to Since, and write 'merged row' at :66. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### CMT-092

**A stale doc line sits above Choices, and choices() has none**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in CH-56, 2026-11-28: the stale line is gone, and choices() has its own doc line (placement/mod.rs). |
| Found | 2026-11-28 |
| Evidence | placement/mod.rs:416-417 stacks two /// lines; the first describes the moved field, which has its own comment at :419; pub(crate) fn choices at :428 has none. |
| Why it matters | Rustdoc joins them into a muddled description, and the function goes undocumented. |
| Suggestion | Move the first line to choices() and reword it. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### TEST-069

**Three merge tests differ only in their rows**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in CH-56, 2026-11-28: one table test, the_right_part_leads_a_merged_row (store/parts/tests.rs). |
| Found | 2026-11-28 |
| Evidence | parts/tests.rs:103, :332, and :355 each seed two orgs, call merge_parts, and assert merged[lead] == [lead, part]. |
| Why it matters | The rubric asks for one test over rows, each row saying what it shows. |
| Suggestion | One test looping over (case, a, b, want) rows, as reply.rs's tests do. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### ERR-094

**Suggest categories checks for a running job, then starts one, with no lock**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in CH-56, 2026-11-28: SUGGEST_STARTING holds the running check and the start together (commands/uplink/accounts.rs). |
| Found | 2026-11-28 |
| Evidence | accounts.rs:170-179 checks job(...).is_some_and(Running), then calls start_suggest, allow_claude_tasks, and start_job with no lock; guides.rs:87-99 holds STARTING across the same sequence (the ERR-066 fix). task.rs:115-118 allow replaces the allowance. |
| Why it matters | Two overlapping starts both pass the check, and the second resets the allowance while the first run spends it. |
| Suggestion | Hold a start lock as start_run does, or move 'already running' into the plugin as guides_running is. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### MOD-354

**SuggestDialog lives in guides/ and copies FetchDialog's sent list**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-56, 2026-11-28: one SentList piece (accounts/SentList.tsx) for FetchDialog and SuggestDialog; SuggestDialog in checklist/; dollars in text/format.ts. |
| Found | 2026-11-28 |
| Evidence | SuggestDialog.tsx:59-81 repeats FetchDialog.tsx:66-88 (first two rows, 'and N more', 'Show all N', WindowedRows); it imports Guides.module.css and guidesText.dollars. Suggest categories is a checklist feature (uplink architecture.md:216). |
| Why it matters | A change to the sent list is made twice, and a reader looking for Suggest finds it under Guides. |
| Suggestion | One sent-list piece taking items, a key, and a row renderer; move SuggestDialog to checklist/, and dollars to text/format.ts. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### PERF-089

**Moving a service to a category reads and places the whole checklist to check one key, then reads it again**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-ONCE |
| Note | Fixed in CH-56, 2026-11-28: set_category checks one row with checklist::require_visible (placement/moves.rs). |
| Found | 2026-11-28 |
| Evidence | moves.rs:20 and :125-128 require_service calls read_bare (visible_orgs, scan/mod.rs:342-355) to check one organization; accounts.rs:70-71 then runs scan_view, reading the whole checklist again. checklist::require_visible (checklist.rs:165-174) does the check from one row. |
| Why it matters | Each category move reads the whole checklist twice where once would do; within budget at 600 rows. |
| Suggestion | Use checklist::require_visible in set_category. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### PERF-088

**Confirm all prepares set_category's statement again for each service, three statements a service**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-LOOP |
| Note | Fixed in CH-56, 2026-11-28: set_category uses prepare_cached (store/order.rs). |
| Found | 2026-11-28 |
| Evidence | suggest/mod.rs:175-180 calls store::confirm per organization (up to 600); suggestion.rs:59-77 runs a SELECT, set_category, and an UPDATE; order.rs:72-78 set_category formats and prepares a new statement each call. confirm also loads and places the whole checklist first (suggest/mod.rs:165), and the command reads it again (accounts.rs:195-196). |
| Why it matters | A Confirm all at 600 services prepares 600 statements and makes 1,800 calls where a few would serve; likely still within the 100 ms budget, unmeasured. |
| Suggestion | Use prepare_cached in set_category, or confirm all with one UPDATE ... FROM category_suggestion and one UPDATE category_suggestion. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### PERF-087

**Find new reads every finished run service's cost on each open, and sums them again for each row**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-LIST |
| Note | Fixed in CH-56, 2026-11-28: finished_costs sums in SQL, and own_average is worked out once per read (guides/list.rs). |
| Found | 2026-11-28 |
| Evidence | guide_store/store.rs:194-203 finished_costs reads every done guide_run_service row with no index on state; list.rs:146-153 estimate sums own_costs on each call, and list.rs:430 calls it per Find new row (up to 600); lists runs on every Guides open, tick, pick, and mark. |
| Why it matters | Work is rows times every service ever finished, which grows with each run with no limit. |
| Suggestion | Work out the average once in lists, or with avg(cost_microdollars) in SQL, and pass it to estimate. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### PERF-086

**Each scan save rewrites every stored organization, about 3.4 s at 100,000, every 5 s and on pause**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | High |
| Confidence | medium |
| Rule | CS-LIST |
| Note | Fixed in CH-56, 2026-11-28: absorb_noting fills a changed set and save_scan writes only those, with one cached lookup each. Release optimizations at 100,000 (time_a_save_at_the_cap): 13 ms for 1,000 changed, 133 ms for 10,000, 1.4 s for all, in hot-paths.md. Test: a_paused_and_resumed_scan_keeps_every_row. |
| Found | 2026-11-28 |
| Evidence | scan/mod.rs:245-247 saves every SAVE_EVERY (5 s) and :273 again on end or pause. store/mod.rs:264-275 save_scan deletes all archive rows (cascading to domains, addresses, kinds) and rewrites every organization. PERF-084's timing (time_a_finished_scan_save, debug, 2026-11-27) measured 3.4 s at 100,000 organizations; hot-paths.md:34 gives 100,000 as MAX_DISTINCT. |
| Why it matters | Save work grows with every organization seen and repeats every 5 s; while it runs there is no progress and no pause check, breaking 'progress at least every second' and 'pause: 1 s to the next checkpoint'. |
| Suggestion | Write only organizations changed since the last save (a dirty set filled by absorb, with an upsert), or space saves out as the map grows; time a save and a pause at 100,000 in a release build and record it in hot-paths.md. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### SEC-117

**Suggest categories sends the services waiting when the run starts, not the ones its confirmation listed**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | SEC-CLAIM |
| Note | Fixed in CH-56, 2026-11-28: the yes sends the listed keys; start keeps those still waiting in suggest_run_service (0009), and run and a resume send only those (suggest/mod.rs start, run_pending). Test: a_row_scanned_after_the_preview_is_not_sent. |
| Found | 2026-11-28 |
| Evidence | SuggestDialog.tsx:26-35 reads uplinkSuggestPreview once when the dialog opens and lists those services. accounts.rs:177-178 counts pending(ctx) again at confirm, and suggest/mod.rs:121 run() calls pending(ctx) a third time and sends every batch. A running scan saves rows every SAVE_EVERY (scan/mod.rs:245-249), and the Suggest button is not gated on the scan's phase (Accounts.tsx:56, :308). Under Allow, task.rs:141 puts no limit on batches. |
| Why it matters | Services the dialog never showed, with their names and domains, can go to Claude, and the run can cost more than its 'at most' figure. GM-42's known gap covers what Suggest sends, not a send that differs from what the user confirmed. |
| Suggestion | Send the previewed keys with uplink_suggest_categories, keep them with the job, and send only those still waiting; or refuse a start when the list changed; stopgap: turn Suggest off while a scan runs. Test: a row scanned between preview and run is not sent. |
| Decision | Accept, fix in an Uplink fix session of its own, 2026-11-28. |

### MOD-356

**Pushing to the site repo is written twice, with different retries**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-28: fixed in CH-50: tools/site/push.mjs commits and pushes with one retry rule, with a test; site.yml and publish.yml both call it. |
| Found | 2026-11-28 |
| Evidence | site.yml:48-75 and publish.yml:76-104 each check out the site repo with SITE_DEPLOY_KEY, set the bot identity, commit, and push; site.yml retries three times with pull --rebase, publish.yml once. |
| Why it matters | Both push to one branch and handle a lost race differently; a fix to one is easy to miss in the other. |
| Suggestion | One script in tools/site/ that commits named paths and pushes with one retry rule, called by both. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### MOD-353

**Unused names on the site**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-DEAD |
| Note | 2026-11-28: fixed in CH-50: removed issues, trademark, pluginSdk, the arrow icon, and data-download-other; Changelog points at CHANGELOG.md. |
| Found | 2026-11-28 |
| Evidence | Nothing reads issues, trademark, or pluginSdk (links.ts:6, :14, :15); no page uses the arrow icon (Icon.astro); nothing reads data-download-other (Download.astro); links.changelog is the same address as links.releases. |
| Why it matters | Each one reads as if something used it. |
| Suggestion | Remove them; point Changelog at CHANGELOG.md or drop the second name. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### MOD-352

**The site's light theme is written twice in tokens.css**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-28: fixed in CH-50: tokens.css writes each colour once with light-dark(); Base.astro notes the theme-color copy. |
| Found | 2026-11-28 |
| Evidence | tokens.css:28-47 ([data-theme=light]) and :52-70 (the no-script prefers-color-scheme fallback) hold the same 17 values; Base.astro hard-codes the dark --color-page as theme-color. |
| Why it matters | A light value has to change twice, and chunk 36 lifts these values into the app. |
| Suggestion | Write each colour once with light-dark() under color-scheme, or generate the fallback; note the meta's copy beside --color-page. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### CMT-091

**site.css says every value is a token, but several are not**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-28: fixed in CH-50: the raw type sizes and motion times are tokens in tokens.css. |
| Found | 2026-11-28 |
| Evidence | site.css:1 says every value is a token, yet :122 and :288 set font-size 1.25rem, :480 1.75rem, and :221 a 150ms transition. |
| Why it matters | The comment tells the next editor there are no raw values to look for. |
| Suggestion | Turn those values into tokens, or reword the comment. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### MOD-351

**site.css is 1031 lines in one file**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SIZE |
| Note | 2026-11-28: fixed in CH-50: site.css split into base.css, sections.css, pages.css, and motion.css, each page's rules in one place. |
| Found | 2026-11-28 |
| Evidence | site.css holds base, nav, and buttons (1-261), the landing sections (262-768), other pages and footer (769-925), and motion plus helpers (926-1031); the helpers tail holds .doc-body, .page-hero, and .doc .card rules that belong with the pages. |
| Why it matters | Past the 600-line line, with one page's rules in two places. |
| Suggestion | Split into base and nav, landing, pages and footer, and motion; move page rules out of the helpers tail. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### TEST-068

**The site's download logic has no test, and no check type-checks site/**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | 2026-11-28: fixed in CH-50: feed.test.ts tests installerFrom and feedVersion, run by ui:test; site has a tsconfig and a typecheck script. |
| Found | 2026-11-28 |
| Evidence | Nothing calls installerFrom (site.ts:123), the guard that only uses the project's own release addresses. ui:test (package.json:15) does not cover site/; site has no typecheck script or tsconfig; astro build does not type-check. |
| Why it matters | UI logic with no test is a gap, and a type error in site.ts reaches freeorbit.org unchecked. |
| Suggestion | Add site/src/**/*.test.ts to ui:test with a test for installerFrom; add a tsconfig and a typecheck script. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### MOD-350

**The site retypes the release address and the feed's platform names, with nothing checking them**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-28: fixed in CH-50: site/src/scripts/feed.ts takes the address from links.ts and only feed.mjs's platform names; feed.test.ts ties them to INSTALLERS and RELEASES. |
| Found | 2026-11-28 |
| Evidence | site.ts:114 RELEASES repeats links.ts's releases; FEED_KEYS (:115-118) reads linux-x86_64-appimage and windows-x86_64-nsis first, but tools/release/feed.mjs:45-48 writes only linux-x86_64 and windows-x86_64, and feed.mjs:23 holds a third copy of the address. |
| Why it matters | A rename in feed.mjs or a changed address silently drops the Download button to the releases page; two keys can never match. |
| Suggestion | Import the address from links.ts, keep only the keys feed.mjs writes, and tie them with a test to feed.mjs's INSTALLERS and RELEASES. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### MOD-349

**The release version tools list the workspace folders by hand and miss site/**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-LIST |
| Note | 2026-11-28: fixed in CH-50: version.mjs reads the folders from pnpm-workspace.yaml (workspaceFolders), with a test; the check now counts site/package.json. |
| Found | 2026-11-28 |
| Evidence | version.mjs:15-16 says the folders are as pnpm-workspace.yaml lists them, then sets PACKAGE_FOLDERS = [apps/*, packages/*, plugins/*/ui]; pnpm-workspace.yaml now adds site, and site/package.json carries 0.1.0-rc.6. |
| Why it matters | pnpm release:version check passes without the site's copy, and the next bump leaves it behind; the comment is no longer true. |
| Suggestion | Read the folders from pnpm-workspace.yaml, or drop version from the private site package. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### STD-023

**hot-paths.md lists no path or budget for the new freeorbit.org pages**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | high |
| Rule | PERF-MEDIA |
| Note | 2026-11-28: fixed in CH-50: hot-paths.md has freeorbit.org's first-view budget, its path, and the largest shot and clip. |
| Found | 2026-11-28 |
| Evidence | site/ is new; Shot.astro:26-33 and Clip.astro:44-57 ship webp at 600, 900, and 1200 px and mp4 clips. hot-paths.md covers only the desktop app. |
| Why it matters | The home page's first view is now something people wait for, with no budget or largest size for a review to judge. |
| Suggestion | Add a site row to hot-paths.md: the home page's first view, its budget, and the largest image and clip it ships. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### STD-022

**The update check waits on the network with no timeout, so a hung freeorbit.org never falls back to GitHub**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | PERF-BOUND |
| Note | 2026-11-28: fixed in CH-50: update.rs sets CHECK_TIMEOUT, 10 s for each address, on the check only; hot-paths.md has the update check's row and budget. |
| Found | 2026-11-28 |
| Evidence | update.rs:92-97 builds the updater with no .timeout(...). tauri-plugin-updater 2.14.1's docs say requests without one do not time out, and its endpoint loop moves on only when send() errors. Check now (:154-156) awaits it. |
| Why it matters | D-APP-108 makes GitHub the fallback if the site is down; a host that accepts and never answers holds the check forever, and Check now waits with no end. |
| Suggestion | Set .timeout(...) on updater_builder(), a few seconds per address; add the update check to hot-paths.md with a budget for Check now. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### STD-021

**The site build runs its dependencies' code in the job that then holds the site deploy key**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | none fits; proposed for SEC-SUPPLY and the threat model |
| Note | 2026-11-28: fixed in CH-50: site.yml's build job holds no secret and uploads site/dist; the deploy job checks out only tools/site and pushes. SEC-SUPPLY gained the CI-secret rule, and the threat model a site-build row and the site deploy key. |
| Found | 2026-11-28 |
| Evidence | site.yml:43-46 runs pnpm install and astro build (Astro, Vite, Rolldown and their dependencies). The same job then checks out the site repo with SITE_DEPLOY_KEY (:48-53), and runs tools/site/sync.mjs from a workspace the build could write to (:57). sync.mjs refuses a build holding app/ or CNAME, but not a process that outlives the build. |
| Why it matters | Build code that stays running, or rewrites sync.mjs, gets the key and can push any app/latest.json, such as an older signed feed, freezing updates from the updater's first address, or change CNAME. Signatures still stop unsigned code. The threat model has no boundary for freeorbit.org. |
| Suggestion | Split into a build job with no secrets that uploads site/dist, and a deploy job that runs sync.mjs from a fresh checkout and pushes. Add a threat-model row for the site build, and a SEC-SUPPLY rule: a CI secret is never in reach of a step that runs dependency code. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### SEC-118

**The feed push skips its rollback check when it cannot read freeorbit.org's feed**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-FAIL |
| Note | 2026-11-28: fixed in CH-50: publish.yml refuses any answer but 200 or 404 from freeorbit.org's feed, and rollbackProblem refuses a version that is not X.Y.Z; tests in publish.test.mjs. |
| Found | 2026-11-28 |
| Evidence | publish.yml:88-90 runs the rollback check only when curl -f succeeds; a timeout, 5xx, or DNS failure skips it and still pushes latest.json. publish.mjs:88-95 rollbackProblem splits versions with Number, so an unparsable live version gives NaN and passes. |
| Why it matters | SEC-115's guard holds only when the live feed answers cleanly, so a network failure or malformed feed lets an older final version roll freeorbit.org back, when a draft exists for an older final tag. |
| Suggestion | Treat only HTTP 404 as no feed yet and refuse on any other failure; have rollbackProblem refuse when either version does not parse as X.Y.Z. |
| Decision | Accept, fix in CH-50, 2026-11-28. |

### MOD-332

**assistant_account is always false outside tests**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-DEAD |
| Note | 2026-11-28: placement/mod.rs:288 and :320 set assistant_account from choices.accounts, and guides/list.rs:440 passes row.only_wrote, so the branch runs outside tests (CH-50 deep run). |
| Found | 2026-11-26 |
| Evidence | decorate sets assistant_account: false and find_row passes a literal false to only_wrote; only importance.rs's tests set it true. |
| Why it matters | GM-15.9's branch cannot run in the app yet, and the same no-answer choice is made in two places that must change together. |
| Suggestion | Note in Facts that CH-42 wires the stored answer, and set both from it there. |
| Decision | Accept, fix in CH-42, 2026-11-26. |

