# Watch and retire: states

Each starts from an empty app home with Mara, AI off, no model, DS-GM-39 `inbox-later`, and a fixed today of 2026-11-13, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-watch-ready` | `gmail-updates-midway` (DS-GM-23 `tiny`), with Prepare done (DS-GM-39), Move marked done, and forwarding marked on as in `gmail-forward-on` (R-GM-132). DS-GM-37's mail is in the INBOX. Monitor not opened |
| `gmail-watch-proposals` | From ready: Monitor opened; the proposals listed, none decided |
| `gmail-watch-decided` | From proposals: N2 accepted (to do), N6 accepted and marked done, N3 dismissed |
| `gmail-watch-unreadable` | As ready, with DS-GM-39 `proton`: no Inbox; the newer-Takeout line shown |
| `gmail-watch-newer-takeout` | From unreadable: DS-GM-37 `newer-takeout` read in Monitor, with its proposals listed |
| `gmail-watch-stopped` | From decided: watching stopped on this step |
| `gmail-retire-start` | DS-GM-38 from decided: Retire open; backup not marked; 8 to do; forwarding on |
| `gmail-retire-start-two-new` | DS-GM-38 `two-new`: Retire open. Backup not marked. 7 to do. Forwarding on. The watch shows N2 and N6 to review, readable under `inbox-later` |
| `gmail-retire-dormant-chosen` | From start-two-new: backup marked done. Keep dormant selected, not finished. N2 and N6 still to review |
| `gmail-retire-backed-up` | From start: backup marked done |
| `gmail-retire-backup-skipped` | From start: skip confirmed |
| `gmail-retire-delete-warned` | From backed-up: delete chosen; the warning and Confirm on screen |
| `gmail-retire-nothing-left` | DS-GM-38 `none-left`: backup done, 0 to do |
| `gmail-finished-kept-dormant` | From backed-up: dormant chosen and finished; watching and forwarding still on |
| `gmail-finished-dormant-proton` | As kept-dormant, built from `gmail-watch-unreadable` |
| `gmail-finished-delete-started` | From backed-up: delete confirmed, Google's delete page opened through the link stand-in, finished, and the screen says deletion was started on Google; watching on, nothing new to review |
