# Watch and retire: data

### DS-GM-37. Mail after the snapshot

Covers: GM-21
Starts from: `gmail-watch-ready`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney (R-GM-67) |
| Checklist | `gmail-updates-midway`'s 12 services (DS-GM-23 `tiny`) |
| New mail | 13 messages in DS-GM-39's INBOX (`inbox-later`), with Gmail's forwarding headers as the shape check finds them (R-GM-145) |
| Variants | `newer-takeout`: DS-GM-27 `tiny` exported again, stamped 2026-11-12<br>• It holds DS-GM-23 `tiny` plus N2, N3, and N6 as Gmail got them<br>• `proton`: no Inbox<br>• Class inboxes: each `straggler-mail` and `inbox-read` class, in `DLPH-D37-`<br>• Fixture inboxes: each `straggle-` fixture, in `DLPH-D37-`<br>• A canary per subject, address, and body (R-GM-21) |
| Markers | `DLPH-D37-`; S1's mail keeps `DLPH-D23-`; a canary in each subject, address, and body (R-GM-21) |

| # | Sender | Mail | Expect (R-GM-146) |
| --- | --- | --- | --- |
| N1 | `mailer.netflix.com` (S1), forwarded | 2 | No proposal: already on the list |
| N2 | `dropbox.com`, forwarded | 1 receipt | Proposed |
| N3 | `parkwise.test`, forwarded | 3 subscriptions; one dated 2026-10-20; the third comes after a dismiss | Proposed once; stays dismissed |
| N4 | `spotify.com`, forwarded | 1 receipt | S12 was added by name with no domains: skipped, no proposal |
| N5 | Ada Brennan, `example.com` | 1 | No proposal: a person |
| N6 | `tidewater-tickets.test` via `sendgrid.net` | 1 order | Proposed as Tidewater, not the platform (R-GM-104) |
| N7 | `oneoff.test`, forwarded | 1, no kind | No proposal: one mail and no kind |
| N8 | `greenleaf-energy.test`, sent straight to the new address | 2 invoices | No proposal: not forwarded |
| N9 | `forwarding-noreply@google.com` | Google's confirmation (R-GM-137) | No proposal from Google's own mail |

### DS-GM-38. Retire choices

Covers: GM-22, GM-23
Starts from: `gmail-watch-decided`

| Item | Value |
| --- | --- |
| Checklist | 13 services, 8 to do: S1, S3, S4, S8, S9, S11, S12, and N2 |
| Variants | `none-left`: every service handled; `one-left`: only S11 to do<br>• `typical`: DS-GM-23 `typical` with 120 to do; `proton`<br>• `two-new`: built from `gmail-watch-proposals` with only N3 dismissed<br>• It has 12 services, 7 to do: S1, S3, S4, S8, S9, S11, S12 |
| Pages | Google's Takeout and delete pages open only through the link stand-in (R-GM-91, R-GM-149) |
| Markers | `DLPH-D38-`; no new mail |

## Journey states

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
