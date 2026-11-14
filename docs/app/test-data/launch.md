# App test data: launch

Flows: First run, Resume a paused journey
Covers: APP-01, APP-02, APP-10, APP-11.
The flow's rules: R-APP-05, R-APP-16, R-APP-17.

## Datasets

### DS-APP-1. Launch states

Covers: APP-01, APP-02, APP-10, APP-11
Starts from: `app-empty`, `app-catalog`, `app-small`, `app-uplink-mid-step`, `app-paused-off`, `app-paused-waiting`, `app-paused-uninstalled`

| | |
| --- | --- |
| Seed and size | `1114`, small |
| Stand-ins | The socket watch; no service stand-in runs |
| Markers | The small profile's `APPMARK-` items |

## Journey states

| State | What is already done |
| --- | --- |
| `app-catalog` | Promise passed, nothing installed, AI off |
| `app-uplink-mid-step` | `app-small`, Uplink last used, 6 items committed, the 7th edited, not committed |
| `app-paused-off` | `app-small`, Uplink last used, then turned off |
| `app-paused-waiting` | `app-small`, Uplink last used, off and waiting on a new line |
| `app-paused-uninstalled` | `app-small`, Uplink last used, then uninstalled, data kept |

## Checks

| ID | Check | Setup | Stories | Rules | Level | By |
| --- | --- | --- | --- | --- | --- | --- |
| C-APP-01 | The promise says what stays local, what is sent only by choice (a plugin's send, a cloud model), and that there is no telemetry; no account form | | APP-01 | | core | |
| C-APP-02 | Continue works only once the promise is on screen, at 800 by 560 too | | APP-01 | | core | |
| C-APP-03 | Restore from a backup is offered after the promise, on its screen | | APP-01 | | likely | |
| C-APP-04 | The next screen is the catalog; no provider, model, or sign-in prompt is on the path | | APP-02 | R-APP-16 | core | |
| C-APP-05 | A later launch, after the promise was accepted, skips the promise | `app-catalog` | APP-01 | | likely | |
| C-APP-06 | After pausing mid-step and relaunching, the phase and the 6 saved items are kept, and the unsaved 7th is not | `app-uplink-mid-step` | APP-10 | R-APP-17 | core | |
| C-APP-07 | Quitting mid-phase asks nothing about finishing it | | APP-10 | | core | |
| C-APP-08 | Launch offers resume; resume opens the same plugin, phase, and item | | APP-11 | R-APP-17 | core | |
| C-APP-09 | With two paused journeys, launch offers the last-used one, Downlink, and lists Uplink | `app-small` | APP-11 | | likely | |
| C-APP-10 | Off offers to turn on; waiting offers to approve; uninstalled offers no resume | `app-paused-off`, `app-paused-waiting`, `app-paused-uninstalled` | APP-11 | | likely | |
| C-APP-11 | Not now opens the catalog; the next launch offers resume again | | APP-11 | | likely | |
| C-APP-12 | AI on at pause and off at return: the journey still opens | | APP-11 | R-APP-16 | likely | |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-11 | gap | State | If I quit on the promise before Continue, does the next launch show it again? | APP-01 |
| G-APP-12 | gap | State | When the last-used journey's plugin is uninstalled, is the other paused journey offered? | APP-11 |
