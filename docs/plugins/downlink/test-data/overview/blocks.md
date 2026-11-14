# Downlink test data: overview blocks and lists

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-105 | Each block shows a count, with W1 to W9:<br>• Follow up 3 (W1, W5, W6)<br>• Wait 4 (W2, W3, W4, W8)<br>• Ask counts W9 as unsent, and W7 is in no block<br>• Prepare shows Done; Ask counts companies with no request and unsent ones | DR-01, DR-03 | R-22 | |
| C-106 | The due list holds W2 (today) and W3 (today plus 7), each with company, kind, and due date. W4 (today plus 8) is not in it | DR-01 | R-61 | |
| C-107 | The late list holds W1, with company, kind, and due date. W6 and W7 are not late. W5 (refused) and W8 (waiting on ID) are never late | DR-01 | R-21, R-61 | |
| C-108 | Counts by status match the manifest, with Late shown, never chosen, at small, medium, and large | DR-01 | R-16, R-24 | |
| C-109 | At `downlink-overview-went-late`, the second open shows the request as late, with nothing else changed | DR-01 | R-37 | |
| C-110 | At `downlink-overview-ties` the late list reads Fjordlys, Larkspur Rail, Quillon Bank: most days late first, ties by name | DR-01 | R-61 | |
| C-111 | At `downlink-overview-ladder` the erasure check is listed after the late and due-soon rows | DR-01, DR-15 | | |
| C-112 | W1 opened at 23:30 local on 2026-05-13 is due today, not late. Opened at 00:30 local on 2026-05-14 it is late | DR-01 | R-60 | |
| C-113 | At `downlink-ch-hand-kept`, the hand-kept request is in no due list and no late list | DR-01, DR-02 | R-55 | |
| C-114 | The overview's help says what each block holds, that the plugin never sends anything, and that the data stays on this machine | DR-01 | | walk |
