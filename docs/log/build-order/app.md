# App build order

Why the App area's chunks come in this order, its map, and its History. The status tables are in [build-order.md](../build-order.md). Read the order and the map whole. History is a log: add a dated line at its end, and find an entry with `pnpm doc:find <date>` rather than reading it whole.

## Why this order

- The shell, the catalog, and the plugin lifecycle come first, because every plugin stands on them.
- Appearance came with the settings page in chunk 6, not in a later chunk that redraws every screen, since plugin screens use the shared color tokens.
- Chunks 15b and 17b apply to every screen built so far, so they depend on no one chunk.
- Chunks 20 to 20f come after a plugin's journey is complete, and are on that plugin's map. They run in order of outside dependencies: what is on this computer, then downloads, then the panel, then the cloud.

## Map

```mermaid
flowchart TD
  c1[1 Skeleton] --> c2[2 Shell and first run]
  c2 --> c3[3 Catalog and install]
  c3 --> c4[4 Turn off, uninstall, delete data]
  c3 --> c5[5 Journey state and plugin overview]
  c5 --> c6[6 Settings basics]
  c4 --> c19[19 Backup, restore, storage move]
  c4 --> c19b[19b Updates]
  c19b --> c19c[19c Versions and build]
  c19c --> c19d[19d Sign, stage, pre-release]
  c19d --> c19e[19e Publish on GitHub]
  c19e --> c19j[19j Update host]
  c6 --> c21[21 Appearance customization]
```

## Chunk notes

What a chunk row in the build order holds, in full.

### 39f

What launch does with a paused move, chosen in Settings (D-APP-092, APP-11.6 and APP-11.7). Added 2026-11-25 at Ken's ask.

- **Settings.** A group "Opening the app" after Privacy, one row "When a move is paused": Ask me (the default), Resume, Go to the catalog. Note: "Your moves are kept either way."
- **Launch.** The home route reads the setting. Resume opens the last used journey, but shows the Resume page when its plugin is off or waits on a permission line. Go to the catalog skips the question.
- **Resume page.** One line under the buttons: "To skip this question, choose in Settings.", Settings an accent link.
- **Data.** A new column on `app_setting` in a new migration (DATA-MIGRATE).
- **Frames.** app-settings, app-settings-custom and app-resume, redrawn from the accepted mockups. Q-138's trigger holds here: ask it at chunk start.

### 39g1

Tables framed (D-DS-141). Added 2026-11-25 from a list and table inventory: 44 views drawn four ways.

- **Scope.** Move: Folders to copy, the copy's folder rows, the folders and calendars from files, Check the copy; Tell's sent results (its hand-drawn panel goes); the shipping list (its Panel goes); Takeout files (the hand copy becomes the piece).
- **Plain Table.** No page uses it after this chunk.
- **Windowing.** Tell's results are windowed with TableGap: lines leave out `.gap` rows.
- **Frames.** Each screen's frame is redrawn from its accepted mockup before its page changes.

### 39g2a

Grouped lists in one frame (D-DS-145, D-DS-146). Split from 39g2 at Ken's ask, 2026-11-25.

- **New in the pieces.** Rows takes a tinted head strip and a muted foot strip inside its frame. ListGroup becomes one Rows frame with tinted, collapsible group rows.
- **Scope.** The checklist and its reorder mode, Find new, Check existing, Review, Downlink Requests. Requests' list column loses its second frame.
- **PERF-079.** The groups are one windowed list, with each head a row, so build-all is decided from the page's total. Count the rows built on DS-GM-23 large before and after.
- **Bug found.** `SelectableRow flat` sets a transparent border after the Rows line rule, so the checklist and Requests show no lines between rows today.
- **Windowing.** Lines and corners target the measured row wrapper. Spacers marked `data-gap` are left out of `:first-child`, `:last-child` and line rules. Space between rows is padding inside the measured element, never `gap` or margin. A closed group drops its rows from the window, not with `display: none`.
- **Frames.** Each screen's frame is redrawn from its accepted mockup before its page changes.

### 39g2b

Every other list in the Rows frame (D-DS-140, D-DS-142 to D-DS-144). Waits on 39g2a's pieces.

- **Scope.** Guides: No Claude, the run, Left out, the Fetch dialog, Ship many. Scan, the hand-over dialog, Downlink's company lists and the ways a company takes requests. The grey wells use Inset (D-DS-144), and the cards stay (D-DS-143).
- **UI-035.** Scan drops its second box and draws its rows with the pieces.
- **Clean-up.** Remove the repeated line rules in Followup, Finish watch and the Downlink overview, Tell's dead `.person + .person` rule, and FinishWatch's undefined `styles.rows`.
- **Row height.** A single-line Row is 48px in the app and 32px in every frame, since the app sizes its padding outside the minimum. Draw it by its border box, as the frames do, and re-shoot what changes (Ken, 2026-11-25).
- **Screens.** Q-145's 95 screens and the two gallery sheets are read beside 39g2b's deep run.
- **Frames.** Each screen's frame is redrawn from its accepted mockup before its page changes.


### 39h

Screen fixes (Q-145). Added 2026-11-26 at Ken's ask, ahead of 36.

- **Likely faults first.** Tell's "Connect to your new mailbox first" over a cut-off picker (seven screens); gm-accounts-flagged, gm-accounts-ai-find, gm-ai-tool-ask, dr-requests-extended and dr-requests-letter-ai clipped or squeezed; app-paused-resume opening Scan, not the checklist at its item (APP-11.2); gm-guides-confirm's count.
- **Then the drifts.** Each of Q-145's other screens goes on a compare page: the frame is redrawn, or the app fixed, as the designer says.
- **Screens.** Re-shot by name and accepted as each is settled.

### 39i

Frames on ListDetail. Added 2026-11-26 at Ken's ask, from 39h.

- **The 37 frames.** Each frame that draws `.split` with a `fo-Box-panel` detail becomes the ListDetail piece the app uses: list, pane handle, and the detail container, so container rules match.
- **How.** Capture the live markup on each Reach and map its classes to the frames' names, as 39h did for 11 frames.
- **Screens.** A deep screen run, read against the redrawn frames.
### 38z

