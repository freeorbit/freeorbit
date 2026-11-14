# App test data: launch: checks, input classes, and edge cases

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-01 | The promise says what stays local, what is sent only by choice (a plugin's send, a cloud model), and that there is no telemetry; no account form | APP-01 | | |
| C-02 | Continue works only once the promise is on screen, at 800 by 560 too | APP-01 | | |
| C-03 | Restore from a backup is offered after the promise, on its screen | APP-01 | | |
| C-04 | The next screen is the catalog; no provider, model, or sign-in prompt is on the path | APP-02 | R-16 | |
| C-05 | A launch at `app-catalog` skips the promise | APP-01 | | |
| C-06 | At `app-uplink-mid-step`, pause and relaunch keep the phase and the 6 committed items, not the uncommitted 7th | APP-10 | R-17 | |
| C-07 | Quitting mid-phase asks nothing about finishing it | APP-10 | | |
| C-08 | Launch offers resume; resume opens the same plugin, phase, and item | APP-11 | R-17 | |
| C-09 | At `app-small`, launch offers Downlink and lists Uplink | APP-11 | | |
| C-10 | Off offers to turn on; waiting offers to approve; uninstalled offers no resume | APP-11 | | |
| C-11 | Not now opens the catalog; the next launch offers resume again | APP-11 | | |
| C-12 | AI on at pause and off at return: the journey still opens | APP-11 | R-16 | |
