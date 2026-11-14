# Assess: IMAP and an app password

GM-26 is high risk (privacy). DS-GM-28 `small`, Tomás. Specs: RFC 3501 §5.1.3 (folder names), RFC 6154, RFC 8314 (TLS), RFC 5530.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-05 | In `gmail-imap-offered`, IMAP sits beside the Takeout archive with the Advanced tag | GM-26 | | |
| C-GM-06 | Before connecting, the step names `imap.gmail.com`, and says the connection is read-only and Gmail is not changed | GM-26 | R-GM-36 | |
| C-GM-07 | `gmail-imap-refused` says the password was refused, gives an example of the app-password shape, and does not use the danger color | GM-26 | R-GM-53, R-GM-98 | |
| C-GM-08 | Connected, the folders and counts equal the stand-in's; after the stand-in adds 5 messages to INBOX, the next read shows them | GM-26 | R-GM-97 | |
| C-GM-09 | The summary and scan over IMAP equal DS-GM-27 `small`'s | GM-02, GM-13, GM-26 | R-GM-97 | |
| C-GM-10 | The stand-in log for Assess and the scan holds read-only selects and header fetches only | GM-13, GM-26 | R-GM-33, R-GM-100 | |
| C-GM-11 | Move's contacts and calendar steps say they need a Takeout archive; skipping both lets the journey go on | GM-08, GM-09, GM-26 | | |
| C-GM-12 | `gmail-imap-disconnected` asks for the password before the next read, and keeps the scan rows; after a restart too, and the canary is in no app-home file | GM-26 | R-GM-99 | |
| C-GM-13 | Each `gmail-imap` class in formats.md gives its Expect at connect or scan | GM-26 | R-GM-98 | |
| C-GM-14 | Mail comes from one source: connecting Gmail forgets the Takeout's mail; a Takeout brought in after adds contacts, calendars, and filters only | GM-01, GM-26 | | |

*Own domain.*

GM-24, low risk. It joins Set up, whose data is in [provider/](../provider/README.md). Tomás, from `gmail-imap-at-setup`.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-01 | `tomas@okafor.example.org` and `mail@okafor.example.org` are accepted at Set up | GM-24 | R-GM-19 | |
| C-GM-02 | The own-domain note shows with the Advanced tag, and says the registrar and the provider handle the domain and DNS | GM-24 | | |
| C-GM-03 | No stand-in logs a request while the address is entered | GM-24 | R-GM-31, R-GM-32 | |
| C-GM-04 | Forwarding and the notify template use `tomas@okafor.example.org` | GM-24 | | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `app-password` | Grouped, with white space | The canary in groups of 4 split by spaces, or U+00A0; a leading tab; trailing spaces | All white space of any kind removed; the stand-in accepts it | GM-26 | R-GM-98 |
| `app-password` | Any other text | The canary one character off; another dataset's canary | The refusal of `gmail-imap-refused` | GM-26 | R-GM-53, R-GM-98 |
| `app-password` | Empty, or white space only | Nothing typed; three spaces; a tab and U+3000 | Refused before connecting; the log shows no LOGIN | GM-26 | R-GM-98 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `imapgate-resume` | How the scan breaks at 40% of `large` {BYE; `NO [UNAVAILABLE]`; pause and resume; disconnect, then reconnect with the password} × one folder's UIDVALIDITY {same, changed}, pairwise | Rows so far kept; after reconnecting, counts equal the manifest; a changed folder is read again, and no count is doubled | GM-13, GM-26 | R-GM-97, R-GM-181 | stored in `gmail-imap-connected`, scan, break, resume |
