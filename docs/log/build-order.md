# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress 2026-11-21: 38t done: core's data model reset (D-APP-084 to D-APP-088); 38u and 38v next, then 36 and 19j |
| [Uplink](build-order/uplink.md) | Done 2026-11-19, with bulk ship | Done 2026-11-19, with bulk ship | Done 2026-11-19, with bulk ship | In progress 2026-11-21: 37o done: several Takeout files chosen one by one; 38s next |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | In progress 2026-11-21: 38u done: Downlink's data model reset (D-DR-067); 38w next |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions](decisions/) and the frames. Each group's meaning is in [Status](../workflow/build-order.md#status).

### In progress

None.

### Waiting

None.

### Not started

In build order: the top row is next. The scope lists behind a row are in its area's file, under Chunk notes.

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 38w. Core store modules | none | App | Core's SQL moved from 15 modules into one store module per data-model part: Settings, Plugins, Journeys, Files and hosts, Jobs; no schema change. | None | Not started | D-APP-087, D-APP-089. After 38u, before 38v. Also PERF-054 (busy timeout) and MOD-261 (unused open_file). |
| 38v. Uplink data model reset | none | Uplink | Uplink's model split into part files with a `service` root (D-GM-170), then its schema rebuilt from one starting migration to it, with its queries, tests, and test data. | None | Not started | D-APP-084 to D-APP-088, D-GM-170: SQL into one store module per part. After 38u; may split into lanes. Also PERF-048: Prepare status lists the chosen files' folders on each refetch. Also MOD-256 (takeout_file states) and MOD-258 (MAX(n) + 1 keys). Then make the sql schema check fail a template name that is not a constant (D-APP-090). |
| 38s. 37z review fixes | none | Uplink, App, Downlink | The 22 findings Ken accepted from the 37z deep review: SEC-107 to SEC-109 (unreadable Claude usage, an empty body copied, the category sent unshown), PERF-044 (a pause waits on running web tasks, Medium), PERF-047, SEC-106, MOD-247, PERF-011 and PERF-038 (finished), MOD-248, MOD-250 to MOD-252, ERR-081, UI-020, UI-021, CMT-065 to CMT-069, and TEST-050. Also: `gm-finish-watch` shows the machine's clock in "Checked on … at HH:MM", so it differs at every screen run; its scenario takes a fixed time. | None | Not started | Ken, 2026-11-20, at 37z's review. MOD-249, NAME-020, PERF-045 and PERF-046 deferred. |
| 38r. Redraw the 37z frames | none | Uplink, Downlink | Redraw the frames whose app the 37z screen review kept: the Explain button (D-DS-047), assistant-open Accounts (D-DS-048), the Read-only archive box (D-DS-050), the category menu (D-DS-052), the Tell privacy note (D-DS-055), Move Checked with Next (D-DS-056), Save the letter (D-DS-058), and the guide editor (D-DS-060). Render them, and accept their screens. | None | Not started | Ken, 2026-11-20, at 37z's screen review. |
| 37s. Bulk add to shipped catalog | GM-41 | Uplink | A developer build's Ship view on the Guides tab: tick checked found guides, and own guides saved from a side-panel proposal, and write their catalog files in one go, with one preview and per-file failures. | None | Not started | Ahead of 36, which is blocked. Frames gm-guides-shiplist and gm-guides-ship-many (D-GM-156 to D-GM-159); own guides from the side panel added 2026-11-21 (D-GM-160 to D-GM-163), with each Ship row naming its source, so chunk start updates gm-guides-shiplist and the single preview's frame. |
| 36. Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over themes: Breeze first, community looks and themes, and the theme format and check. | None | Not started | Blocked: waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43. |
| 19j. Update host | APP-38 | App | Copies a release to the update host, feed last, and sets the update address and key. | None | Not started | Blocked: waits on the host and the repo going public. Last. |

## Area details

Each area's History, its "Why this order", and its map are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
