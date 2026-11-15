# Uplink test data: Choose a provider and Set up

Flows: Choose a provider; Set up the new account
Covers: GM-03, GM-04, GM-06

The provider list, the pick, and the guided signup, all with AI off and no model. Mara's mail is DS-GM-27 `small` (DS-GM-23's mailbox), and Tomás joins from `gmail-imap-at-setup` (DS-GM-28). Own domain (GM-24) is checked in [Assess's cases](../assess/cases.md), and GM-05 in [the assistant](../assistant.md).

| File | Holds |
| --- | --- |
| [cases.md](cases.md) | The new address's input classes and edge cases (GM-06); the list and the pick (GM-03, GM-04); the guided setup and the new address (GM-06) |
| [data.md](data.md) | DS-GM-30, the provider lists v1 to v3 and the one-gap lists, and DS-GM-31, the new addresses; the `gmail-provider-` and `gmail-setup-` states |

## Rules

The shared rules are in [core.md](../core.md) and [formats.md](../formats.md).

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-115 | Stand-ins | craft | Typing, checking, and accepting the new address makes no request: every stand-in log stays empty across it | GM-06, GM-24 | 2026-11-13 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
