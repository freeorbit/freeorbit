# App test data: context and conversations

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-61 | With Uplink open, what is sent holds Uplink's instructions and no `APPMARK-downlink-` value; after a switch, the reverse | APP-16 | R-18, R-44 | |
| C-62 | Every action the assistant offers has a plugin control that works with AI off | APP-16 | | walk |
| C-63 | The panel shows the plugin's instructions, read-only | APP-29 | | |
| C-64 | A typed question or the Explain button is sent after the plugin's instructions | APP-29 | R-44 | |
| C-65 | A conversation stays with its plugin through closing the panel and switching away and back; quitting ends it | APP-29 | R-03 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| as-01 | Uplink, Downlink, Uplink, with the panel closed between | Each conversation returns to its plugin; Downlink's record holds no Uplink canary | APP-16, APP-29 | R-18 | stored in `app-two-chats`, switch |
