# App test data

Written blind from the overview, stories, flows, personas, and the rules in [core.md](core.md) and [formats.md](formats.md). Process: [test-data-process.md](../../workflow/test-data-process.md).

Updated: 2026-12-13

Status: first draft for APP-01 to APP-25, APP-27, and APP-29 to APP-37. Nothing is built yet.

## Areas

Each flow area holds its rules, datasets, states, input classes, edge cases, and gaps. The shared rules, personas, and size profiles are in [core.md](core.md). Format input classes are in [formats.md](formats.md), and the plain meanings of the words the rows use in [glossary.md](glossary.md).

<!-- areas -->
| File | Flows | Datasets | Stories |
| --- | --- | --- | --- |
| [core.md](core.md) | Every area | none | none |
| [formats.md](formats.md) | Every area | none | none |
| [ai-setup.md](ai-setup.md) | Turn AI on later | DS-APP-5 | APP-12, APP-13, APP-14, APP-15, APP-17, APP-44 |
| [appearance.md](appearance.md) | Choose appearance; Choose a look and theme; Install a community look or theme | DS-APP-11, DS-APP-13 | APP-22, APP-25, APP-26, APP-39, APP-40, APP-41, APP-42, APP-43 |
| [assistant.md](assistant.md) | Use a plugin's assistant | DS-APP-6 | APP-16, APP-29, APP-30, APP-31 |
| [backup.md](backup.md) | Back up and restore | DS-APP-9 | APP-21 |
| [glossary.md](glossary.md) | Every area | none | none |
| [launch.md](launch.md) | First run, Resume a paused journey | DS-APP-1 | APP-01, APP-02, APP-10, APP-11, APP-46, APP-47 |
| [plugins.md](plugins.md) | Install a plugin; Turn off, uninstall, or delete data | DS-APP-2 | APP-03, APP-04, APP-06, APP-07, APP-08, APP-09, APP-28 |
| [release.md](release.md) | Release a version | DS-APP-12 | APP-27, APP-34, APP-35, APP-36, APP-38 |
| [settings.md](settings.md) | Move the data folder, Remove saved sign-ins | DS-APP-10 | APP-18, APP-19, APP-45, APP-48, APP-49 |
| [shared/](shared/README.md) | Every area | none | none |
| [tools.md](tools.md) | none | DS-APP-7 | APP-32, APP-33 |
| [updates.md](updates.md) | Update the app | DS-APP-8 | APP-05, APP-20 |
| [workspace.md](workspace.md) | none | DS-APP-3 | APP-23, APP-24, APP-37 |
<!-- /areas -->

Waiting for their chunks (37a, 19j): APP-28 and APP-38.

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
| APP-20.1 | walked CH-91 |
| APP-25.6 | walked 37r |
| APP-34.1 | walked CH-92 |
| APP-36.3 | walk |
| APP-44.15 | 37b2 |

## Refresh history

Newest first. One line per refresh: the day, what changed, and the stories it was for.

