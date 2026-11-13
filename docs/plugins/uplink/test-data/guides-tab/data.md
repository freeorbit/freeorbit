# Guides tab: data

What D22 is made of. Each topic file checks one part of it.

## Datasets

### D22. Guides found in bulk with Claude

Covers: GM-35 to GM-41, and the found-guide line of GM-16.

Starts from: `gmail-guides-tab-ready`, `gmail-guides-run-done`, `gmail-guides-stale`, `gmail-guides-review-two-runs`, `gmail-guides-dev-build`.

| | |
| --- | --- |
| Seed | `20261028` |
| Data | Tomás on the D17 mailbox and the D20 v1 catalog, with D16's rows A to E, as `gmail-guide-assistant-ready` holds them. No new mailbox |
| Checked in | Unit tests, on D22's dataset-local catalog (E2E-049). The E2E walk runs on the shipped catalog and checks only what does not depend on which guides exist: the tab, the counts, the confirmation, what is sent, the run, the cap, Stop, and the summary |

**The Claude stub** (R-01 to R-04). For each service and task the manifest gives the searches, the pages read with their address and fixed text, the reply, a fixed token usage, or a fixed error. Page text holds no canary, mail address, or guide marker. D16's tool stub stays connected with both tools allowed, so a call to it would show.

**Markers** (R-15).

| Guide | Sections | Links and sources |
| --- | --- | --- |
| Change email, or a task the user added | `DLPH-FOUND-<n>-S1`: three steps. `-S2`: a paragraph | One link button `DLPH-LINK-<m>` on `https://help.<seen>/<path>` |
| Other emails | One section of one line | One link |
| Every guide | | Two sources, `https://help.<seen>/DLPH-SOURCE-<k>/<path>`, both pages the stub fetched |

`<seen>` is a seen domain of the row. The manifest records each guide's step count, source count, and run date.

The expected list and the script are in [script.md](script.md).
