# Shared: new-provider stand-ins

### DS-GM-39. New provider

Covers: GM-11, GM-20, GM-21, GM-23
Starts from: the states that name it, first `gmail-forward-ready`, `gmail-notify-ready`, `gmail-watch-ready`, and `gmail-retire-start`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Host | `newmail.example.net`, played on loopback (R-GM-31, R-GM-130) |
| Mailboxes | `mara.lindqvist@newmail.example.net`; `tomas@okafor.example.org` in the IMAP-door states |
| Sign-in | One fake password, `DLPH-D39-CANARY-NEWPW-1`, stored as Setup leaves it (R-GM-30, R-GM-132) |
| IMAP | INBOX only; read-only select and fetch; every write refused and logged (R-GM-133) |
| SMTP | Submission per RFC 6409 with AUTH; each envelope and message logged whole |
| Variant | `proton`: Proton, which the app can neither write to, read, nor send from; no port is open |
| Markers | `DLPH-D39-` |

| Script | What the stand-in does | Used by |
| --- | --- | --- |
| `ok` | Accepts every allowed command | The default |
| `inbox-confirm` | INBOX holds Google's forwarding confirmation (R-GM-137) | `gmail-forward-pending` |
| `inbox-later` | INBOX holds DS-GM-37's mail; N3's third mail appears only after N3 is dismissed | The `gmail-watch-` states |
| `smtp-mixed` | 250 for most; 550 5.1.1 for C2 every time; 451 4.3.0 for C4, then 250; 553 5.6.7 for C10 (no SMTPUTF8) | `gmail-notify-some-failed`, `smtp-reply` Refused for good and Refused for now classes |
| `smtp-drop` | Closes the connection after the second accepted recipient | `smtp-reply` Session lost mid-send class |
| `smtp-cap` | 452 4.5.3 past 100 recipients in one transaction | `tell-many` |
| `inbox-drop` | Closes IMAP halfway through an INBOX FETCH | `straggle-drop-mid` |
| `inbox-flood` | INBOX of 5,000 forwarded messages from 300 senders, 40 not on the list | `inbox-read` Huge class |
| `imap-auth-refused` | `NO [AUTHENTICATIONFAILED]` to every LOGIN | `inbox-read` Sign-in refused class |
| `smtp-auth-refused` | 535 5.7.8 to every AUTH | `smtp-reply` Sign-in refused class |

No script ever opens a real connection. Google's pages are the link stand-in (R-GM-91), not DS-GM-39.

## Journey states

Each starts from an empty app home with Mara, AI off, no model, and a fixed today of 2026-11-13 in Australia/Sydney, unless the row says otherwise. A state that needs Prepare or Move stores them as data (R-GM-132).

| State | What is already done |
| --- | --- |
| `gmail-fresh` | Uplink installed and on. The journey is not started, nothing is loaded, and step help is shown |
| `gmail-prepare-started` | From fresh: the journey started and was left on Prepare's "Bring in your mail". No archive, no checklist, no copied mail |
| `gmail-assessed` | The same as `gmail-assess-summary`: DS-GM-27 `small` read and the summary shown, not yet continued |
| `gmail-scan-complete` | The same as `gmail-discover-scanned`: DS-GM-29 `tiny` scanned, 22 rows, the explanation shown, archive unchanged (R-GM-94) |
| `gmail-overview-import-waiting` | DS-GM-27 `small` read and scanned (40 rows), so Move and Accounts count one mailbox.<br>• Prepare done with DS-GM-39 `proton` and Mara's new address.<br>• Move waits: mail saved as a file, not marked imported.<br>• Contacts saved and marked imported, no count typed.<br>• Calendar not started. The check waits on the mail import.<br>• Accounts: 6 handled (3 done, 1 skipped, 1 unsubscribe, 1 delete account instead).<br>• Finish not started. The overview suggests Move next |
| `gmail-overview-folder-failed` | DS-GM-27 `small` read and scanned.<br>• Prepare done with Fastmail (R-GM-109) and Mara's new address.<br>• Move: every folder copied but the fault label, failed under DS-GM-32 `drop`.<br>• Contacts and calendar marked imported; no check yet.<br>• Forwarding as in `gmail-forward-pending`.<br>• Accounts: 3 handled (2 done, 1 unsubscribe).<br>• The Gmail stand-in logged no write. The overview suggests Move next |
| `gmail-overview-copying` | `gmail-move-copy-frozen` held at 62%, seen on the plugin overview.<br>• DS-GM-27 `small` read, not scanned. Prepare done with Fastmail<br>• Accounts and Finish not started<br>• The overview suggests Move next<br>• It suggests Prepare until Prepare is done, then Move until Move's check is done<br>• It never suggests Accounts or Finish |
