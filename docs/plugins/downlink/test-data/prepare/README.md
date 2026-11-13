# Downlink test data: prepare

Flows: Prepare
Covers: DR-02, DR-03, DR-04

The Prepare flow's branch from Uplink, with its matching and needs-a-contact path, is drawn in [../hand-over/](../hand-over/README.md). DR-02 (evidence) and DR-04 (outside input) are high risk. DR-04's typed fields have input classes, the formats' in [../formats.md](../formats.md). Both have edge-case fixtures for what only the flow shows. DR-03 is low.

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | Prepare's rules |
| [data.md](data.md) | D19 where you live, D20 the list, D21 by hand |
| [states.md](states.md) | Prepare's own journey states |
| [where.md](where.md) | Where you live: checks and edge cases |
| [list.md](list.md) | Search and pick from the list: checks |
| [by-hand.md](by-hand.md) | Adding a company by hand, and checking its fields: checks and the `company-name` input classes |
| [by-hand-match.md](by-hand-match.md) | Matching, editing, and removing a typed company: checks and edge cases |
| [gaps.md](gaps.md) | Open questions |
