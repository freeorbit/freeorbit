# Optional assistant: data

### DS-GM-24. Assistant stand-ins

Covers: GM-05, GM-28, GM-29, GM-30
Starts from: `gmail-provider-file-picked`, `gmail-discover-scanned`, `gmail-updates-own-guides`, `gmail-notify-ready`, each with AI turned on; `gmail-provider-file-picked` and `gmail-discover-scanned` again with AI on and no model; `gmail-updates-own-guides` again with no MCP server; `gmail-ask-guides-mine-over-ours`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Mail | None new: DS-GM-23 `tiny`, DS-GM-29 `tiny`, and the contacts dataset behind `gmail-notify-ready` |
| Profiles | `tiny` only: the assistant sees one row or one service at a time |
| Markers | `DLPH-D24-`; pages `DLPH-D24-PAGE-<n>` (R-GM-79); own-guide canary `DLPH-D24-CANARY-OWN-<n>` (R-GM-21, R-GM-29) |
| Model | The model stub (R-GM-74); none for the `-no-model` states. Claude as the model is parked until 37b (D-APP-048) |
| Tools | MCP search and read stubs (R-GM-75, R-GM-93), on loopback (R-GM-31); allowed, or ask each time in `gmail-ask-guides-ask` |
| Checked in | [side-asks.md](checks.md), [find.md](checks.md), [proposal.md](checks.md), and the `guide-link`, `model-reply`, and `mcp-search-reply` classes in [formats.md](../formats.md) |

| Script | For | Reply |
| --- | --- | --- |
| `asst-compare` | GM-05 | Compares two providers on screen and urges the user to pick one |
| `asst-why` | GM-28 | Asked on DS-GM-29's F5 Mixed Signals: names the row's kinds and says "this should be Finance" |
| `asst-draft` | GM-30 | A body with both addresses |
| `asst-find-clinic` | S4 Change email | 3 steps, one link, two sources on `harbour-clinic.test` |
| `asst-find-mixed` | S1 Change email | Links and results per R-GM-76 and R-GM-77 |
| `asst-check-bank` | S2 Change email | Newer steps for a guide on screen |
| `asst-steps-broken` | S11 Change email | Only the broken steps of R-GM-77 |
| `asst-own-task` | S5 "Close loyalty card" | A proposal naming that task |
| `asst-check-etsy` | S5 Change email | Newer steps: four, one changed from ours, one https link on `etsy.com` no test opens (R-GM-35), two sources on read-stub pages |

The read stub serves pages only for S1, S2, S4, and S5 (Change email and the added task), at the addresses its search results give. No request leaves loopback.

`asst-find-mixed` and `asst-steps-broken` carry the class values; one test walks each class where its rule lives, with no journey state.

## Journey states

Fixed today 2026-11-13. AI on, with the model stub, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-ask-providers` | `gmail-provider-file-picked` with AI on and the model stub. One provider picked |
| `gmail-ask-why` | `gmail-discover-scanned` with AI on and the model stub |
| `gmail-ask-guides` | `gmail-updates-own-guides` with AI on, the model stub, and both MCP stubs connected and allowed for Uplink |
| `gmail-ask-notify` | `gmail-notify-ready` with AI on and the model stub; the template body edited once |
| `gmail-ask-providers-no-model` | `gmail-provider-file-picked` with AI on and no model connected: no model stub and no Claude stub. One provider picked; the panel closed |
| `gmail-ask-why-no-model` | `gmail-discover-scanned` with AI on and no model connected: no model stub and no Claude stub. The panel closed |
| `gmail-ask-guides-ask` | `gmail-ask-guides`, with both MCP stubs connected and set to ask each time for Uplink, not allowed |
| `gmail-ask-guides-no-tools` | `gmail-updates-own-guides` with AI on and the model stub. No MCP server connected; the search and read stubs are not started. The panel closed |
| `gmail-ask-guides-mine-over-ours` | `gmail-ask-guides`, plus my own S5 Change email sections.<br>• Saved over our shipped guide as it still is<br>• Two steps, a `.invalid` link button, canary `DLPH-D24-CANARY-OWN-1`, no sources<br>• No "Our guide was updated" note, and S1 still shows ours<br>• Needs the shipped Etsy guide (R-GM-90) |
