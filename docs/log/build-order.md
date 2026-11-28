# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). A cell says where the area stands now and what is next, in one line, and is replaced, not added to. Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress 2026-11-29: CH-57 Freeorbit look done; next CH-58 motion, then CH-59 icons |
| [Uplink](build-order/uplink.md) | Done 2026-11-26, with the importance order (GM-14, GM-15, GM-36, GM-42, GM-43) | Done 2026-11-26, with the importance frames; the other checklist frames take the row icons later | Done 2026-11-26, with the importance order (D-GM-197 to D-GM-203) | In progress 2026-11-28: CH-56 review fixes done; nothing left in the table; GT21 waits on Q-150 |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | In progress 2026-11-21: 38u done; nothing left in the table |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions](decisions/) and the frames. Each group's meaning is in [Status](../workflow/build-order.md#status).

### In progress

None.

### Waiting

None.

### Not started

In build order: the top row is next. The scope lists behind a row are in its area's file, under Chunk notes.

| Chunk | Title | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CH-58 | Motion | APP-26 | App | Calm motion on a five-step scale: page and tab crossfades, list items, a drawn tick, a milestone glow, smooth progress, expand and collapse, a loading pulse, and a Reduce motion switch (D-APP-129). | None | Not started | Waits on CH-57; before media/ is shot again and CH-51. |
| CH-59 | Freeorbit's own icons | APP-39 | App | The key icons of the Freeorbit look, hand-drawn for its space theme, chosen with Ken first; the rest stay Lucide, and Breeze keeps its set (D-DS-169). | None | Not started | After CH-58, before media/ is shot again. Step 2 first: which icons, then their drawings. |
| CH-55 | Website, part 2 | none | App | The plugin pages, the click-through tour, short docs in Starlight, the roadmap, and the press kit (D-APP-124, D-APP-125). | Starlight (D-APP-122) | Not started | Waits on CH-50. |
| CH-51 | Promo video | none | App | A scripted pipeline from CH-48's shots: a muted hero loop and a 1 to 2 minute explainer with captions. | None | Not started | Builds from docs/app/launch-direction.md (CH-54); no voice (D-APP-121). The composer and music are Step 3. |
| CH-52 | Support in the app | none | App | A Support entry in About and at most one notice a year, as D-APP-104 says. | None | Not started | Blocked: needs its story and frames (Steps 1 and 2) first. |
| CH-53 | Go public | none | App | The repo made public with private vulnerability reporting turned on, the NLnet Restack application, and the launch posts. | None | Not started | Waits on CH-47 to CH-52 and 19j. NLnet's next round is in January (D-APP-103). |
| 36 | Community looks and themes | APP-40 to APP-43 | App | Community looks and themes: find, install, update, remove, and make one, as checked data (D-APP-128). | None | Not started | After CH-53; waits on the community format (Q-044, Q-046, Q-078). |

## Area details

Each area's chunk notes are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
