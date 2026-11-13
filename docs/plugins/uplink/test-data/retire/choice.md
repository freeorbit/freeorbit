# Watch and retire: dormant or delete

GM-23 is high risk (irreversible).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `gmail-retire-start` says 8 services are still to do, with a link to Accounts | GM-23 | R-151 |
| `gmail-retire-start-two-new` says 7 to do. The two proposals not yet accepted are not counted | GM-23 | R-151 |
| The count reads each `todo-count` class below as its Expect says | GM-23 | R-151 |
| The choices are dormant, with forwarding able to stay on, and delete the mailbox | GM-23 | |
| Delete warns about Drive, Photos, purchases, and Android sign-in<br>• It says the plugin removes none of them<br>• It says removing Gmail needs a non-Gmail sign-in that Google verifies<br>• That sign-in can be the new address | GM-23 | |
| Nothing counts as deleted until Confirm, with the consequence on screen; Stop leaves it dormant | GM-23 | |
| Confirm, then continue: Google's page opens through the link stand-in, the journey is finished, and the screen says deletion was started on Google | GM-23 | R-149 |
| Dormant finishes the journey and leaves the forwarding mark on | GM-23, GM-11 | |
| `gmail-finished-kept-dormant` and `gmail-finished-delete-started` offer no way to reopen Retire, only the finished view | GM-23 | R-149 |
| No retire or finished state logs a Gmail-side write | GM-23 | R-149 |
| The choice and finished are the same after a restart | GM-23 | R-150 |
| `gmail-finished-dormant-proton`, after a restart, is finished, and watching shows the newer-Takeout line | GM-23, GM-21 | R-130, R-150 |
| Help says what each choice keeps, and that nothing is deleted until Confirm; AI off | GM-23 | R-27 |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `todo-count` | None | 0: D38 `none-left` | Says none are to do; the link to Accounts still works | GM-23 | R-151 |
| `todo-count` | One | 1: D38 `one-left` | Says 1, singular | GM-23 | R-151 |
| `todo-count` | Many | 7; 8; 120 from D38 `typical` | Says the number, plural | GM-23 | R-151 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `rm-step-back` | At the warning {Cancel at Confirm, choose dormant instead} | Cancel: not finished, still on Retire. Dormant: finished dormant. Neither logs the delete link | GM-23 | R-149 | stored in `gmail-retire-delete-warned`, cancel or choose |
| `rm-after-confirm` | After Confirm {pressed twice fast, hard quit before Google's page opens, the link stand-in opens nothing} | One delete record and one finish, at most one link logged; never "deleted"<br>• After a restart: finished, and deletion was started<br>• It says the app cannot see whether Google finished<br>• After a failed open, "Open Google's delete page" shows again | GM-23 | R-149, R-150, R-91 | stored in `gmail-retire-delete-warned`, confirm |
| `rm-count-changes` | S11 marked done in Accounts, then back to Retire | Says 7, not the stale 8 | GM-23 | R-151 | typed at `gmail-retire-start`, return |
| `rm-warn-marks` | Backup {done, skipped} × forwarding mark {on, off} × Move {checked, waiting on an import}, pairwise, then delete chosen | The full warning every time; a forwarding line only when on; a Move line only when Move is not checked; an acknowledged count difference counts as checked | GM-23, GM-11 | R-132 | stored in `gmail-retire-backed-up` with the row's marks, choose delete |
