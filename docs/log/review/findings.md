# Review findings

Last reviewed: 7510e431 on 2026-11-28, diff.
Deep reviewed: 59d25efd on 2026-11-27.
Deferred: 1 times, last at b5cd6384 on 2026-11-28.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `56b07a48..7510e431` | 2026-11-28 | diff |
| `96b9c8ed..abe33d85` | 2026-11-28 | diff |
| `35f82b44..7b5bf486` and uncommitted | 2026-11-28 | diff |
| `5c0d508f..35f82b44` and uncommitted | 2026-11-27 | diff |
| `c150f78f..5c0d508f` and uncommitted | 2026-11-27 | diff |
| `d44b00e4..d44b00e4` and uncommitted | 2026-11-27 | diff |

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
| [UI-040](#ui-040) | Low | deferred | A Review row is role=button and holds a checkbox | plugins/uplink/ui/src/pages/accounts/guides/Review.tsx:380 |
| [MOD-346](#mod-346) | Low | deferred | The Claude stand-in's messages is 109 lines and repeats its JSON shapes | tools/testdata-base/src/stand_in/claude.rs:216 |
| [MOD-345](#mod-345) | Low | deferred | Which tasks a guide run can pick is written in five places | plugins/uplink/backend/src/services/guide_store/store.rs:454 |
| [MOD-279](#mod-279) | Low | deferred | specta_builder is 201 lines | apps/desktop/src-tauri/src/lib.rs |
| [MOD-344](#mod-344) | Low | deferred | find_row and check_reply keep growing | plugins/uplink/backend/src/services/guides/list.rs:375 |
| [TEST-066](#test-066) | Low | deferred | The Tooltip's close and placement rules (MOD-341's fix) have no test | packages/ui-kit/src/content/Tooltip/Tooltip.tsx:121 |
| [MOD-337](#mod-337) | Low | deferred | Every open-row action is passed by hand through four files | plugins/uplink/ui/src/pages/accounts/checklist/Checklist.tsx:24 |
| [MOD-332](#mod-332) | Low | accepted | assistant_account is always false outside tests | plugins/uplink/backend/src/services/placement.rs:254; plugins/uplink/backend/src/services/guides/list.rs:421 |
| [PERF-083](#perf-083) | Low | accepted | The startup script has grown past the figure under Known costs | docs/app/hot-paths.md:67; .cache/review-scan/bundle-size.txt:12 |
| [MOD-325](#mod-325) | Low | deferred | Grouping rows into runs of one key is written three times in Uplink | plugins/uplink/ui/src/pages/accounts/checklist/checklistRows.ts:40 |
| [MOD-324](#mod-324) | Low | deferred | Checklist and Requests keep their own shut-groups state beside useShutGroups | plugins/uplink/ui/src/pages/accounts/checklist/useChecklistView.ts:18 |
| [UI-038](#ui-038) | Low | deferred | Downlink's Late and due soon draws its own box around its Rows frame | plugins/downlink/ui/src/pages/overview/Overview.module.css:9 |
| [MOD-323](#mod-323) | Low | deferred | Each page that draws Rows on a ul repeats the list reset, a tighter row gap, and a name-and-detail column | packages/ui-kit/src/layout/Box/Box.module.css:29 |
| [UI-037](#ui-037) | Low | deferred | A confirm dialog's labelled consequence list is drawn two ways, and the app's copy lives in the catalog's stylesheet | apps/desktop/src/parts/DialogText.module.css:1 |
| [MOD-322](#mod-322) | Low | deferred | SectionLabel's look is restyled in about 20 stylesheets | packages/ui-kit/src/content/SectionLabel/SectionLabel.module.css:1 |
| [ARCH-014](#arch-014) | Medium | deferred | Plugin pages type the shell's routes by hand | plugins/uplink/ui/src/pages/accounts/guides/NoClaude.tsx:24 |
| [MOD-306](#mod-306) | Low | deferred | The numbered step row is written in three files and two stylesheets | plugins/uplink/ui/src/pages/move/MoveItemStep.tsx:188 |
| [MOD-249](#mod-249) | Low | deferred | Ten more changed components are over 100 lines | apps/desktop/src/shell/assistant/AssistantPanel.tsx:124 |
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
| [MOD-348](#mod-348) | Low | fixed | Display discovery shells out to ls and sleep where Node has built-ins | tools/capture/capture.mjs (startDisplay) |
| [ERR-093](#err-093) | Low | fixed | Ctrl-C during a capture stops the display but leaves the app running | tools/capture/capture.mjs (main's SIGINT handler) |
| [SEC-115](#sec-115) | Low | fixed | The feed pushed to freeorbit.org is not tied to its tag or checked against the live feed | tools/release/publish.mjs:52, .github/workflows/publish.yml:84 |
| [TEST-067](#test-067) | Low | fixed | The two-address feed and the site push step have no test | apps/desktop/src-tauri/src/commands/update.rs:52, .github/workflows/publish.yml:76 |
| [MOD-347](#mod-347) | Medium | fixed | The app's public key and release address each live in two places, unchecked | apps/desktop/src-tauri/src/commands/update.rs:24, tools/release/feed.mjs:23 |
| [SEC-114](#sec-114) | Low | fixed | pnpm dev pulls and runs unpinned :latest SearXNG images | tools/searxng/compose.yml:6 |
| [STD-020](#std-020) | Info | fixed | plugin-client's generated bindings.ts holds the GPL plugins' command surface under MIT OR Apache-2.0 | packages/plugin-client/src/bindings.ts:1 |
| [DATA-005](#data-005) | Low | fixed | The Uplink data-model index omits guide_task_pick | docs/plugins/uplink/data-model.md:25 |
| [CMT-090](#cmt-090) | Low | fixed | Two comments above reviewServices say the same thing | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:139 |
| [MOD-343](#mod-343) | Low | fixed | Review's services are grouped twice, in GuidesTab and in Review | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:140 |
| [MOD-342](#mod-342) | Low | fixed | The three run tasks are named in several places, and the store matches raw strings | plugins/uplink/backend/src/services/guide_store/store.rs:276 |
| [MOD-340](#mod-340) | Info | fixed | The answer categories are listed again in migration 0007's check | plugins/uplink/backend/migrations/0007-category-suggestion.sql:8 |
| [MOD-339](#mod-339) | Low | fixed | placement.rs is past the size line and holds two jobs | plugins/uplink/backend/src/services/placement.rs:1 |
| [PERF-085](#perf-085) | Low | fixed | Confirm checks each named service against a list with a linear scan | plugins/uplink/backend/src/services/suggest/mod.rs:172 |
| [SEC-113](#sec-113) | Low | fixed | Suggest categories caps the name but not the domains it sends | plugins/uplink/backend/src/services/suggest/request.rs:31 |
| [ERR-092](#err-092) | Medium | fixed | Confirm turns every database error into no suggestion | plugins/uplink/backend/src/services/store/suggestion.rs:60 |
| [CMT-088](#cmt-088) | Low | fixed | checklistRows.ts keeps a doc comment for the constant MOD-329 removed | plugins/uplink/ui/src/pages/accounts/checklist/checklistRows.ts:3 |
| [CMT-087](#cmt-087) | Low | fixed | The open row's first chips are the first hosts in sort order, not one for each part | plugins/uplink/ui/src/pages/accounts/guide/ServiceGuide.tsx:127 |
| [TEST-065](#test-065) | Low | fixed | The split tests are written twice, in the plugin and in test data | plugins/uplink/tools/testdata/src/discover/tests.rs:307 |
| [TEST-064](#test-064) | Low | fixed | Which part's unsubscribe link a merged row keeps has no test | plugins/uplink/backend/src/services/scan/organizations/mod.rs:169 |
| [NAME-031](#name-031) | Low | fixed | Joined and merged name the same row | plugins/uplink/backend/src/services/store/mod.rs:125 |
| [NAME-030](#name-030) | Low | fixed | Uplink's code now calls a service a company, Downlink's word | plugins/uplink/backend/src/services/store/company/mod.rs:1 |
| [DATA-004](#data-004) | Low | fixed | A one-column check is named, which FREE-NAME leaves unnamed | plugins/uplink/backend/migrations/0005-one-row-per-company.sql:13 |
| [DATA-003](#data-003) | Low | fixed | 0005's undo note says to drop a column SQLite will not drop | plugins/uplink/backend/migrations/0005-one-row-per-company.sql:5 |
| [DATA-002](#data-002) | Low | fixed | Migration 0005 mixes a schema change with filling in data | plugins/uplink/backend/migrations/0005-one-row-per-company.sql:20 |
| [MOD-338](#mod-338) | Low | fixed | discover/mail.rs is 682 lines, over 600 | plugins/uplink/tools/testdata/src/discover/mail.rs:1 |
| [MOD-336](#mod-336) | Low | fixed | The join's case-blind name match is not the one adding by name uses (D-GM-205) | plugins/uplink/backend/src/services/store/company/mod.rs:28 |
| [MOD-335](#mod-335) | Low | fixed | The shown rule and the row-and-its-parts rule are retyped inline beside their constants | plugins/uplink/backend/src/services/store/company/mod.rs:36 |
| [PERF-084](#perf-084) | Medium | fixed | The first join after a scan takes 64 s at 100,000 stored organizations | plugins/uplink/backend/src/services/store/company/mod.rs:25 |
| [SEC-112](#sec-112) | Medium | fixed | A stranger's lookalike domain can join a real company's row and lead it | plugins/uplink/backend/src/services/store/company/mod.rs:25 |
| [TEST-063](#test-063) | Low | fixed | The icon-set tests leave two of the check's failures untested | tools/design/icon-set.test.mjs:45 |
| [MOD-331](#mod-331) | Low | fixed | The gallery retypes every icon concept by hand | apps/desktop/src/gallery/samples/content.tsx:6 |
| [CMT-086](#cmt-086) | Low | fixed | icons.mjs says the frames can draw no icon the app lacks, yet it writes eight kept ones | tools/design/icons.mjs:9; tools/design/icons.mjs:93 |
| [ERR-091](#err-091) | Low | fixed | The gallery's missing-icon failure tells you to edit a list that no longer exists | tools/design/kit-pieces.mjs:134 |

## Open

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

### MOD-337

**Every open-row action is passed by hand through four files**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | CS-ADD |
| Found | 2026-11-27 |
| Evidence | Split touched useChecklistActions, Accounts, Checklist, OpenService, and ServiceGuide; Checklist passes onCategory, onStatus, onSplit and onGuideChanged through unused, and takes 14 props. |
| Why it matters | Each new action on the open service costs a prop in three signatures and a wrapper. |
| Suggestion | Give OpenService the actions object, or an OpenServiceActions type. |
| Decision | Defer to the next chunk that adds an open-row action, 2026-11-27. |

### MOD-332

**assistant_account is always false outside tests**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-DEAD |
| Found | 2026-11-26 |
| Evidence | decorate sets assistant_account: false and find_row passes a literal false to only_wrote; only importance.rs's tests set it true. |
| Why it matters | GM-15.9's branch cannot run in the app yet, and the same no-answer choice is made in two places that must change together. |
| Suggestion | Note in Facts that CH-42 wires the stored answer, and set both from it there. |
| Decision | Accept, fix in CH-42, 2026-11-26. |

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

### MOD-249

**Ten more changed components are over 100 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | high |
| Rule | CS-FUNC |
| Note | 2026-11-24, 39e2a deep review: ScanTab grew from 102 to 111 lines (ScanTab.tsx:18). 2026-11-25: MoveItemStep 124 lines, ScanTab 111, BringMail 121, FetchDialog 101. 2026-11-26: more components over 100 lines: TellContacts 102, FinishBackup 111, RequestPanel 104, ScanTab 110, FetchDialog 100. |
| Found | 2026-11-20 |
| Evidence | structure.txt: AssistantPanel 115, WaitStep 112, CloudGroup 115, Followup ForwardMail 134, MoveItemStep 134, BringMail 121, BringTakeout Bring 113, PluginDetail 102, RequestPanel 102, ScanTab 102. MOD-206 deferred AssistantPanel and WaitStep to their next change. |
| Why it matters | Each body holds several screens or states at once. |
| Suggestion | One split per component along the states it branches on (the review lists each). |
| Decision | Defer, 2026-11-20. |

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

### MOD-348

**Display discovery shells out to ls and sleep where Node has built-ins**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-BOIL |
| Note | Fixed in CH-48: readdirSync and an async wait. |
| Found | 2026-11-28 |
| Evidence | startDisplay lists /tmp/.X11-unix with spawnSync('ls') and polls with spawnSync('sleep', ['0.1']). |
| Why it matters | It depends on external programs and parses ls output where readdirSync and an async delay do the same. |
| Suggestion | Use readdirSync for the taken list and an async wait for the socket. |
| Decision | Accept, fix now, 2026-11-28. |

### ERR-093

**Ctrl-C during a capture stops the display but leaves the app running**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-STATE |
| Note | Fixed in CH-48: Ctrl-C stops the app, then the display; tried by hand, the app was stopped after. |
| Found | 2026-11-28 |
| Evidence | The SIGINT handler kills only Xvfb and exits 130, skipping take's finally that runs wf app stop, so instance 8 and its services stay up with their display gone. |
| Why it matters | The next run starts --fresh on the same instance 8 and may collide with the leftover app; cleanup lives in two places that disagree. |
| Suggestion | Stop the app in the SIGINT handler too, or set an abort flag and let the finally blocks run. |
| Decision | Accept, fix now, 2026-11-28. |

### SEC-115

**The feed pushed to freeorbit.org is not tied to its tag or checked against the live feed**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-SUPPLY |
| Note | Fixed in 19j: Publish refuses a feed whose version is not the tag's, and the push refuses one older than freeorbit.org serves. |
| Found | 2026-11-28 |
| Evidence | signatureProblems checks each signature and url but not that latest.json's version equals the tag; nothing compares it with the version freeorbit.org serves. |
| Why it matters | Re-running Publish for an older final tag would roll freeorbit.org back, so users on that line are not offered the newer release from the first address. |
| Suggestion | Require the feed's version to equal tagVersion(tag), and before the push refuse a version lower than the live app/latest.json. |
| Decision | Accept, fix now, 2026-11-28. |

### TEST-067

**The two-address feed and the site push step have no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Note | Fixed in 19j: a Rust test pins the address order; publish.test.mjs pins both site steps' pre-release guard. |
| Found | 2026-11-28 |
| Evidence | feed() now returns site then GitHub in a release build; the publish.yml steps that push to the site carry a pre-release guard that no test pins. |
| Why it matters | The guard keeps a pre-release out of the feed, and the order is D-APP-108's fallback. |
| Suggestion | Extend publish.test.mjs's workflow test to assert both site steps carry the pre-release if, and pin the address order. |
| Decision | Accept, fix now, 2026-11-28. |

### MOD-347

**The app's public key and release address each live in two places, unchecked**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in 19j: Sign and stage and Publish refuse a release when update.rs's key differs from UPDATE_PUBLIC_KEY; a test ties the fallback to RELEASES. |
| Found | 2026-11-28 |
| Evidence | update.rs holds UPDATE_PUBLIC_KEY as a literal while release.yml and publish.yml verify against vars.UPDATE_PUBLIC_KEY; the repo slug appears in update.rs's fallback and feed.mjs's RELEASES. No test compares them. |
| Why it matters | Rotating one copy and not the other lets Publish pass while every shipped app refuses the update, and nothing in CI shows it. |
| Suggestion | A tools/release test that reads UPDATE_PUBLIC_KEY and the fallback from update.rs and compares them with the .pub text and RELEASES; Sign and stage compares the variable with update.rs. |
| Decision | Accept, fix now, 2026-11-28. |

### SEC-114

**pnpm dev pulls and runs unpinned :latest SearXNG images**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | SEC-SUPPLY |
| Note | Both images pinned by digest in tools/searxng/compose.yml, each with its tag and the date read: searxng 2026.11.26-b5605b8f2, mcp-searxng 2.12.0. Bump by hand. |
| Found | 2026-11-28 |
| Evidence | `tools/searxng/compose.yml:6` and `:15` use `docker.io/searxng/searxng:latest` and `docker.io/isokoliuk/mcp-searxng:latest`; `package.json` `dev` runs `sh tools/searxng/up.sh`, which runs `docker compose up -d` with no opt-in. Ports bind to 127.0.0.1. |
| Why it matters | SEC-SUPPLY says only signed or pinned bytes run. A moved tag or a compromised upstream account runs new code on the developer's machine at the next `pnpm dev`, and the tool server's replies feed the model. |
| Suggestion | Pin both images by digest (`image@sha256:...`) and bump them by hand; optionally start the stack only when asked, such as `search:up`. |
| Decision | Accept, pin the two images by digest in a follow-up session, 2026-11-28. |

### STD-020

**plugin-client's generated bindings.ts holds the GPL plugins' command surface under MIT OR Apache-2.0**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | low |
| Rule | none fits |
| Note | Fixed in CH-47: noted under Q-151 and in the exception draft's questions. |
| Found | 2026-11-28 |
| Evidence | `packages/plugin-client/package.json` is `MIT OR Apache-2.0`; `bindings.ts:1` is generated by `apps/desktop/src-tauri` and holds every Uplink and Downlink command's typed call and types, such as `uplinkPickGuideTask` at line 504. |
| Why it matters | The SDK's licence and its generated content may not match. D-APP-099 names plugin-client as permissive, so it is a question for the lawyer who words the exception (Q-151). |
| Suggestion | Note it in Q-151, or generate a separate SDK-only bindings file. |
| Decision | Accept, ask the lawyer under Q-151, 2026-11-28. |

### DATA-005

**The Uplink data-model index omits guide_task_pick**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | DATA (the area data model lists each table) |
| Note | Fixed in CH-47: guide_task_pick added to the Guides index row. |
| Found | 2026-11-28 |
| Evidence | `data-model.md:25` lists the Guides tables up to `guide_delete_ask`; `data-model/guides.md:108` documents `guide_task_pick`, which migration 0008 adds. |
| Why it matters | The index and the detail file disagree, so a reader of the index cannot find the table. |
| Suggestion | Add `guide_task_pick` to the index row. |
| Decision | Accept, fix now, 2026-11-28. |

### CMT-090

**Two comments above reviewServices say the same thing**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in CH-47: the first comment is dropped. |
| Found | 2026-11-28 |
| Evidence | `GuidesTab.tsx:139-140`: both lines cite D-GM-224 and say "one row a service". |
| Why it matters | A leftover from an edit; the second line is the better one. |
| Suggestion | Drop line 139. |
| Decision | Accept, fix now, 2026-11-28. |

### MOD-343

**Review's services are grouped twice, in GuidesTab and in Review**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | 2026-11-27: GuidesTab groups once and passes the services to Review. |
| Found | 2026-11-27 |
| Evidence | GuidesTab.tsx:140 runs byService(guides.lists.review).length only for the tab count; Review.tsx:214 runs byService(rows) again in its own useMemo. |
| Why it matters | One row a service (D-GM-224) is decided in two places, and the grouping runs twice a read. |
| Suggestion | Group once in GuidesTab and pass the services to Review. |
| Decision | Accept, fix now, 2026-11-27. |

### MOD-342

**The three run tasks are named in several places, and the store matches raw strings**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | 2026-11-27: stored picks parse with TaskId::parse and fail on an unknown id; TaskPicks::get is shared with picked(). |
| Found | 2026-11-27 |
| Evidence | store.rs:276 matches "change-email", "other-emails", "delete-account" by hand beside TaskPicks' one field a task (store.rs:249); picked() matches each TaskId again (tasks.rs:541); FindNew.tsx keeps ASK_FOR; TaskId::id() and TaskId::parse already exist. |
| Why it matters | A run task added or renamed touches six places, and a typo in the store's strings is dropped by `_ => {}`, so a stored pick stops applying. |
| Suggestion | Parse each row with TaskId::parse, and give TaskPicks one get(TaskId) that picked() and the store both use. |
| Decision | Accept, fix now, 2026-11-27. |

### MOD-340

**The answer categories are listed again in migration 0007's check**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | low |
| Rule | CS-MOD |
| Note | Fixed in CH-42, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | The SQL check lists eight ids; `Category` holds them too. |
| Why it matters | A new category must change both, and the check fails only at write time. |
| Suggestion | A test that every answer category passes the check. |
| Decision | Accept, fix now in CH-42, 2026-11-27. |

### MOD-339

**placement.rs is past the size line and holds two jobs**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SIZE |
| Note | Fixed in CH-42, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | 608 lines above the tests; placing and ordering share the file. |
| Why it matters | Two parts that change for different reasons. |
| Suggestion | Move the moves and ranks into placement/moves.rs. |
| Decision | Accept, fix now in CH-42, 2026-11-27. |

### PERF-085

**Confirm checks each named service against a list with a linear scan**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | PERF-LOOP |
| Note | Fixed in CH-42, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | `named.filter(\|o\| marked.contains(o))` on a Vec: named times marked. |
| Why it matters | It grows with the checklist; nothing measured breaks a budget. |
| Suggestion | Collect `marked` into a BTreeSet. |
| Decision | Accept, fix now in CH-42, 2026-11-27. |

### SEC-113

**Suggest categories caps the name but not the domains it sends**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | low |
| Rule | SEC-PROMPT |
| Note | Fixed in CH-42, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | `Sent::new` cuts the name to 80 characters; `domains` pass through with no length or count limit. |
| Why it matters | A domain comes from a stranger's mail; outside text to a model needs a limit. Core's per-request cap still bounds spend. |
| Suggestion | Limit each domain's length and the domains per service. |
| Decision | Accept, fix now in CH-42, 2026-11-27. |

### ERR-092

**Confirm turns every database error into no suggestion**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | CS-ERR |
| Note | Fixed in CH-42, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | The lookup ends in `.query_row(...).ok()`, and a None returns Ok(0). |
| Why it matters | A locked database or a broken statement looks like nothing waiting: the click does nothing, with no word. |
| Suggestion | Use `.optional()?` and add a test. |
| Decision | Accept, fix now in CH-42, 2026-11-27. |

### CMT-088

**checklistRows.ts keeps a doc comment for the constant MOD-329 removed**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-CMT |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | `/** Groups the suggested order puts first. */` stands alone above ServiceGroup's own comment. |
| Why it matters | It reads as ServiceGroup's comment. |
| Suggestion | Delete it. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### CMT-087

**The open row's first chips are the first hosts in sort order, not one for each part**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-CMT |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | `seen.slice(0, parts.length)` takes the first sorted hosts, which can all be one part's. |
| Why it matters | The chips can leave out the part the One company box explains. |
| Suggestion | Show row.parts as the first chips, with a node test. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### TEST-065

**The split tests are written twice, in the plugin and in test data**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-TEST |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | company/tests.rs and discover/tests.rs both check the split, the rescan, and what I set reaching both parts. |
| Why it matters | A test that repeats another is flagged. |
| Suggestion | Keep the store tests for the rule; cut the state tests to the markers (R-GM-240) and the restart. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### TEST-064

**Which part's unsubscribe link a merged row keeps has no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-TEST |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | `take_part` keeps the newer link, and a link with no instant loses; every org in company/tests.rs has no link. |
| Why it matters | The merged row's Unsubscribe tab depends on it. |
| Suggestion | Test: the part's link newer, the lead's newer, one with no instant. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### NAME-031

**Joined and merged name the same row**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-NAME |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | The column is merged_into_id and the state gmail-discover-merged; the store says joined (`Joined`, order.rs, own.rs); tests use both. |
| Why it matters | A reader has to work out they are one row. |
| Suggestion | Use the story's word, merged, everywhere. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### NAME-030

**Uplink's code now calls a service a company, Downlink's word**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-NAME |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | project-structure.md gives Company to Downlink and Service to Uplink. New code: store/company/, join_companies, the 0005 file name, OneCompany. |
| Why it matters | Company means two things, and a search for Downlink's companies lands in Uplink's store. |
| Suggestion | Name the code for parts, such as store/parts and join_parts; the screen copy stays the design's. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### DATA-004

**A one-column check is named, which FREE-NAME leaves unnamed**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | FREE-NAME |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | `check_service_is_kept_apart` is named; every other flag check is unnamed. checklist.md:41 records the name. |
| Why it matters | Constraint names drift. |
| Suggestion | Drop the name in the migration and in checklist.md. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### DATA-003

**0005's undo note says to drop a column SQLite will not drop**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | DATA-MIGRATE |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | merged_into_id has a REFERENCES clause; ALTER TABLE DROP COLUMN refuses a column in a foreign key. |
| Why it matters | The stated undo does not work. |
| Suggestion | Say merged_into_id goes only by rebuilding service, as 0004 does for service_kind. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### DATA-002

**Migration 0005 mixes a schema change with filling in data**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | DATA-MIGRATE |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | 0005 adds the columns and index, then computes merged_into_id for every row. It is not released yet. |
| Why it matters | The rubric keeps schema changes and backfills apart. |
| Suggestion | Split it: 0005 the columns and index, 0006 the join of an older store. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### MOD-338

**discover/mail.rs is 682 lines, over 600**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-SIZE |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | The mbox writer (lines 9-183) and DS-GM-29's rows (184-682) share one file; F12 to F16 pushed it over. |
| Why it matters | The writer and the rows change for different reasons. |
| Suggestion | Move the writer to discover/mbox.rs. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### MOD-336

**The join's case-blind name match is not the one adding by name uses (D-GM-205)**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | medium |
| Rule | CS-MOD |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | The join uses SQLite `lower(trim(name))`, ASCII only; `add_service` uses Rust `trim().to_lowercase()`. No test has a non-ASCII name. |
| Why it matters | "Ärzte" and "ÄRZTE" match when added by name but do not join. |
| Suggestion | Work out the match key once, in Rust, and add a non-ASCII row to the GM-43.1 test. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### MOD-335

**The shown rule and the row-and-its-parts rule are retyped inline beside their constants**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | high |
| Rule | CS-MOD |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | `VISIBLE`'s expression is typed again in `join_companies` and `is_part`; `AND_ITS_PARTS`'s subquery is typed again in `save_own_guide` (own.rs:125). |
| Why it matters | A change to GM-13's rule would leave the join and is_part on the old rule, so a row could be neither shown nor reachable. |
| Suggestion | Build those statements from `{FROM_ARCHIVE} AND {VISIBLE}` and `AND_ITS_PARTS`. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### PERF-084

**The first join after a scan takes 64 s at 100,000 stored organizations**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | high |
| Rule | PERF-LOOP |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | Measured 2026-11-27, debug build, `time_a_finished_scan_save`: 100,000 organizations, every tenth a part. Save 3.4 s, prune 95 ms, the first join 64 s, a join with nothing to change 0.55 s, the checklist read at 90,000 rows 2.1 s. A materialized CTE did not help. Migration 0005 runs the same statement at launch. |
| Why it matters | A finished scan's last save, and the first launch after the update, can stall for a minute on a large store; the scan budget is progress every second, launch 2 s. |
| Suggestion | Group the parts in Rust from one read, and update only the rows whose pointer changes. Backfill an older store through an indexed temporary table in its own migration. Add the stored-organizations count to hot-paths.md. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### SEC-112

**A stranger's lookalike domain can join a real company's row and lead it**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | medium |
| Rule | Threat model, Archive to parser (proposed addition) |
| Note | Fixed in CH-41, 2026-11-27. |
| Found | 2026-11-27 |
| Evidence | Rows join on name and domain label with any ending; the lead is the part with more mail, and Spam mail counts. `take_part` keeps the newer unsubscribe link with the part's own off_site flag. Find sends the lead's key as fetch_domains. No test covers a stranger's part. |
| Why it matters | A stranger's newer unsubscribe link can show unmarked on the real company's row, and a stranger with more mail becomes the key Claude fetches the guide from (D-GM-072). |
| Suggestion | Judge a part's link against the lead's key, so it is marked; let a row the catalog knows always lead; add a test with a lookalike part; add the line to the threat model. |
| Decision | Accept, fix now in CH-41, 2026-11-27. |

### TEST-063

**The icon-set tests leave two of the check's failures untested**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | Fixed in CH-44, 2026-11-26. |
| Found | 2026-11-26 |
| Evidence | No case for a concept whose glyph differs between the map and the doc, and the stale icons.css check sits in the main block with no test. |
| Why it matters | A glyph changed in the map but not in the doc is the most likely drift, and nothing proves the check catches it. |
| Suggestion | Add that row to the drift test, and move the stale check into an exported function the test calls. |
| Decision | Accept, fix now in CH-44, 2026-11-26. |

### MOD-331

**The gallery retypes every icon concept by hand**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ADD |
| Note | Fixed in CH-44, 2026-11-26. |
| Found | 2026-11-26 |
| Evidence | CONCEPTS: Record<IconName, true> holds 76 entries by hand, used only for Object.keys in the every-concept sample. |
| Why it matters | A third copy of the set beside the map and the doc, one more file each time an icon is added. |
| Suggestion | Export the names from Icon.tsx and map over them in the gallery. |
| Decision | Accept, fix now in CH-44, 2026-11-26. |

### CMT-086

**icons.mjs says the frames can draw no icon the app lacks, yet it writes eight kept ones**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in CH-44, 2026-11-26. |
| Found | 2026-11-26 |
| Evidence | The kept glyphs are assigned to no concept, so icons.css lets a frame draw them; the frame check is what refuses them. The --check line counts the kept glyphs as the map's. |
| Why it matters | A reader learns the wrong guard, and the count overstates the map. |
| Suggestion | Say the map's glyphs and the kept ones go into icons.css and that pnpm design:icons refuses a kept one in a frame; count them apart. |
| Decision | Accept, fix now in CH-44, 2026-11-26. |

### ERR-091

**The gallery's missing-icon failure tells you to edit a list that no longer exists**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in CH-44, 2026-11-26. |
| Found | 2026-11-26 |
| Evidence | It says add each to ICONS in tools/design/icons.mjs, but ICONS is now built from the ui-kit's map and the kept glyphs. |
| Why it matters | It sends an agent to edit generated input and skip the designer's yes D-DS-158 asks for. |
| Suggestion | Print HOW_TO_PROPOSE from icon-set.mjs, or point to Adding an icon in docs/design/icons.md. |
| Decision | Accept, fix now in CH-44, 2026-11-26. |

