# Watch and retire: dormant or delete

GM-23 is high risk (irreversible).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `gmail-retire-start` says 8 services are still to do, with a link to Accounts | GM-23 | R-151 |
| `gmail-retire-start-two-new` says 7 to do. The two proposals not yet accepted are not counted | GM-23 | R-151 |
| The choices are dormant, with forwarding able to stay on, and delete the mailbox | GM-23 | |
| Delete warns about Drive, Photos, purchases, and Android sign-in, and says the plugin removes none of them | GM-23 | |
| Nothing counts as deleted until Confirm, with the consequence on screen; Stop leaves it dormant | GM-23 | |
| Confirm, then continue: Google's page opens through the link stand-in, the journey is finished, and the screen says deletion was started on Google | GM-23 | R-149 |
| Dormant finishes the journey and leaves the forwarding mark on | GM-23, GM-11 | |
| No retire or finished state logs a Gmail-side write | GM-23 | R-149 |
| The choice and finished are the same after a restart | GM-23 | R-150 |
| Help says what each choice keeps, and that nothing is deleted until Confirm; AI off | GM-23 | R-27 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `rm-cancel` | Cancel at Confirm | Not finished; no link logged | GM-23 | R-149 | stored in `gmail-retire-delete-warned`, cancel |
| `rm-double-confirm` | Confirm pressed twice fast | One link logged, one finish | GM-23 | R-149 | stored in `gmail-retire-delete-warned`, confirm |
| `rm-back-to-dormant` | Delete warned, then dormant chosen | Finished dormant; no delete link logged | GM-23 | R-149 | stored in `gmail-retire-delete-warned`, choose |
| `rm-quit-mid` | Hard quit between Confirm and continuing | After restart the journey is finished and says deletion was started, and that the app cannot see whether Google finished | GM-23 | R-150 | stored in `gmail-retire-delete-warned`, confirm and quit |
| `rm-link-fails` | The link stand-in reports nothing could open | Finished, saying deletion was started, with "Open Google's delete page" again; never "deleted" | GM-23 | R-91 | stored in `gmail-retire-delete-warned`, continue |
| `rm-count-zero` | D38 `none-left` | Says none are to do; the link still works | GM-23 | R-151 | stored in `gmail-retire-nothing-left`, open |
| `rm-count-one` | D38 `one-left` | Says 1, singular | GM-23 | R-151 | stored in `gmail-retire-start`, open |
| `rm-count-many` | D38 `typical` | Says 120 | GM-23 | R-151 | stored in `gmail-retire-start`, open |
| `rm-count-changes` | S11 marked done in Accounts, then back | Says 7, not the stale 8 | GM-23 | R-151 | typed at `gmail-retire-start`, return |
| `rm-skipped-backup` | Delete after a skipped backup | The full warning still shows | GM-23 | | stored in `gmail-retire-backup-skipped`, choose |
| `rm-forward-on` | Delete with forwarding marked on | Warns that forwarding stops with the mailbox | GM-23, GM-11 | | stored in `gmail-retire-backed-up`, choose |
| `rm-move-waiting` | Delete while Move waits on an import | Warns that Move is not checked yet | GM-23 | | stored in `gmail-overview-import-waiting`, Retire |
| `rm-reopen` | Retire reopened after finishing | No way to reopen; the finished view only; Gmail untouched | GM-23 | R-149 | stored in `gmail-finished-kept-dormant`, open |
| `rm-proton` | Dormant at Proton | Finished; watching shows the newer-Takeout line | GM-23, GM-21 | R-130 | stored in `gmail-finished-dormant-proton`, restart |
