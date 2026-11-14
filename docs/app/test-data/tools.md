# App test data: tools

Flows: none
Covers: APP-32, APP-33

Both are high risk. They rely on the `tool-reply` and `install-lines` classes in [formats.md](formats.md#input-classes).

Shared rules used here: R-APP-20, R-APP-31, R-APP-44.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-APP-50 | Stand-ins | craft | Two MCP-over-HTTP stand-ins log every call: `tools.test` on loopback, and `tools-far.test` at 198.51.100.20 | APP-32, APP-33 | 2026-11-14 |

## Datasets

### DS-APP-7. Tool servers

Covers: APP-32, APP-33
Starts from: `app-ai-local`, `app-tools-two`

| | |
| --- | --- |
| Seed and size | `1114`, medium |
| Stand-ins | R-APP-50's two servers: `tools.test` with 1 search tool, `tools-far.test` with a search and a page reader; a model stand-in whose reply asks for a tool call |
| Markers | Tool text carries `APPCANARY-tool-NNNN` instruction canaries |

## Journey states

| State | What is already done |
| --- | --- |
| `app-tools-two` | `app-ai-local` with both servers; Uplink's tool lines at Ask each time |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| tl-01 | GM-29's chain, Search the web then Read a web page, at Ask each time: yes, then no | Only the first call is in the log; the second asks once its text is known | APP-33 | R-APP-50 | stored in `app-tools-two`, run |
| tl-02 | A second server that also fits a matched line is added | The line asks me to pick before the next send | APP-33 | | stored in `app-tools-two`, add |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-30 | gap | Trust | When a server's tools change after I picked one for a line, is the pick kept or asked again? | APP-33 |
| G-APP-31 | gap | Input shape | Is a tool reply that is an image or a resource link dropped, or shown as nothing to read? | APP-32 |
