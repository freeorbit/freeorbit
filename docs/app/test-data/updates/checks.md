# App test data: updates: checks, input classes, and edge cases

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-87 | A check reaches only `updates.test`, and only on Check now or when allowed at launch | APP-20 | R-05 | |
| C-88 | Install says which journeys pause; after the restart each is at the same item | APP-20 | R-17 | |
| C-89 | A built-in plugin updates with the app and keeps its progress and data | APP-05 | R-40 | |
| C-90 | Downlink's new host line keeps it off with its data, the line is shown; accept turns it on and offers resume; refuse keeps it off | APP-05 | R-53 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| up-01 | Kill during install: after download, during unpack | Next launch runs one whole version; journeys at the same item | APP-20 | R-42 | stored in `app-update-ready`, install |
| up-02 | Downlink, with the new line, was the last used | Launch offers to approve, then resumes | APP-05, APP-11 | | stored in `app-update-ready`, restart |
