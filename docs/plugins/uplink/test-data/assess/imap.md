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
| `gmail-imap-disconnected` asks for the password before the next read, and keeps the scan rows; after a restart too, and the canary is in no app-home file | GM-26 | R-99 |
| Each `gmail-imap` class in formats.md gives its Expect at connect or scan | GM-26 | R-98 |
| Mail comes from one source: connecting Gmail forgets the Takeout's mail; a Takeout brought in after adds contacts, calendars, and filters only | GM-01, GM-26 | |
| All of the above with AI off and no model | GM-26 | R-27 |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `app-password` | Grouped, with white space | The canary in groups of 4 split by spaces, or U+00A0; a leading tab; trailing spaces | All white space of any kind removed; the stand-in accepts it | GM-26 | R-98 |
| `app-password` | Any other text | The canary one character off; another dataset's canary | The refusal of `gmail-imap-refused` | GM-26 | R-53, R-98 |
| `app-password` | Empty, or white space only | Nothing typed; three spaces; a tab and U+3000 | Refused before connecting; the log shows no LOGIN | GM-26 | R-98 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `imapgate-resume` | How the scan breaks at 40% of `large` {BYE; `NO [UNAVAILABLE]`; pause and resume; disconnect, then reconnect with the password} × one folder's UIDVALIDITY {same, changed}, pairwise | Rows so far kept; after reconnecting, counts equal the manifest; a changed folder is read again, and no count is doubled | GM-13, GM-26 | R-97, R-181 | stored in `gmail-imap-connected`, scan, break, resume |
