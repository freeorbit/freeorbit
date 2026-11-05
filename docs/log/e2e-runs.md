# E2E runs

One row per run of the `e2e-test` skill, oldest first. The skill is a hypothesis under test: it is worth keeping while its runs find, after replay, faults that the unit tests and the screen review would not have caught. Two or three runs with none, or with mostly drafts that do not replay, are the sign to drop or change it (decided 2026-11-05).

| Date | Area and journeys | Drafts | Kept after replay | Accepted | Also caught elsewhere | Tokens |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-11-05 | Downlink, D13 and D14 (chunk 32) | 2 | 2 | 1 (E2E-001, fixed); E2E-002 rejected as decided | 0: no test or screen check looks for a saved line | Tester about 26k. No scenario holds the D13 X-rows or the D14 canaries, so the formula, script, long-letter, and on-disk lines were not walked. |
