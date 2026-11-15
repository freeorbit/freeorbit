# Watch and retire: dormant or delete

GM-23 is high risk (irreversible).

GM-22 has no Risk line, so it gets no edge-case fixtures.

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `rm-step-back` | At the warning {Cancel at Confirm, choose dormant instead} | Cancel: not finished, still on Retire. Dormant: finished dormant. Neither logs the delete link | GM-23 |  | stored in `gmail-retire-delete-warned`, cancel or choose |
| `rm-after-confirm` | After Confirm {pressed twice fast, hard quit before Google's page opens, the link stand-in opens nothing} | One delete record and one finish, at most one link logged; never "deleted"<br>• After a restart: finished, and deletion was started<br>• It says the app cannot see whether Google finished<br>• After a failed open, "Open Google's delete page" shows again | GM-23 | R-GM-91 | stored in `gmail-retire-delete-warned`, confirm |
