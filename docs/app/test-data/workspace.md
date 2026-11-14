# App test data: workspace

Flows: none
Covers: APP-23, APP-24, APP-37

APP-24 and APP-37 are high risk. They rely on the `guide` and `handover-payload` classes in [formats.md](formats.md#input-classes).

Shared rules used here: R-APP-17, R-APP-18, R-APP-19, R-APP-20, R-APP-33, R-APP-34, R-APP-36, R-APP-42.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-APP-46 | Trust | craft | Link buttons and sources open through a browser stand-in that records each address; no real browser starts | APP-24 | 2026-11-14 |
| R-APP-47 | Workspaces | craft | Hand-over items carry `APPMARK-uplink-NNNN`; each field the preview does not show carries `APPCANARY-handover-NNNN`; Downlink's store is scanned for both | APP-37 | 2026-11-14 |
| R-APP-48 | Never sent or stored | safety | A hand-over opens no outbound connection; the socket watch runs from the preview to Downlink's count | APP-37 | 2026-11-14 |

## Datasets

### DS-APP-3. Guides and help

Covers: APP-23, APP-24
Starts from: `app-small`, `app-guide-open`, `app-help-hidden`

| | |
| --- | --- |
| Seed and size | `1114`, small |
| Stand-ins | Uplink's step help and its guide for one seeded service; the next build (R-APP-53); the browser stand-in (R-APP-46) |
| Markers | Instruction canaries `APPCANARY-guide-0001` to `-0005` in section text |

The guide is GM-16's guide for one seeded service, its task tabs as Uplink ships them. The canaries sit in a task I add and a pasted note. The canaries sit in seeded Uplink data, never in a build (R-APP-21).

### DS-APP-4. Hand-over

Covers: APP-37
Starts from: `app-medium`, `app-handover-preview`

| | |
| --- | --- |
| Seed and size | `1114`; 1 item at small, 40 at medium, 400 at large |
| Stand-ins | The socket watch |
| Markers | R-APP-47's items and canaries |

## Journey states

| State | What is already done |
| --- | --- |
| `app-guide-open` | `app-small`, Uplink's guide for one seeded service open on its first-open task |
| `app-help-hidden` | `app-guide-open`, help hidden on Uplink's second step only |
| `app-handover-preview` | `app-medium`, Uplink's 40 services in the preview to Downlink |

## Checks

*Guide document.* Relies on the `guide` classes in [formats.md](formats.md#input-classes).

*Hand a list over.* Relies on the `handover-payload` classes in [formats.md](formats.md#input-classes).

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| gd-01 | Add a task, leave the guide, quit, relaunch, reopen | My task is a tab after the plugin's, the same text; the first-open tab shows | APP-24 | R-APP-17 | typed at `app-guide-open`, restart |
| ho-01 | Downlink turned off, or uninstalled, between preview and approve | Refused; nothing passes; Uplink unchanged | APP-37 | R-APP-40 | typed at `app-handover-preview`, approve |
| ho-02 | Kill after approve, at the first item and before the last; at 40 and 400 | As G-APP-18 settles; never an item twice | APP-37 | R-APP-42 | stored in `app-handover-preview`, approve |
| ho-03 | Approve pressed twice quickly; the same list approved again later | One delivery for each approve; the second counts 0 new | APP-37 | R-APP-36 | typed at `app-handover-preview`, approve |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-17 | gap | State | Does a plugin update keep tasks I added to its guide, even one with the same name as a new task? | APP-24 |
| G-APP-18 | gap | State | If the app quits after approve, before Downlink has every item, is the hand-over finished, undone, or offered again? | APP-37 |
| G-APP-19 | gap | State | Can I approve a hand-over with every item left out? | APP-37 |
| G-APP-21 | gap | Input shape | A source's checked date that is not a valid date: is the date hidden, or the source? | APP-24 |
