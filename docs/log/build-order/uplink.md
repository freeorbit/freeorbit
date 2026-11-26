# Uplink build order

Why the Uplink area's chunks come in this order, its map, and its History. The status tables are in [build-order.md](../build-order.md). Read the order and the map whole. History is a log: add a dated line at its end, and find an entry with `pnpm doc:find <date>` rather than reading it whole.

## Why this order

the scan and the checklist need only the archive, so they come before moving mail, which also needs the new mailbox, IMAP, and TLS. The advanced IMAP door comes after the move because it reuses the move's client.

The importance order comes in three chunks. CH-40, the score and categories, needs only the scan's own facts, so it comes first. CH-41 changes how rows are kept, and stands alone. CH-42 sends names to Claude, so it is an opt-in extra and comes last, on top of CH-40's score and marks.

## Map

```mermaid
flowchart TD
  c5[5 App: journey state and plugin overview] --> c7[7 Choose a provider]
  c5 --> c8[8 Takeout archive and jobs]
  c6[6 App: settings basics] --> c8
  c8 --> c9[9 Scan]
  c9 --> c10[10 Categories and order]
  c10 --> c11[11 Checklist status]
  c11 --> c12[12 Service guide]
  c7 --> c13[13 New mailbox setup]
  c13 --> c14[14 Move mail, contacts, calendar]
  c8 --> c14
  c14 --> c15[15 Forwarding and filters]
  c11 --> c16[16 Notify contacts]
  c13 --> c16
  c12 --> c17[17 Monitor and retire]
  c14 --> c17
  c6 --> c18[18 Advanced doors]
  c14 --> c18
  c17 --> c20[20 App: AI setting and local runner]
  c20 --> c20b[20b App: model download]
  c20 --> c20c[20c App: panel and plugin helper]
  c20b --> c20c
  c20c --> c20d[20d Gmail questions and drafts]
  c20c --> c20e[20e Guide proposals]
  c20c --> c20f[20f App: cloud models]
  c12 --> c22[22 Catalog tool]
  c10 --> c40[CH-40 Importance score]
  c10 --> c41[CH-41 One row per company]
  c40 --> c42[CH-42 Suggest categories]
  c20f --> c42
```

## Chunk notes

What a chunk row in the build order holds, in full.

### Importance score (CH-40)

The importance order with AI off, from [service-importance.md](../../research/service-importance.md): GM-14, GM-15, and GM-36.

- **Starts with** the frames for the category's source, the reasons on a row, and the ticks by score.
- **Done when** the checklist and Find new go by the score, and each row says where its category came from.

### One row per company (CH-41)

One row per company: GM-43.

- **Starts with** the data model for a merge and a split, since nothing I set may be lost.
- **Done when** two rows that share a name and a domain label show as one, and a split gives each part what I set.

### Suggest categories (CH-42)

Suggest categories with Claude: GM-42, after CH-40.

- **Starts with** Q-146: Claude on a button, the local model, or after each scan.
- **Done when** a run marks each suggestion, never changes a category I set, and its account answer moves the score.

### 38l

Uplink's tests cite acceptance lines: the steps of [38k](downlink.md#38k) with area `uplink`. Measured 2026-11-15: 86 check IDs cited on 77 lines in 26 code files, most under `tools/testdata/src/uplink/`, and 98 check rows in 11 spec files, 12 of them `walk`.

- **Starts with** Downlink's measure from 38k: how many checks mapped to no line, and how many lines stayed unproven.
- **Files.** Six `checks.md` (`assess`, `assistant`, `discover`, `notify`, `provider`, `updates`), `forwarding.md`, `move/mail.md`, `move/contacts.md`, `retire/choice.md`, `retire/watch.md`.
- **Done when** no code or spec names a `C-GM-` ID, and `npx wf testdata trace --chunk 38j` and `37b` show proven lines: 90 and 19 of the cited checks are theirs.

### 38o

Uplink's risk, budgets, and Types: the steps of [38n](downlink.md#38n).

- **Risk.** 19 stories tagged whole, at most 108 of 361 lines high (122 allowed). GM-20 holds 5 fixtures, GM-07 and GM-23 hold 4.
- **Fixtures.** `asst-save-quit` and `rm-warn-marks` lose GM-31 and GM-11.
- **Notes.** The 104 added and changed notes leave the acceptance lines for `docs/plugins/uplink/story-changes.md`, as Downlink's did in 38n (D-WF-097); about ten sit mid-line or name no decision and are moved by hand.
- **Types.** 147 rows in 13 rules tables; 87 warn today.
- **Then** set `testdata.untagged` to `"fail"` in `.workflow/config.json`, once no plugin has an untyped rule.
- `testdata.chunkChecks` is `"fail"` since 2026-11-15, after 38h2 ended with nothing proven by nothing. With kit v0.76.0 the chunk end holds only high-risk lines and product, safety, and untyped rules.

