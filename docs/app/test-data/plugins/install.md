# App test data: install

Relies on the `install-lines` classes in [formats.md](../formats.md#input-classes).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-13 | Each entry shows a name, a one-line purpose, and installed or not; Uplink is listed as built-in | APP-03 | | |
| C-14 | Installing Uplink from `app-catalog`: hosts, accounts, storage, and optional AI actions are separate lines; the optional ones say so | APP-04 | R-35 | |
| C-15 | Installing Uplink, declining every optional line installs, and AI stays off | APP-04 | | |
| C-16 | Installing Uplink, declining a required line cancels, names that line, and nothing changes | APP-04 | R-40 | |
| C-17 | Start shows the first step; the journey is in progress after a restart | APP-09 | R-17 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| pl-01 | Quit with the permission prompt open | After relaunch Downlink is not installed and nothing changes | APP-04 | R-40, R-42 | typed at `app-downlink-listed`, quit |
| pl-02 | Install Downlink while Uplink is paused | Uplink's journey and the resume offer are unchanged | APP-04 | R-18, R-40 | stored in `app-downlink-listed`, install |
