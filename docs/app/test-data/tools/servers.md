# App test data: tool servers

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-74 | Under Advanced, nothing is connected until I add one; the app starts and installs no server | APP-32 | | |
| C-75 | Each server shows its address, whether it answers, and its tool count; `tools-far.test` says what is sent goes there | APP-32 | R-50 | |
| C-76 | Only an address is asked for; no tool pick, no text to send | APP-32 | | |
| C-77 | A model reply asking for a tool makes no call; only a plugin's fixed step calls | APP-32 | R-50 | |
| C-78 | A reply that used a tool names it, and says when it gave nothing to read | APP-32 | | |
| C-79 | With no server, the assistant says what needs a tool, and the rest works | APP-32 | | |
