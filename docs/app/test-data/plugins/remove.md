# App test data: turn off, uninstall, delete

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-18 | Turned off: not running, not the workspace, gone from the sidebar, data kept | APP-06 | R-40 | |
| C-19 | Turned on again resumes the same phase and item | APP-06 | | |
| C-20 | Uninstall asks to keep or delete; kept, a reinstall resumes the same item | APP-07 | R-17 | |
| C-21 | Delete data too shows what APP-08 removes and asks before anything goes | APP-07, APP-08 | | |
| C-22 | Delete from the installed plugin and from a kept uninstall both list what goes before confirm | APP-08 | | |
| C-23 | The `delete-lines` None class shows the app's lines: saved data and progress go, nothing outside this computer changes | APP-08 | R-54 | |
| C-24 | After confirm, its folder and keychain entries are gone; the other plugin's are unchanged | APP-08 | R-40, R-41, R-45 | |
| C-25 | Turning off, uninstalling, or deleting never turns AI on | APP-06, APP-07, APP-08 | | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| pl-03 | Kill during delete: after the first file, before the keychain entries | As G-14 settles; never a plugin running on half its data | APP-08 | R-42 | stored in `app-uplink-kept`, delete |
| pl-04 | Keep on uninstall, delete from the kept list, reinstall | Starts at the first step; no resume offered | APP-07, APP-08 | R-40 | stored in `app-uplink-kept`, reinstall |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `delete-lines` | Supplied | Uplink's and Downlink's own | Shown as given | APP-08 | R-54 |
| `delete-lines` | None | an empty list; the field absent | The app's lines: saved data and progress go, nothing outside this computer changes | APP-08 | R-54 |
| `delete-lines` | Outside text | 2,000 characters; RTL; an instruction canary | Plain text, wrapped | APP-08 | R-20, R-54 |
