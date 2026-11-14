# App test data: appearance

Flows: Choose appearance
Covers: APP-22, APP-25. APP-26 and APP-39 to APP-43 wait for chunk 36: APP-40, APP-41, APP-42, APP-43.

## Datasets

### DS-APP-11. Windows and long text

Covers: APP-22, APP-25
Starts from: `app-small`, `app-medium`

| | |
| --- | --- |
| Seed and size | `1114`, medium |
| Window sizes | 800×560, 1099×700, 1100×700, 1920×1080 |
| Long text | A 300-character service name with no spaces; a 40-column table; an 8-task guide (DS-APP-3) |

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-APP-107 | Uplink's and Downlink's pages follow the same rules | APP-25 |  | walk |
