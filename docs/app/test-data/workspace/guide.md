# App test data: guide document

Relies on the `guide` classes in [formats.md](../formats.md#input-classes).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-30 | Sections in order, heading and text, steps numbered, buttons from the guide; collapsed shows its step and link counts | APP-24 | R-34 | |
| C-31 | Collapse and the chosen tab are forgotten on leaving the guide | APP-24 | | |
| C-32 | A button or source opens in the browser stand-in; tab, scroll, and collapse stay | APP-24 | R-46 | |
| C-33 | Sources sit under the last section with their date; hover and keyboard focus show the whole address; none, no list | APP-24 | R-34 | |
| C-34 | One tab per task; first-open and suggested as the plugin says; my task is a tab after the plugin's | APP-24 | | |
| C-35 | A pasted note draws where the sections go, as the plugin chooses | APP-24 | | |
| C-36 | The next build changes Uplink's shipped guide text; a task I added stays | APP-24 | R-17, R-53 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| gd-01 | Add a task, leave the guide, quit, relaunch, reopen | My task is a tab after the plugin's, the same text; the first-open tab shows | APP-24 | R-17 | typed at `app-guide-open`, restart |
