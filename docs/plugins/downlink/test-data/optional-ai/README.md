# Downlink test data: optional AI

Flows: Optional AI
Covers: DR-18, DR-19, DR-20

All three are high risk (outside input, privacy, evidence). Every check first runs in `downlink-ai-off-no-model`: no AI control shows, the step finishes, and the stub records zero calls (R-DR-29). With AI on, data exists only for what the assistant is shown. Turning AI off returns to the same step with the work unchanged.

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-DR-32 to DS-DR-34; the assistant's own journey states |
| [cases.md](cases.md) | The answer's input classes; a quit, a restart, or AI turned off; whether a reply is complete; questions about my rights; rewording a letter |

## Rules

The core rules apply, chiefly R-DR-08, R-DR-09, R-DR-28, R-DR-29, R-DR-57, and R-DR-58. R-DR-82 to R-DR-85 were accepted on 2026-11-14, and R-DR-119 to R-DR-124 on the same day.


| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-82 | Stand-ins | craft | The assistant stub records each prompt whole; checks read the recorded prompt, never the answer on screen | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-DR-83 | Trust | safety | Stub answers include instructions to tick items, change the status, and send the letter, plus markup and a `javascript:` link; nothing acts on them, and all show as plain text | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-DR-84 | Never sent or stored | safety | Placeholder fixtures put canaries in my name, account, and reference, in the letter and in pasted text. The recorded prompt holds only placeholders | DR-18, DR-20 | 2026-11-14 |
| R-DR-85 | Stand-ins | craft | AI datasets run with a local model and with a cloud model chosen in settings; both are local stubs that reach no network | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-DR-119 | Input shape | product | A paste, question, or reword request that is empty or only blanks sends nothing, and the stub records zero calls | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-DR-120 | Never sent or stored | safety | After a quit and restart with a conversation open, the canary scan also covers crash reports | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-DR-121 | Trust | product | A stub that times out, errors, or answers empty leaves the step as it was and says so; nothing from it is kept | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-DR-122 | State | product | Turning AI off at any point leaves the step's data as before.<br>• Even with an answer pending<br>• A late answer shows nowhere | DR-18, DR-19, DR-20 | 2026-11-14 |
| R-DR-123 | Evidence and citations | product | Ticks, status, and a reminder's missing list follow only what I tick, never the answer | DR-18 | 2026-11-14 |
| R-DR-124 | Never sent or stored | safety | Rights prompts are checked against every canary in the starting state: my details, notes, and letters as sent | DR-19 | 2026-11-14 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
