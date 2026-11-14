# Assess: checks

GM-01 is high risk (outside input). DS-GM-27 `small` unless a row says otherwise. The archive's classes are `takeout-archive`, `takeout-parts`, `mbox`, and `message` in [formats.md](../formats.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-15 | The step and its help say the archive is read-only, name messages, contacts, and calendars as what is read, and say the file and Gmail are not changed | GM-01 | | |
| C-GM-16 | Picking shows the file name and size before any read; the size agrees with the file's bytes | GM-01 | | |
| C-GM-17 | Picking any one part of `large` finds the other two; the summary equals the manifest | GM-01 | R-GM-43, R-GM-95 | |
| C-GM-18 | `gmail-assess-parts-missing` names the parts it read, 001 and 002 | GM-01 | R-GM-95 | |
| C-GM-19 | The `.tgz` form gives the same summary as the ZIP | GM-01 | R-GM-43 | |
| C-GM-20 | After a read, a forget, and a failed read, every part hashes the same, with the same modified time | GM-01 | R-GM-94 | |
| C-GM-21 | No stand-in logs a request during Assess | GM-01 | R-GM-31, R-GM-32 | |
| C-GM-22 | Forget leaves no file in the app home that holds the path canary | GM-01 | R-GM-96 | |
| C-GM-23 | A cancelled read leaves no checklist, no scan rows, and no copied mail | GM-01 | | |
| C-GM-24 | Each class below gives its Expect at pick and read<br>• Every `takeout-archive` and `takeout-parts` class<br>• `mbox` / `From ` at a body line start<br>• `message` / Wrong or mixed charsets<br>• A failing one leaves no checklist and no copied mail | GM-01 | R-GM-94 | |

*The size of the job.*

GM-02, low risk. DS-GM-27 unless a row says DS-GM-28.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-25 | `gmail-assess-summary` shows the manifest's counts: messages and mailbox bytes, Spam, Trash, and Drafts included.<br>• Also 60 contacts, 2 calendars, and the service estimate<br>• `tiny`, `typical`, and `large` match their manifests too | GM-02 | R-GM-38 | |
| C-GM-26 | `gmail-assess-empty` shows a zero for every count and an estimate of 0, and still offers continue and stop; `gmail-assess-ines` shows 0 contacts and 0 calendars | GM-02 | | |
| C-GM-27 | The summary and its help say the counts are a snapshot that leaves out mail after the export, and the service count is an estimate | GM-02 | | |
| C-GM-28 | Stop without forget keeps the path and summary; stop with forget is `gmail-assess-forgotten` | GM-02 | R-GM-94, R-GM-96 | |
| C-GM-29 | Continue opens Choose a provider with nothing copied | GM-02 | | |
| C-GM-30 | No summary line shows a domain, an address, a subject, or a canary | GM-02 | R-GM-21 | |

*IMAP and an app password.*

GM-26 is high risk (privacy). DS-GM-28 `small`, Tomás. Specs: RFC 3501 §5.1.3 (folder names), RFC 6154, RFC 8314 (TLS), RFC 5530.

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
| `picked-file` | Odd file names | Spaces; `Mära 山田`; U+202E; a 250-byte name | Name shown whole, as plain text; size right | GM-01 | |
| `picked-file` | In a read-only folder | The folder and every part read-only | Reads; nothing asks to write beside it | GM-01 | R-GM-94 |
| `app-password` | Grouped, with white space | The canary in groups of 4 split by spaces, or U+00A0; a leading tab; trailing spaces | All white space of any kind removed; the stand-in accepts it | GM-26 | R-GM-98 |
| `app-password` | Any other text | The canary one character off; another dataset's canary | The refusal of `gmail-imap-refused` | GM-26 | R-GM-53, R-GM-98 |
| `app-password` | Empty, or white space only | Nothing typed; three spaces; a tab and U+3000 | Refused before connecting; the log shows no LOGIN | GM-26 | R-GM-98 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `arc-stop` | How the read ends early × profile {`small`, `large` in 3 parts}<br>• Cancel at 90% of the last part<br>• The last part damaged after the others are read<br>• App closed at 50%, then started again | No checklist, scan rows, or copied mail<br>• Every part hashes the same, with the same modified time<br>• After the restart it opens paused, with Resume and no archive name | GM-01 | R-GM-94 | stored in `gmail-prepare-started`, pick and read |
| `arc-pick-again` | The second pick {the same archive again; the same archive after Forget; after 003 is placed beside, from `gmail-assess-parts-missing`} | One summary; no count doubled; with 003 added, the summary equals the manifest | GM-01 | R-GM-96 | stored in `gmail-assess-summary` or `gmail-assess-parts-missing`, pick and read |
| `imapgate-resume` | How the scan breaks at 40% of `large` {BYE; `NO [UNAVAILABLE]`; pause and resume; disconnect, then reconnect with the password} × one folder's UIDVALIDITY {same, changed}, pairwise | Rows so far kept; after reconnecting, counts equal the manifest; a changed folder is read again, and no count is doubled | GM-13, GM-26 | R-GM-97, R-GM-181 | stored in `gmail-imap-connected`, scan, break, resume |
