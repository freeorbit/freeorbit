# Downlink build order

Why the Downlink area's chunks come in this order, its map, and its History. The status tables are in [build-order.md](../build-order.md). Read the order and the map whole. History is a log: add a dated line at its end, and find an entry with `pnpm doc:find <date>` rather than reading it whole.

## Why this order

the plugin and where the user lives come first, because every deadline needs a law. Companies come next, then the letter, then the wait, because each needs the one before. The overview is whole once requests can be late. Follow-up and records reuse the request history. The hand-over waits until Downlink's journey works without it. The assistant is last, as an opt-in.

## Map

```mermaid
flowchart TD
  c27[27 Downlink: plugin and where you live] --> c28[28 Company list and own companies]
  c28 --> c29[29 Choose, letter, send]
  c29 --> c30[30 Due dates, replies, ID check, overview]
  c30 --> c31[31 Reminder, complaint, close, check later]
  c31 --> c32[32 Export and remove]
  c32 --> c26[26 App: hand-over, with Uplink and Downlink]
  c26 --> c33[33 Downlink assistant]
```

## Chunk notes

What a chunk row in the build order holds, in full.

### 38k

Downlink's tests cite acceptance lines, as kit v0.69 asks (D-WF-093, D-WF-094). Measured 2026-11-15: 66 check IDs cited on 65 lines in 27 code files, and 80 check rows in 8 spec files, 13 of them `walk`.

1. **Map, read-only.** For each check row: the acceptance line it proves, else its rule, else drop. A `walk` row becomes a proof row for its line. The map stays out of git.
2. **Pilot: `ask` and `prepare`** (23 rows). Re-cite the tests, so a check comment becomes one such as `// DR-07.4`, then `npx wf testdata trace --chunk 38h2`.
   - Stop and tell Ken if more than 30% of cited checks map to no line, or more than half of 38h2's 23 lines are still proven by nothing.
3. **The other six files**, a commit each, with the touched crates' or UI tests run after each.
4. **Proof table.** One `| Line | By |` table under `## Proof` in the test-data README: `walk`, or `walked <chunk>` where [chunks-done.md](../chunks-done.md) shows the sign-off.
5. **G-DR-01** names C-DR-122: point it at the acceptance line it questions, or close it.
6. **Prune and tidy.** `npx wf testdata prune downlink`, read the list, then `--write`. Take out the empty `## Checks` sections, rename each `checks.md` to `cases.md` (D-WF-096) unless doc:check advises a merge or fold, and fix the README rows that say "checks".
7. **Restamp once**, at the end: `npx wf testdata index downlink`, the README's `Updated:` line, and the three records in `plugins/downlink/tools/testdata/src/lib.rs`.
8. **Done when** no code or spec names a `C-DR-` ID, `npx wf testdata trace --chunk 38h2` and `38h3` show proven lines, and `pnpm check --all` and `npx wf doc:check` pass. A light review: the code diff is comments.

### 38n

Downlink's risk, budgets, and Types. One ask page for Ken, marked only where wrong.

1. **Risk.** In each of the 14 stories tagged whole, end only the high lines with `Risk: high (<why>)` and take the story's Risk line out. At most 64 of 212 lines (72 allowed). A story keeps its own line only when every line is high.
   - A line-tagged story holds 2 fixtures a high line, up to 5: DR-02 and DR-17 hold 5 each.
2. **Fixtures.** `d25-late-edge` and `d31-what-stays` lose DR-01 and DR-15 from their Stories cells, unless one of their lines was tagged (D-WF-096).
3. **Types.** A Type column in the 11 rules tables, and a Type on all 108 rows; 77 warn today. `npx wf testdata review downlink | npx wf ask page -` gives Ken the product rules, the safety list, and the craft rules as one row.
4. **Close.** `npx wf testdata covered downlink` (D-WF-095), then `stale` lists none, and a restamp for the fixture cells.
5. **Done when** doc:check has no Downlink warning, `npx wf testdata budget downlink --check` passes, and `pnpm check --all` passes.

### 38h

