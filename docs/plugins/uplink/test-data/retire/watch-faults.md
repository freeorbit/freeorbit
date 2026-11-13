# Watch and retire: watch edge cases

GM-21 is high risk (outside input). D37 over D39; each row's INBOX is built as its Varies says (R-146 gives each sender's expected outcome).

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `straggle-empty-inbox` | INBOX empty | No proposal; no error | GM-21 | R-146 | stored in `gmail-watch-ready`, open Monitor |
| `straggle-flood` | `inbox-flood` | Exactly the manifest's 40 proposed, each once | GM-21 | R-146, R-157 | stored in `gmail-watch-ready`, open Monitor |
| `straggle-drop-mid` | `inbox-drop` on the first read, `ok` on Check now | No proposal doubled; after Check now, the full set | GM-21 | R-147, R-157 | stored in `gmail-watch-ready`, open Monitor then Check now |
| `straggle-auth-refused` | `imap-auth-refused` | Says the Inbox could not be read; no proposal; watching stays on | GM-21 | R-25, R-157 | stored in `gmail-watch-ready`, open Monitor |
| `straggle-dup-forward` | N2's receipt forwarded twice with one Message-ID, and once from `mail.dropbox.com` | One N2 proposal | GM-21 | R-146 | stored in `gmail-watch-ready`, open Monitor |
| `straggle-across-reads` | N2's two mails arrive 15 minutes apart | One proposal | GM-21 | R-147, R-156 | date at `gmail-watch-ready`, advance 15 minutes |
| `straggle-after-accept` | New N2 mail after N2 was accepted | No new proposal | GM-21 | R-147 | stored in `gmail-watch-decided`, Check now |
| `straggle-encoded-kind` | Kind word only in an RFC 2047 Subject, B and Q forms; From name in ISO-2022-JP | Proposed, as a plain receipt is | GM-21 | R-46, R-146 | stored in `gmail-watch-ready`, open Monitor |
| `straggle-non-english-kind` | One mail each, subject only "Quittung" or "Reçu", no list headers | Not proposed | GM-21 | R-146 | stored in `gmail-watch-ready`, open Monitor |
| `straggle-list-header` | One forwarded mail with List-Id and List-Unsubscribe only | Proposed | GM-21 | R-48, R-146 | stored in `gmail-watch-ready`, open Monitor |
| `straggle-bad-dates` | Forwarded receipts with no Date, an unparseable Date, and 2031-01-01 | Proposed; no year from them | GM-21 | R-49, R-145 | stored in `gmail-watch-ready`, open Monitor |
| `straggle-name-match` | S12 renamed `  SPOTIFY `; an added name `Park` beside N3 | N4 skipped; N3 proposed, since a name must match whole | GM-21, GM-32 | R-146 | stored in `gmail-watch-ready`, open Monitor |
| `straggle-google-own` | Forwarded security alert from `no-reply@accounts.google.com`, and `calendar-notification@google.com` | Neither proposed | GM-21 | R-146 | stored in `gmail-watch-ready`, open Monitor |
| `straggle-forged-forward` | N8-style direct mail carrying a forged forwarding header | Proposed, as the headers name the old address | GM-21 | R-146 | stored in `gmail-watch-ready`, open Monitor |
| `straggle-clock` | Controlled clock: 14:59 then 15:00 after launch; closed 2 hours; launched again | Reads at launch and 15:00; none at 14:59 or while closed | GM-21 | R-156 | date at `gmail-watch-ready`, launch and advance |
| `straggle-dst` | Clock crosses Sydney's 2027-04-04 03:00 to 02:00 change | One read per 15 elapsed minutes; none skipped or doubled | GM-21 | R-156 | date at `gmail-finished-kept-dormant`, advance |
| `straggle-check-race` | Check now pressed during a timed read, and twice fast | No proposal doubled | GM-21 | R-147 | stored in `gmail-watch-proposals`, Check now |
| `straggle-takeout-bad` | A truncated ZIP, then a ZIP that is not a Takeout, brought in | Fails with a reason; no proposal; first archive byte-equal | GM-21 | R-94, R-148 | stored in `gmail-watch-unreadable`, bring in |
| `straggle-takeout-same` | Prepare's own archive brought in again | No proposal; first archive byte-equal | GM-21 | R-148 | stored in `gmail-watch-unreadable`, bring in |
