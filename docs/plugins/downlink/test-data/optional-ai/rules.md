# Downlink test data: optional AI, rules

The core rules apply, chiefly R-08, R-09, R-28, R-29, R-57, and R-58. R-82 to R-85 were accepted on 2026-11-14, and R-119 to R-124 on the same day.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-82 | Stand-ins | The assistant stub records each prompt whole; checks read the recorded prompt, never the answer on screen | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-83 | Trust | Stub answers include instructions to tick items, change the status, and send the letter, plus markup and a `javascript:` link; nothing acts on them, and all show as plain text | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-84 | Never sent or stored | Placeholder fixtures put canaries in my name, account, and reference, in the letter and in pasted text. The recorded prompt holds only placeholders | DR-18, DR-20 | 2026-11-14 |
| R-85 | Stand-ins | AI datasets run with a local model and with a cloud model chosen in settings; both are local stubs that reach no network | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-119 | Input shape | A paste, question, or reword request that is empty or only blanks sends nothing, and the stub records zero calls | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-120 | Never sent or stored | After a quit and restart with a conversation open, the canary scan also covers crash reports | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-121 | Trust | A stub that times out, errors, or answers empty leaves the step as it was and says so; nothing from it is kept | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-122 | State | Turning AI off at any point leaves the step's data as before.<br>• Even with an answer pending<br>• A late answer shows nowhere | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-123 | Evidence and citations | Ticks, status, and a reminder's missing list follow only what I tick, never the answer | DR-18 | 2026-11-14 |
| R-124 | Never sent or stored | Rights prompts are checked against every canary in the starting state: my details, notes, and letters as sent | DR-19 | 2026-11-14 |
