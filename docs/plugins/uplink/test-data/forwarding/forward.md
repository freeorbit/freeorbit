# Forwarding and filters: forward new mail

GM-11 has no Risk line, so it gets checks only.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-98 | In `gmail-forward-ready`, the steps say to add `mara.lindqvist@newmail.example.net` in Gmail, and that Google then sends a confirmation there | GM-11 | | |
| C-GM-99 | The step says whether forwarding is on is the user's own mark, since a Takeout cannot show Gmail's settings | GM-11 | | |
| C-GM-100 | Keep a copy in Gmail is chosen by default, and `gmail-forward-on-nocopy` keeps the other choice | GM-11 | | |
| C-GM-101 | In `gmail-forward-pending`, DS-GM-39's INBOX holds the confirmation; the app sends nothing and opens no link | GM-11 | R-GM-137, R-GM-32 | |
| C-GM-102 | Turning off from `gmail-forward-on` gives `gmail-forward-off` | GM-11 | | |
| C-GM-103 | The mark and the copy choice are the same after a restart | GM-11 | R-GM-136 | |
| C-GM-104 | The Gmail-side stand-in logs no command in any `gmail-forward-` state, the IMAP door included | GM-11 | R-GM-33, R-GM-100 | |
| C-GM-105 | `gmail-forward-proton` names the new address and reads nothing at the provider | GM-11 | R-GM-130 | |
| C-GM-106 | `gmail-forward-imap` uses Tomás's own-domain address | GM-11, GM-24 | | |
| C-GM-107 | Help says the user turns forwarding on in Gmail, and what Google sends to the new address | GM-11 | | walk |
