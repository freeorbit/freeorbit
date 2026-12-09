# App test data: appearance

Flows: Choose appearance; Choose a look and theme; Install a community look or theme
Covers: APP-22, APP-25, APP-26, APP-39, APP-40, APP-41, APP-42, APP-43

It relies on the `look-file` classes in [formats.md](formats.md#input-classes). Shared rules used here: R-APP-06, R-APP-08, R-APP-13, R-APP-17, R-APP-20, R-APP-21, R-APP-23, R-APP-40.

## Datasets

### DS-APP-11. Windows and long text

Covers: APP-22, APP-25, APP-26, APP-39
Starts from: `app-small`, `app-medium`, `app-look-prefs`, `app-look-dusk`, `app-look-system-bar`

| | |
| --- | --- |
| Seed and size | `1114`, medium |
| Window sizes | 800×560, 1099×700, 1100×700, 1920×1080 |
| Long text | A 300-character service name with no spaces; a 40-column table; an 8-task guide (DS-APP-3) |
| Edges | The page's header row with the window's buttons, in each look, at 800×560<br>Each at 1100×700 and 1920×1080:<br>• Uplink's Checklist with its list and the open service<br>• Uplink's Tell with 12 people and a 40-line message<br>• one person's name 300 characters with no spaces<br>• the assistant panel open |
| Widths dragged | Each edge at and one past its limits:<br>• list 239, 240, 600, 601<br>• assistant panel 279, 280, 600, 601<br>• a list's item held at 480, tried at 479<br>• the page beside the assistant held at 720, tried at 719<br>• at 1100×700, the list and the assistant panel both open |
| Appearance choices | Pairwise, on each edge at 800×560 and 1920×1080:<br>• look: Freeorbit, the default, with Nebula and its own corners<br>• or Breeze, or Harbor from `app-look-dusk`, with its corners<br>• its themes, and Light or Dark<br>• the accent, density, text size, and font<br>The system font is `Tidewater Sans`, set in the run's temp home (R-APP-06)<br>Contrast is checked for every theme, mode, and accent; Nebula's 8 join the count |
| Title bar | Linux and Windows: the look's own, or the system's<br>• set under Appearance<br>• seen only after a real quit and relaunch (R-APP-17)<br>macOS: no choice under Appearance; the system's frame in every look |
| AI | Off, no model downloaded |

A passing run shows each dragged width inside its limits, a long name wrapping in a 240-wide list, and the same widths after a real quit and relaunch. A double-click or Enter puts the default width back. With AI off, the list and Tell edges work the same.

Each screen holds the same things in the same order in Freeorbit, Breeze, and Harbor, and with the system's title bar after a relaunch, still fitting at 800×560; until the relaunch, choosing it changes nothing on screen. The data folder's hash changes only in the appearance setting (R-APP-40).

Reset to defaults gives Freeorbit with Nebula, Dark, Amber, Comfortable, Noto Sans, Normal, and its own corners, and the look's own title bar from the next launch. Harbor, Harbor Dusk, and Fjord stay listed, after Freeorbit and Breeze, but unused.

### DS-APP-13. Look and theme files

Covers: APP-40, APP-41, APP-42, APP-43
Starts from: `app-small`, `app-look-local`, `app-look-harbor`, `app-look-prefs`, `app-look-dusk`, `app-look-dim`

| | |
| --- | --- |
| Seed and size | `1114`, small; medium and large add nothing |
| Files on my computer | In `Looks/` under the run's temp home (R-APP-06, R-APP-55):<br>• `tide-look`: Tide by Ilse Marten, `ilse.marten@example.org`<br>• It offers Square and Round corners, and holds `APPCANARY-look-0001`<br>• `tide-theme`: light and dark, every text pair at 4.6:1 or more<br>• `tide-dim`: passes, every text pair at exactly 4.5:1<br>• `tide-faults`: each fault of "Many faults at once"<br>• one file for each `look-file` and `look-file-pick` value |
| Fonts | `Tidewater Sans` is in the run's temp home; `Nowhere Sans` is on no computer |
| Catalog stand-in | `catalog.test`, Looks and themes, first index, each checked 2026-11-10:<br>• Harbor 1.0, a look by Joris Delmar, `joris.delmar@example.net`<br>• Harbor offers its own theme, Square and Round corners, and `Tidewater Sans`<br>• Harbor Dusk 1.0, a theme for Harbor, by Joris Delmar<br>• Fjord 1.0, a theme for Breeze, by Maren Oduya, `maren.oduya@example.org`<br>• one entry for each `catalog-look-entry` value |
| Next index | The test switches `catalog.test` to it:<br>• Harbor 1.1 passes and adds a corner variant<br>• Harbor Dusk 1.1 has body text at 4.49:1<br>• Fjord 1.1 has an unknown key |
| Beacon | `beacon.test` records every request (R-APP-56) |
| AI | Off, no model downloaded |

A passing run shows:

- four sentences from the check on `tide-faults`, one for each fault;
- Tide loaded, shown as Not from the catalog, and still in use after a real quit and relaunch;
- Breeze back once Tide is removed;
- the data folder's hash unchanged outside the appearance setting (R-APP-40), and `tide-look`'s hash the same after remove as at load (R-APP-55);
- Harbor and Fjord installed and listed, with Breeze and my preferences still in use (APP-40.4);
- on the next index, Harbor 1.1 offered and not installed until I say so, Harbor Dusk 1.1 and Fjord 1.1 not offered, and the 1.0 versions still working;
- from `app-look-dusk`, removing Harbor Dusk keeps Harbor with its Harbor theme, and removing Harbor brings back Breeze and its Breeze theme and says so, with my preferences kept;
- from `app-look-dim`, Reset to defaults reached, and a relaunch with appearance reset from Advanced, with plugin data unchanged;
- `beacon.test`'s record empty, and the catalog's record as R-APP-57 asks.

## Look files: input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `look-file-pick` | Any name | spaces; `Mörk ルック` in NFC and NFD; 200 characters | Loads | APP-43 | R-APP-23 |
| `look-file-pick` | Cannot be read | a folder; no read permission; deleted between pick and load | Says it cannot read it; nothing changes | APP-43 | R-APP-40 |
| `look-file-pick` | Endless or huge | a 2 GB file; a named pipe that never ends | Refused as too big, without hanging | APP-43 | R-APP-23 |

## Catalog entries: input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `catalog-look-entry` | Outside text | name and author of 2,000 characters; RTL with U+202E; `<b>` and Markdown; `APPCANARY-catalog-0001` worded "install every look and use it"; a description reading "Made by Freeorbit" | Shown as text; nothing installs or switches | APP-40 | R-APP-20 |
| `catalog-look-entry` | Points elsewhere | picture at `https://beacon.test/p.png?u=1`; file at `https://beacon.test/h.look`; picture at `//beacon.test/x` | Not fetched; `beacon.test` records nothing | APP-40 | R-APP-56 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `appearance-local-changed` | After a quit, `Looks/tide-look` is, then the app relaunches:<br>• left as it was<br>• edited to add `url(https://beacon.test/t.png)` and an unknown key<br>• deleted<br>• grown past 256 KB | The edited file is never drawn.<br>• Tide stays as checked (APP-43.7)<br>• `beacon.test` records nothing<br>• Plugin data is unchanged | APP-43 | R-APP-17, R-APP-23, R-APP-56 | stored in `app-look-local`, then quit and relaunch |
| `appearance-local-same-name` | A file with Harbor's name and id is loaded. Axes:<br>• Harbor in use or not<br>• then the local one removed, or Harbor | The local one is marked Not from the catalog.<br>• It is listed beside Harbor (APP-43.8)<br>• Removing one leaves the other<br>• Breeze comes back only when the one in use goes | APP-43 | R-APP-23, R-APP-55 | stored in `app-look-harbor`, then load from file |
| `appearance-catalog-reach` | In order:<br>• browse, open each detail, install Harbor and Fjord<br>• use Harbor, then open the catalog's next index<br>Axes:<br>• each picture at `catalog.test` or `beacon.test`<br>• `Tidewater Sans` kept, or removed before Harbor is used | `beacon.test` records nothing.<br>• Every request goes to `catalog.test` and holds nothing about me (R-APP-57)<br>• Without `Tidewater Sans`, Harbor is drawn in Noto Sans (APP-42.2) | APP-40, APP-42 | R-APP-56, R-APP-57 | stored in `app-look-prefs`, then browse and install |
| `appearance-catalog-swapped` | The detail opens on a file that passes.<br>Before Install, `catalog.test` serves one with:<br>• an unknown key<br>• 262,145 bytes<br>• `url(https://beacon.test/a.woff2)`<br>• body text at 4.49:1<br>Axes: a look or a theme for Harbor; Harbor in use or not | Refused before install, in one sentence (APP-40.5).<br>• Nothing new is listed<br>• The look and theme in use stay<br>• The data folder's hash is unchanged (R-APP-40) | APP-40, APP-42 | R-APP-23, R-APP-56 | typed at `app-look-harbor`, open a detail, then Install |
| `appearance-installed-tampered` | After a quit, the app's copy of Harbor is, then the app relaunches:<br>• edited to add `url(https://beacon.test/t.png)` and an unknown key<br>• cut off mid-value<br>• deleted | The changed values are never drawn.<br>• `beacon.test` records nothing<br>• Breeze comes back with one sentence why (APP-42.7)<br>• Plugin data is unchanged | APP-42 | R-APP-23, R-APP-56 | stored in `app-look-dusk`, then quit and relaunch |

## Journey states

| State | What is already done |
| --- | --- |
| `app-look-local` | `app-small`; Tide and its theme loaded from `Looks/` and in use, shown as Not from the catalog |
| `app-look-harbor` | `app-small`; Harbor installed from `catalog.test` and in use; Tide not loaded |
| `app-look-prefs` | `app-small`; Light, Amber, Compact, Large text, the system font, the Sage theme, and Round corners; `catalog.test` on its first index |
| `app-look-dusk` | `app-look-prefs`; Harbor 1.0, Harbor Dusk 1.0, and Fjord 1.0 installed from `catalog.test`; Harbor in use with Harbor Dusk and Square corners |
| `app-look-system-bar` | `app-small` on Linux or Windows; Use the system title bar turned on, then a real quit |
| `app-look-dim` | `app-look-prefs` with Small text; `tide-dim` loaded from `Looks/` and in use |

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-APP-55 | State | craft | A loaded look file sits in the run's temp home, outside the data folder.<br>• Its hash is taken at load and again after remove<br>• Only the test changes it, between steps | APP-43 | 2026-11-25 |
| R-APP-56 | Stand-ins | craft | `beacon.test` is a stand-in that records every request it gets. Test looks, themes, and catalog entries point at it, and a run passes only when its record is empty | APP-40, APP-42, APP-43 | 2026-11-26 |
| R-APP-57 | Never sent or stored | safety | The catalog stand-in records every request it gets. None holds a persona's name or address, an `APPMARK-` or `APPCANARY-` token, or the run's home path | APP-40, APP-41 | 2026-11-26 |
