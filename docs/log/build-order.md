# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress 2026-11-22: 39a1 done 2026-11-22: kit.css and the pieces sample page build from the ui-kit (D-DS-092); 39a2 done 2026-11-22: the 160 frames draw from kit.css; 39a3 done 2026-11-22: the frame check is in `pnpm check`; 39a4 done 2026-11-22: one drawing for the group box, framed rows, and Reply's table; 39a5 started 2026-11-22; then 39a6, 39c, 39b, 36 and 19j |
| [Uplink](build-order/uplink.md) | Done 2026-11-19, with bulk ship | Done 2026-11-19, with bulk ship | Done 2026-11-19, with bulk ship | In progress 2026-11-22: 38x done: the five screen faults left from Q-140 fixed and accepted |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | In progress 2026-11-21: 38u done: Downlink's data model reset (D-DR-067); 38w next |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions](decisions/) and the frames. Each group's meaning is in [Status](../workflow/build-order.md#status).

### In progress

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 39a5. Page styles in kit.css | none | App, Uplink, Downlink | `kit.css` also builds the app's and the plugins' page styles, and the 78 frames' own style blocks are emptied onto them. | None | In progress | D-DS-093, D-DS-094; gap 45. After 39a4, before 39c. |

### Waiting

None.

### Not started

In build order: the top row is next. The scope lists behind a row are in its area's file, under Chunk notes.

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 39a6. Page parts without a style block | none | Uplink, Downlink | The frames that drew a page part from `frame.css` and had no style block are redrawn from the app's markup: Downlink's request path, timeline, and history, the Prepare provider cards, and the checklist's suggested-task line. | None | Not started | D-DS-098; gap 44. After 39a5, before 39c. |
| 39c. Placeholder on every empty state | none | App, Uplink, Downlink | The about 17 pages that draw their own empty, loading, failed, or paused line use the Placeholder piece; each one's frame is redrawn first and accepted. | None | Not started | D-DS-067, gap 11. After 39a, so each frame is redrawn once, in the shared styles. Before 39b, whose state check then covers it. |
| 39b. Gallery and state check | none | App | A generated page of every piece and state for each look, shot by the screen review, and a check that fails a piece with a state missing. | None | Not started | D-DS-065. After 39a, before 36. |
| 36. Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over themes: Breeze first, community looks and themes, and the theme format and check. | None | Not started | Blocked: waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43. |
| 19j. Update host | APP-38 | App | Copies a release to the update host, feed last, and sets the update address and key. | None | Not started | Blocked: waits on the host and the repo going public. Last. |

## Area details

Each area's History, its "Why this order", and its map are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
