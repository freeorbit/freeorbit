# Downlink test data: prepare rules

Prepare relies on these core and format rules: R-07, R-11, R-17, R-23, R-25, R-27, R-32, R-33, R-34, R-35, R-42, R-43, R-49, R-50, R-53, R-54, R-58, and R-59.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-63 | Input shape | Blank fixtures use each Unicode `White_Space` character, alone and at either end. The zero-width marks U+200B, U+200C, U+200D, U+2060, U+FEFF, and U+180E are content | DR-04 | 2026-11-14 |
| R-64 | State | A where-I-live change fixture records each sent request's law, regulator, due date, and letter as sent before and after the change | DR-02 | 2026-11-14 |
| R-86 | State | Where I live is saved only when whole: DE needs a state, and a change that is cut off leaves the earlier value | DR-02 | 2026-11-14 |
| R-88 | Evidence and citations | Where-I-live fixtures hold a sent request, an unsent unedited letter, and an unsent edited letter with a canary, all at once, and assert each after every move | DR-02, DR-07 | 2026-11-14 |