State gaps, from [the gap register](../../design/gaps.md), and the first gates (D-DS-066).

- **Designer's answers first.** The gaps that need the designer (11, 30, 34, 35, 36) and the brand page's open items are asked on one page at chunk start, each with a recommendation.
- **States.** Pressed, hover, disabled, refused, focus, selected, busy, and motion for every piece, with their tokens (gaps 1 to 10).
- **Sizes.** A token for each raw control size in a ui-kit piece.
- **Gate: undefined token.** `pnpm check` fails a style that reads a token no file defines.
- **Gate: raw sizes.** `design:looks` also fails a raw size in a piece or a page, with its allow list.
- **Gate: the spec is loaded.** A design skill, and a hook on edits to UI styles and frames that names the piece's spec.

### 38z2

The pieces the system lacks, split from 38z at its end on 2026-11-22. Each is decided and specified; none is built.

- **Placeholder** for empty, loading, failed, and paused (D-DS-067, gap 11), and busy in ConfirmDialog and GuideTabs (gap 10).
- **Menu**, the raised list Select and the calendar share (D-DS-070, gap 34), and the **thin scrollbar** (D-DS-069, gap 36).
- **Table and History** move into the ui-kit (D-DS-071, gap 30). **Tooltip** and **Link** become pieces (gaps 32, 33).
- **One drawing each** for the group box frame and for framed rows (gaps 37, 38).
- **Tokens** for layers, mixing shares, icon sizes, the type pairing, and the two pane widths (gaps 16, 18 to 27).

### 39a

