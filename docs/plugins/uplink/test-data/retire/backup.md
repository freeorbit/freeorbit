# Watch and retire: final backup

GM-22 has no Risk line, so it gets checks only.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `gmail-retire-start` walks through starting Takeout, with its link going to the link stand-in | GM-22 | R-91, R-149 |
| The step names Drive, Photos, and the rest as things the plugin does not back up | GM-22 | |
| Mark done gives `gmail-retire-backed-up` | GM-22 | |
| Skip asks first and says the plugin's copied mail is not a full Google account archive; Cancel leaves it unmarked | GM-22 | |
| The mark is the same after a restart | GM-22 | R-150 |
| The Gmail-side stand-in logs no write | GM-22 | R-149 |
| Help says what a Takeout backup covers, and what the plugin's copy does not | GM-22 | |
| Every state finishes with AI off and no model | GM-22 | R-27 |
