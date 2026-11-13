# Downlink test data: wait

Flows: Wait
Covers: DR-09, DR-10, DR-11

All three are high risk (evidence, evidence, privacy), so each has input classes and edge-case fixtures. Dates follow `request-date` and notes follow `typed-text` in [formats.md](../formats.md#input-classes). Most data starts from `downlink-gb-in-flight` in [shared/states.md](../shared/states.md). Every dataset runs with AI off and no model (R-29).

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | Wait's rules |
| [data.md](data.md) | D25 to D27 |
| [states.md](states.md) | Wait's own journey states |
| [due.md](due.md) | Due dates, days left, and late: checks, input classes, and edge cases |
| [events.md](events.md) | Recording what happened: checks, input classes, and edge cases |
| [proof.md](proof.md) | A request for proof of who I am: checks, input classes, and edge cases |
| [gaps.md](gaps.md) | Open questions |
