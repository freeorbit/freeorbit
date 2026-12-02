# App test data: launch

Flows: First run, Resume a paused journey
Covers: APP-01, APP-02, APP-10, APP-11, APP-46, APP-47.
The flow's rules: R-APP-17.

## Datasets

### DS-APP-1. Launch states

Covers: APP-01, APP-02, APP-10, APP-11, APP-46, APP-47
Starts from: `app-empty`, `app-catalog`, `app-support-due`, `app-support-given`, `app-setup-look`, `app-setup-comfort`, `app-setup-updates`, `app-setup-assistant`, `app-small`, `app-uplink-mid-step`, `app-paused-off`, `app-paused-waiting`, `app-paused-uninstalled`, `app-paused-resume`, `app-paused-catalog`, `app-paused-off-resume`, `app-paused-waiting-resume`

| | |
| --- | --- |
| Seed and size | `1114`, small |
| Stand-ins | The socket watch; no service stand-in runs |
| Markers | The small profile's `APPMARK-` items |
| Launch setting | When a move is paused is Ask me, the default, in every state but the four that name another; AI off and no model in all |

Each state that sets a choice made it in Settings, then quit the app for real (R-APP-17). A passing run relaunches it once and shows what APP-11 says for that choice. Ask me runs on `app-uplink-mid-step`, `app-paused-off`, `app-paused-waiting`, and `app-paused-uninstalled`.

## Journey states

| State | What is already done |
| --- | --- |
| `app-empty` | A new data folder: nothing accepted or installed (D-APP-068) |
| `app-catalog` | Promise passed, setup done, nothing installed, AI off |
| `app-setup-look` | Promise passed on a new install; the setup not started, so it opens on Look (APP-46) |
| `app-setup-comfort` | `app-setup-look`, then the setup left at Comfort and quit (APP-46.12) |
| `app-setup-updates` | `app-setup-look`, then left at Updates, the update check off |
| `app-setup-assistant` | `app-setup-look`, then left at the assistant note |
| `app-support-due` | `app-catalog` with Uplink installed, the first run 40 days back and a job finished since, so the support card is due (APP-47) |
| `app-support-given` | `app-catalog`, then I already gave (APP-47) |
| `app-uplink-mid-step` | `app-small`, Uplink last used, 6 items committed, the 7th edited, not committed |
| `app-paused-off` | `app-small`, Uplink last used, then turned off |
| `app-paused-waiting` | `app-small`, Uplink last used, off and waiting on a new line |
| `app-paused-uninstalled` | `app-small`, Uplink last used, then uninstalled, data kept |
| `app-paused-resume` | `app-uplink-mid-step`, then When a move is paused set to Resume, then quit |
| `app-paused-catalog` | `app-uplink-mid-step`, then When a move is paused set to Go to the catalog, then quit |
| `app-paused-off-resume` | `app-paused-off`, with Resume chosen before the quit |
| `app-paused-waiting-resume` | `app-paused-waiting`, with Resume chosen before the quit |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-11 | gap | State | If I quit on the promise before Continue, does the next launch show it again? | APP-01 |
| G-APP-12 | gap | State | When the last-used journey's plugin is uninstalled, is the other paused journey offered, and with Resume chosen, opened with no question? | APP-11 |
