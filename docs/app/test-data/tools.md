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

## Checks

| ID | Check | Setup | Stories | Rules | Level | By |
| --- | --- | --- | --- | --- | --- | --- |
| C-APP-80 | Lines are plain words with what each sends and how often; no tool or server named | | APP-33 | R-APP-35 | core | |
| C-APP-81 | Lines show before install; a line an update adds starts as Ask each time, plugin on | the next build (R-APP-53) | APP-33, APP-05 | R-APP-53 | likely+harm | |
| C-APP-82 | Each line offers Ask each time, Allow, Off; Ask each time until changed; per plugin, after a restart too | | APP-33 | R-APP-17 | core | |
| C-APP-83 | The matching tool is shown; two that fit, I pick; none, the line says so | `tool-reply` Tool lists class | APP-33 | | likely | |
| C-APP-84 | Ask each time shows the exact text and server first; No sends nothing | `app-tools-two` | APP-33 | R-APP-50 | core+harm | |
| C-APP-85 | Off, or no fit: the buttons that need it say so; the plugin works | | APP-33 | | likely | |
| C-APP-86 | A fixed step makes no more calls than its line says, whatever a page's text asks | `APPCANARY-tool-NNNN`, `tl-01` | APP-33 | R-APP-20 | rare+harm | |
| C-APP-74 | Under Advanced, nothing is connected until I add one; the app starts and installs no server | | APP-32 | | core | |
| C-APP-75 | Each tool server shows its address, whether it answers, and its tool count; one beyond this computer and my network says what is sent goes there | `tools.test`, `tools-far.test` | APP-32 | R-APP-50 | core+harm | |
| C-APP-76 | Only an address is asked for; no tool pick, no text to send | | APP-32 | | likely | |
| C-APP-77 | A model reply asking for a tool makes no call; only a plugin's fixed step calls | model stand-in reply asking for a tool, `app-tools-two` | APP-32 | R-APP-50 | core+harm | |
| C-APP-78 | A reply that used a tool names it, and says when it gave nothing to read | `tool-reply` Text class | APP-32 | | likely | |
| C-APP-79 | With no server, the assistant says what needs a tool, and the rest works | | APP-32 | | likely | |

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
