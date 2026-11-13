# Assess: IMAP and an app password

GM-26 is high risk (privacy). D28 `small`, Tomás. Specs: RFC 3501 §5.1.3 (folder names), RFC 6154, RFC 8314 (TLS), RFC 5530.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| In `gmail-imap-offered`, IMAP sits beside the Takeout archive with the Advanced tag | GM-26 | |
| Before connecting, the step names `imap.gmail.com`, and says the connection is read-only and Gmail is not changed | GM-26 | R-36 |
| `gmail-imap-refused` says the password was refused, gives an example of the app-password shape, and does not use the danger color | GM-26 | R-53, R-98 |
| Connected, the folders and counts equal the stand-in's; after the stand-in adds 5 messages to INBOX, the next read shows them | GM-26 | R-97 |
| The summary and scan over IMAP equal D27 `small`'s | GM-02, GM-13, GM-26 | R-97 |
| The stand-in log for Assess and the scan holds read-only selects and header fetches only | GM-13, GM-26 | R-33, R-100 |
| Move's contacts and calendar steps say they need a Takeout archive; skipping both lets the journey go on | GM-26 | |
| After save, the password is never shown again | GM-26 | R-25 |
| The password canary is in no log, export, backup, error, screen, or plain-text app-home file | GM-26 | R-25, R-99 |
| `gmail-imap-disconnected` asks for the password before the next read, and keeps the scan rows | GM-26 | |
| All of the above with AI off and no model | GM-26 | R-27 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `imapgate-bad-cert` | Stand-in with an untrusted certificate | No connection; the log shows no LOGIN or AUTHENTICATE | GM-26 | R-98 | stored in `gmail-imap-offered`, connect |
| `imapgate-plaintext` | Stand-in on a plain port, no TLS | Same as bad cert | GM-26 | R-98 | stored in `gmail-imap-offered`, connect |
| `imapgate-echo` | The refusal text holds the typed password | Refusal shown without the canary; in no log | GM-26 | R-25, R-98 | typed at `gmail-imap-offered`, connect |
| `imapgate-spaces` | Password in 4 groups of 4 with spaces, and with edge blanks | Spaces and edge blanks are removed; the stand-in accepts it | GM-26 | R-98 | typed at `gmail-imap-offered`, connect |
| `imapgate-drop` | `large`; BYE at 40% of the scan | Rows so far kept; after reconnecting, counts equal the manifest | GM-13, GM-26 | R-97 | stored in `gmail-imap-connected`, scan |
| `imapgate-uidvalidity` | UIDVALIDITY changes between pause and resume | That folder is read again; no count doubled | GM-13, GM-26 | R-97 | stored in `gmail-imap-connected`, scan, pause, resume |
| `imapgate-utf7` | Labels in modified UTF-7, nested with `/`, and `[Google Mail]` in place of `[Gmail]` | Names decoded; special folders found by flags, not names | GM-26 | R-52 | stored in `gmail-imap-offered`, connect |
| `imapgate-unavailable` | `NO [UNAVAILABLE]` with `[ALERT]` text holding markup | A plain-text message; nothing lost of what was scanned | GM-26 | R-53 | stored in `gmail-imap-connected`, scan |
