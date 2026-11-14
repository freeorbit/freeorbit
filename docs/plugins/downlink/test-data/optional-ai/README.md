# Downlink test data: optional AI

Flows: Optional AI
Covers: DR-18, DR-19, DR-20

All three are high risk (outside input, privacy, evidence). Every check first runs in `downlink-ai-off-no-model`: no AI control shows, the step finishes, and the stub records zero calls (R-DR-29). With AI on, data exists only for what the assistant is shown. Turning AI off returns to the same step with the work unchanged.

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | The assistant's rules |
| [data.md](data.md) | DS-DR-32 to DS-DR-34; the assistant's own journey states |
| [session.md](session.md) | The answer's input classes; a quit, a restart, or AI turned off |
| [reply.md](reply.md) | Whether a reply is complete |
| [rights.md](rights.md) | Questions about my rights |
| [reword.md](reword.md) | Rewording a letter |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