### 38j

Assess and Discover. 38j was split in three by flow area at its start, 2026-11-15. Each item says what the app should do, and where the audit found the code.

- **Assess.**
  - The summary names the parts it read (GM-01.8): today a count and the first part's name, `ui/src/text/format.ts`, `takeout/mod.rs`.
  - A typed app password loses all white space, and nothing left is refused before connecting (GM-26.9, GM-26.10): `imap.rs` passes it unchanged.
- **Scan.** All in `services/scan/organizations.rs` and `mail/headers.rs`.
  - A service's catalog domains are one row (D-GM-105).
  - An IDN and its A-label are one row.
  - List-Post alone is a list header, and Cc is read as who I wrote to.
  - Mail I sent to myself makes no row (GM-13.4).
  - A future Date adds no year, judged in my zone, and years are read in my zone, not the sender's (GM-13.12, GM-13.13, R-GM-67).
    - The backend has no zone or today now: `parse_date` keeps the day as written. A Date becomes an instant, then a day in my zone, in one place, with the `jiff` library reading the system zone (D-GM-106). Tests name Australia/Sydney.
    - Add `jiff` to the workspace dependencies and run the deps scans; say so in the pull request.
  - Added rows come last in their category, by my order, then name (GM-15).
- **Each fix moves its pinning test:** the `GAPS` rows in `organizations.rs`, and `APP_GAPS` and `ADDED_GAPS` in `plugins/uplink/tools/testdata/src/discover/tests.rs`.
- **Held at the chunk end.** GM-01.5, GM-01.9, GM-01.11, GM-13.1, GM-13.5, GM-13.12, GM-26.2, GM-26.6, GM-26.7, R-GM-20, R-GM-28, and R-GM-179. A test already shows GM-01.9; GM-13.5, GM-26.2, R-GM-20, and R-GM-28 have none.

### 38j2

Move, Forwarding, and Tell.

- **Provider and Move.**
  - After a re-pick, an IMAP copy's note names where it went, such as "Copied to Fastmail" (GM-04.7): `moving/view.rs` uses the current pick.
  - A turned-away message is tried again on Retry (GM-07.10): a Copied folder is never queued again, `moving/copy/mod.rs`.
  - Two messages sharing a Message-ID both copy: the second is counted and lost, `moving/copy/run.rs`.
  - Folder names go in modified UTF-7 (RFC 3501 5.1.3): `imap.rs` sends them raw, and the test helper leaves `Receipts ✓` out (troubleshooting).
  - Move's Copied status is the frame's green check: `Copy.tsx` uses the accent colour, and the kit's `Status` has the state.
- **Forwarding.** A filter's size rule shows in its row (`takeout/filters.rs`); on the IMAP door, Filters says filters come with a Takeout archive (GM-12.6).
- **Tell.**
  - My own card is left out, and the list says why its count differs from the archive's (GM-19.5).
  - On the IMAP door, Tell says contacts come with a Takeout archive (GM-19.6).
  - A blank or blanks-only subject or body is refused with the reason (GM-20.8, GM-20.9): `tell.rs` checks neither.
- **Held at the chunk end.** GM-07.4, GM-07.11, GM-19.5, GM-19.7, GM-20.7, GM-20.11, and R-GM-216. No test covers SMTP's TLS, and none shows R-GM-216.

### 38j3

Accounts, Monitor, Retire, and the assistant.

- **Unsubscribe.** The newest mail is picked by instant, not by day, and its date shows in my zone; a link off the service's site is offered and marked with the assistant's mark, not dropped (GM-16.17, D-GM-110): `organizations.rs` `own_link`, `mail/headers.rs` `parse_date`.
- **Assistant.** The row the assistant is shown holds its name, category, and kinds, never counts or years (GM-28.5): `assistant.rs` adds status, count, earliest, and latest.
- **Monitor.** Google's own mail, google.com and its subdomains, is never proposed (GM-21.10, GM-21.12): `finish/watch.rs`.
- **Retire.** Delete warns when forwarding is on or Move is not checked, and says removing Gmail needs a non-Gmail sign-in (GM-23.10, GM-23.11); the backup and retire days come from the app's today, not the clock: `finish/mod.rs`, `FinishRetire.tsx`.
- **Answers at the start.** The Delete dialog's frame is redrawn with GM-23.10's warnings before the code (D-GM-114). The app follows the frames for the open guide's Edit guide (D-GM-116) and the checklist head (D-GM-109). Frames are redrawn to the app for the assistant's look (D-GM-111) and Retire's strip (D-GM-113). Q-106 waits, untied.
- **Held at the chunk end.** GM-16.9, GM-21.12, GM-23.2, GM-23.3, GM-23.9, GM-23.10, GM-29.7, GM-29.16, R-GM-54, R-GM-149, and R-GM-197. Tests already show GM-16.9 and GM-29.7; GM-29.16 waits on Claude, parked until 37a.

