# Notify contacts: choose who to tell

GM-19 has no Risk line, so it gets checks only.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `gmail-notify-ready` lists D36's contacts with nothing selected | GM-19 | R-138 |
| `gmail-notify-copy-skipped` lists the same contacts, read from the archive | GM-19 | |
| Each persona name shows in its own script; C7's long name is not cut mid-character | GM-19 | |
| Selecting none and finishing gives `gmail-notify-told-none`; the send stand-in logs nothing | GM-19 | R-140 |
| `small` and `typical` list each contact once, as the manifest does | GM-19 | R-38 |
| Help says who can be told, and that nothing is sent until Confirm | GM-19 | |
| The contact canary reaches no request or log | GM-19 | R-144, R-21 |
| Every state finishes with AI off and no model | GM-19 | R-27 |
