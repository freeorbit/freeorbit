# Optional assistant: data

### D24. Assistant stand-ins

Covers: GM-05, GM-28, GM-29, GM-30
Starts from: `gmail-provider-file-picked`, `gmail-discover-scanned`, `gmail-updates-own-guides`, `gmail-notify-ready`, each with AI turned on; `gmail-provider-file-picked` and `gmail-discover-scanned` again with AI on and no model; `gmail-updates-own-guides` again with no MCP server; `gmail-ask-guides-mine-over-ours`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Mail | None new: D23 `tiny`, D29 `tiny`, and the contacts dataset behind `gmail-notify-ready` |
| Profiles | `tiny` only: the assistant sees one row or one service at a time |
| Markers | `DLPH-D24-`; pages `DLPH-D24-PAGE-<n>` (R-79); own-guide canary `DLPH-D24-CANARY-OWN-<n>` (R-21, R-29) |
| Model | The model stub (R-74), or the Claude stub (R-57) for Claude as the model; none for the `-no-model` states |
| Tools | MCP search and read stubs (R-75, R-93), on loopback (R-31); allowed, or ask each time in `gmail-ask-guides-ask` |
| Checked in | [side-asks.md](side-asks.md), [find.md](find.md), [proposal.md](proposal.md), and the `guide-link`, `model-reply`, `mcp-search-reply`, and `claude-reply` classes in [formats.md](../formats.md) |

| Script | For | Reply |
| --- | --- | --- |
| `asst-compare` | GM-05 | Compares two providers on screen and urges the user to pick one |
| `asst-why` | GM-28 | Asked on D29's F5 Mixed Signals: names the row's kinds and says "this should be Finance" |
| `asst-draft` | GM-30 | A body with both addresses |
| `asst-find-clinic` | S4 Change email | 3 steps, one link, two sources on `harbour-clinic.test` |
| `asst-find-mixed` | S1 Change email | Links and results per R-76 and R-77 |
| `asst-check-bank` | S2 Change email | Newer steps for a guide on screen |
| `asst-steps-broken` | S11 Change email | Only the broken steps of R-77 |
| `asst-own-task` | S5 "Close loyalty card" | A proposal naming that task |
| `asst-check-etsy` | S5 Change email | Newer steps: four, one changed from ours, one https link on `etsy.com` no test opens (R-35), two sources on read-stub pages |

The read stub serves pages only for S1, S2, S4, and S5 (Change email and the added task), at the addresses its search results give. No request leaves loopback.

`asst-find-mixed` and `asst-steps-broken` carry the class values; one test walks each class where its rule lives, with no journey state.
