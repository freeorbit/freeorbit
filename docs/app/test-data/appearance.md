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
| C-APP-101 | Light and Dark, Dark first; Blue, Sage, Violet, Amber, Blue first; the accent named next to the swatches | APP-22 | | |
| C-APP-102 | The shell and the open plugin use the choice, and it holds after a restart | APP-22 | R-APP-17 | |
| C-APP-103 | A change leaves plugin data, journeys, and AI as they were | APP-22 | R-APP-40 | |
| C-APP-104 | At each size, nothing is cut off, hidden, or overlapping; dialogs and the panel fit | APP-25 | | |
| C-APP-105 | Under 1100 wide: a narrow sidebar, steps in a row above the step, one column of blocks, the list above its item | APP-25 | | |
| C-APP-106 | A tall page scrolls with the sidebar still; a wide table scrolls in its box; text wraps | APP-25 | | |
| C-APP-107 | Uplink's and Downlink's pages follow the same rules | APP-25 | | walk |
