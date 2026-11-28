# Review findings

Last reviewed: d4d4caf1 on 2026-11-29, diff, plus uncommitted changes.
Deep reviewed: c739dc16 on 2026-11-29.
Deferred: 1 times, last at 6218dc9d on 2026-11-29.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `d4d4caf1..d4d4caf1` and uncommitted | 2026-11-29 | diff |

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
| [MOD-345](#mod-345) | Low | deferred | Which tasks a guide run can pick is written in five places | plugins/uplink/backend/src/services/guide_store/store.rs:454 |
| [MOD-322](#mod-322) | Low | deferred | SectionLabel's look is restyled in about 20 stylesheets | packages/ui-kit/src/content/SectionLabel/SectionLabel.module.css:1 |
| [MOD-249](#mod-249) | Low | deferred | Ten more changed components are over 100 lines | apps/desktop/src/shell/assistant/AssistantPanel.tsx:124 |
| [UI-040](#ui-040) | Low | deferred | A Review row is role=button and holds a checkbox | plugins/uplink/ui/src/pages/accounts/guides/Review.tsx:380 |
| [MOD-346](#mod-346) | Low | deferred | The Claude stand-in's messages is 109 lines and repeats its JSON shapes | tools/testdata-base/src/stand_in/claude.rs:216 |
| [MOD-279](#mod-279) | Low | deferred | specta_builder is 201 lines | apps/desktop/src-tauri/src/lib.rs |
| [MOD-344](#mod-344) | Low | deferred | find_row and check_reply keep growing | plugins/uplink/backend/src/services/guides/list.rs:375 |
| [TEST-066](#test-066) | Low | deferred | The Tooltip's close and placement rules (MOD-341's fix) have no test | packages/ui-kit/src/content/Tooltip/Tooltip.tsx:121 |
| [PERF-083](#perf-083) | Low | accepted | The startup script has grown past the figure under Known costs | docs/app/hot-paths.md:67; .cache/review-scan/bundle-size.txt:12 |
| [MOD-325](#mod-325) | Low | deferred | Grouping rows into runs of one key is written three times in Uplink | plugins/uplink/ui/src/pages/accounts/checklist/checklistRows.ts:40 |
| [MOD-324](#mod-324) | Low | deferred | Checklist and Requests keep their own shut-groups state beside useShutGroups | plugins/uplink/ui/src/pages/accounts/checklist/useChecklistView.ts:18 |
| [UI-038](#ui-038) | Low | deferred | Downlink's Late and due soon draws its own box around its Rows frame | plugins/downlink/ui/src/pages/overview/Overview.module.css:9 |
| [MOD-323](#mod-323) | Low | deferred | Each page that draws Rows on a ul repeats the list reset, a tighter row gap, and a name-and-detail column | packages/ui-kit/src/layout/Box/Box.module.css:29 |
| [UI-037](#ui-037) | Low | deferred | A confirm dialog's labelled consequence list is drawn two ways, and the app's copy lives in the catalog's stylesheet | apps/desktop/src/parts/DialogText.module.css:1 |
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
| [CMT-096](#cmt-096) | Low | fixed | The gmail-suggest-ready builder has no comment | plugins/uplink/tools/testdata/src/suggest.rs:47 |
| [MOD-366](#mod-366) | Low | fixed | start builds Shown twice, from SuggestService and from Sent, and Shown repeats SuggestService's two fields | plugins/uplink/backend/src/services/suggest/mod.rs:125 |
| [MOD-365](#mod-365) | Low | fixed | The Guides tab's text rules live in dialogText.module.css, a file named for dialogs, and ship and tell keep their own copies | plugins/uplink/ui/src/pages/accounts/accountsText.module.css:1 |
| [MOD-361](#mod-361) | Low | fixed | Uplink's dialogText.module.css copies five Guides.module.css rules, and Fetch guides still reads the other copy | plugins/uplink/ui/src/pages/accounts/dialogText.module.css:2 |
| [MOD-364](#mod-364) | Low | fixed | Settings writes a Switch's On/Off word by hand three times, and declares .accentName twice | apps/desktop/src/routes/settings/AppearanceGroup.tsx:166 |
| [MOD-363](#mod-363) | Low | fixed | Three changed components are over 100 lines | apps/desktop/src/routes/settings/AppearanceGroup.tsx:81 |
| [PERF-092](#perf-092) | Low | fixed | Installing an update waits on the download with no timeout, after pausing every job | apps/desktop/src-tauri/src/commands/update.rs:180 |
| [PERF-091](#perf-091) | Low | fixed | Accounts reads Claude's state from the keychain on every job change | plugins/uplink/ui/src/pages/accounts/checklist/useSuggestCategories.tsx:11 |
| [SEC-119](#sec-119) | Low | fixed | A Suggest run keeps the listed rows' keys, not the domains it showed, so a later merge sends a domain the user never saw | plugins/uplink/backend/src/services/suggest/mod.rs:113 |
| [PERF-093](#perf-093) | Low | fixed | Four site clips below the fold fetch on page load | site/src/components/Clip.astro:50 |
| [UI-042](#ui-042) | Low | fixed | The milestone glow and the drawn ticks animate box-shadow and clip-path, but the motion rule says transform and opacity only | packages/ui-kit/src/tokens.css:189 |
| [TEST-070](#test-070) | Low | fixed | a_new_install_starts_in_freeorbit repeats the fresh-install test to carry APP-39.2 | crates/core/src/storage/mod.rs:148 |
| [CMT-095](#cmt-095) | Low | fixed | Three comments no longer hold after CH-57 and CH-58 | packages/ui-kit/src/looks/breeze.css:2 |
| [MOD-362](#mod-362) | Low | fixed | The Freeorbit palette is written in the site's tokens.css and in the ui-kit's freeorbit.css, with nothing tying them | site/src/styles/tokens.css:11 |
| [MOD-359](#mod-359) | Low | fixed | Two look rules are each decided twice in the shell, with no test | apps/desktop/src/routes/settings/AppearanceGroup.tsx:91 |
| [DATA-006](#data-006) | Low | fixed | 0003-look-name.sql adds a column and fills it in the same migration | crates/core/migrations/0003-look-name.sql:8 |
| [MOD-358](#mod-358) | Low | fixed | The core data model does not list look_motion, and its Migrations line stops at 0002 | docs/app/data-model.md:34 |
| [PERF-090](#perf-090) | Low | fixed | Progress fills animate width on every update | packages/ui-kit/src/feedback/Progress/Progress.module.css:11 |
| [UI-041](#ui-041) | Medium | fixed | The overviews draw Not started before their first read, so every done part glows each time the overview opens | plugins/uplink/ui/src/pages/overview/Overview.tsx:79 |

## Open

### MOD-345

**Which tasks a guide run can pick is written in five places**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-29: TaskPicks::get/set now at guide_store/store.rs:239-255, still None for Unsubscribe (:246). |
| Found | 2026-11-28 |
| Evidence | `store.rs:454-470` `TaskPicks::get`/`set` match all four `TaskId`s, `get` gives `None` for Unsubscribe; `store.rs:505` filters on it; `view.rs:820` `pick_task` rejects Unsubscribe again; `tasks.rs:771` `picked` reads `get(..).unwrap_or(true)`; migration `0008-guide-task-pick.sql` CHECK lists the three ids; `FindNew.tsx:127` `ASK_FOR` lists them again. |
| Why it matters | A fourth run task means touching all of these, and `unwrap_or(true)` quietly disagrees with `pick_task`'s error. |
| Suggestion | One small type or const list of a run's tasks that `get`, `set`, `pick_task`, the SQL, and the UI list derive from, so the command cannot receive Unsubscribe. |
| Decision | Defer to the next chunk that touches that code, 2026-11-28. |

### MOD-322

**SectionLabel's look is restyled in about 20 stylesheets**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-SHARE |
| Note | 2026-11-29: one more copy of the SectionLabel look in plugins/uplink/ui/src/pages/accounts/dialogText.module.css:2-8 (.label). |
| Found | 2026-11-26 |
| Evidence | SectionLabel draws muted small uppercase text with --letter-spacing-label; the same declarations are repeated in HandoverDialog.module.css:24-29, Companies.module.css:36-42, Requests.module.css:317-322, Ship.module.css:13-19, Guides.module.css:115-121, TellContacts.module.css:89-94, Finish.module.css:51-58, MoveSteps.module.css:61-67 and :247-253, and outside scope in Resume, AssistantPanel, Wait, Overview, BringMail, Setup, Prepare, ConnectForm. Guides already drifted to secondary text. |
| Why it matters | A change to the label look must be made in each copy, and copies drift. |
| Suggestion | Give SectionLabel a margin-free form and an `as` prop, and replace the page rules with it. |
| Decision | Defer, 2026-11-26. |

### MOD-249

**Ten more changed components are over 100 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-24, 39e2a deep review: ScanTab grew from 102 to 111 lines (ScanTab.tsx:18). 2026-11-25: MoveItemStep 124 lines, ScanTab 111, BringMail 121, FetchDialog 101. 2026-11-26: more components over 100 lines: TellContacts 102, FinishBackup 111, RequestPanel 104, ScanTab 110, FetchDialog 100. 2026-11-28: two more components over 100 lines: Accounts (Accounts.tsx:254, 115 lines) and Checklist (Checklist.tsx:18, 101). 2026-11-29: Accounts (Accounts.tsx:258) is still 115 lines and gained the Suggest wiring in CH-56; moving the dialog wiring into one component would take it under 100. |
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

### CMT-096

**The gmail-suggest-ready builder has no comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-29: fixed in CH-60: ready says what gmail-suggest-ready builds. |
| Found | 2026-11-29 |
| Evidence | pub(crate) fn ready has no doc line; its sibling run has one; the structure scan flags it. |
| Why it matters | It is the one scenario builder here that does not say what state it builds. |
| Suggestion | Add one line saying what it builds: Claude connected, and the service moved to Health. |
| Decision | Accept, fix in CH-60, 2026-11-29. |

### MOD-366

**start builds Shown twice, from SuggestService and from Sent, and Shown repeats SuggestService's two fields**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-29: fixed in CH-60: Shown has From<&SuggestService> and From<Sent>, and start builds both maps through them. |
| Found | 2026-11-29 |
| Evidence | start writes Shown { name, domains } in two closures; Shown in store/suggestion.rs has the same fields as SuggestService. |
| Why it matters | What was shown is written in two places, so a third field would need both closures and as_shown. |
| Suggestion | Give Shown a From<&SuggestService> and a From<Sent>, or one helper both use. |
| Decision | Accept, fix in CH-60, 2026-11-29. |

### MOD-365

**The Guides tab's text rules live in dialogText.module.css, a file named for dialogs, and ship and tell keep their own copies**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Note | 2026-11-29: fixed in CH-60: renamed accountsText.module.css, its imports and the frames' gm-accountsText- classes with it; ship and tell joining it is left for a later chunk. |
| Found | 2026-11-29 |
| Evidence | Six Guides files import text from ../dialogText.module.css for strong, secondary, muted, label, and field; guide/ship and tell still declare their own styles.secondary, styles.strong, and styles.label. |
| Why it matters | A reader of Guides.module.css will not look for its text in a dialog file one folder up, and the shared text is half done. |
| Suggestion | Rename the file for what it holds, such as pageText.module.css, and decide whether ship and tell join it. |
| Decision | Accept, fix in CH-60, 2026-11-29. |

### MOD-361

**Uplink's dialogText.module.css copies five Guides.module.css rules, and Fetch guides still reads the other copy**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-29: fixed in CH-60: FetchDialog reads dialogText.module.css, and Guides.module.css composes its five rules from it. 2026-11-29: fixed in CH-60: Guides.module.css drops its five copies; FetchDialog and the Guides tab's pieces read dialogText.module.css, and 13 frames name gm-dialogText- classes. A composes was tried first, but the frames' pages.css cannot follow one. |
| Found | 2026-11-29 |
| Evidence | dialogText.module.css:2-29 .label, .strong, .secondary, .muted, .field match Guides.module.css's rules; FetchDialog draws its Estimate line from Guides.module.css, SuggestDialog from dialogText. |
| Why it matters | The two confirmations SentList serves can drift apart; .label adds to MOD-322's count. |
| Suggestion | FetchDialog imports dialogText; Guides.module.css composes these or drops them. |
| Decision | Accept, fix in a session of its own, 2026-11-29. |

### MOD-364

**Settings writes a Switch's On/Off word by hand three times, and declares .accentName twice**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-SHARE |
| Note | 2026-11-29: fixed in CH-60: Switch takes showState and says On or Off itself (controls.md, gallery samples); the three Settings rows use it; one .accentName rule. |
| Found | 2026-11-29 |
| Evidence | AppearanceGroup, AssistantGroup, and UpdatesGroup each add an On/Off span beside a Switch; Settings.module.css:108-115 declares .accentName twice. |
| Why it matters | A control's look and state belong to the ui-kit piece; Reduce motion made it three copies. |
| Suggestion | Give Switch an optional state word; merge the two .accentName rules. |
| Decision | Accept, fix in a session of its own, 2026-11-29. |

### MOD-363

**Three changed components are over 100 lines**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-29: fixed in CH-60: AppearanceGroup 75 lines with LookPicker and MotionRow; Downlink's blocks in OverviewBlocks.tsx, one component each; Accounts 89 lines with useAccountsData and useSuggestCategories. |
| Found | 2026-11-29 |
| Evidence | AppearanceGroup 102 lines, Downlink Overview 108, Accounts 115 (structure.txt); none in MOD-249's list. |
| Why it matters | Each body holds several independent parts at once. |
| Suggestion | AppearanceGroup: a LookPicker and a MotionRow; Downlink: one component per block; Accounts: a SuggestCategories piece. |
| Decision | Accept, fix in a session of its own, 2026-11-29. |

### PERF-092

**Installing an update waits on the download with no timeout, after pausing every job**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | PERF-BOUND |
| Note | 2026-11-29: fixed in CH-60: the install downloads under a stall watch, given up after 60 s with no bytes (STALL_LIMIT), then installs; hot-paths.md has the budget row; a_stalled_download_is_given_up_and_a_moving_one_is_not. |
| Found | 2026-11-29 |
| Evidence | update.rs:180-187 pauses every job then awaits download_and_install with nothing bounding it; tauri-plugin-updater sets the Update's timeout to None. |
| Why it matters | A host that stalls holds install_update forever, with jobs paused and Install busy and no error. |
| Suggestion | A stall watchdog on the chunk callback, or a generous total timeout; add the install's limit to hot-paths.md. |
| Decision | Accept, fix in a session of its own, 2026-11-29. |

### PERF-091

**Accounts reads Claude's state from the keychain on every job change**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-IPC |
| Note | 2026-11-29: fixed in CH-60: useCanSuggest reads appState and claudeState in its own useLive on SETTINGS; loadAccounts no longer reads Claude, and a refused keychain hides only Suggest categories. |
| Found | 2026-11-29 |
| Evidence | loadAccounts calls commands.claudeState() for canSuggest, and useLiveLoad reruns it on every Uplink data or job change, up to twice a second; claude() reads the spend months and the OS keychain; GuidesTab reads it only on SETTINGS changes. |
| Why it matters | Up to 7,200 keychain reads an hour during a copy for a value only Settings changes, and a refused keychain fails the whole Accounts read. |
| Suggestion | Read canSuggest in its own useLive on SETTINGS, as GuidesTab does. |
| Decision | Accept, fix in a session of its own, 2026-11-29. |

### SEC-119

**A Suggest run keeps the listed rows' keys, not the domains it showed, so a later merge sends a domain the user never saw**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-MIN |
| Note | 2026-11-29: fixed in CH-60: the start takes the listed services back, keeps each with the name and domains shown (migration 0010), and a row whose name or domains differ at start or at send is not sent; a_row_merged_after_the_preview_is_not_sent. |
| Found | 2026-11-29 |
| Evidence | start keeps only keys (keep_run_services); run_pending rebuilds each item from the live checklist, so a merged row's domains are read at run time; every finished scan merges parts, and nothing stops one during an open confirmation or a paused run; the SEC-117 test checks only keys. |
| Why it matters | The dialog promises what is sent, never more; a merge can add a domain from the user's service list, sent to Claude without a yes. |
| Suggestion | Store each listed row's domains in suggest_run_service and send only those, or drop a row whose parts changed since start; test a merge between preview and run. |
| Decision | Accept, fix in a session of its own, 2026-11-29. |

### PERF-093

**Four site clips below the fold fetch on page load**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-MEDIA |
| Note | 2026-11-29: fixed in CH-58: every clip is preload none, and site.ts sets metadata as one nears the window (rootMargin 400px). |
| Found | 2026-11-29 |
| Evidence | Clip.astro:50 preloads metadata for clips with no poster; index.astro has two themed clips, four videos, one of each pair hidden; site.ts never changes preload; Clip.astro says a clip loads only while in view. |
| Why it matters | Browsers act on preload for hidden and off-screen video; four whole files would pass the 400 KB first-view budget. |
| Suggestion | preload none on every clip, and set preload or call load() as a clip nears view, with a rootMargin on the existing observer. |
| Decision | Accept, fix in CH-58, 2026-11-29. |

### UI-042

**The milestone glow and the drawn ticks animate box-shadow and clip-path, but the motion rule says transform and opacity only**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-UI |
| Note | 2026-11-29: fixed in CH-58: the glow is a fixed shadow on ::after whose opacity alone moves; the tick's clip named as the one exception in design-system.md. |
| Found | 2026-11-29 |
| Evidence | fo-glow animates box-shadow; Status's fo-draw and Choice's tick animate clip-path; design-system.md says only position and opacity move, D-DS-168 transform and opacity only. |
| Why it matters | The design system and the pieces disagree, and box-shadow repaints every frame. |
| Suggestion | Draw the glow as a fixed shadow on a ::after and animate its opacity, and name the tick draw as an exception in design-system.md. |
| Decision | Accept, fix in CH-58, 2026-11-29. |

### TEST-070

**a_new_install_starts_in_freeorbit repeats the fresh-install test to carry APP-39.2**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | 2026-11-29: fixed in CH-58: the storage copy dropped; APP-39.2 cited in a_fresh_install_has_everything_off; the migration test kept. |
| Found | 2026-11-29 |
| Evidence | storage/mod.rs:148-153 checks a new install's look_name; core.rs:167-189 already asserts name: LookName::Freeorbit through app_state. |
| Why it matters | A test that adds nothing but an ID is flagged: cite first, then write. |
| Suggestion | Cite APP-39.2 in a_fresh_install_has_everything_off and drop the storage copy; keep the migration test. |
| Decision | Accept, fix in CH-58, 2026-11-29. |

### CMT-095

**Three comments no longer hold after CH-57 and CH-58**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | 2026-11-29: fixed in CH-58: breeze.css, look.rs, and PartLink.tsx comments now say what the code does. |
| Found | 2026-11-29 |
| Evidence | breeze.css:2 calls Breeze the default look; look.rs:1-3 lists the choices without motion; PartLink.tsx:5 says 'with none' though className is required. |
| Why it matters | Each tells the next reader something the code does not do. |
| Suggestion | Say the base every look builds on, add motion to the list, and drop the 'with none' clause. |
| Decision | Accept, fix in CH-58, 2026-11-29. |

### MOD-362

**The Freeorbit palette is written in the site's tokens.css and in the ui-kit's freeorbit.css, with nothing tying them**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-29: fixed in CH-58: site/src/styles/palette.test.ts holds the 14 shared colours in step, light and dark; the site's header reworded. |
| Found | 2026-11-29 |
| Evidence | site tokens.css:11-28 and looks/freeorbit.css:19-48, :80-107 hold the same Deep orbit values; the site's header still says chunk 36 will lift them; no check reads both. |
| Why it matters | D-DS-164: what people see before downloading must be what they get; a tuned value in one file leaves the other behind. |
| Suggestion | A small test that the shared semantic names hold the same values in both, and reword the site's header. |
| Decision | Accept, fix in CH-58, 2026-11-29. |

### MOD-359

**Two look rules are each decided twice in the shell, with no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-29: fixed in CH-58: apps/desktop/src/app/lookRules.ts holds motionReduced and hasSchemes with a table test; AppStateProvider exposes reducedMotion. |
| Found | 2026-11-29 |
| Evidence | Whether motion is reduced: appState.tsx:63,135 and AppearanceGroup.tsx:91-92, each with its own useSystemReducedMotion. Whether the scheme applies: appState.tsx:127 and AppearanceGroup.tsx:146. motion.test.ts tests only turnedOn. |
| Why it matters | The switch must show what the root attribute does; a change to one copy leaves the other wrong; UI logic with no test is a gap. |
| Suggestion | Pure motionReduced(choice, systemReduced) and hasSchemes(lookName) in one place with a table test; AppStateProvider exposes the effective motion. |
| Decision | Accept, fix in CH-58, 2026-11-29. |

### DATA-006

**0003-look-name.sql adds a column and fills it in the same migration**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | DATA-MIGRATE |
| Note | 2026-11-29: fixed in CH-58: 0003 only adds look_name; 0004-look-name-kept.sql is the fill; motion is 0005; fingerprints updated (none released). |
| Found | 2026-11-29 |
| Evidence | 0003:8-9 ADD COLUMN look_name, :11 UPDATE app_setting SET look_name = 'breeze'; Uplink keeps such a fill in its own migration (0006). |
| Why it matters | A schema change is not mixed with filling in data; a fill on its own can be read, fingerprinted, and undone. |
| Suggestion | 0003 is in no release yet: split the fill into its own migration and renumber motion after it. |
| Decision | Accept, fix in CH-58, 2026-11-29. |

### MOD-358

**The core data model does not list look_motion, and its Migrations line stops at 0002**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-DATA |
| Note | 2026-11-29: fixed in CH-58: data-model.md lists look_motion and names 0003 to 0005. |
| Found | 2026-11-29 |
| Evidence | 0004-look-motion.sql adds app_setting.look_motion; data-model.md:34 lists every other look_ column but not it; data-model.md:288 names only 0001 and 0002. |
| Why it matters | The schema and its model change together in the same chunk; the model is where a reader starts. |
| Suggestion | Add look_motion to app_setting (APP-26.14) and name 0003 and 0004 on the Migrations line. |
| Decision | Accept, fix in CH-58, 2026-11-29. |

### PERF-090

**Progress fills animate width on every update**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | PERF-LAYOUT |
| Note | 2026-11-29: fixed in CH-58: each fill is a full-width layer scaled to its running total by transform (--share), largest first; frames converted, frame capture keeps --share. |
| Found | 2026-11-29 |
| Evidence | Progress.module.css:11-15 transitions width over 300ms; Progress.tsx:50 sets width per segment; job progress updates up to four times a second, and the bar shows in the status bar on every page. |
| Why it matters | The fill is almost always moving, so layout runs every frame for a whole job; D-DS-168 says transform and opacity only. |
| Suggestion | Draw each fill full width and scaleX it from the left, as .moving does; stack segments as layers scaled to their running totals. |
| Decision | Accept, fix in CH-58, 2026-11-29. |

### UI-041

**The overviews draw Not started before their first read, so every done part glows each time the overview opens**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-STATUS |
| Note | 2026-11-29: fixed in CH-58: both overviews show the loading Placeholder until their first read, so the blocks mount with their real state and nothing done glows on open. |
| Found | 2026-11-29 |
| Evidence | Uplink Overview.tsx:79-86 and Downlink Overview.tsx:80-87 start every value as null and draw the blocks anyway, with state none; useLive reads after mount (live.ts:41-55). OverviewBlock.tsx:54 and Status.tsx:16 useTurnedOn fire on false to true, so the first read makes every done part glow and every done mark draw. |
| Why it matters | D-DS-170 wants the glow rare; motion.ts says what opens already done stays still; the blocks also show Not started and first-run words before the read. |
| Suggestion | Hold the block grid behind the loading Placeholder until the first read, as Requests does (UI-033), or give useTurnedOn a ready flag. |
| Decision | Accept, fix in CH-58, 2026-11-29. |

