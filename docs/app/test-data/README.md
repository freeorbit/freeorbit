# App test data

Written blind from the overview, stories, flows, personas, and the rules in [core.md](core.md) and [formats.md](formats.md). Process: [test-data-process.md](../../workflow/test-data-process.md).

Updated: 2026-11-16

Status: first draft for APP-01 to APP-25, APP-27, and APP-29 to APP-37. Nothing is built yet.

## Areas

Each flow area holds its rules, datasets, states, input classes, edge cases, and gaps. The shared rules, personas, and size profiles are in [core.md](core.md). Format input classes are in [formats.md](formats.md), and the plain meanings of the words the rows use in [glossary.md](glossary.md).

<!-- areas -->
| File | Flows | Datasets | Stories |
| --- | --- | --- | --- |
| [core.md](core.md) | Every area | none | none |
| [formats.md](formats.md) | Every area | none | none |
| [ai-setup.md](ai-setup.md) | Turn AI on later | DS-APP-5 | APP-12, APP-13, APP-14, APP-15, APP-17, APP-44 |
| [appearance.md](appearance.md) | Choose appearance | DS-APP-11 | APP-22, APP-25, APP-26, APP-39, APP-40, APP-41, APP-42, APP-43 |
| [assistant.md](assistant.md) | Use a plugin's assistant | DS-APP-6 | APP-16, APP-29, APP-30, APP-31 |
| [backup.md](backup.md) | Back up and restore | DS-APP-9 | APP-21 |
| [glossary.md](glossary.md) | Every area | none | none |
| [launch.md](launch.md) | First run, Resume a paused journey | DS-APP-1 | APP-01, APP-02, APP-10, APP-11 |
| [plugins.md](plugins.md) | Install a plugin; Turn off, uninstall, or delete data | DS-APP-2 | APP-03, APP-04, APP-06, APP-07, APP-08, APP-09, APP-28 |
| [release.md](release.md) | Release a version | DS-APP-12 | APP-27, APP-34, APP-35, APP-36, APP-38 |
| [settings.md](settings.md) | Move the data folder | DS-APP-10 | APP-18, APP-19 |
| [shared/](shared/README.md) | Every area | none | none |
| [tools.md](tools.md) | none | DS-APP-7 | APP-32, APP-33 |
| [updates.md](updates.md) | Update the app | DS-APP-8 | APP-05, APP-20 |
| [workspace.md](workspace.md) | none | DS-APP-3, DS-APP-4 | APP-23, APP-24, APP-37 |
<!-- /areas -->

Waiting for their chunks (36, 37a, 19j): APP-26, APP-28, APP-38, and APP-39 to APP-44.

## Proof

Acceptance lines no test can prove, as [test-data-formats.md](../../workflow/test-data-formats.md#acceptance-lines-and-what-proves-them) says. `walk` is a walk through the app by hand, on the sign-off page of the next chunk that names the story.

| Line | By |
| --- | --- |
| APP-14.2 | walked 38i2 |
| APP-01.1 | walked 38i |
| APP-07.1 | walked 38i |
| APP-07.4 | walked 38i |
| APP-16.2 | walk |
| APP-19.2 | walk |
| APP-25.6 | walk |
| APP-36.3 | walk |

## Refresh history

Newest first. One line per refresh: the day, what changed, and the stories it was for.

- 2026-11-16: lean prune under D-WF-101: 14 rules with no leak or loss tie dropped, with their citations; G-APP-39 closed by the drop of R-APP-16. No story changed.
- 2026-11-15: 38m, kit v0.69: the seven check rows leave, four walks become proof rows, and `up-02` no longer names APP-11. R-APP-26 reads plainly, in the words Ken chose, which closes G-APP-40. APP-01, APP-04, APP-11, APP-16, APP-19, APP-25, APP-36.
- 2026-11-14: Lantern out (D-APP-052); the built-ins and the next build (R-APP-53) in its place, and plugin text they do not ship as input classes (R-APP-54). APP-04, APP-05, APP-08, APP-11, APP-20, APP-23, APP-24, APP-33.

## Dropped

Rows the owner dropped as not worth testing. The designer never proposes them again, and their IDs are never reused.

| ID | What | Why | Dropped |
| --- | --- | --- | --- |
| R-APP-05 | With every default left, first launch through the catalog opens no outbound connection; the test watches every socket, loopback stand-ins included | Ken, 38i start, 2026-11-15: no network watch; the update check off by default is the test. | 2026-11-15 |
| R-APP-48 | A hand-over opens no outbound connection; the socket watch runs from the preview to Downlink's count | Ken, 38i start, 2026-11-15: no network watch; the update check off by default is the test. | 2026-11-15 |
| R-APP-22 | The repo never holds a real API key, the real signing key, real mail, or real model weights; a model stand-in is a small file | Ken, 38i2 start, 2026-11-15: gitleaks blocks keys; no weights check wanted. | 2026-11-15 |
| R-APP-49 | The machine's memory is a value the test sets: above, at, and below the model's need | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-14 | Spend is asserted from the stand-in's usage numbers and a price table fixed in the test, never from today's real prices | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-15 | Monthly spend data puts replies on both sides of a local month boundary, in one zone ahead of UTC and one behind | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-16 | Every step's data runs with AI off and no model downloaded; AI stories get data only for what the assistant is shown | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-19 | Every dataset uses the built-in Uplink and Downlink as its plugins; no test-only or invented plugin | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-24 | Contrast uses the WCAG 2.2 relative-luminance formula (SC 1.4.3, 1.4.11): text 4.5:1, large text and controls 3:1; data sits at each threshold and just under | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-25 | The update feed is static JSON signed with a test key.<br>• It holds `version`, `notes`, and `pub_date` (RFC 3339)<br>• It holds each platform's `url` and `signature` | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-26 | Only a release or release-candidate version tag starts a build | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-28 | The OpenAI-compatible stand-in follows OpenAI's public Chat Completions and Models shapes; a refusal uses the `error.message` body | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-29 | The Claude stand-in follows Anthropic's Messages API: `usage.input_tokens`, `usage.output_tokens`, `usage.server_tool_use.web_search_requests`, `stop_reason`, and the `error` body; one variant ends the stream with no usage | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-30 | The Ollama stand-in follows Ollama's public API (`/api/tags`, `/api/chat`), reached on loopback, private, and public test addresses | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-34 | A help strip, and a guide's tasks, sections, steps, links, sources, and checked dates (ISO 8601 date), carry each field the stories name; a shape check confirms each one | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-39 | Catalog entries for plugins, looks, and themes carry each field the stories name.<br>• Pictures come from the catalog stand-in only<br>• Name, purpose or author, picture, and kind<br>• The looks a theme is for, installed state, and last-checked date | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-APP-54 | Plugin text the built-ins do not ship is an input class, never a test plugin:<br>• No delete lines<br>• An unknown line kind<br>• Outside text in a line | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
