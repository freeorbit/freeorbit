# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). A cell says where the area stands now and what is next, in one line, and is replaced, not added to. Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | Done 2026-11-29: CH-55, the site in step with the app; next CH-67 |
| [Uplink](build-order/uplink.md) | Done 2026-11-26, with the importance order (GM-14, GM-15, GM-36, GM-42, GM-43) | Done 2026-11-26, with the importance frames; the other checklist frames take the row icons later | Done 2026-11-26, with the importance order (D-GM-197 to D-GM-203) | Done 2026-11-29: CH-66, steady progress; GT21 waits on Q-150 |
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
| CH-67 | Website, part 3: the plugins | none | App | A page per plugin, an assistant page, the features since CH-50, and new media shots: both looks, the assistant, the hand-over (D-APP-131). | None | Not started | After CH-55. |
| CH-68 | Website, part 4: docs and more | none | App | Short user docs in Starlight, the click-through tour, the roadmap, and the press kit (D-APP-124, D-APP-125, D-APP-131). | Starlight (D-APP-122) | Not started | After CH-67. |
| CH-51 | Promo video | none | App | A scripted pipeline from CH-48's shots: a muted hero loop and a 1 to 2 minute explainer with captions. | None | Not started | Builds from docs/app/launch-direction.md (CH-54); no voice (D-APP-121). The composer and music are Step 3. |
| CH-65 | README, part 2 | none | App | A fuller README than CH-49's lean one, with CH-51's video at the top. Candidates, settled at chunk start: a move step by step with its shots, where data stays and what the assistant sends, a short FAQ, building from source, and the roadmap. | None | Not started | After CH-51 (Ken, 2026-11-29), so the video and its stills can go in. |
| CH-52 | Support in the app | none | App | A Support entry in About and at most one notice a year, as D-APP-104 says. | None | Not started | Blocked: needs its story and frames (Steps 1 and 2) first. |
| CH-53 | Go public | none | App | The repo made public with private vulnerability reporting turned on, the NLnet Restack application, and the launch posts. | None | Not started | Waits on CH-47 to CH-52 and 19j. NLnet's next round is in January (D-APP-103). |
| 36 | Community looks and themes | APP-40 to APP-43 | App | Community looks and themes: find, install, update, remove, and make one, as checked data (D-APP-128). | None | Not started | After CH-53; waits on the community format (Q-044, Q-046, Q-078). |

## Area details

Each area's chunk notes are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
