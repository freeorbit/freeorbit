# Downlink test data: optional AI

Flows: Optional AI
Covers: DR-18, DR-19, DR-20

All three are high risk (outside input, privacy, evidence). Every check first runs in `downlink-ai-off-no-model`: no AI control shows, the step finishes, and the stub records zero calls (R-29). With AI on, data exists only for what the assistant is shown. Turning AI off returns to the same step with the work unchanged.

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | The assistant's proposed rules |
| [data.md](data.md) | D32 to D34 |
| [states.md](states.md) | The assistant's own journey states |
| [reply.md](reply.md) | Whether a reply is complete: checks and edge cases |
| [rights.md](rights.md) | Questions about my rights: checks and edge cases |
| [reword.md](reword.md) | Rewording a letter: checks and edge cases |
| [gaps.md](gaps.md) | Open questions |
