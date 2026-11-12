# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress: 19j next, waiting on the update host |
| [Uplink](build-order/uplink.md) | Done 2026-11-13, with the Guides tab | In progress 2026-11-13: the Guides tab | Not started 2026-11-13: the Guides tab, after its frames | Not started 2026-11-13: chunk 37 waits on Step 3 |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-06 |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions](decisions/) and the frames. Each group's meaning is in [Status](../workflow/build-order.md#status).

### In progress

None.

### Waiting

None.

### Not started

| Chunk | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 37. Guides tab | GM-35 to GM-41, APP-44 | Uplink | The Guides tab: find, check, and review guides in bulk with Claude and its web tools, a cost cap, found guides on their services, Add to shipped catalog in a developer build, and Claude in Settings. It replaces the catalog tool, which is then removed. Also moves Reorder into the filter row as an icon (D-GM-069). | Decided at Step 3 | Not started | Waits on the Guides tab's Step 3 (D-GM-065). Step 3 may split it. |
| 36. Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over the themes and preferences, Breeze as the first look, community looks and themes as checked data in the catalog, and the theme author's format and check. | None | Not started | Waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43, added 2026-11-08. The analysis and conventions are done (theming.md); 36a and 36b come first. |
| 19j. Update host | APP-38 | App | Copies a published release to the update host, feed last, and sets the update address and public key. | None | Not started | Waits on the host and on the repo going public. Last in the build order, after chunk 33 (2026-11-04). |

## Area details

Each area's History, its "Why this order", and its map are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
