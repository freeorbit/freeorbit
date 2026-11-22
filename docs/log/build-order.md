# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress 2026-11-22: 38z done: size tokens, three design gates, and every state (D-DS-066 to D-DS-085); 38z2, 39a, and 39b, then 36 and 19j |
| [Uplink](build-order/uplink.md) | Done 2026-11-19, with bulk ship | Done 2026-11-19, with bulk ship | Done 2026-11-19, with bulk ship | In progress 2026-11-22: 37s done: the Ship view (GM-41 bulk); 38x next, after the efficiency check |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | In progress 2026-11-21: 38u done: Downlink's data model reset (D-DR-067); 38w next |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions](decisions/) and the frames. Each group's meaning is in [Status](../workflow/build-order.md#status).

### In progress

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |

### Waiting

None.

### Not started

In build order: the top row is next. The scope lists behind a row are in its area's file, under Chunk notes.

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 38x. Screen faults from Q-140 | none | Uplink | Fix the five screens the 38r and 37s screen reads left open (Q-140): gmail-assess-file-gone (a moved Takeout file still reads "0 B. The file is unchanged", not named with choose again or forget), gm-accounts-edit-guide (Cancel and Save out of view under a cut-off section), gm-accounts-tell-guided (steps 3 and 4 past the message panel), gm-accounts-ai-find and gm-ai-tool-ask (the detail squeezed with the assistant open). Then accept them. | None | Not started | Ken, 2026-11-22, at 37s's screen review; after the efficiency check. |
| 38z2. New pieces | none | App | Placeholder, Menu, the thin scrollbar, Tooltip, Link, and Table and History in the ui-kit, with the tokens 38z left. | None | Not started | D-DS-067, D-DS-069 to D-DS-071. Split from 38z. Before 39a and 36. |
| 39a. One set of styles | none | App | Frames and the ui-kit draw each piece from one set of styles; `frame.css`'s copy goes. | None | Not started | D-DS-064. Blocked: waits on its Step 3 architecture. Before 36. |
| 39b. Gallery and state check | none | App | A generated page of every piece and state for each look, shot by the screen review, and a check that fails a piece with a state missing. | None | Not started | D-DS-065. After 39a, before 36. |
| 36. Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over themes: Breeze first, community looks and themes, and the theme format and check. | None | Not started | Blocked: waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43. |
| 19j. Update host | APP-38 | App | Copies a release to the update host, feed last, and sets the update address and key. | None | Not started | Blocked: waits on the host and the repo going public. Last. |

## Area details

Each area's History, its "Why this order", and its map are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
