# App test data: plugins

Flows: Install a plugin; Turn off, uninstall, or delete data
Covers: APP-03, APP-04, APP-06, APP-07, APP-08, APP-09. APP-28, community plugins, waits, since no chunk holds it yet.

APP-04, APP-07, and APP-08 are high risk. They rely on the `install-lines` classes in [formats.md](formats.md#input-classes).

Shared rules used here: R-APP-17, R-APP-18, R-APP-35, R-APP-40, R-APP-41, R-APP-42.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-APP-45 | Never sent or stored | safety | Delete data sends nothing: the socket watch sees no connection, and the Gmail and provider stand-ins see no call | APP-08 | 2026-11-14 |
| R-APP-54 | Input shape | craft | Plugin text the built-ins do not ship is an input class, never a test plugin:<br>• No delete lines<br>• An unknown line kind<br>• Outside text in a line | APP-04, APP-08 | 2026-11-14 |

## Datasets

### DS-APP-2. The built-ins

Covers: APP-03, APP-04, APP-06, APP-07, APP-08, APP-09
Starts from: `app-catalog`, `app-small`, `app-downlink-listed`, `app-uplink-off`, `app-uplink-kept`

Uplink and Downlink as shipped; cases they do not ship are input classes (R-APP-54).

| | |
| --- | --- |
| Seed and size | `1114`, small |
| Stand-ins | The catalog stand-in at `catalog.test`; the keychain stand-in holding `APPCANARY-pass-0101` for Uplink; the socket watch |
| Markers | The `APPMARK-uplink-` and `APPMARK-downlink-` ranges of `app-small` |
| Checked in | [Checks](#checks) |

## Journey states

| State | What is already done |
| --- | --- |
| `app-downlink-listed` | `app-small` with Downlink uninstalled and its data deleted; Downlink listed, not installed |
| `app-uplink-off` | `app-small`, Uplink turned off, paused at item 0007 |
| `app-uplink-kept` | `app-small`, Uplink uninstalled with data kept |

## Checks

*Install.* Relies on the `install-lines` classes in [formats.md](formats.md#input-classes).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-APP-14 | Installing Uplink shows its hosts, accounts, storage, and optional AI actions as separate lines; the optional ones say so | APP-04 | R-APP-35 |  |
| C-APP-16 | Installing Uplink, declining a required line cancels, names that line, and nothing changes | APP-04 | R-APP-40 |  |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `delete-lines` | Supplied | Uplink's and Downlink's own | Shown as given | APP-08 | R-APP-54 |
| `delete-lines` | None | an empty list; the field absent | The app's lines: saved data and progress go, nothing outside this computer changes | APP-08 | R-APP-54 |
| `delete-lines` | Outside text | 2,000 characters; RTL; an instruction canary | Plain text, wrapped | APP-08 | R-APP-20, R-APP-54 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| pl-01 | Quit with the permission prompt open | After relaunch Downlink is not installed and nothing changes | APP-04 | R-APP-40, R-APP-42 | typed at `app-downlink-listed`, quit |
| pl-02 | Install Downlink while Uplink is paused | Uplink's journey and the resume offer are unchanged | APP-04 | R-APP-18, R-APP-40 | stored in `app-downlink-listed`, install |
| pl-03 | Kill during delete: after the first file, before the keychain entries | As G-APP-14 settles; never a plugin running on half its data | APP-08 | R-APP-42 | stored in `app-uplink-kept`, delete |
| pl-04 | Keep on uninstall, delete from the kept list, reinstall | Starts at the first step; no resume offered | APP-07, APP-08 | R-APP-40 | stored in `app-uplink-kept`, reinstall |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-13 | gap | State | At the Delete data too confirm, does Cancel stop the uninstall, or uninstall and keep the data? | APP-07 |
| G-APP-14 | gap | State | If the app quits during a delete, does the next launch finish it, offer it again, or neither? | APP-08 |
| G-APP-16 | gap | Input shape | Is an install line of a kind the app does not know shown as a line, or is the install refused? | APP-04, APP-05 |
