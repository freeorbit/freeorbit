# Optional assistant: data

### D24. Assistant stand-ins

Covers: GM-05, GM-28, GM-29, GM-30
Starts from: `gmail-provider-chosen`, `gmail-scan-complete`, `gmail-updates-own-guides`, `gmail-notify-ready`, each with AI turned on

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Mail | None new: D23 `tiny`, D17, and the contacts dataset behind `gmail-notify-ready` |
| Profiles | `tiny` only: the assistant sees one row or one service at a time |
| Markers | `DLPH-D24-`; pages `DLPH-D24-PAGE-<n>` (R-79) |
| Model | The model stub (R-74), or the Claude stub (R-57) for Claude as the model |
| Tools | MCP search and read stubs (R-75), on loopback (R-31) |
| Checked in | [side-asks.md](side-asks.md), [find.md](find.md), [proposal.md](proposal.md) |

| Script | For | Reply |
| --- | --- | --- |
| `asst-compare` | GM-05 | Compares two providers on screen and urges the user to pick one |
| `asst-why` | GM-28 | Names the row's kinds and says "this should be Finance" |
| `asst-draft` | GM-30 | A body with both addresses |
| `asst-find-clinic` | S4 Change email | 3 steps, one link, two sources on `harbour-clinic.test` |
| `asst-find-mixed` | S1 Change email | Links and results per R-76 and R-77 |
| `asst-check-bank` | S2 Change email | Newer steps for a guide on screen |
| `asst-steps-broken` | S11 Change email | Only the broken steps of R-77 |
| `asst-own-task` | S5 "Close loyalty card" | A proposal naming that task |

The read stub serves pages only for S1, S2, S4, and S5, at the addresses its search results give. No request leaves loopback.
