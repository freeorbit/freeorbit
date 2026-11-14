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

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-APP-01 | The promise says what stays local, what is sent only by choice (a plugin's send, a cloud model), and that there is no telemetry; no account form | APP-01 |  |  |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-11 | gap | State | If I quit on the promise before Continue, does the next launch show it again? | APP-01 |
| G-APP-12 | gap | State | When the last-used journey's plugin is uninstalled, is the other paused journey offered? | APP-11 |
