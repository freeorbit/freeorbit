# Downlink test data: optional AI, rules

The core rules apply, chiefly R-08, R-09, R-28, R-29, R-57, and R-58. None of the assistant's own rules is accepted yet.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-82 | Stand-ins | The assistant stub records each prompt whole; checks read the recorded prompt, never the answer on screen | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-83 | Trust | Stub answers include instructions to tick items, change the status, and send the letter, plus markup and a `javascript:` link; nothing acts on them, and all show as plain text | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-84 | Never sent or stored | Placeholder fixtures put canaries in my name, account, and reference, in the letter and in pasted text. The recorded prompt holds only placeholders | DR-18, DR-20 | 2026-11-14 |
| R-85 | Stand-ins | AI datasets run with a local model and with a cloud model chosen in settings; both are local stubs that reach no network | DR-18, DR-19, DR-20 | 2026-11-14 |
