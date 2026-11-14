# Downlink test data: ask

Flows: Ask
Covers: DR-06, DR-07, DR-08

DR-07 (privacy) and DR-08 (irreversible) are high risk, so they have edge-case fixtures. DR-06 has no Risk line: checks and rules only. Every dataset here runs with AI off and no model, and the assistant stub records zero calls (R-DR-29).

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | Ask's rules |
| [data.md](data.md) | DS-DR-23 and DS-DR-24 |
| [states.md](states.md) | Ask's own journey states |
| [choose.md](choose.md) | Choosing what to ask: checks |
| [letter.md](letter.md) | The letter and my details: checks, `my-details` input classes, and edge cases |
| [send.md](send.md) | Sending and marking sent: checks and edge cases |
| [gaps.md](gaps.md) | Open questions |

The format classes Ask relies on are in [formats.md](../formats.md).
