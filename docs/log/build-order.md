# Build order

The order every area's stories are built in, chunk by chunk. The status tables come first: [Areas](#areas), then [Chunks](#chunks). To work on a chunk, read those and its area's file in [build-order/](build-order), not the whole set. Its open questions are in [open-questions.md](open-questions.md).

- **How it is made:** the words, the status rules, and how an area's order is made and updated are in [build-order.md](../workflow/build-order.md).
- **Elsewhere:** other words are in [the docs index](../README.md#words-we-use). Story IDs are from [app stories](../app/user-stories.md) and each plugin's stories, such as [Gmail stories](../plugins/uplink/user-stories.md). How to run the checks is in [development.md](../workflow/development.md). Finished chunks are in [chunks-done.md](chunks-done.md).

## Areas

Each area has a row here and its own file in [build-order/](build-order). The status words and when to change a cell are in [Status](../workflow/build-order.md#status). A cell says where the area stands now and what is next, in one line, and is replaced, not added to. Build is Step 4: its chunks are in [Chunks](#chunks), and then in [chunks-done.md](chunks-done.md).

| Area | Stories | Frames | Architecture | Build |
| --- | --- | --- | --- | --- |
| [App](build-order/app.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-03 | In progress 2026-11-28: CH-47 licence and repo files built, waiting on the exception's wording; next 19j, then CH-48 |
| [Uplink](build-order/uplink.md) | Done 2026-11-26, with the importance order (GM-14, GM-15, GM-36, GM-42, GM-43) | Done 2026-11-26, with the importance frames; the other checklist frames take the row icons later | Done 2026-11-26, with the importance order (D-GM-197 to D-GM-203) | In progress 2026-11-28: CH-45 done; nothing left in the table; GT21 waits on Q-150 |
| [Downlink](build-order/downlink.md) | Done 2026-11-04 | Done 2026-11-04 | Done 2026-11-04 | In progress 2026-11-21: 38u done; nothing left in the table |

## Chunks

What is left to build or check, by where it stands. A finished chunk moves to [chunks-done.md](chunks-done.md), with what it delivered. The detail is in [decisions](decisions/) and the frames. Each group's meaning is in [Status](../workflow/build-order.md#status).

### In progress

None.

### Waiting

| Chunk | Title | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CH-47 | Licence and repo files | none | App | The split licence's files and package fields, CONTRIBUTING with the DCO, TRADEMARK, SECURITY, a code of conduct, issue templates, FUNDING.yml, and Ken's email out of two files. | None | Waiting | Built 2026-11-28; donation accounts listed in FUNDING.yml 2026-11-28. Waits on a lawyer's wording of the plugin exception (Q-151). |

### Not started

In build order: the top row is next. The scope lists behind a row are in its area's file, under Chunk notes.

| Chunk | Title | Stories | Area | What it builds | Likely new libraries | Status | Detail |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 19j | Update host | APP-38 | App | freeorbit.org on GitHub Pages from its own public repo, publish.yml writing latest.json there after the release, the update addresses with GitHub as the fallback, DNS at DreamHost, and email forwarding. | None | Not started | D-APP-106 to D-APP-109. The GitHub fallback works once the repo is public. Q-056's real update needs two published versions. |
| CH-48 | Capture script | none | App | A script that shoots the real app on synthetic scenarios, screenshots and short clips, for the README, the website, and the video. | None | Not started | Its tool choices are Step 3; docs/research/launch-prep.md compares them. |
| CH-49 | README | none | App | The README rebuilt: pitch, hero loop, downloads, why, features with screenshots, support, contributing, licence, trademarks; and the social preview. | None | Not started | Waits on CH-47 and CH-48. |
| CH-50 | Website | none | App | freeorbit.org's site in its public repo: landing, downloads, privacy, donate, and short docs, with no trackers. | None | Not started | Waits on 19j's site repo and CH-48. Its generator is Step 3. |
| CH-51 | Promo video | none | App | A scripted pipeline from CH-48's shots: a muted hero loop and a 1 to 2 minute explainer with captions. | None | Not started | Waits on CH-48. Voice, composer, and music are Step 3. |
| CH-52 | Support in the app | none | App | A Support entry in About and at most one notice a year, as D-APP-104 says. | None | Not started | Blocked: needs its story and frames (Steps 1 and 2) first. |
| CH-53 | Go public | none | App | The repo made public with private vulnerability reporting turned on, the NLnet Restack application, and the launch posts. | None | Not started | Waits on CH-47 to CH-52 and 19j. NLnet's next round is in January (D-APP-103). |
| 36 | Looks and themes | APP-26, APP-39 to APP-43 | App | Looks over themes: Breeze first, community looks and themes, and the theme format and check. | None | Not started | Blocked: waits on Step 2 frames and Step 3 architecture for APP-39 to APP-43. |

## Area details

Each area's chunk notes are in its own file in [build-order/](build-order): [App](build-order/app.md), [Uplink](build-order/uplink.md), and [Downlink](build-order/downlink.md). A new area gets its file at its Step 1.
