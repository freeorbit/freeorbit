# App test data: appearance

Flows: Choose appearance
Covers: APP-22, APP-25, APP-43. APP-26 and APP-39 to APP-42 wait for chunk 36.

## Datasets

### DS-APP-11. Windows and long text

Covers: APP-22, APP-25
Starts from: `app-small`, `app-medium`

| | |
| --- | --- |
| Seed and size | `1114`, medium |
| Window sizes | 800×560, 1099×700, 1100×700, 1920×1080 |
| Long text | A 300-character service name with no spaces; a 40-column table; an 8-task guide (DS-APP-3) |
| Edges | Each at 1100×700 and 1920×1080:<br>• Uplink's Checklist with its list and the open service<br>• Uplink's Tell with 12 people and a 40-line message<br>• one person's name 300 characters with no spaces<br>• the assistant panel open |
| Widths dragged | Each edge at and one past its limits:<br>• list 239, 240, 600, 601<br>• assistant panel 279, 280, 600, 601<br>• a list's item held at 480, tried at 479<br>• the page beside the assistant held at 720, tried at 719<br>• at 1100×700, the list and the assistant panel both open |

A passing run shows each dragged width inside its limits, a long name wrapping in a 240-wide list, and the same widths after a real quit and relaunch. A double-click or Enter puts the default width back. With AI off, the list and Tell edges work the same.

### DS-APP-13. Look and theme files

Covers: APP-43
Starts from: `app-small`, `app-look-local`, `app-look-harbor`

| | |
| --- | --- |
| Seed and size | `1114`, small; medium and large add nothing |
| Files on my computer | In `Looks/` under the run's temp home (R-APP-06, R-APP-55):<br>• `tide-look`: Tide by Ilse Marten, `ilse.marten@example.org`<br>• It offers Square and Round corners, and holds `APPCANARY-look-0001`<br>• `tide-theme`: light and dark, every text pair at 4.6:1 or more<br>• `tide-faults`: each fault of "Many faults at once"<br>• one file for each `look-file` and `look-file-pick` value |
| Catalog stand-in | `catalog.test` lists one community look, Harbor, by Joris Delmar, `joris.delmar@example.net` |
| AI | Off, no model downloaded |

A passing run shows:

- four sentences from the check on `tide-faults`, one for each fault;
- Tide loaded, shown as Not from the catalog, and still in use after a real quit and relaunch;
- Breeze back once Tide is removed;
- the data folder's hash unchanged outside the appearance setting (R-APP-40), and `tide-look`'s hash the same after remove as at load (R-APP-55).

## Look files: input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `look-file-pick` | Any name | spaces; `Mörk ルック` in NFC and NFD; 200 characters | Loads | APP-43 | R-APP-23 |
| `look-file-pick` | Cannot be read | a folder; no read permission; deleted between pick and load | Says it cannot read it; nothing changes | APP-43 | R-APP-40 |
| `look-file-pick` | Endless or huge | a 2 GB file; a named pipe that never ends | Refused as too big, without hanging | APP-43 | R-APP-23 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `appearance-local-changed` | After a quit, `Looks/tide-look` is, then the app relaunches:<br>• left as it was<br>• edited to add `url(https://beacon.invalid/t.png)` and an unknown key<br>• deleted<br>• grown past 256 KB | The edited file is never drawn.<br>• Tide stays as checked (APP-43.7)<br>• Plugin data is unchanged | APP-43 | R-APP-17, R-APP-23 | stored in `app-look-local`, then quit and relaunch |
| `appearance-local-same-name` | A file with Harbor's name and id is loaded. Axes:<br>• Harbor in use or not<br>• then the local one removed, or Harbor | The local one is marked Not from the catalog.<br>• It is listed beside Harbor (APP-43.8)<br>• Removing one leaves the other<br>• Breeze comes back only when the one in use goes | APP-43 | R-APP-23, R-APP-55 | stored in `app-look-harbor`, then load from file |

## Journey states

| State | What is already done |
| --- | --- |
| `app-look-local` | `app-small`; Tide and its theme loaded from `Looks/` and in use, shown as Not from the catalog |
| `app-look-harbor` | `app-small`; Harbor installed from `catalog.test` and in use; Tide not loaded |

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-APP-55 | State | craft | A loaded look file sits in the run's temp home, outside the data folder.<br>• Its hash is taken at load and again after remove<br>• Only the test changes it, between steps | APP-43 | 2026-11-25 |
