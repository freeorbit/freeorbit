# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress 2026-11-22: 39a1 done 2026-11-22: kit.css and the pieces sample page build from the ui-kit (D-DS-092); 39a2 done 2026-11-22: the 160 frames draw from kit.css; 39a3 done 2026-11-22: the frame check is in `pnpm check`; 39a4 done 2026-11-22: one drawing for the group box, framed rows, and Reply's table; 39a5 done 2026-11-22: `pages.css`, and 70 frames redrawn from the app's markup; 39a6 done 2026-11-22: `frame.css` draws no piece and no page part; 39c done 2026-11-22: Placeholder on every empty pane and one RefusedLine; 39b1 done 2026-11-23: the gallery, and checks for stale frames and changed pictures; 39b2 done 2026-11-23: one check that screens use the pieces; then 39d and 39e in Uplink; next 39f, 39g1, 39g2, then 36 and 19j |
| [Uplink](build-order/uplink.md) | Done 2026-11-19, with bulk ship | Done 2026-11-19, with bulk ship | Done 2026-11-19, with bulk ship | In progress 2026-11-24: 39e2b done: every long list drawn in view; 36 next |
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
| 39f. Resume setting | APP-11 | App | Settings' Opening the app group sets what launch does with a paused move: Ask me, Resume, or Go to the catalog; the Resume page links to it. | None | Not started | D-APP-092. Ahead of 36 at Ken's ask; mockups accepted 2026-11-25. |
| 39g1. Tables framed | none | Uplink | Every table under column heads is the framed Table: Move's folder lists and Check the copy, Tell's results, the shipping list, Takeout files. | None | Not started | D-DS-141; mockups accepted 2026-11-25. Ahead of 36. |
| 39g2. Lists in the Rows frame | none | App, Uplink, Downlink | Every list of rows is the Rows frame, with a head and foot strip, and every grouped list one frame with collapsible group rows; double frames and page-drawn lists go. | None | Not started | D-DS-140, D-DS-142 to D-DS-146; mockups accepted 2026-11-25. Ahead of 36. |
| 36. Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over themes: Breeze first, community looks and themes, and the theme format and check. | None | Not started | Blocked: waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43. |
| 19j. Update host | APP-38 | App | Copies a release to the update host, feed last, and sets the update address and key. | None | Not started | Blocked: waits on the host and the repo going public. Last. |

## Area details

Each area's History, its "Why this order", and its map are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
