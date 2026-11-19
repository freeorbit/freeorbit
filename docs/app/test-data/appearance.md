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
| Edges | Each at 1100×700 and 1920×1080:<br>• Uplink's Checklist with its list and the open service<br>• Uplink's Tell with 12 people and a 40-line message<br>• one person's name 300 characters with no spaces<br>• the assistant panel open |
| Widths dragged | Each edge at and one past its limits:<br>• list 239, 240, 600, 601<br>• assistant panel 279, 280, 600, 601<br>• a list's item held at 480, tried at 479<br>• the page beside the assistant held at 720, tried at 719<br>• at 1100×700, the list and the assistant panel both open |

A passing run shows each dragged width inside its limits, a long name wrapping in a 240-wide list, and the same widths after a real quit and relaunch. A double-click or Enter puts the default width back. With AI off, the list and Tell edges work the same.

