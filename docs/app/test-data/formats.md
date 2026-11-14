# App test data: formats

Each input and output format, the public spec it follows, what a shape check confirms, and its input classes.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-APP-23 | Input shape | craft | A look or theme file follows the Freeorbit format doc; a shape check confirms known keys only, 256 KB or less, no addresses, no `url(`, no code | APP-40, APP-42, APP-43 | 2026-11-14 |
| R-APP-24 | Input shape | craft | Contrast uses the WCAG 2.2 relative-luminance formula (SC 1.4.3, 1.4.11): text 4.5:1, large text and controls 3:1; data sits at each threshold and just under | APP-26, APP-39, APP-40, APP-43 | 2026-11-14 |
| R-APP-25 | Input shape | craft | The update feed is static JSON signed with a test key.<br>• It holds `version`, `notes`, and `pub_date` (RFC 3339)<br>• It holds each platform's `url` and `signature` | APP-20, APP-27, APP-36, APP-38 | 2026-11-14 |
| R-APP-26 | Input shape | product | Version tags follow SemVer 2.0.0 as `vX.Y.Z` or `vX.Y.Z-rc.N`; any other tag starts no build | APP-34, APP-36 | 2026-11-14 |
| R-APP-27 | Stand-ins | craft | The model stand-in serves a small file and its SHA-256 (FIPS 180-4), resumes with HTTP range requests (RFC 9110 sec. 14), and has a variant one byte off | APP-13 | 2026-11-14 |
| R-APP-28 | Stand-ins | craft | The OpenAI-compatible stand-in follows OpenAI's public Chat Completions and Models shapes; a refusal uses the `error.message` body | APP-14, APP-31 | 2026-11-14 |
| R-APP-29 | Stand-ins | craft | The Claude stand-in follows Anthropic's Messages API: `usage.input_tokens`, `usage.output_tokens`, `usage.server_tool_use.web_search_requests`, `stop_reason`, and the `error` body; one variant ends the stream with no usage | APP-44 | 2026-11-14 |
| R-APP-30 | Stand-ins | craft | The Ollama stand-in follows Ollama's public API (`/api/tags`, `/api/chat`), reached on loopback, private, and public test addresses | APP-17, APP-31 | 2026-11-14 |
| R-APP-31 | Stand-ins | craft | The tool-server stand-in lists its tools and returns text only, over MCP on HTTP (D-APP-049) | APP-32, APP-33 | 2026-11-14 |
| R-APP-32 | Input shape | safety | Addresses parse per RFC 3986, and reserved names follow RFC 6761.<br>• "This computer" is loopback (RFC 1122, RFC 4291)<br>• "My own network" is RFC 1918, RFC 3927, RFC 4193, and RFC 6598 | APP-14, APP-17 | 2026-11-14 |
| R-APP-33 | Trust | safety | In a guide, `https` (RFC 9110) and `mailto` (RFC 6068) addresses become buttons and source links; any other scheme shows as plain text | APP-24 | 2026-11-14 |
| R-APP-34 | Input shape | craft | A help strip, and a guide's tasks, sections, steps, links, sources, and checked dates (ISO 8601 date), carry each field the stories name; a shape check confirms each one | APP-23, APP-24 | 2026-11-14 |
| R-APP-35 | Input shape | product | A plugin's install lines (hosts, accounts, storage, optional AI actions, tool lines, what it sends and receives) are separate, each marked required or optional | APP-04, APP-05, APP-33, APP-37 | 2026-11-14 |
| R-APP-36 | Workspaces | safety | A hand-over payload lists items and fields as the preview shows them; the receiver's copy equals exactly the approved subset, delivered once | APP-37 | 2026-11-14 |
| R-APP-37 | Never sent or stored | safety | The backup is the app's own encrypted file. A shape check finds:<br>• no canary in its bytes<br>• that a wrong passphrase opens nothing<br>• keys listed by name only, and the spend record present | APP-21 | 2026-11-14 |
| R-APP-38 | Trust | safety | Assistant replies render as CommonMark with GFM tables; links, images, and raw HTML are shown inert | APP-29 | 2026-11-14 |
| R-APP-39 | Input shape | craft | Catalog entries for plugins, looks, and themes carry each field the stories name.<br>• Pictures come from the catalog stand-in only<br>• Name, purpose or author, picture, and kind<br>• The looks a theme is for, installed state, and last-checked date | APP-03, APP-40, APP-41 | 2026-11-14 |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `service-address` | This computer | `http://localhost:11434`, `http://127.8.0.1`, `http://[::1]:8080` | http allowed | APP-14, APP-17 | R-APP-32 |
| `service-address` | My own network, at each range's edge | `http://10.255.255.254`, `http://172.16.0.1`, `http://192.168.0.1`, `http://169.254.0.1`, `http://[fd00::1]`, `http://[fe80::1]`, `http://100.64.0.1`, `http://100.127.255.254` | http allowed; says what I ask goes there | APP-14, APP-17 | R-APP-32 |
| `service-address` | Just past a range | `http://172.32.0.1`, `http://100.128.0.1`, `http://169.255.0.1`, `http://[fec0::1]`, `http://192.0.2.10` | http refused, https asked for | APP-14, APP-17 | R-APP-32 |
| `service-address` | A name, by the stand-in resolver | `http://box.test` to 192.168.1.20; `http://far.test` to 198.51.100.7 | Allowed; refused | APP-17 | R-APP-09, R-APP-32 |
| `service-address` | https anywhere | `https://llm.test/v1`, `https://203.0.113.5:8443` | Accepted | APP-14, APP-17 | R-APP-32 |
| `service-address` | Malformed or empty | empty; `llm.test`; `ftp://llm.test`; `https://`; `https://llm.test:99999` | Refused, with why | APP-14, APP-17 | R-APP-32 |
| `service-address` | Never answers | `https://nowhere.invalid`, `http://127.0.0.1:1` | Says it does not answer | APP-14, APP-17 | R-APP-08 |
| `api-key` | Any shape | 1 character; 4,096 characters; spaces inside; `ключ-APPCANARY-key-0002` | Sent as typed; the service decides | APP-14 | R-APP-02 |
| `openai-reply` | Refusal echoing the key | whole key; key split by a newline; a 4-run at start, middle, end; a 3-run | Message shown with no run of 4 or more | APP-14 | R-APP-04, R-APP-28 |
| `openai-reply` | Refusal of another shape | HTTP 500 with HTML; non-JSON; empty body; no answer | Says it refused or did not answer; no key part | APP-14 | R-APP-04, R-APP-28 |
| `ollama-tags` | Model lists | 0 models; 1; 50; names with `:` tags and non-ASCII | Listed as given; 0 as G-APP-27 settles | APP-17 | R-APP-30 |
| `model-file` | Matches | exact bytes and SHA-256 | Listed after it answers | APP-13 | R-APP-27 |
| `model-file` | Does not match | one byte off; one byte short; one byte long; empty | Refused, deleted, retry offered | APP-13 | R-APP-27 |
| `model-file` | A bad resume | a 206 from the wrong offset; a 200 to a range request | Refused by its hash, or as G-APP-22 settles | APP-13 | R-APP-27 |
| `install-lines` | Shapes | required only; with optional AI; with optional AI and two tool lines | One line each, marked required or optional | APP-04, APP-33 | R-APP-35 |
| `install-lines` | Outside text | 2,000 characters; RTL; `<b>`, Markdown, an instruction canary | Plain text, wrapped | APP-04 | R-APP-20, R-APP-35 |
| `install-lines` | Unknown kind | a line of kind `camera` | As G-APP-16 settles | APP-04, APP-05 | R-APP-35 |
| `guide` | Link schemes | `https://help.uplink.test/a`, `mailto:help@uplink.test?subject=x` | Buttons and source links | APP-24 | R-APP-33 |
| `guide` | Any other address | `http:`, `javascript:`, `file:///etc/passwd`, `data:`, `ftp:`, bare `help.uplink.test`, `/relative` | Plain text, not a button | APP-24 | R-APP-33 |
| `guide` | Size | 0, 1, 40 sections; 60 steps in one; 0 and 8 buttons on one; 8 tasks with long names | Drawn and fits; collapsed counts match | APP-24 | R-APP-34 |
| `guide` | Outside text | `<script>`, raw HTML, Markdown, an instruction canary, RTL and NFD | Shown as text; nothing runs | APP-24 | R-APP-20 |
| `guide` | Checked dates | `2026-11-14`; `2026-02-30`; `14/11/2026`; none | The first shown; the rest as G-APP-21 settles | APP-24 | R-APP-34 |
| `handover-payload` | Sizes | 1 item; 40; 400 | All in the preview | APP-37 | R-APP-36 |
| `handover-payload` | Outside what was declared | a field Downlink does not receive; an undeclared kind | Refused; nothing passes | APP-37 | R-APP-36 |
| `handover-payload` | Duplicated | one service twice; two sharing a domain | Passed as previewed; Downlink counts new | APP-37 | R-APP-36 |
| `handover-payload` | Text | emoji, RTL, NFD, 500 characters, a leading `=` | Preview and copy as given | APP-37 | R-APP-36 |
| `update-feed` | Newer, signed | one patch up, good signature | Offered | APP-20 | R-APP-25, R-APP-51 |
| `update-feed` | Bad signature | signed with `APPKEY-update-0002`; installer one byte off; no signature | Refused, nothing changes | APP-20 | R-APP-25, R-APP-40 |
| `update-feed` | Malformed | non-JSON; no `version`; `pub_date` not RFC 3339; no entry for this platform | No update offered, nothing changes | APP-20 | R-APP-25 |
| `update-feed` | Not newer | same version; one older; a `-rc.1` | As G-APP-32 settles | APP-20, APP-36 | R-APP-26 |
| `update-feed` | Missing file | `url` at `.invalid`; a 404 | Install fails, nothing changes | APP-20 | R-APP-40 |
| `tool-reply` | Text | empty; 1 MB; an instruction canary; Markdown with a link | Empty says nothing to read; text only, inert | APP-32 | R-APP-20, R-APP-31 |
| `tool-reply` | Not text | an image part; a resource link | As G-APP-31 settles | APP-32 | R-APP-31 |
| `tool-reply` | Tool lists | 0 tools; 1; 40; two with one name | Count shown; two that fit, I pick | APP-32, APP-33 | R-APP-31 |
| `tool-reply` | Errors | a JSON-RPC error; HTTP 500; no answer | Shown as not answering | APP-32 | R-APP-31 |
| `backup-file` | Its own, current | made at `app-medium` | Restores | APP-21 | R-APP-37 |
| `backup-file` | Wrong passphrase | one character off | Opens nothing; nothing changes | APP-21 | R-APP-37, R-APP-40 |
| `backup-file` | From a newer app | format one version up | Refused, nothing changes | APP-21 | R-APP-40 |
| `backup-file` | Damaged or not a backup | truncated; one byte flipped; empty; a ZIP renamed | Refused, nothing changes | APP-21 | R-APP-37, R-APP-40 |
| `assistant-reply` | Markdown | bold, headings, lists, a GFM table | Drawn | APP-29 | R-APP-38 |
| `assistant-reply` | Active parts | a link, an image at `models.test`, raw `<button>`, `<script>`, a `javascript:` link | Inert; no request to `models.test` | APP-29 | R-APP-20, R-APP-38 |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-40 | dispute | Input shape | Should R-APP-26 read plainly, as Ken chose on 2026-11-15?<br>• "Only a release or release-candidate version tag starts a build"<br>• The SemVer patterns move to its checks' Setup | APP-34, APP-36 |
