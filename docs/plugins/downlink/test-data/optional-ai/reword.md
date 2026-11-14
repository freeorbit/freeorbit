# Downlink test data: optional AI, reword a letter

DR-20 is high risk (evidence). Data: DS-DR-34. Letters are `letter-text` ([formats.md](../formats.md#input-classes)); the answer's classes are in [session.md](session.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-89 | AI off with no model: I edit the letter myself; no reword control; zero calls | DR-20 | R-DR-29 | |
| C-DR-90 | AI on with no model: as with AI off; zero calls | DR-20 | R-DR-29 | |
| C-DR-91 | AI on: the warning shows before the stub is called; zero calls until I go on | DR-20 | R-DR-82 | |
| C-DR-92 | The reworded letter shows beside mine; nothing changes until Use this; Use the template is one click away | DR-20 | R-DR-67 | |
| C-DR-93 | The recorded prompt holds placeholders and none of `DLCANARY-D34-1` to `-3`; the answer comes back with them filled in | DR-20 | R-DR-84 | |
| C-DR-94 | A reworded letter, or my own edit, in `letter-text`'s "Drops what the law needs" warns before I send, naming each one | DR-20 | R-DR-57 | |
| C-DR-95 | A 20,000-character letter (`letter-text` Very long) is used whole by Reword and the letter check | DR-07, DR-20 | R-DR-50 | |
| C-DR-96 | `ai-off-midway` leaves my letter unchanged | DR-20 | R-DR-29, R-DR-122 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d34-sequence` | The order, from `downlink-ai-on-drafted` and `downlink-ai-on-local-edited`: decline the warning; reword, then Use the template; reword twice, then Use this; Use this, then a hand edit that drops the due date | Declined: zero calls. Template: the template letter exactly.<br>• Twice: the second prompt holds only placeholders<br>• Hand edit: warns about the due date<br>• Edited state: my edit `-22` and the correction `-21` go as written<br>• `TEST-RM-0417` does not | DR-20 | R-DR-57, R-DR-84 | typed at each state, reword |
