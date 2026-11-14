# App test data: plugins rules

Shared rules used here: R-17, R-18, R-35, R-40, R-41, R-42.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-45 | Never sent or stored | Delete data sends nothing: the socket watch sees no connection, and the Gmail and provider stand-ins see no call | APP-08 | 2026-11-14 |
| R-54 | Input shape | Plugin text the built-ins do not ship is an input class, never a test plugin:<br>• No delete lines<br>• An unknown line kind<br>• Outside text in a line | APP-04, APP-08 | 2026-11-14 |
