# Notify contacts: choose who to tell

GM-19 is high risk (privacy, outside input). Its input classes are the `vcard` classes in [formats.md](../formats.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-138 | `gmail-notify-ready` lists D36's contacts with nothing selected | GM-19 | R-138 | |
| C-139 | `gmail-notify-copy-skipped` lists the same contacts, read from the archive | GM-19 | | |
| C-140 | Each persona name shows in its own script; C7's long name is not cut mid-character | GM-19 | | |
| C-141 | Selecting none and finishing gives `gmail-notify-told-none`; the send stand-in logs nothing | GM-19 | R-140 | |
| C-142 | `small` and `typical` list each contact once, as the manifest does | GM-19 | R-38 | |
| C-143 | Help says who can be told, and that nothing is sent until Confirm | GM-19 | | walk |
| C-144 | The contact canary reaches no request or log | GM-19 | R-144, R-21 | |
| C-145 | `gmail-notify-ready` shows 10 of the archive's 12, and says why.<br>• C6 is listed and cannot be picked (`vcard` No email)<br>• C1 and C8 are listed once (`vcard` Twin cards)<br>• C11 is left out (`vcard` The user's own card) | GM-19 | R-138 | |
| C-146 | `gmail-notify-imap` lists no contacts and says they come with a Takeout archive | GM-19 | | |
