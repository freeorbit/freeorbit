# Shared: new-provider stand-ins

### D39. New provider

Covers: GM-11, GM-20, GM-21, GM-23
Starts from: the states that name it, first `gmail-forward-ready`, `gmail-notify-ready`, `gmail-watch-ready`, and `gmail-retire-start`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Host | `newmail.example.net`, played on loopback (R-31, R-130) |
| Mailboxes | `mara.lindqvist@newmail.example.net`; `tomas@okafor.example.org` in the IMAP-door states |
| Sign-in | One fake password, `DLPH-D39-CANARY-NEWPW-1`, stored as Setup leaves it (R-30, R-132) |
| IMAP | INBOX only; read-only select and fetch; every write refused and logged (R-133) |
| SMTP | Submission per RFC 6409 with AUTH; each envelope and message logged whole |
| Variant | `proton`: Proton, which the app can neither write to, read, nor send from; no port is open |
| Markers | `DLPH-D39-` |

| Script | What the stand-in does | Used by |
| --- | --- | --- |
| `ok` | Accepts every allowed command | The default |
| `drop-half` | Drops the IMAP connection halfway through one folder's APPEND batch | `gmail-overview-folder-failed` |
| `inbox-confirm` | INBOX holds Google's forwarding confirmation (R-137) | `gmail-forward-pending` |
| `inbox-later` | INBOX holds D37's mail; N3's third mail appears only after N3 is dismissed | The `gmail-watch-` states |
| `smtp-mixed` | 250 for most; 550 5.1.1 for C2 every time; 451 4.3.0 for C4, then 250; 553 5.6.7 for C10 (no SMTPUTF8) | `gmail-notify-some-failed`, send faults |
| `smtp-drop` | Closes the connection after the second accepted recipient | `tell-drop-mid` |
| `smtp-cap` | 452 4.5.3 past 100 recipients in one transaction | `tell-huge-list` |
| `inbox-drop` | Closes IMAP halfway through an INBOX FETCH | `straggle-drop-mid` |
| `inbox-flood` | INBOX of 5,000 forwarded messages from 300 senders, 40 not on the list | `straggle-flood` |
| `imap-auth-refused` | `NO [AUTHENTICATIONFAILED]` to every LOGIN | `straggle-auth-refused` |
| `smtp-auth-refused` | 535 5.7.8 to every AUTH | `tell-auth-refused` |

No script ever opens a real connection. Google's pages are the link stand-in (R-91), not D39.
