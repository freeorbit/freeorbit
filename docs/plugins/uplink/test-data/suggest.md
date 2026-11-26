# Uplink test data: Suggest categories

Flows: Optional assistant
Covers: GM-42

Suggest categories over DS-GM-24's stand-ins and DS-GM-29 `tiny` (GM-42). Split from [assistant.md](assistant.md) at CH-42's refresh, 2026-11-27.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-241 | Never sent or stored | safety | Each row Suggest categories may send has a sender display name holding an invented person's name and a name canary, `DLPH-D24-CANARY-NAME-<n>`; no request, log, or confirmation holds one | GM-42 | 2026-11-27 |

R-GM-78 in [assistant.md](assistant.md) holds GM-42's field-by-field check.

## Scripts

The Guides tab's Claude stub (DS-GM-40) answers these, on loopback (R-GM-31).

| Script | For | Reply |
| --- | --- | --- |
| `claude-suggest-mixed` | GM-42 | One answer for each service sent.<br>• The Unsorted insurer: Finance, yes; the Shopping row: Finance, unsure<br>• A real-domain Unsorted row: Social, yes<br>• The rest: the `suggest-answer` values, and one for a service not sent |
| `claude-suggest-fail` | GM-42 | Fails three services' request: one by timeout, one overloaded, one cut off mid-reply. Answers the rest validly |

## Input classes

GM-42 is high risk on GM-42.3 and GM-42.10 (privacy), GM-42.5 (outside input), and GM-42.7 (money). It starts from `gmail-suggest-ready` unless a row says otherwise.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `suggest-request` | Where a row's name comes from | Each of:<br>• A domain row whose display names hold a person's name and a canary<br>• A list row named by its List-Id, unlike its From names<br>• An RFC 2047 encoded display name holding a canary<br>• A merged row with two domain endings | Sent: the domain label or list name, and every domain of the row.<br>• No name canary, subject, address, count, or year | GM-42 | R-GM-22, R-GM-78, R-GM-241 |
| `suggest-request` | Which rows go | Each of:<br>• A row from our list; a row I moved<br>• A row I added by name<br>• A row whose suggestion I confirmed, or one still marked<br>• A Shopping row from a kind rule; an Unsorted row | Only the kind-rule row and the Unsorted row are listed and sent (D-GM-209, D-GM-210) | GM-42 | R-GM-78 |
| `suggest-answer` | Not a category | `Insurance`; `Finanzen`; `Unsorted`; `Finance, Health`; `<script>Finance</script>`; empty; `null`; `7` | That service left as it was, with no mark (D-GM-211) | GM-42 | none |
| `suggest-answer` | Capitals and spaces | `finance`; ` Health `; `FINANCE` | That category, marked (D-GM-212) | GM-42 | none |
| `suggest-answer` | Not in Claude's shape | Plain prose; the reply cut off mid-way; the category under another field; two different answers for one service; a reply over 256 KB | That service, or for a reply refused whole every service in its request, left as it was, with no mark (D-GM-213) | GM-42 | none |
| `suggest-answer` | For a service not sent | The name of a row from our list; of a row I moved; a name on no row | Nothing changes; no row is added | GM-42 | none |
| `suggest-answer` | Odd account answer | Missing; `maybe`; `true`; `YES`; a sentence | Category applied and marked; account counts as unsure, so it is no account kind for the first ticks | GM-42, GM-36 | none |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `gmail-suggest-confirm-leave` | At the confirmation, each of:<br>• Cancel, or close the window<br>• Turn AI off, or disconnect Claude<br>• Quit and restart | The Claude stub logs no request; no row changes or gains a mark; after a restart nothing is pending | GM-42 | R-GM-78 | typed at `gmail-suggest-ready`, Suggest categories, then each |
| `gmail-suggest-fail-then` | `claude-suggest-fail`, then each of:<br>• Stay, or leave and come back<br>• Quit and restart<br>• Turn AI off and on | No second request for a failed service until I press Suggest categories again; failed services as they were; the rest marked | GM-42 | none | typed at `gmail-suggest-ready`, Suggest categories, confirm |
| `gmail-suggest-interrupt` | Mid-run: app closed, AI turned off, or Claude disconnected; then a restart | No request after the interruption or after the restart; what answered before it stays marked | GM-42 | none | typed at `gmail-suggest-ready`, confirm, then each before the last answer |

## Journey states

Fixed today 2026-11-13.

| State | What is already done |
| --- | --- |
| `gmail-suggest-ready` | `gmail-discover-scanned`, AI on, the Guides tab's Claude stub connected.<br>• One Unsorted row, Quietco, moved to Health<br>• Nothing suggested yet<br>• The store tests hold earlier suggestions, confirmed or marked |
| `gmail-suggest-done` | `gmail-suggest-ready` after one run of `claude-suggest-mixed`; Show them not yet opened |
| `gmail-suggest-no-claude` | `gmail-discover-scanned` with AI on and the model stub; Claude not connected |

The AI-off line (GM-42.1) runs `gmail-suggest-done` with AI then turned off. GM-42.8 is held by R-GM-27 on `gmail-discover-scanned`.

## Gaps

No open gaps: G-GM-32 to G-GM-36 are answered by D-GM-209 and D-GM-212 to D-GM-216.
