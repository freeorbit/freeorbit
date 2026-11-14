# Watch and retire: add services the snapshot missed

GM-21 is high risk (outside input). DS-GM-37 runs over DS-GM-39. The newer-Takeout path is in [newer-takeout](#input-classes), and when the watch reads in [reads](#input-classes). The message classes are `message` in [formats.md](../formats.md).

GM-21 is high risk (outside input). When the new Inbox cannot be read (DS-GM-39 `proton`), a newer Takeout is read only to look for new senders.

GM-21 is high risk (outside input). DS-GM-37 runs over DS-GM-39, on the controlled clock of R-GM-156. What one read proposes is in [watch.md](watch.md).

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `inbox-read` | Empty | An INBOX with no message | No proposal; no error | GM-21 | R-GM-146 |
| `inbox-read` | Huge | `inbox-flood`: 5,000 messages from 300 senders, 40 not on the list | Exactly the manifest's 40 proposed, each once | GM-21 | R-GM-146, R-GM-157 |
| `inbox-read` | Sign-in refused | `imap-auth-refused` | Says the Inbox could not be read; no proposal; watching stays on; no password canary shown | GM-21 | R-GM-25, R-GM-157 |
| `straggler-mail` | No English kind, one mail | Subject only "Quittung" or "Reçu", no list headers; N7 | Not proposed | GM-21 | R-GM-146 |
| `straggler-mail` | List headers only | List-Id and List-Unsubscribe, no kind word | Proposed | GM-21 | R-GM-48, R-GM-146 |
| `straggler-mail` | One message twice | N2's receipt twice with one Message-ID; once more from `mail.dropbox.com` | One N2 proposal | GM-21 | R-GM-146 |
| `straggler-mail` | Forged forwarding | N8-style direct mail with a forged header naming the old address | Proposed, as forwarded mail is | GM-21 | R-GM-146 |
| `straggler-mail` | Google's own | `no-reply@accounts.google.com`, `calendar-notification@google.com`; N9 | Not proposed | GM-21 | R-GM-146 |
| `straggler-mail` | One past Google | Forwarded receipts from `google.com.mailer.test` and `mail-google.test` | Proposed, as any sender | GM-21 | R-GM-146 |
| `straggler-mail` | Whole added name | S12 added as `  SPOTIFY `; N4 from `spotify.com` | N4 skipped | GM-21, GM-32 | R-GM-146 |
| `straggler-mail` | Part of an added name | `Park` added; N3 from `parkwise.test` | N3 proposed | GM-21, GM-32 | R-GM-146 |
| `newer-takeout` | Prepare's own archive | The archive Prepare read, brought in again | No proposal; first archive byte-equal | GM-21 | R-GM-148 |
| `newer-takeout` | Older by its stamp | An export stamp before Prepare's archive | Still read; only mail newer than the last scan counts | GM-21 | R-GM-148 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `straggle-drop-mid` | `inbox-drop` on the first read, `ok` on Check now | No proposal doubled; after Check now, the full set | GM-21 | R-GM-147, R-GM-157 | stored in `gmail-watch-ready`, open Monitor then Check now |
| `straggle-repeat` | N2's second mail lands {at the next timed read, after N2 is accepted} × the read {timed, Check now, Check now during a timed read, Check now twice fast}, pairwise | At most one N2 proposal; none once N2 is accepted | GM-21 | R-GM-147, R-GM-156 | stored in `gmail-watch-proposals` or `gmail-watch-decided`, advance or Check now |
| `straggle-clock` | Clock {14:59 then 15:00 after launch; closed 2 hours, then launched} × day {plain, across Sydney's 2027-04-04 03:00 to 02:00 change} × from {`gmail-watch-ready`, `gmail-finished-kept-dormant`} | A read at launch and one per 15 elapsed minutes; none at 14:59 or while closed; none skipped or doubled at the change | GM-21 | R-GM-156 | date at `gmail-watch-ready` or `gmail-finished-kept-dormant`, launch and advance |