- 2026-12-13: DS-APP-12 takes the Mac disk image and packed app in every release, a Published row, `release-draft` input classes, rl-01 and rl-02 updated, rl-03 added, three glossary rows; G-APP-60 and G-APP-61 answered by D-APP-182, G-APP-62 by D-APP-183; a proposed APP-27 line declined (APP-27, APP-34, CH-95).
- 2026-12-09: DS-APP-11 catches up with APP-39: Freeorbit as default and reset look, the title bar row, `app-look-system-bar`; G-APP-56 answered by D-DS-221, G-APP-57 to G-APP-59 from the code and D-DS-220; APP-39.16 added (APP-39, CH-93).
- 2026-12-09: DS-APP-12 gains the macOS runs and what stays out of a release; rl-01 gains the macOS failure axis; G-APP-54 answered by D-APP-174 and G-APP-55 by D-APP-173; two glossary rows (APP-34, CH-92).
- 2026-11-25: chunk 36's stories first covered at 39g2b's start: DS-APP-11 and DS-APP-13 widen, the `catalog-look-entry` classes, fixtures `appearance-catalog-reach`, `appearance-catalog-swapped` and `appearance-installed-tampered`, states `app-look-prefs`, `app-look-dusk` and `app-look-dim`, and R-APP-56 and R-APP-57, accepted 2026-11-26. G-APP-50 to G-APP-53 answered by D-APP-095 and APP-40.10, APP-41.8, APP-42.7 and .8; APP-39.13, APP-41.6 and .7 added (APP-26, APP-39 to APP-42).
- 2026-11-25: APP-43 first covered at 39g2's start: DS-APP-13, the `look-file` and `look-file-pick` classes, fixtures `appearance-local-changed` and `appearance-local-same-name`, states `app-look-local` and `app-look-harbor`, and R-APP-55. G-APP-47 to G-APP-49 answered by D-APP-094 and APP-43.6 to .8; APP-43.9 and .10 added (APP-43).
- 2026-11-25: DS-APP-1 gains the launch setting and four states, `app-paused-resume`, `app-paused-catalog`, `app-paused-off-resume` and `app-paused-waiting-resume`; G-APP-12 widens to Resume; R-APP-05 dropped from launch.md's rules line. The designer's gap on Resume with the plugin off or waiting was already answered by D-APP-092 (APP-11).
- 2026-11-19: DS-APP-11 gains the dragged edges and their limits; R-APP-17 covers APP-25. No journey state: the widths live in the window's storage, not the data folder. G-APP-44 to G-APP-46 answered by D-DS-043 (APP-25).
- 2026-11-16: APP-44 first covered at 37a's start: the `claude-reply` classes, the `app-claude` state, fixtures ai-03 to ai-05, and gaps G-APP-41 to G-APP-43, closed the same day by APP-44.14 to .16 (D-APP-070) (APP-44).

- 2026-11-16: one dataset per flow area under D-WF-102: DS-APP-4 joins DS-APP-3; ruleless rows pruned (D-WF-101). No story changed.
- 2026-11-16: lean prune under D-WF-101: 14 rules with no leak or loss tie dropped, with their citations; G-APP-39 closed by the drop of R-APP-16. No story changed.
- 2026-11-15: 38m, kit v0.69: the seven check rows leave, four walks become proof rows, and `up-02` no longer names APP-11. R-APP-26 reads plainly, in the words Ken chose, which closes G-APP-40. APP-01, APP-04, APP-11, APP-16, APP-19, APP-25, APP-36.
- 2026-11-14: Lantern out (D-APP-052); the built-ins and the next build (R-APP-53) in its place, and plugin text they do not ship as input classes (R-APP-54). APP-04, APP-05, APP-08, APP-11, APP-20, APP-23, APP-24, APP-33.

## Dropped

Rows the owner dropped as not worth testing. The designer never proposes them again, and their IDs are never reused.

| ID | What | Why | Dropped |
| --- | --- | --- | --- |
| R-APP-05 | With every default left, first launch through the catalog opens no… | Ken, 38i start, 2026-11-15: no network watch; the update check off by default is the test. | 2026-11-15 |
| R-APP-48 | A hand-over opens no outbound connection; the socket watch runs from… | Ken, 38i start, 2026-11-15: no network watch; the update check off by default is the test. | 2026-11-15 |
| R-APP-22 | The repo never holds a real API key, the real signing key, real mail… | Ken, 38i2 start, 2026-11-15: gitleaks blocks keys; no weights check wanted. | 2026-11-15 |
| R-APP-49 | The machine's memory is a value the test sets: above, at, and below… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-14 | Spend is asserted from the stand-in's usage numbers and a price table… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-15 | Monthly spend data puts replies on both sides of a local month… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-16 | Every step's data runs with AI off and no model downloaded; AI… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-19 | Every dataset uses the built-in Uplink and Downlink as its plugins… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-24 | Contrast uses the WCAG 2.2 relative-luminance formula (SC 1.4.3… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-25 | The update feed is static JSON signed with a test key.; It holds… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-26 | Only a release or release-candidate version tag starts a build | D-WF-101 lean prune | 2026-11-16 |
| R-APP-28 | The OpenAI-compatible stand-in follows OpenAI's public Chat… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-29 | The Claude stand-in follows Anthropic's Messages API… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-30 | The Ollama stand-in follows Ollama's public API (`/api/tags`… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-34 | A help strip, and a guide's tasks, sections, steps, links, sources… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-39 | Catalog entries for plugins, looks, and themes carry each field the… | D-WF-101 lean prune | 2026-11-16 |
| R-APP-54 | Plugin text the built-ins do not ship is an input class, never a test… | D-WF-101 lean prune | 2026-11-16 |