One set of styles for the frames and the ui-kit (D-DS-064), split in three at its Step 3 on 2026-11-22. The design is in [frames.md](../../design/frames.md#one-set-of-styles).

- **39a1** builds `kit.css` from the ui-kit, with its staleness check and a sample page.
- **39a2** moves the 160 frames over by script, checked by pixel comparison, and deletes the piece copies from `frame.css`.
- **39a3** adds the frame check: known classes only, no inline look value, and a falling count of style-block look values (D-DS-091, D-DS-094). It moves the frame parts still under old names.
- **39a4** takes the app-side cleanups: duplicate frames and rows, Reply's table, two old tooltips, the breakpoint, shared keyframes, GuideTabs' busy button (D-DS-093).
- **39a5** builds the pages' styles into `kit.css` and empties the frames' own style blocks (D-DS-093).
- **Left for 39b.** Whether pages take their spacing only from layout pieces, with the page-style gate.

### 39c

Placeholder on every empty, loading, failed, and paused state (D-DS-067, gap 11). Added 2026-11-22 at Ken's ask.

- **Step 2 first.** Each screen's frame is redrawn with the Placeholder, and the designer accepts it, before its page changes.
- **23 places** fill their pane and move (D-DS-100). A line beside other content stays a line. Each place gets a frame, accepted first (D-DS-101); only the checklist search had one.
- **Order.** After 39a, so a frame is redrawn once, in the shared styles. Before 39b, so the state check covers Placeholder from its first run.
- **Loading in a frame.** A loading Placeholder waits 300ms in the app. `frame.css` sets the wait to 0, so a frame shows it (D-DS-104).
- **Taken in too.** RefusedLine for MOD-294 (D-DS-102), and Try again where a failed load can run again (D-DS-103). Panes that are blank while loading are gap 45.

### 39b

The gallery and the gates that need it (D-DS-065, D-DS-066). Split in two at its start on 2026-11-23 (D-DS-107).

### 39b1

The gallery, and what keeps it true.

- **Every piece.** Each ui-kit piece in every form and state, composite ones included, and the assistant panel's drawn parts, exported from the app (D-DS-112). The shell's sidebar and status bar wait for 36 with gap 31.
- **Drawn states.** `kit.css` also answers to `data-show="hover"`, `pressed`, and `focus`, so a still page and a frame can draw them (D-DS-109, gap 12).
- **Gate: gallery snapshots.** A committed hash for each piece and state, drawn with a fresh install's settings only (D-DS-110, D-DS-122). A changed picture is shown before against after and needs the designer's yes, named by a decision ID.
- **Gate: stale frames.** A frame whose piece markup differs from the gallery's fails. Today's are fixed by script and compared by pixel; a visible change goes to the designer.
- **In the app.** A debug-only route draws the same samples, and the screen review shoots it beside the static page (D-DS-111).
- **Screens.** The 22 screens 39c's deferral lost were to run by name. Ken deferred them with 39b1's own review, and Q-141 keeps the names.

### 39b2

Screens use the pieces, and one check holds it.

- **One check: screens use the pieces** (D-DS-136). A screen that draws its own control or box fails. The shell waits for 36 (gap 31).
- **Not built.** State coverage (D-DS-135), spec in step, page-style counts, and allow-list decisions (D-DS-136): measured, mostly noise.
- **Raw controls.** A raw `button` fails too; today's are allowed, each with its reason (D-DS-115).
- **Gaps.** One label spacing (43, D-DS-117), and the raw-size count becomes the rule (21, D-DS-118).
- **Spacing.** A page places with space tokens (D-DS-114); MOD-297 is rejected on it.
- **A token for the ring drawn inside** (MOD-301, deferred from 39b1's review): five styles write the same calc.

### 38i

Launch, plugins, and hand-over. 38i was split in three by flow area at its start (D-WF-099).

- **Story lines.** APP-01's Restore after the promise and no call before a switch, APP-07's delete confirm, APP-11's resume with two journeys or a plugin off, APP-37's receiver gone between preview and approve.
- **Test data.** The App generator, and the launch, plugin, and hand-over scenarios (DS-APP-1, DS-APP-2, DS-APP-4), as D-APP-057 says. R-APP-05 and R-APP-48 are dropped: no network watch.
- **Frames.** The resume offer and the receiver-gone state are drawn from the app before the screen run (D-APP-062).

### 38i2

Models (APP-13, APP-14): a failed check deleted and retried, the memory warning, the disk warning (D-APP-061), and own-network http to every model server, never with a key (D-APP-059). The model scenarios and stand-ins (DS-APP-5), with `app-medium` and the hand-over preview (DS-APP-4), which 38i left since `app-medium` holds the models.

### 38i3

Folders, backup, and guide links (APP-18, APP-21, APP-24): a move cut off mid-copy, a non-empty folder or a Freeorbit one offered, the backup's reconnect list and passphrase rules, and guide buttons as https or mailto, others as text, in Uplink too (D-APP-058). The spend record waits on 37a (D-APP-060). DS-APP-3, DS-APP-9, DS-APP-10.

### 38m

The App's move to kit v0.69, in one chunk, since no code cites an App check.

- **Checks.** The four `walk` rows (C-APP-62, C-APP-100, C-APP-107, C-APP-116) become proof rows under `## Proof` in the test-data README. C-APP-01, C-APP-14, and C-APP-16 leave once each has its acceptance line. D-APP-056 keeps its words.
- **Risk.** 27 stories tagged whole, at most 80 of 265 lines high (90 allowed), as in [38n](downlink.md#38n).
- **Notes.** The 34 added and changed notes leave the acceptance lines for `docs/app/story-changes.md` (D-WF-097).
- **Fixtures.** `up-02` loses APP-11. R-APP-42 holds 7 by exception (D-WF-096).
- **Stale.** APP-42 to APP-44 stay stale for chunk 36; `covered` records only the stories this chunk tagged (D-WF-095).
- **R-APP-26** is reworded in plain words through a proposed `edit` row, on the same ask page.
- **Done when** doc:check has no App test-data warning, `npx wf testdata budget app --check` passes, and `pnpm check --all` passes, with the stamp in `tools/testdata/src/app/mod.rs` set.

## History

- 2026-10-27: [architecture](../../app/architecture.md) done.
- 2026-10-29: stories done, and [frames](../../design/frames/app) accepted.
- 2026-10-30: APP-25 and APP-29 to APP-32 accepted, and the chunk 19, 19b, and 20 frames.
- 2026-10-31: the chunk 20b frames accepted.
- 2026-11-03: APP-32, APP-33, and the chunk 25 frames accepted. APP-27 split into APP-27 and APP-34 to APP-36, stories accepted, no frames, and the [release architecture](../../app/architecture.md#releases) done.
- 2026-11-04: APP-37 and `app-handover` accepted.
- 2026-11-04: chunk 19i done: the app icon, concept N, with its frames accepted.
- 2026-11-04: 19e split: 19e publishes on GitHub (APP-27), and 19j sets up the update host (APP-38). Both stories accepted, no frames.
- 2026-11-04: 19j moved to last in the build order, after Downlink's chunks.
- 2026-11-04: chunk 19e started.
- 2026-11-04: chunk 19e built and reviewed. It waits on its first real run, `v0.1.0-rc.2`.
- 2026-11-04: chunk 19e done: `v0.1.0-rc.2` signed, staged, and published as a pre-release.
- 2026-11-06: the `release` skill and `pnpm release:check` walk each release, and the notes have a template.
- 2026-11-06: `app-handover` redrawn with every row in a scrolling list, and `app-handover-sent` accepted, with an after-send line in APP-37.
- 2026-11-06: chunk 26 done: APP-37, the hand-over between plugins. 19j is next, and waits on the update host.
- 2026-11-08: chunk 35c started, Accounts and shared buttons, from Ken's review of the guide screens. Chunks 35d (shared controls) and 35e (Reaches and scenarios) follow. CS-SHARE added: shared controls live in the ui-kit.
- 2026-11-08: chunk 35c done: the Accounts screen to its frames, the ui-kit Button's sizes and pressed look with every page on it, and the controls check (CS-SHARE). 35d, shared controls, is next.
- 2026-11-08: chunk 35d started, shared controls: a day-first date field, Checkbox, Radio, OptionCard, Panel, Inset, Rows, Select menus, and PageTabs in the ui-kit.
- 2026-11-08: chunk 35d done: shared fields, choices, boxes, menus, tabs, and step numbers in the ui-kit, with every page on them; reviews deferred to 35e.
- 2026-11-08: Step 1 reopened for looks and themes: APP-39 to APP-43 added, APP-26's corners moved into the look. Chunk 36 added, waiting on Step 2 and Step 3.
- 2026-11-08: theming analysis and conventions adopted (theming.md, CS-THEME). Chunks 36a (theming prep) and 36b (whole-app structure review) added, before 35e.
- 2026-11-08: chunk 36a done: Breeze as its own look file, the token tiers in place, and the look-value check. Its code review folds into 36b, and its screen review into 35e.
- 2026-11-08: chunk 36b started, the full deep review of the whole app.
- 2026-11-08: chunk 36b done: the full deep review. Eight findings fixed in the chunk; the shared-piece and structure ones go to chunk 36c, added before 35e.
- 2026-11-08: chunk 36c done: Button's plain variant, ListGroup, and Progress, with every copy moved onto them; the long bodies split, and the request styles and three folders regrouped. 35e is next.
- 2026-11-08: chunk 35e started, Reaches and scenarios. Ken chose to reach every screen, cut into 35e (Reach steps and journey states), 35f (a stand-in model), and 35g (live and system states).
- 2026-11-08: chunk 35e done: the frame Reaches land on their states, seven new journey states, and the deep screen review in all three pictures read and accepted (127 screens, no faults). Code review deferred. 35h is next.
- 2026-11-08: chunk 35h started, a faster screen review.
- 2026-11-08: chunk 35h done: a screen review shoots on 8 apps at once on virtual displays, one session a viewport, each scenario built once; a whole deep run takes about 2.5 minutes, against 34. Code review deferred. 35f is next.
- 2026-11-08: chunk 35f started, a stand-in model. Ken chose all 15 assistant screens, DR-18 to DR-20 included; the cloud and local-model Settings screens move to 35g.
- 2026-11-08: chunk 35f done: a scripted stand-in model reaches 13 assistant screens; two panel-open faults fixed and five frames redrawn. Light code review and deep screen review run; the efficiency check added a guard that holds the screen review for the code review. 35g is next.
- 2026-11-08: chunk 35g started. Ken split it in three: 35g for missing scenarios and system states, 35i for live sign-ins, and 35j for model files. The hover tip stays unreached, and app-privacy gets a first-run scenario.
- 2026-11-08: chunk 35g done: nine scenarios reach 14 screens, with updates on a local feed. Code and screen reviews deferred. 35i is next.
- 2026-11-08: chunk 35i started. Ken chose a debug-only file store for test sign-ins, a debug-only name map for another computer, and a slow GreenMail proxy, all named in a scenario's test-env.json.
- 2026-11-08: chunk 35i done: 18 more screens reached with live sign-ins, the cloud, and another computer; 123 of 126 frames reached. Reviews deferred to 35j, where Ken wants a deep diff review. 35j is next.
- 2026-11-08: chunk 35j started. Ken chose a debug-only catalog file the stand-in serves, with a held download and a runner script that answers as llama-server.
- 2026-11-08: chunk 35j done: the two model screens reached, 125 of 126 frames. Deep diff code review with 15 findings fixed, and the deep screen review accepted. 36 is next, waiting on its Step 2 and Step 3.
- 2026-11-12: the [structure move](../../research/structure-audit.md) done, Steps 0 to 6 (D-APP-030 to D-APP-039): migrations as `.sql` per crate, `folder/mod.rs`, core in `storage/`, `plugin_host/`, and `app/`, the ui-kit by role, and the UIs by page and part.
- 2026-11-13: Test data to be redrawn with kit v0.48.0's designer, fresh, by Risk tier: chunks 38a to 38g, starting with the story check (38a).
- 2026-11-13: 38a done: the story check's answers are in the stories and decisions, and high-risk stories carry a Risk line.
- 2026-11-14: The deep review's fixes changed core: the app lock is dropped before folder listing (ERR-060), and a job stop waits once (MOD-167), in PR #141.
- 2026-11-14: 38g started: the App's first test-data folder, rules drafted blind, an overview for the designer, and five story lines and three Risk tags from its gaps (D-APP-049 to D-APP-051).
- 2026-11-14: 38g done: rules R-APP-01 to R-APP-54 accepted, Lantern out (D-APP-052), the spec refreshed and covered for 35 stories, and an App stamp; each App chunk builds its scenarios (D-APP-057).
- 2026-11-14: Build order rewritten in build order, rows cut to a line, and their scope lists moved here under Chunk notes; the order is 38h, 38j, 38i, 37a to 37d, then 36 and 19j when unblocked.
- 2026-11-15: test data tagged on kit v0.67: each check a Level, each rule a Type, plain Checks with a Setup column, and [a glossary](../../app/test-data/glossary.md); Ken reviewed all 169 rows as Fine.
- 2026-11-15: 38m added for kit v0.69: proof rows for the walks, risk on the line, and budgets (D-WF-093 to D-WF-096).
- 2026-11-15: 38m started on `testdata/app-lines-risk`.
- 2026-11-15: 38m done. Ken took every row of the review page as Fine; the 25 edited stories that were covered are recorded covered with no designer run (D-WF-095). APP-26, APP-28, and APP-38 to APP-44 have never been covered and stay stale for their chunks. G-APP-39, the split of R-APP-16, stays open.
- 2026-11-15: 38p done on `design/q-115-screen-fixes`: the deep screen review's faults fixed, its Reaches and rows corrected, and its frame-or-app pairs filed as Q-116 to Q-131.
- 2026-11-15: 38i started on `app/38i-story-check-answers` and split in three by flow area (D-WF-099); answers D-APP-058 to D-APP-062; R-APP-05 and R-APP-48 dropped.
- 2026-11-15: 38i done: resume offers the last-used journey and lists the others, turn-on and review for a plugin off or waiting, the receiver-gone test, and the App generator's first 8 scenarios. MOD-182, MOD-183, CMT-044, CMT-045 fixed; APP-01.1, APP-07.1, APP-07.4 walked; app-handover-sent's help line follows the app (D-DS-037).
- 2026-11-15: 38q done (screen fixes across App, Uplink, and Downlink): the deep run after 38i accepted but for gm-move and gm-move-check-imap (Q-134); the deep review's 12 accepted findings fixed; kit v0.85.1.
- 2026-11-15: 38i2 started on `app/38i2-model-answers`. R-APP-22 dropped, Q-073 closed at its start.
- 2026-11-15: 38i2 done. Light review, three findings fixed; screen run deferred; APP-14.2 walked; 38i3 next.
- 2026-11-15: 38i3 started on `app/38i3-folder-backup-links`. D-APP-064 to D-APP-068 settle G-APP-34 to G-APP-37 and add app-empty and app-large.
- 2026-11-15: 38i3 done. Light review, three findings fixed; deep screen run accepted with the gm-move pair left open; Q-135 raised.
- 2026-11-16: lean prune under D-WF-101 on `testdata/lean`: test-data rules with no leak or loss tie dropped, with their citations; no story or build-order change.
- 2026-11-16: one test-data dataset per flow area (D-WF-102) on `testdata/datasets`, with ruleless rows pruned; no story or build-order change.
- 2026-11-16: 37a started. APP-44's test data refreshed (fixtures ai-03 to ai-05, state `app-claude`); Ken pinned Claude Sonnet 5.5 (D-APP-069), answered G-APP-41 to G-APP-43 (D-APP-070), closed Q-067 and Q-129 (D-APP-071, D-APP-072); Assistant frames redrawn in this chunk.
- 2026-11-16: 37a's real call made by Ken: structured outputs with web search and fetch work on Sonnet 5.5, about $0.05 a task; findings in the architecture's Claude section.
- 2026-11-16: 37a frames accepted by Ken: app-settings-ai-claude redrawn (Where it runs as text, fixed model, spend estimate), app-settings-ai-claude-setup and app-confirm-claude-refused added (D-APP-072).
- 2026-11-16: 37a core built: Claude client in `crates/core/src/ai/claude/`, Connect keeping only an accepted key, spend by local month, the web task through `PluginContext::web_task` with its `claude-web` line, the stand-in's `/v1/messages`, and scenario `app-claude`. Settings UI and Claude chat still to come.
- 2026-11-16: 37a Settings UI built: Claude's group (connected, not connected with kept spend) and the Connect dialog with its refusal, all four Claude frames reached from `app-claude`. Claude chat in the panel still to come.
- 2026-11-16: 37a done: Claude chat in the panel, the review's fixes (SEC-094, SEC-095 and five more), every Assistant frame with Claude's group, and a deep screen run with 28 screens left open (Q-137).
- 2026-11-17: 37h started (D-APP-074): plan in docs/research/test-speed-plan.md.
- 2026-11-17: 37h done: tests get the stand-in Claude's guide replies at once and the app gets them at `/paced`; `pnpm test:times` added. A full warm Rust run takes 46 s from 80 s. Light review, TEST-042 fixed.
- 2026-11-17: 37i started (D-APP-074).
- 2026-11-17: 37i done: each scenario built once a run and copied, checked against its build; `gmail-move-copy-paused` on DS-GM-32 `small` (R-GM-237). A full warm Rust run takes 33 s from 46 s.
- 2026-11-17: 37j started.
- 2026-11-17: 37j done (D-APP-075): test data split into `tools/testdata-base` and a crate per plugin at `plugins/<id>/tools/testdata`; the per-change check runs dependents. A warm full Rust run takes 39 s from 33 s.
- 2026-11-17: 37l started: test binaries side by side.
- 2026-11-17: 37l done (D-APP-076): test binaries run 4 at once through `tools/check/rust-tests.mjs`, each with its own stand-in port; a warm full Rust step takes 22 to 24 s from 46 s.
- 2026-11-18: 37m added to the build order, after 37f: the first performance review's eight accepted findings, PERF-001 to PERF-008 (kit v1.0.0's performance pass, run alone over the hot paths).
- 2026-11-18: 37m widened by the second performance pass over all UI and the remaining Rust: PERF-012, PERF-013, PERF-015 to PERF-019, MOD-221, and ERR-068 (still there).
- 2026-11-18: 37m split in three (D-APP-077) and moved ahead of 37f, by Ken's pick: 37m1 main thread and commits, 37m2 Uplink jobs, 37m3 replies and change events (D-APP-080). 37m1 started.
- 2026-11-18: 37m1 done: commands on the blocking pool, writes in one transaction, progress throttled; the deep review's two new races (SEC-101, SEC-102) fixed; a paused d27-huge read stops in 7 ms from 7,540 ms.
- 2026-11-18: 37m3 started: pages refetch on core's change events from SQLite's hooks (D-APP-081), smaller replies, the chat by event.
- 2026-11-18: 37m3 done: change events from SQLite's hooks (D-APP-081) replace polling; smaller checklist and Tell replies; light review's twelve findings fixed. 37m done; 37f is next.
- 2026-11-19: 37f started: the 28 screens left open (Q-137) shot again on main after 37m, for the designer to settle each drift.
- 2026-11-19: 37f done: Ken settled each drift; eight frames redrawn, faults fixed, a deep review (lettre 0.11.24 and eight findings fixed), and a deep screen run accepting 266 screens, 40 left open (Q-140).
- 2026-11-19: 37r started: Ken chose five panels to widen by dragging and the handle's rules (D-DS-041 to D-DS-043); APP-25 gains two lines.
- 2026-11-19: 37r done: the pane handle on five panels (D-DS-041 to D-DS-044), light review's four findings fixed, the screen run deferred, APP-25.6 walked.
- 2026-11-19: Ken triaged the 51 open review findings: 48 to fix in 37p and new chunks 37t to 37x, SEC-007 and STD-015 accepted as risks, E2E-046 kept deferred.
- 2026-11-19: 37w started: MOD-214, NAME-014, MOD-051 from Ken's triage.
- 2026-11-19: 37w done: run split, the gmail alias renamed uplink, stamps and optional archive entry points on the plugin row; generated data unchanged; light review, CMT-061 fixed, MOD-237 deferred.
- 2026-11-19: 37v started and done: the watched table names pinned to core (TYPES-002), useLive's pacing in pace.ts with a test (TEST-046), the local-model files in ai/local/ (MOD-207), and the ask names (NAME-004); light review, no new findings.
- 2026-11-19: 37p started and done: chat words reach the panel in about 30 ms plus a 50 ms read gap, a masked reply fills only its new part, tool servers are asked at once; light review; screen review deferred.
- 2026-11-20: 37u started and done on `app/ui-splits`: the components the review named are split to 100 lines or under, Guides labels and the cap range come from the backend (MOD-202), and a ui-kit NoWrap replaces two .nowrap copies; light review; screen review deferred.
- 2026-11-20: 37x started and done: core holds web_fetch pages to 4,000 tokens and stops a task with OverShare before its first round; plugins send their proposal wording (D-APP-082); npm and Rust dependencies updated; light review; screen review deferred.
- 2026-11-20: deep review at 1e865405: 67 fixes verified, 4 reopened, 17 new findings; Ken accepted 21 into chunk 37y and DEP-010 as a risk.
- 2026-11-20: 37y started and done on `app/37y-deep-review-fixes`, with the IMAP lane merged in: the 21 deep-review findings fixed, and SEC-106, CMT-064 and PERF-043 from its light review; a resumed Gmail copy of 60,000 messages 1,289 s to 45 s; deep screen review, 51 screens accepted and 229 left open for 37z.
- 2026-11-20: 37z started on `app/37z-settle-open-screens`: the kit-bump review closed with no findings; `gmail-updates-downlink-added` built so gm-accounts-send reaches an added service with no guide; deep screen run of 312 screens.
- 2026-11-20: 37z done: four deep screen runs settled all 312 screens (none left open); shared faults fixed (field margin, row height D-DS-045, button sizes, panel borders), seven drifts coded to their frames and eight kept for 38r's redraws; deep review at 7d4857a8, 22 findings accepted into 38s and 4 deferred.
- 2026-11-21: 38t started on `app/data-model-reset`: schemas reset before release to the 2026-11-21 data standards (D-APP-084 to D-APP-086), core first.
- 2026-11-21: 38t done: app.sqlite reset to one 0001-schema.sql of 18 STRICT tables (docs/app/data-model.md); inline SQL plus the `sql schema` check (D-APP-087, D-APP-088); light review fixed PERF-049 and PERF-050, deferred PERF-048 to 38v.
- 2026-11-21: 38w started on `app/core-store-modules`: core's SQL into one store module per data-model part (D-APP-087, D-APP-089).
- 2026-11-21: 38w done: core's SQL in five store modules in storage/ (D-APP-091), one error type and one owner rule; 1 s busy timeout (PERF-054); open_file removed (MOD-261); light review fixed MOD-263 to MOD-265 and TEST-052.
- 2026-11-22: 38y started on `design/38y-design-system-spec`: the design system audited beside Atlas NX's ([audit](../../research/design-system-audit.md)); D-DS-063 to D-DS-065; 38z, 39a, and 39b added before 36.
- 2026-11-22: 38y done: each ui-kit piece, its states, and the spacing written down as they are, with 40 gaps for 38z to 39b and a brand page; no code changed, review deferred.
- 2026-11-22: 38z started on `design/38z-state-gaps`, on top of 38y's branch: ten gates agreed (D-DS-066) and written into the notes of 38z, 39a, and 39b; the designer's open items go on one ask page.
- 2026-11-22: 38z: Ken answered the 12 open design items on one ask page (D-DS-067 to D-DS-078): Placeholder, the mixed tick box, a thin scrollbar, Menu, Table and History into the ui-kit, and the brand's icon rules, word list, and line. Specs written; none built yet.
- 2026-11-22: 38z: every raw size in a ui-kit piece is now a token of the same value; `design:looks` also fails a raw size in a piece, a page's raw sizes rising, and an undefined token; the design-system skill and its edit hook added (D-DS-066). The state rules are on an ask page.
- 2026-11-22: 38z: the state rules agreed on an ask page (D-DS-079 to D-DS-085) and built in every ui-kit piece, the shell, and frame.css: hover, pressed, one focus ring, one selection, disabled with no fade, refused, a busy button, a mixed tick box, and motion; 50 frames re-rendered; gaps 1 to 9, 13, and 35 closed.
- 2026-11-22: 38z split at its end: the new pieces and the remaining tokens go to 38z2, next after 38z (Ken).
- 2026-11-22: 38z done: sizes, gates, and states built; light review with MOD-280 and CMT-074 fixed and MOD-281 left to 39a; the deep screen review of 322 screens deferred by Ken, with app-settings and gm-move-connect read by hand and matching their frames in the changed states.
- 2026-11-22: 38z2 started on `design/38z2-new-pieces`, ahead of 38x at Ken's choice.
- 2026-11-22: 38z2 done: Menu, the thin scrollbar, Table, Link, Tooltip, Placeholder, and the remaining tokens; four chunk-start answers (D-DS-086 to D-DS-089); light review fixed UI-024 and PERF-061; the deep screen run, deferred at 38z, compared with a pre-38z baseline (no screen changed over 1.2%), the scrollbar's cost kept by Ken (D-DS-090), 310 screens accepted and 5 left to 38x.
- 2026-11-22: 39c added, between 39a and 39b: the pages that draw their own empty and loading lines move to Placeholder, frames first (Ken).
- 2026-11-22: 39a's Step 3 started on `design/39a-one-set-of-styles`.
- 2026-11-22: 39a's Step 3 done: a proof built the ui-kit's styles into one stylesheet with installed tools, and plain HTML drew 19 controls from it with 652 of about 300,000 pixels differing, all existing drift. Ken chose the built stylesheet (D-DS-092) and layout-only inline styles in frames (D-DS-091). 39a split into 39a1 to 39a3. The 39a note's heading, lost when 38z2's note was added, is back.
- 2026-11-22: 39a1 started on `design/39a1-build-kit-css`.
- 2026-11-22: 39a1 done: `pnpm design:kit` and `pnpm design:pieces` write kit.css and pieces.html from the ui-kit, checked in `pnpm check`; the sample page was the first real render of Placeholder and the busy progress bar; light review fixed MOD-285, MOD-286, and TEST-055; screens deferred to 39a2.
- 2026-11-22: 39a2 started on `design/39a2-move-frames`, on top of 39a1's branch.
- 2026-11-22: 39a2 built: the migration script moved 30 piece families in all 160 frames onto `kit.css`, and 131 rules left `frame.css`, with no picture changed by the deletion. Every frame's picture changed where it took the app's drawing; the designer's acceptance and the deep screen run are still to do.
- 2026-11-22: Ken accepted the moved frames on ten before-and-after pairs, one for each kind of change (ask page `39a2-frame-samples`).
- 2026-11-22: 39a2 done: deep review since f57a703f with no security finding, seven new low ones (CMT-076 fixed, six deferred), and MOD-283 and NAME-022 finished; the app's screens shot before and after the icon-rule change were the same in 491 of 492 pictures, the other a different tab selected, so Ken accepted the 322 screens due on pixels.
- 2026-11-22: 39a3 started on `design/39a3-frame-check`. Ken split it: 39a4 takes the app-side cleanups and 39a5 the page styles (D-DS-093), and style-block look values are counted, not failed (D-DS-094).
- 2026-11-22: 39a3 built: `pnpm design:frames` is in `pnpm check`; 103 first findings fixed, so no frame has an unknown class or an inline look value, and 65 frames' style-block counts are held in `frame-allow.json`. Menus, option cards, and the first-run header moved to their pieces; 47 pictures changed.
- 2026-11-22: Ken accepted the 47 changed frames on seven before-and-after pairs (ask page `39a3-frame-samples`).
- 2026-11-22: 39a3 done: light review with MOD-291 fixed (`--update` refuses a count that rose) and MOD-283 and NAME-022 verified; Ken accepted the 322 screens due, no app code having changed.
- 2026-11-22: 39a4 started on `design/39a4-one-drawing`. Ken chose one `--rows-*` token set for framed rows (D-DS-095), and a check for the breakpoint with no new tool (D-DS-096).
- 2026-11-22: 39a4 built: OverviewBlock on GroupBox, ListGroup and InfoList on Box's rows, Reply on Table, three system tips on Tooltip, a breakpoint check, shared fade and rise, and GuideTabs' buttons on Button. A pixel comparison of the app against a baseline caught Add a task and a reply's table in body text, both fixed; 44 screens and 44 frames changed. Ken accepted them on five pairs (ask page `39a4-samples`).
- 2026-11-22: 39a4 done: light review since 0e1a311a with DEP-025 fixed (`url` to 2.5.9, RUSTSEC-2026-0592) and MOD-292 fixed (the breakpoint check fails the range form); the full check passes.
- 2026-11-22: 39a5 started on `design/39a5-page-styles`. Ken chose area prefixes for page classes (D-DS-097), to redraw all 65 frames now (D-DS-098), and to run the families in parallel worktrees.
- 2026-11-22: 39a5 built: `pages.css` builds from 34 page style files and every frame links it; six agents redrew the Uplink families (guides 19, move 14, assistant 9, prepare 7, finish 6, accounts 5) in their own worktrees, and the app family of 5 was done here. No style block holds a look value; 33 more unused rules left `frame.css`. Left for 39a6: page parts in frames that had no style block (gap 44).
- 2026-11-22: Ken accepted the redrawn frames on 14 before-and-after pairs, each as the app draws it (ask page `39a5-samples`).
- 2026-11-22: 39a5 done: light review with no new finding (DEP-025 finished in the fuzz lockfile); three blind readers compared 61 app screens with their redrawn frames, 33 the same and the rest mostly data or state. Seven Guides frames gained the help strip the app shows, and gm-move lost a line the app does not; all 322 screens are accepted. UI-025 and MOD-293, app faults the redraw exposed, are deferred.
- 2026-11-22: 39a6 started on `design/39a6-page-parts`.
- 2026-11-22: 39a6 built: four agents redrew 48 frames in worktrees (Downlink wait 9 and ask 13, Uplink checklist 14, Prepare and assistant 12). `frame.css` now draws no piece and no page part, at 12.7 KB from 43 KB before 39a2. A duplicate panel rule in it, which cancelled the inner panel's padding, is gone, and six page rules that color an icon by `svg` also match a frame's icon span.
- 2026-11-22: Ken accepted the redrawn frames on 14 before-and-after pairs (ask page `39a6-samples`), and pinned Add a task in gm-accounts: a grey box. 15 frames still wrote it as a bare button, from before 39a4 made it a text Button; they now write the Button's classes.
- 2026-11-22: 39a6 done: deep review since 39a1 with no security or performance finding and eight structure ones, six fixed and MOD-294 (the refused mark drawn six times) and MOD-295 deferred; the frame check now fails any look value in a style block (D-DS-099). Three blind readers compared 61 screens with their frames, 34 the same and the rest state, data, or wording the frames keep; two timeline frames gained the late mark the app shows. All 322 screens are accepted.
- 2026-11-22: 39c started on `design/39c-placeholder`. The code has 23 panes to move, not about 17, and one had a frame. Ken took every recommendation on the start page (`39c-start`): the 23 only, a new frame for each, RefusedLine, Try again, and a 0ms wait in frames (D-DS-100 to D-DS-104). Blank loading panes became gap 45, and Q-120, Q-125, Q-126, Q-127, and Q-132 stay parked, since 39c changes none of what they ask.
- 2026-11-22: 39c's Step 2 drawn: RefusedLine in the ui-kit and on the pieces page, 22 new frames, the checklist search and seven refused-line frames redrawn. The 14 new frames a scenario can open were shot in the app before any page changed. They showed two drifts: two error lines for an unknown plugin, and no Add a service on an empty checklist (GM-32.1).
- 2026-11-22: Ken accepted 39c's 27 changed or new frames (ask page `39c-frames`). The six copies of the refused mark are gone: the pages draw RefusedLine, and the seven screens that show it were shot again.
- 2026-11-22: Ken accepted the words and both drift fixes (`39c-words`, D-DS-105, D-DS-106). The 23 places draw Placeholder and gap 11 is closed. The states no scenario reaches were forced in the app with a stubbed command: loading, failed, and Try again on Move, Finish, Tell, launch, hand-over, and the ship list in a developer build.
- 2026-11-22: 39c's light review: nothing new in security or performance. Six findings triaged: UI-028, UI-029, MOD-298 (LoadFailed, and `reload` from useLive), and ARCH-013 fixed, MOD-297 deferred to 39b, UI-030 rejected. MOD-294 is fixed.
- 2026-11-22: 39c done: gap 11 closed, with 182 frames. Ken deferred the chunk-end screen review (`screens-run`), so the 344 screens it reaches through shared code stay due for the next run, 39b's at the earliest. The changed screens a scenario opens were compared with their frames by the main session while building, not by blind readers, and none is accepted.
- 2026-11-22: 39b started on `design/39b-gallery-gates` on Ken's word, after 39c merged (PR 267). A correction to 39c's line above: 322 screens stayed due after the merge, not 344. The 22 new ones have no mark, so they count from `origin/main` and fell off the list when it moved; 39b runs them by name.
- 2026-11-23: 39b split at its start (`39b-start`): 39b1 the gallery, snapshots, and stale frames, 39b2 the other gates (D-DS-107 to D-DS-121). Ken took every recommendation and left the snapshot looks to the agent, which took nine. Test data for APP-26 and APP-39 to APP-43 waits for 36's start. At Ken's word the kit fault behind the lost screens went to the kit's session.
- 2026-11-23: Ken set the snapshots to a fresh install's settings only, replacing the agent's nine looks: combinations on every `pnpm check` are too granular and cost too much (D-DS-122). 39b1's build is paused at Ken's word.
- 2026-11-23: 39b1 resumed at Ken's word. Built: the gallery (313 samples on 34 sheets) as a page, frames, and a debug-only screen; the stale-frame check, which catches both of 39a's misses; and the picture check, about 4 s. 212 markup faults were fixed with no pixel moved, and 68 frames redrawn from the app's markup wait on Ken.
- 2026-11-23: Ken took all seven on ask page `39b1-verdicts`: the redrawn frames (D-DS-123), three focus rings drawn inside (D-DS-124), checked in the app, and the pictures as the first baseline (D-DS-125).
- 2026-11-23: 39b1's light code review found nothing for security or performance. Ken accepted MOD-299 and TEST-056, both fixed with a test that fails without the fix, rejected MOD-300, and deferred MOD-301, the inset ring token, to 39b2.
- 2026-11-23: Ken deferred 39b1's screen review (ask page `screens-run`), so no screen was shot. The screens never accepted, 39c's 22 and the gallery's 34, leave the due list at the merge (the kit fault in the troubleshooting log); whether they run by name, as `39b-start` said for the 22, is asked of Ken.
- 2026-11-23: 39b1 done: Ken deferred the 56 never-accepted screens too, kept by name in Q-141. Next is 39b2.
- 2026-11-23: 39b1 merged as PR 268 (main `e168db78`) on Ken's yes. 39b2 started on `design/39b2-gates`.
- 2026-11-23: Ken answered `39b2-start`: ten as recommended (D-DS-126 to 134), and no check of each state: screens must use the pieces (D-DS-135). The ten are applied. The fixes exposed a position-dependent hash in 39b1's picture check, fixed with a test; the baseline was shot again from main's screens.
- 2026-11-23: Ken picked the one check on `39b2-check` (D-DS-136), built in the controls step: 40 boxes and eight raw controls allowed as they were. Replayed over 40 merges it stops two hand-drawn boxes. The page had said three: the third was a misreading of selectors sharing a rule, fixed with a test.
- 2026-11-23: 39b2's deep review found 27 and confirmed 13 fixes. Ken had six fixed here, took SEC-111's risk, retired DEP-003 and DEP-018, deferred nine, and put the rest in two new Uplink chunks before 36: 39d (Tell and Accounts tell the truth), then 39e (long lists, timed).
- 2026-11-23: 39b2 done. Ken deferred its screen review, and with it the 57 never-accepted screens, kept by name in Q-141. 39d is next.
- 2026-11-25: 39f, 39g1 and 39g2 added ahead of 36 at Ken's ask, from the resume setting (D-APP-092) and a list and table inventory (D-DS-140 to D-DS-146). Ken accepted mockups of every changed screen before anything is built.
- 2026-11-25: 39f started. The APP-11 test data now has the launch setting and four states; Ken added APP-11.8 and closed Q-138 by redrawing the Settings frames to the app (D-APP-093).
- 2026-11-25: 39f done. Light review: MOD-314 fixed. Ken took 39f's 11 screens by name and left the deep backlog for a later deep run. 39g1 is next.
- 2026-11-25: 39g1 started. No story or test data changed; Ken kept Q-120 open, since the chunk only restyles the Takeout files table.
- 2026-11-25: 39g1 done. Deep review cleared three light runs; Ken took 39g1's 13 screens by name. PERF-079 (groups build every row) and UI-035 (Scan's second box) go to 39g2, which is next.
- 2026-11-25: 39g2 split into 39g2a (grouped lists, PERF-079) and 39g2b (every other list) at Ken's ask; 39g2a started. APP-43's test data drawn for chunk 36, with Ken's answers in D-APP-094.
- 2026-11-25: 39g2a done. Light review: PERF-079 fixed (one windowed list); Ken took a deep screen run: 269 accepted, 95 older drifts in Q-145, the Box row height to 39g2b. 39g2b is next.
- 2026-11-26: 39g2b started. Chunk 36's other five stories got their test data (39g2a's start had refreshed only APP-43); Ken answered its nine questions as recommended (D-APP-095).
- 2026-11-26: 39g2b done. Light review: MOD-321, NAME-028, CMT-083 fixed. Deep screen run: 280 accepted, 88 in Q-145, which goes to the new chunk 39h at Ken's ask.
- 2026-11-26: 39h started. No story is stale; Ken chose to see all 88 screens on compare pages before any fix, moved Q-139 under 39h, and put the efficiency check after it.
- 2026-11-26: 39h done. Ken settled all 88 held screens; Reaches and test data fixed, 11 frames redrawn, five app fixes. Deep review: four fixed, seven deferred. 39i (frames on ListDetail) is next.
- 2026-11-26: 39i started at Ken's ask, after weighing a drop: 28 frames move to ListDetail (the Requests ones by their wrapper, the checklist and catalog ones from the live markup); the five dialog frames keep their plain page behind the dim.
- 2026-11-26: 39i done. 28 frames on ListDetail; light review, CMT-085 fixed; the 28 screens accepted. 36 is next.
- 2026-11-26: CH-43 Icon colors added, on Ken's word: colors for the row icons in the Breeze way; its research is in research/icon-colors.md.
- 2026-11-26: CH-43's colors chosen: option A, Breeze meaning, with a tooltip on every icon (D-DS-153).
- 2026-11-26: CH-43 widened on Ken's word to the whole icon set: inventoried in design/icons.md and locked (D-DS-154 to D-DS-158), renamed Icon set and colors.
- 2026-11-26: CH-43 split on Ken's word (D-WF-104): CH-43 Icon colors and Suggested keeps the tones, the lightbulb, and the inventory, and starts chunk end; CH-44 Icon set lock takes the map's new marks, the labelled mark, and the check.
- 2026-11-26: CH-43 done: tones, Suggested's lightbulb, and the icon inventory; light review with MOD-328 fixed and MOD-327 to CH-44; screen review deferred by Ken.
- 2026-11-26: CH-44 started on `design/ch-44-icon-set-lock`: the check on stated terms (D-DS-160), row marks read with their row (D-DS-161); Q-127 stays open.
- 2026-11-26: CH-44 done: the locked set held by pnpm design:icons, the labelled mark, SuggestedMark, and backup on its own icon; deep review (six fixed, PERF-083 to 36, MOD-329 to CH-40) and deep screen run (36 older differences left to Q-149).