## History

- 2026-10-29: stories accepted, and [architecture](../../plugins/uplink/architecture.md) done.
- 2026-10-30: [frames](../../design/frames/uplink) accepted.
- 2026-11-01: the chunk 20d and 20e frames accepted.
- 2026-11-02: the [test-data spec](../../plugins/uplink/test-data/README.md) accepted.
- 2026-11-03: GM-29 and `gm-ai-tool-ask` accepted.
- 2026-11-04: GM-33 and `gm-accounts-send` accepted.
- 2026-11-05: test data refreshed for GM-24 and GM-26 before the first Uplink E2E run. Every journey has its `Starts from:` states and every fixture its Reach, each scenario names its state, and `gmail-notify-ready` and `gmail-imap-copied` were added. The DS-GM-14 `rotated` server mode and the `imap-folder-count-changed` server step are not built yet.
- 2026-11-06: the first E2E run's findings E2E-022 to E2E-045 and E2E-047 fixed or settled. GM-01, GM-13, and APP-30 changed. The test-data refresh for E2E-048 to E2E-051 and GM-33 is drafted and waits for Ken.
- 2026-11-06: test data refreshed for GM-01, GM-13, GM-33, and E2E-048 to E2E-051, and its rules accepted. DS-GM-19's and DS-GM-20's shipped-guide lines moved to unit tests. A contact's preferred email is the one told (GM-20). Five fixtures added. DS-GM-21's Downlink states wait for chunk 26, and the DS-GM-09 provider move waits on a question.
- 2026-11-06: E2E-050 fixed. DS-GM-09's Monitor and finished states are at Fastmail, with a GreenMail watch mailbox that `greenmail start` fills, and a Proton variant.
- 2026-11-06: chunk 26 done: GM-33, Send to Downlink. Every Uplink chunk is built.
- 2026-11-06: guide tasks. APP-24, GM-16, GM-27, GM-29, and GM-31 changed for task tabs, and GM-34 added for the suggested task. Chunk 34 added. The frames are next.
- 2026-11-07: task tab frames accepted: gm-accounts, gm-accounts-no-guide, the new gm-accounts-task-gap, gm-accounts-own-guide, gm-accounts-edit-guide, and gm-accounts-ai-find.
- 2026-11-07: chunk 34 started. Ken split the catalog tool off as 34b, carried the shipped sections over as Change email, accepted the test-data refresh and its 13 rules, and let Find run on a task the user added.
- 2026-11-07: chunk 34 done: task tabs, the suggested task, own tasks, per-tab own guides, Find, and export, on service files that hold tasks. Light review fixed six findings; the deep screen review read 36 screens and four Accounts frames were redrawn for the tabs. Chunk 34b, the catalog tool, is next.
- 2026-11-07: chunk 34b started, the catalog tool asking for every task.
- 2026-11-07: chunk 34b done: four tasks per response, the suggested task, the help page, and the category from the mail kinds, at rules 2. The real batch passed GitHub, accepted with Change email suggested; Chase stays queued. Review deferred.
- 2026-11-07: chunk 35 started, category-first guides. GM-15 and GM-16 changed for the list order by mail and the Unsubscribe link from the user's own mail; chunk 35b, the catalog tool by category, added after it.
- 2026-11-07: chunk 35 done: the list ordered by mail within a category, and the Unsubscribe tab's link from the user's own mail, kept on this computer. The deep review's security findings were fixed in the chunk, and its structure findings with them. Chunk 35b, the catalog tool by category, is next.
- 2026-11-07: chunk 35b started, the catalog tool by category. Ken chose a file and no guide for newsletters, a re-scan then Haiku for categories, and rules 3 to rewrite the shipped guides.
- 2026-11-07: chunk 35b done: categories first, the queue by importance, only the tasks each category gets, and a newsletter as a draft with no guide. A re-scan keeps the ticks. The real run passed 10 of 20 guides; the rest of the drafts wait in Review. Review deferred.
- 2026-11-08: chunk 35c started, Accounts and shared buttons, from Ken's review of the guide screens. Chunks 35d (shared controls) and 35e (Reaches and scenarios) follow. CS-SHARE added: shared controls live in the ui-kit.
- 2026-11-08: chunk 35c done: the Accounts screen to its frames, the ui-kit Button's sizes and pressed look with every page on it, and the controls check (CS-SHARE). 35d, shared controls, is next.
- 2026-11-08: chunk 35d started, shared controls: a day-first date field, Checkbox, Radio, OptionCard, Panel, Inset, Rows, Select menus, and PageTabs in the ui-kit.
- 2026-11-08: chunk 35d done: shared fields, choices, boxes, menus, tabs, and step numbers in the ui-kit, with every page on them; reviews deferred to 35e.
- 2026-11-13: Uplink went back to Step 1 for the Guides tab (GM-35 to GM-41, APP-44), which moves the catalog tool into the plugin with Claude. Ken agreed the stories and flows; frames started. Chunk 37 added, waiting on Step 3.
- 2026-11-13: Guides tab frames done: 13 in Uplink and 2 for Claude in Settings, accepted by Ken (D-GM-070). Step 3 is next.
- 2026-11-13: Guides tab Step 3 done: Claude in core as a fixed web task, one request per service, fetch limited to the service's domains, and chunks 37a to 37d (D-GM-071 to D-GM-077, D-APP-042).
- 2026-11-13: Test data to be redrawn with kit v0.48.0's designer, fresh, by Risk tier: chunks 38a to 38g, starting with the story check (38a).
- 2026-11-13: 38a done: the story check's answers are in the stories and decisions, and high-risk stories carry a Risk line.
- 2026-11-13: 38b done: Uplink's shared rules drawn fresh as R-GM-19 to R-GM-66, accepted by category (D-GM-086). 38c is next.
- 2026-11-13: 38c done: the guides, assistant, and Guides tab test data drawn fresh, and DS-GM-23 and DS-GM-24 built beside the old data. 38c2 moves everything over; 38j builds two gaps the data found.
- 2026-11-13: 38c2 done: guides and assistant screens and tests on DS-GM-23 and DS-GM-24, the old datasets retired, Q-105 to Q-107 for 38j. 38d is next.
- 2026-11-13: 38d done: Assess, the IMAP door, and Discover test data drawn fresh, and DS-GM-27 to DS-GM-29 built beside the old data. 38d2 is next.
- 2026-11-13: 38d2 done: Assess, IMAP, and Discover screens and tests on DS-GM-27 to DS-GM-29, the old variants retired. 38e is next.
- 2026-11-13: 38e done: provider, move, forwarding, notify, retire, and the shared spec drawn fresh, and DS-GM-30 to DS-GM-39 built beside the old data, with a DS-GM-39 mail stand-in that needs no Podman. 38e2 is next.
- 2026-11-13: 38e2 done: every Uplink screen and test on the new data, and the old datasets retired. 38e3 matches the moved screens' states to their frames.
- 2026-11-13: 38e3 done: the moved screens open on the states their frames draw; two frames redrawn to what the app does (D-GM-100). Uplink's test-data redo is finished; 38f, Downlink, is next.
- 2026-11-14: The deep review of the test-data redo found 12 issues, all fixed in PR #141: the Overview takes Move's wording from the Move page (MOD-165), and the shell states that need Uplink's data moved into Uplink's test data (ARCH-010).
- 2026-11-14: Build order rewritten in build order, rows cut to a line, and their scope lists moved here under Chunk notes; the order is 38h, 38j, 38i, 37a to 37d, then 36 and 19j when unblocked.
- 2026-11-15: 38l added before the next chunk: the test data's Levels and Types on kit v0.68, as App's were in #167.
- 2026-11-15: 38l rewritten for kit v0.69, since tag mode is gone: tests cite acceptance lines. 38o added for risk on the line, budgets, and Types (D-WF-093 to D-WF-096).
- 2026-11-15: 38l started on `testdata/uplink-cite-lines`.
- 2026-11-15: 38l done. The re-cite proves 60 of 38j's 181 lines, with 6 more on the sign-off page and 115 proven by nothing; 37b has 83 of 98 unproven. Review deferred.
- 2026-11-15: 38o started on `testdata/uplink-risk-types`.
- 2026-11-15: 38o done. Ken took every row of the review page as Fine; the 31 edited stories are recorded covered with no designer run (D-WF-095), and `testdata.untagged` is `fail`.
- 2026-11-15: in 38o, the 108 added and changed notes left the acceptance lines for [story-changes.md](../../plugins/uplink/story-changes.md) (D-WF-097), and each step's "finishes with AI off" line is proven by R-GM-27 in the proof table. 38j has 108 lines and rules proven by nothing, where 131 were.
- 2026-11-15: the chunk gate is on: `testdata.chunkChecks` is `"fail"`, and under kit v0.76.0 it holds high-risk lines and owner rules only. 38j starts with 30 held (23 lines, 7 rules) and 78 low-risk lines counted.
- 2026-11-15: 38j started on `uplink/story-check-answers`, and split in three by flow area, as Ken chose: 38j Assess and Discover, 38j2 Move, Forwarding, and Tell, 38j3 Accounts, Monitor, and Retire. An audit found 7 of its 32 items already built; Q-105 is answered (D-GM-105).
- 2026-11-15: 38j done: scan rows by organization (D-GM-105), days in my zone with jiff (D-GM-106), added rows last, parts named, and blank app passwords refused. `GAPS`, `APP_GAPS`, and `ADDED_GAPS` are gone. The gate holds nothing; GM-26.2 walked by Ken. 38j2 is next.
- 2026-11-15: 38p done on `design/q-115-screen-fixes`: the deep screen review's faults fixed, its Reaches and rows corrected, and its frame-or-app pairs filed as Q-116 to Q-131.
- 2026-11-15: 38j2 started on `uplink/38j2-move-forward-tell`. Ken kept the app over its Move frames (D-GM-107), and the frames are redrawn; Q-118's folder table waits as Q-132.
- 2026-11-15: 38j2 done: folder names in modified UTF-7, the re-pick note, turned-away retry, the size rule, the IMAP-door notes, and Tell's own card, count line, and blank refusal. MOD-172 fixed; the gate holds nothing; five lines walked by Ken. Screen calls in D-GM-108, Q-133 filed. 38j3 is next.
- 2026-11-15: 38j3 started on `uplink/38j3-accounts-monitor-retire`. Ken answered the start page (D-GM-109 to D-GM-116): the Delete dialog is redrawn first, Q-106 is left for later, and Q-115 waits on the deep screen run.
- 2026-11-15: 38j3 done: unsubscribe links by instant and marked off-site (D-GM-117), the assistant row without counts, no Google proposals, Delete's warnings, the app's today, Edit guide and the Reorder icon. MOD-180, MOD-181, and TEST-032 fixed; R-GM-149 dropped; six lines walked. Screen runs use 4 jobs after a WebKit crash in the NVIDIA driver.
- 2026-11-15: 38q done (screen fixes across App, Uplink, and Downlink): the deep run after 38i accepted but for gm-move and gm-move-check-imap (Q-134); the deep review's 12 accepted findings fixed; kit v0.85.1.
- 2026-11-16: lean prune under D-WF-101 on `testdata/lean`: test-data rules with no leak or loss tie dropped, with their citations; no story or build-order change.
- 2026-11-16: one test-data dataset per flow area (D-WF-102) on `testdata/datasets`, with ruleless rows pruned; no story or build-order change.
- 2026-11-16: 37b started. No story stale; Ken answered the run's Ask, cap, and estimate (D-GM-119 to D-GM-121), chose to draw the missing Guides states first (D-GM-122), closed Q-074 and Q-113, and kept Q-077 on Q-076.
- 2026-11-16: 37b frames accepted by Ken: gm-guides-cap, gm-guides-refused, and gm-guides-discard added; gm-guides-confirm gains APP-44.15's line; Review and Edit drift fixed (D-GM-122).
- 2026-11-16: 37b split into 37b1 (backend) and 37b2 (UI) by Ken (D-GM-123); the Guides frames wait on 37b2.
- 2026-11-16: 37b1 built: found-guide store and migration 0023, Find new and Review lists, the request and its checks, the run job (3 at a time, cap kept, stop, refused account), the Guides commands, the stand-in's guide replies, and six gmail-gtab scenarios.
- 2026-11-16: 37b1 done: light review with SEC-097, ERR-066, ERR-067 and three more fixed; the six gmail-gtab screens accepted; the deep screen run deferred to 37b2.
- 2026-11-16: 37b2 started. No story stale; GM-38.13 and GM-40.8 reuse drawn dialogs (D-GM-125); own added tasks wait for the new 37e (D-GM-126).
- 2026-11-16: 37b2 built: the Guides tab (Find new, the Fetch confirmation, the run and its summary, Review with bulk Edit and Discard), found guides on the checklist with Mine, Ours, and Found, and the export's found section; the uplink_save_found_guide command.
- 2026-11-16: 37b2 done: light review with MOD-197 to MOD-199 fixed; drift settled by Ken (D-GM-127, run rows show the category, Review keeps Open, the status bar stays); the 12 Guides screens accepted; the 28 open screens shot again and still open under Q-137.
- 2026-11-16: 37c started.
- 2026-11-16: 37c built: Check existing (stale and flagged guides, check run with still-matches, a check's date for ours), Flag as wrong and Remove the flag, migration 0024, the stand-in's check replies, and gmail-gtab-check-open; flag frames accepted (D-GM-131), G-GM-08 to 11 answered (D-GM-128 to 130, 132).
- 2026-11-17: 37c done: deep review with SEC-098 (the cap now holds against each task's worst case), SEC-099, MOD-200 and 9 more fixed, 7 deferred; the 15 Guides screens accepted; the deep screen run deferred to 37f.
- 2026-11-17: 37e started.
- 2026-11-17: 37e built: added tasks asked by name in a Guides run and listed in Find new, a Newsletters service for its added task only; Delete account added from a row (migration 0025); found guides keyed by tab id, so an added task's guide is kept, reviewed, and saved (D-GM-133).
- 2026-11-17: 37e done: light review with ERR-071, SEC-100, STD-017 (CS-SAME-LIMIT) and 3 more fixed, MOD-209 deferred; the 15 Guides screens accepted; the deep screen run deferred again to 37f.
- 2026-11-17: 37g added to the build order, after 37e: today from each app's own clock, so the Guides scenario tests run in parallel again (ERR-070).
- 2026-11-17: 37g started and built: the plugin context carries its app's day (AppDay), set at a debug start from FREEORBIT_TODAY or by a test's Core; the Guides tests run in parallel again (~38 s from ~200 s).
- 2026-11-17: 37g done: light review with MOD-210, ERR-072, TEST-041, NAME-017 fixed; ERR-070 verified; a full Rust run takes 79 s.
- 2026-11-17: 37h, 37i, and 37j added to the build order before 37d: test timings with stand-in delays off, built scenarios cached, and tools/testdata split per plugin; research in docs/research/test-growth.md.
- 2026-11-17: 37d started: Add to shipped catalog (GM-41) and the catalog tool's removal; the Reorder icon was already built in 38j3.
- 2026-11-17: 37d done: Add to shipped catalog in a developer build only, the catalog tool removed, GM-41.13 added; light review with MOD-217, MOD-219, MOD-220 fixed and MOD-218 deferred to 37f; gm-guides-ship checked by hand and gains Change folder.
- 2026-11-18: 37m2 started: Gmail's read paged with a pause check per page, the copy's pause checked per message, the watch reading only new mail, and header lines borrowed (PERF-004, PERF-007, PERF-015).
- 2026-11-18: 37m2 done: Gmail's read paged with a pause per page, the copy's pause per message, the watch reading only new Inbox mail (D-GM-140, migration 0026); light review fixes in; the watch split into watch/mod.rs and watch/store.rs.
- 2026-11-19: 37n started: hands-on fixes from Ken's run on a real Takeout (Claude grammar error, read progress, Move select all and counts, chips fold, next-part link); 37o and 37p planned.
- 2026-11-19: 37n done: read progress, copy counts, folders found late copied, chips fold, Select all, Next part; the Claude error was a pre-fix run; screen review deferred. 37o next.
- 2026-11-19: 37q started: a search field over the checklist, by name and domain, within the filters (D-GM-145 to D-GM-147); GM-18 gains its line, 20 checklist frames get the field, and gm-accounts-search is new.
- 2026-11-19: 37q done: checklist search by name and domain, a ui-kit SearchField shared with Downlink (MOD-234); light review; screen review deferred, three screens checked by name.
- 2026-11-19: GM-41.14 to GM-41.18 added (bulk add to shipped catalog, D-GM-156 to D-GM-159); frames gm-guides-shiplist and gm-guides-ship-many accepted; architecture noted; chunk 37s added ahead of 36.
- 2026-11-19: Ken triaged the 51 open review findings: 48 to fix in 37p and new chunks 37t to 37x, SEC-007 and STD-015 accepted as risks, E2E-046 kept deferred.
- 2026-11-19: 37t started: the eleven backend findings; for NAME-016 Ken chose the store split only, keeping the `guides` module and FindNew names.
- 2026-11-19: 37t done: the eleven findings fixed; light review's PERF-035, PERF-036, MOD-238 and CMT-062 fixed, MOD-239 to 37u; screen review deferred. 37o next.
- 2026-11-19: 37p started and done: the scan's pause check reads the on/off flag four times a second, not per message; the Tell tab re-reads only for its own tables and redraws only changed rows; the checklist skips unchanged reads; three costs accepted by Ken (PERF-010, 013, 020).
- 2026-11-20: 37u started and done on `app/ui-splits`: the components the review named are split to 100 lines or under, Guides labels and the cap range come from the backend (MOD-202), and a ui-kit NoWrap replaces two .nowrap copies; light review; screen review deferred.
- 2026-11-20: 37x started and done: pages held to 4,000 tokens and counted in each Guides task's share, a task that cannot start leaves the run at its cap with its service ticked, the fetch dialog's honest margin (D-GM-148), the guide proposal's words sent by Uplink, quick-xml 0.42 and jiff 1.0; light review, MOD-243 and TEST-048 fixed; screen review deferred.
- 2026-11-20: deep review at 1e865405: 67 fixes verified, 4 reopened, 17 new findings; Ken accepted 21 into chunk 37y and DEP-010 as a risk.
- 2026-11-20: 37y started and done on `app/37y-deep-review-fixes`, with the IMAP lane merged in: the 21 deep-review findings fixed, and SEC-106, CMT-064 and PERF-043 from its light review; a resumed Gmail copy of 60,000 messages 1,289 s to 45 s; deep screen review, 51 screens accepted and 229 left open for 37z.
- 2026-11-20: 37z done across Uplink and Downlink screens; 38r (frame redraws) and 38s (review fixes) added.
- 2026-11-21: GM-41.19 to GM-41.22 added: own guides saved from a side-panel proposal can be added to the shipped catalog, folded into 37s (D-GM-160 to D-GM-163); frames to update at 37s start.
- 2026-11-21: 37o started on `app/37o-several-takeouts`: the user chooses the Takeout files in a list, with the export's other files offered and what each holds named (D-GM-149 to D-GM-155); GM-01 rewritten, frames next.
- 2026-11-21: GM-01's frames accepted and its test data refreshed (D-GM-164 to D-GM-167); 37o split into 37o1 (backend, in progress) and 37o2 (Prepare's list).
- 2026-11-21: 37o1 built: core keeps a key's chosen files as a list and offers the export's others (D-APP-083); Uplink peeks each file's kinds, keeps mail from one export, reads files added later alone, and replaces the mail only once the new read is whole; six new scenarios; Uplink's data model written (D-GM-169).
- 2026-11-21: 37o1 done: light review, MOD-253 fixed; light screen review left the five Prepare screens with Add more files open for 37o2. 37o2 next.
- 2026-11-21: 37o2 started on `app/37o2-chosen-files-prepare`: Prepare's file list, the offer, gap and refused lines, the replace dialog, and Add more files; a moved file chosen again keeps its entry; the step's note before the read kept as the app's (D-DS-061).
- 2026-11-21: 37o2 done: code review deferred; light screen review accepted the Prepare screens and the four new frames. 37o done; 38s next.
- 2026-11-21: 38v started on `uplink/data-model-reset`: Uplink's data model split into parts with a `service` root, and its schema reset (D-APP-084 to D-APP-091, D-GM-170).
- 2026-11-21: 38v done: model in eight parts with a `service` root (D-GM-172), one starting migration, SQL in eight store modules; light review (MOD-267 fixed), deep screen run (291 accepted, 21 to Q-140). 38s next.
- 2026-11-21: 38s started on `uplink/38s-review-fixes`: the 22 37z review fixes; category shown (SEC-109), pause cancels web tasks (PERF-044), filters per Guides list (ERR-081) (D-GM-173). Then 38r, then 37s, one at a time (Ken).
- 2026-11-22: 38s done: the 22 37z fixes and 17 of the deep review's 20 (PERF-055, ERR-083, SEC-110 among them); screen review deferred. 38r next.
- 2026-11-22: 38r started on `design/38r-redraw-frames`: redraw the 8 frames the 37z screen review kept (D-DS-047 to D-DS-060), and read the Q-140 screens they show (Ken).
- 2026-11-22: 38r done: 21 frames redrawn to the app (D-DS-047 to D-DS-060, D-DS-062); 18 of 21 screens accepted, 3 left open under Q-140. 37s next.
- 2026-11-22: 37s started on `uplink/37s-ship-view`: the Ship view and own guides from the side panel (GM-41, D-GM-156 to D-GM-163).
- 2026-11-22: 38x added, not started: the five screens Q-140 holds open after 37s (Ken).
- 2026-11-22: 37s done: the Ship view and own side-panel guides in the shipped catalog (GM-41, D-GM-174 to D-GM-178); light review fixed 7; 5 screens to 38x.
- 2026-11-22: 38x started on `uplink/38x-screen-faults`: the five screens the 38r, 37s, and 38z2 screen reads left open.
- 2026-11-22: 38x done: the five Q-140 screens fixed and accepted, with gm-accounts and gm-accounts-own-guide re-read; D-GM-179 for the open service beside the assistant; light review fixed CMT-075, MOD-283, and MOD-284; one core chat test failed once under load and is logged as open in troubleshooting.
- 2026-11-23: 39d and 39e added before 36 on Ken's word, from 39b2's deep review (ask page `39b2-findings`): first Tell and Accounts telling the truth, then long lists.
- 2026-11-24: 39d started on `uplink/39d-tell-truth`: Tell and Accounts tell the truth (UI-031, ERR-084 to ERR-086, UI-032, MOD-305, Q-142).
- 2026-11-24: 39d done: Retry counts everyone not yet sent (D-GM-180), Tell keeps its tab and shows a refused send, read errors apart from action errors on six pages, Accounts' scan loading and failed states; light review fixed DEP-026; screen review deferred (Q-141). 39e next.
- 2026-11-24: 39e started on `uplink/39e-long-lists`: a tick and a search in Tell's and Find new's lists cost what changed (PERF-063 to PERF-066, PERF-069).
- 2026-11-24: 39e split on Ken's word into 39e1 (fixes, the windowed list piece, Tell's lists) and 39e2 (Review, Requests, the 600-row lists), from the list survey (D-DS-138).
- 2026-11-24: 39e1 done: ticks show at once and send the list once (D-GM-182), the windowed list piece (D-DS-137, D-DS-138), Tell's lists built only in view: 5,000 contacts at about 440 MB, a tick in 5 to 20 ms. 39e2 next.
- 2026-11-24: 39e2 started on `uplink/39e2-long-lists`: the windowed list made generic, then every list that can pass 500 rows (gap 46, D-DS-138, PERF-073).
- 2026-11-24: 39e2 split on Ken's word into 39e2a (the generic piece, PERF-WINDOW, the checklist, Requests) and 39e2b (Guides lists, scan, dialogs); branch renamed `uplink/39e2a-generic-window`.
- 2026-11-24: 39e2a done: the generic windowed list (groups, reveal, observers), PERF-WINDOW (D-WF-103), the checklist and Requests drawn only in view; deep then light review. 39e2b next.
- 2026-11-24: 39e2b started on `uplink/39e2b-long-lists`: the Scan list, the Guides lists, and the Fetch and hand-over dialogs drawn only in view (PERF-074 to PERF-076, D-DS-139).
- 2026-11-24: 39e2b done: WindowedList, every Uplink list that can pass 500 rows drawn only in view, the Fetch dialog's capped box (D-DS-139), the Tell message commands answer small (PERF-076). 36 next.
- 2026-11-26: Step 1 reopened on `uplink/importance-order`: categories by kind priority and government endings, an importance score, ticks by score, the assistant's marked category suggestions, and one row per organization (D-GM-186 to D-GM-190, Q-146 to Q-148).
- 2026-11-26: the story check settled (D-GM-191 to D-GM-195), and the importance order became CH-40 Importance score, CH-41 One row per company, and CH-42 Suggest categories, the first chunks named by D-WF-104.
- 2026-11-26: Step 2 reopened on `uplink/importance-frames`: gm-accounts and gm-guides-find redrawn, gm-accounts-suggest, -suggested, and -merged drawn, with the icon pilot's row marks and cuts (D-DS-149 to D-DS-152).
- 2026-11-26: Steps 1 and 2 done for the importance order: Ken accepted the five frames, with colored row icons and bulk review of the assistant's categories (D-GM-196). Step 3 next for CH-40 to CH-42.
- 2026-11-26: Step 3 done for the importance order on `uplink/step-3-importance`: the score, the category source, and the first ticks worked out on each read; one company kept by a pointer; the assistant's answers in `category_suggestion`; Suggest categories as a web task with no tools, 50 a request (D-GM-197 to D-GM-203; Q-146 to Q-148 answered). CH-44 goes ahead of CH-40, whose row icons it draws.
- 2026-11-26: CH-40 started on `uplink/ch-40-importance-score`; a test-data refresh for GM-14, GM-15, GM-36, and GM-43.
- 2026-11-26: CH-40 done: the score, the kind priority, wrote-team, row marks, and Find new by score; light review (MOD-333, MOD-334 fixed; MOD-332 to CH-42); GT21 moved to CH-42. CH-41 and CH-42 ready.
