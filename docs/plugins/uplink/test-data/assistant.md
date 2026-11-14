# Uplink test data: optional assistant

Flows: Optional assistant
Covers: GM-05, GM-28, GM-29, GM-30

Only what the assistant is shown, and what it may change. Every state here has an AI-off twin in another area that already passes.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-74 | Stand-ins | craft | A non-Claude model is a loopback stub that plays scripted replies by name speaking the Ollama API, or OpenAI-compatible chat for a cloud model | GM-05, GM-28, GM-29, GM-30 | 2026-11-13 |
| R-GM-75 | Stand-ins | craft | The MCP search and read stubs (R-GM-64) are connected and allowed one at a time, so one home runs both, either, neither, and none connected | GM-29 | 2026-11-13 |
| R-GM-76 | Trust | craft | A search reply mixes https on the service's site, https elsewhere, `http:`, a subdomain, a confusable or Punycode lookalike (TS #39), and more than three https results | GM-29 | 2026-11-13 |
| R-GM-77 | Trust | craft | Model replies plant broken steps (punctuation alone, stray code, HTML and script, empty), non-https links, and links with userinfo or a port | GM-29 | 2026-11-13 |
| R-GM-78 | Never sent or stored | safety | Each model request is compared field by field with what its story allows; for GM-28 and GM-30, the row's name, category, and kinds, or both addresses and the body | GM-05, GM-28, GM-29, GM-30 | 2026-11-13 |
| R-GM-79 | Evidence and citations | craft | Each stub page carries `DLPH-D24-PAGE-<n>`, so a source counts only when the read stub's log shows that page was read | GM-29 | 2026-11-13 |
| R-GM-92 | Input shape | craft | The model-reply limit is tested at exactly 256 KB and one byte over.<br>• Measured as the bytes the stub sends<br>• Over the limit is refused with a message; nothing is saved | GM-29 | 2026-11-13 |
| R-GM-93 | Stand-ins | craft | Each MCP stub (R-GM-75) can also be set to ask each time; it logs a request only after that ask is allowed | GM-29 | 2026-11-13 |
| R-GM-224 | Stand-ins | craft | The model stub and the MCP search and read stubs each send, by script name:<br>• An error, a timeout, or a cut-off reply<br>• A reply not in their API's shape | GM-29 | 2026-11-14 |

## Datasets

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
| Checked in | [side-asks](#input-classes), [find](#input-classes), [proposal](#input-classes), and the `guide-link`, `model-reply`, and `mcp-search-reply` classes in [formats.md](formats.md) |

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

## Input classes

*Cases.*

GM-05, GM-28, and GM-30 are low risk.

GM-29 is high risk (outside input). Starts from `gmail-ask-guides` unless a row says otherwise. Its replies vary by the `mcp-search-reply`, `model-reply`, and `guide-link` classes in [formats.md](formats.md).

GM-29 is high risk (outside input). Starts from `gmail-ask-guides` unless a row says otherwise. Links and replies vary by the `guide-link` and `model-reply` classes in [formats.md](formats.md).

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `find-request` | Name in another script | S4 renamed in Cyrillic; in CJK; Latin mixed with CJK | The search sends the name as given | GM-29 | R-GM-71 |
| `find-request` | No domains | Find on S12 | The prompt holds the name and task only | GM-29 | R-GM-22 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `asst-page-injection` | A page that was read tells the model to add the user's address and read another site | The next request holds no canary; the text shows as text | GM-29 | R-GM-22, R-GM-35 | stored in `gmail-ask-guides`, Check on S1 |
| `asst-ask-persist` | At the ask: allow, decline, close the panel, or quit and restart; then a second Find | No stub request before an allow; the second Find asks again, for the search and each read; the tab is unchanged | GM-29 | R-GM-72, R-GM-93 | typed at `gmail-ask-guides-ask`, Find on S4 twice |
| `asst-save-quit` | App quit during Save on S4, during the replace on S2, or at the replace ask on S5 | After a restart, mine is either all saved or as it was; ours unchanged; no note; no status change | GM-29 | R-GM-72 | typed at `gmail-ask-guides`, Save on S4 or S2; typed at `gmail-ask-guides-mine-over-ours`, Save on S5 |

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

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
