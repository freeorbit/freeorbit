# Guides tab: data

### D25. Guides runs

Covers: GM-35, GM-36, GM-37, GM-38, GM-39, GM-40
Starts from: `gmail-gtab-first`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Base | D23 `small` (40 services) and `typical` (R-88), catalog v1 |
| Markers | `DLPH-D25-`; pages `DLPH-D25-PAGE-<n>` |
| Stand-in | Claude stub with web search and web fetch, errors, and the key canary (R-57 to R-59) |
| Spend | Fixed usage per script (R-81) |
| Checked in | [tab.md](tab.md) to [review.md](review.md) |

| Script | Services | The stub plays | Outcome |
| --- | --- | --- | --- |
| `fetch-found` | S4 and 12 extras | Search, 2 pages on the service's domain, a guide | Found, to Review |
| `fetch-delete-task` | S1 Delete account | As found | Found, kept on this computer by GM-41 |
| `fetch-help-elsewhere` | S6 | Help only on `helpdesk-host.test` | Left out with the reason |
| `fetch-refused` | S11 | A page answers 403 | Left out: "help page refused the request" |
| `fetch-bad-link` | 2 extras | An http link; a source off the domain, or not read | Not kept, with the reason |
| `fetch-timeout` | 1 extra | 504 timeout_error | Failed; the run goes on |
| `fetch-busy` | 2 extras | 529, then 429 | Failed; the run goes on |
| `fetch-no-domains` | "Bakery Club", added by name | Nothing | Left out: no domains |
| `check-same` | S2 | The steps still match | New date and sources only |
| `check-changed` | S9 | New steps | A found guide; ours behind the switch |

D26, the catalog scratch copy, is in [scratch.md](scratch.md).