- **Story lines met here.** The small and medium ones the 38h audit found unmet (D-DR-032 to D-DR-054):
  - companies: a skip list of removed domains and names, registered-domain matching, a typed name matching the list, registered domains on my own companies, NFD folding (D-DR-059), the empty-label email and IPv6 form host
  - requests: undo, reminders by hand, one open request per kind, reopen keeping its check date, extension dates, proof clearing an old extension, the address a request was sent to, a kept ID reply and complaint edit, removing a request keeping its company (D-DR-059), and export of my name and account
  - blanks named on every send path; the reply topic's dates and status; the overview's erasure check; opening the first picked company; Not sent (D-DR-059)
- **Test-data calls.** Load a test company list, undo, a second reminder, and a drafted ID reply kept before sending.
- **Design (D-DR-056, D-DR-057).** Scenarios install Uplink; the request panel scrolls; a picked country reads In progress; frames redrawn for the app's copy and pieces.

### 38h2

- After a move, unsent unedited letters take the new law, edited ones keep my text with a note, and an uncovered country keeps them by hand (D-DR-044, D-DR-047, D-DR-052).
- By-hand requests get a plain letter and a reminder, and no complaint (D-DR-033).

### 38h3

- Personal details go to the assistant as placeholders and come back filled in, for Reword, pasted replies, and rights questions; it says which placeholder was dropped or changed (D-DR-039, D-DR-045, D-DR-051, D-DR-053, D-DR-054).

## History

- 2026-11-04: [stories](../../plugins/downlink/user-stories.md) and [flows](../../plugins/downlink/user-flows.md) accepted, with APP-37 and GM-33 for the hand-over from Uplink. [Frames](../../design/frames/downlink) accepted, with `app-handover` and `gm-accounts-send`.
- 2026-11-04: Step 3, architecture, started on `downlink/architecture`.
- 2026-11-04: [architecture](../../plugins/downlink/architecture.md), [test-data rules](../../plugins/downlink/test-data/core.md), and [spec](../../plugins/downlink/test-data/README.md) accepted, with five acceptance lines in DR-03, DR-05, DR-08, DR-09, and DR-16, and chunks 27 to 33. Story coverage is recorded at chunk 27's start, once Downlink is in the test-data tool.
- 2026-11-04: chunk 27 started. `dr-prepare-germany` accepted, with a State line in DR-02, and three test-data rules for German states.
- 2026-11-05: chunk 27 done: the plugin, the law files, the deadline rule, Where you live, and the start overview. Deep review run, with ten findings fixed in the chunk.
- 2026-11-05: chunk 28 done: the company importer and list, search with the user's country first, and adding, editing, and removing own companies. `dr-prepare-companies-list` accepted. Light review, three findings fixed in the chunk.
- 2026-11-05: chunk 29 done: the Requests page with choosing what to ask, the letter from the law's template, the details offer, sending by draft, form, or saved letter, Mark sent, and requests kept by hand. `dr-requests-letter-offer` and `dr-requests-letter-by-hand` accepted. Light review, four findings fixed in the chunk.
- 2026-11-05: chunk 30 done: due dates by the law's rule, the progress timeline, marks with their dates, part answers and their ticks, extensions capped by the law, the ID pause with the too-much reply, Change the dates, and the whole overview with late and due soon. The frame check (`frames.mjs`) and the fixed scenario day came out of it. Deep review: sixteen findings fixed in the chunk, MOD-065 deferred to chunk 31.
- 2026-11-05: chunk 31 done: the reminder and the complaint from the law files' templates, marked sent with their letters and the regulator's reference, two weeks from reminder to complaint, close and reopen, the Closed filter, and the check after an erasure with "Ask for a copy now". The overview names the follow-up ("Remind Brightcart"), counts the closed, and lists a due check. MOD-065's folder split and DR-01's earliest-due suggestion came with it. Review deferred, now twice.
- 2026-11-05: chunk 32 started. Export first in the remove dialog exports one request or company, Remove sits on every request panel, secure delete is on for every database, and the dialog says earlier backups keep what was removed.
- 2026-11-05: chunk 32 done: the CSV export of every request or what a removal takes, Remove on every request and company with its dialog, and secure delete for every database. Light review, with MOD-073 and ERR-014 fixed in the chunk.
- 2026-11-05: chunk 34 done: every Uplink and app frame checked beside the app with the one screen check. The Uplink overview gained its state lines, Accounts progress, and named next steps; Move opens on the step waiting on you; tabs, group heads, the scan list, and part panels match their frames. The catalog, IMAP, and setup frames were redrawn from the app. Review deferred.
- 2026-11-05: the second E2E run's 19 findings fixed (E2E-003 to E2E-021): letter autosave and date, late part answers, ID dates and a second ask, dated reminder and reply marks, the reference and refusal reason in later letters, the header counts, and Add a company checks. Four frames redrawn, and the test-data spec says D3 and D6 run on the shipped list.
- 2026-11-06: chunk 26 started, the hand-over from Uplink.
- 2026-11-06: `dr-prepare-from-uplink` redrawn and accepted: no skipped row arrives, and an added row has no domain.
- 2026-11-06: chunk 26 built: the declared hand-over in core, Uplink's offer, Downlink's receiver with domain-then-name matching, the dialog and the sent line, and three scenarios. Deep review: twelve findings fixed in the chunk, DEP-012 accepted as risk, and MOD-081's Downlink part left as its own task. Waits on the screen review.
- 2026-11-06: chunk 26 done: the deep screen review read 119 screens with nothing from the hand-over. Three older differences are in open-questions.
- 2026-11-06: chunk 33 started, the assistant. Ken chose the reword path, the check rule, the rights Ask on every step, and the Send warning.
- 2026-11-06: chunk 33 built: the reply reading, the rights Ask on every step, and the reword with its check, on a core draft that takes the user's words. Light review: MOD-085, CMT-020, and ERR-017 fixed in the chunk. Light screen review of the request screens read clean; the deep review of the screens ListDetail reaches waits.
- 2026-11-06: chunk 33 done (#51), marked by Ken with the deep screen review of the ListDetail screens left to the next deep run. Downlink's build is done.
- 2026-11-08: chunk 35d started, shared controls: a day-first date field, Checkbox, Radio, OptionCard, Panel, Inset, Rows, Select menus, and PageTabs in the ui-kit.
- 2026-11-08: chunk 35d done: shared fields, choices, boxes, menus, tabs, and step numbers in the ui-kit, with every page on them; reviews deferred to 35e.
- 2026-11-13: Test data to be redrawn with kit v0.48.0's designer, fresh, by Risk tier: chunks 38a to 38g, starting with the story check (38a).
- 2026-11-13: 38a done: the story check's answers are in the stories and decisions, and high-risk stories carry a Risk line.
- 2026-11-14: Back to In progress for the test-data redo: 38f redraws Downlink's test data, and 38h builds the story-check answers (D-DR-032 to D-DR-037).
- 2026-11-14: 38f started: Downlink's rules redrawn as R-DR-01 to R-DR-58 (D-DR-038), and its spec drawn fresh as shared/ and eight flow folders, DS-DR-17 to DS-DR-34, with answers D-DR-039 to D-DR-048; 38f2 moves the screens.
- 2026-11-14: 38f done: DS-DR-17 to DS-DR-34 built beside DS-DR-1 to DS-DR-16 (39 states, 132 fixtures); 38h gains the plugin calls and behaviour tests the new data waits on.
- 2026-11-14: 38f2 started: moving Downlink's screens and tests onto DS-DR-17 to DS-DR-34, and retiring DS-DR-1 to DS-DR-16.
- 2026-11-14: 38f2 done: every Downlink screen and test on DS-DR-17 to DS-DR-34, DS-DR-1 to DS-DR-16 retired, 30 frames' sample text redrawn; older drift logged as Q-108 to Q-112 for 38h.
- 2026-11-14: Build order rewritten in build order, rows cut to a line, and their scope lists moved here under Chunk notes; the order is 38h, 38j, 38i, 37a to 37d, then 36 and 19j when unblocked.
- 2026-11-14: 38h started and split into 38h, 38h2, and 38h3 after a code audit found 47 of 89 lines not or partly met (D-DR-058); Q-108 to Q-112 answered (D-DR-056, D-DR-057).
- 2026-11-14: 38h done: the skip list, undo, more reminders, one open request per kind, the sent-to address, kept drafts, blanks on every send path, and the debug-only test company list (D-DR-060); Uplink in every scenario, a pinned request foot, and frames redrawn (D-DR-056, D-DR-057).
- 2026-11-15: 38k added before the next chunk: the test data's Levels and Types on kit v0.68, as App's were in #167.
- 2026-11-15: 38k rewritten for kit v0.69, since tag mode is gone: tests cite acceptance lines. 38n added for risk on the line, budgets, and Types (D-WF-093 to D-WF-096).
- 2026-11-15: 38k started on `testdata/downlink-cite-lines`.
- 2026-11-15: 38k done. A re-cite alone proved 3 of 38h2's 23 lines; citing nine more in the tests that show them took about three searches. Review deferred.
- 2026-11-15: 38n started on `testdata/downlink-risk-types`.
- 2026-11-15: 38k2 and 38l2 renamed 38n and 38o, since `wf ready chunk` takes digits then letters only.
- 2026-11-15: 38n done. Ken took every row of the review page as Fine; the 14 tagged stories are recorded covered with no designer run (D-WF-095).
- 2026-11-15: in 38n, the 89 added and changed notes left the acceptance lines for [story-changes.md](../../plugins/downlink/story-changes.md), since the lines go to the client (D-WF-097).
- 2026-11-15: 38h2 started on `downlink/redraft-after-move`, ahead of 38j and 38i: Ken chose it as the small chunk that proves the every-line gate before `testdata.chunkChecks` goes to fail.
- 2026-11-15: 38h2 done, the first chunk to end with nothing proven by nothing: 23 lines and the product and safety rules of DR-02 and DR-07 are proven by a test or walked by Ken. The light code review covered f421fab to ebe5eb94; the deep screen review is deferred a third time.
- 2026-11-15: 38p done on `design/q-115-screen-fixes`: the deep screen review's faults fixed, its Reaches and rows corrected, and its frame-or-app pairs filed as Q-116 to Q-131.
- 2026-11-15: 38q done (screen fixes across App, Uplink, and Downlink): the deep run after 38i accepted but for gm-move and gm-move-check-imap (Q-134); the deep review's 12 accepted findings fixed; kit v0.85.1.
- 2026-11-15: 38h3 started on `downlink/38h3-assistant-placeholders`. D-DR-065 sets the placeholder shape; Q-064 and Q-065 stay parked.
- 2026-11-16: 38h3 done. Light review, five findings fixed and SEC-086 verified; DR-18.6 walked; screen run deferred.
- 2026-11-16: lean prune under D-WF-101 on `testdata/lean`: test-data rules with no leak or loss tie dropped, with their citations; no story or build-order change.
- 2026-11-16: one test-data dataset per flow area (D-WF-102) on `testdata/datasets`, with ruleless rows pruned; no story or build-order change.
- 2026-11-17: 37k started on `downlink/save-own-speed`: adding an own company folded the whole shipped list each time; the list's names are now folded once.
- 2026-11-17: 37k done. Light review, no findings; the large-mix test takes 6.1 s from 14.2 s.
- 2026-11-19: 37v started and done: the export words history as the Wait timeline does, held by one golden file (D-DR-066, MOD-185), one folded company index (MOD-230), and one test_support module (MOD-186).
- 2026-11-20: 37u started and done on `app/ui-splits`: the components the review named are split to 100 lines or under, Guides labels and the cap range come from the backend (MOD-202), and a ui-kit NoWrap replaces two .nowrap copies; light review; screen review deferred.
- 2026-11-20: 37y started and done on `app/37y-deep-review-fixes`, with the IMAP lane merged in: the 21 deep-review findings fixed, and SEC-106, CMT-064 and PERF-043 from its light review; a resumed Gmail copy of 60,000 messages 1,289 s to 45 s; deep screen review, 51 screens accepted and 229 left open for 37z.
- 2026-11-20: 37z done across Uplink and Downlink screens; 38r (frame redraws) and 38s (review fixes) added.
- 2026-11-21: 38u started on `downlink/data-model-reset`: Downlink's data model and schema reset (D-APP-084 to D-APP-088).
- 2026-11-21: 38u done: Downlink's plugin.sqlite reset to one 0001-schema.sql of 11 STRICT tables (data-model.md, D-DR-067), its SQL in three store modules; deep review fixed 13 findings, and the sql schema check now fills constant templates (D-APP-090).
- 2026-11-22: 38r done: dr-requests-complaint gets Save the letter (D-DS-058), and the send step its print icon too (D-DS-062).
