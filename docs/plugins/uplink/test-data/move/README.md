# Uplink test data: Move mail, contacts, and calendar

Flows: Move mail, contacts, and calendar
Covers: GM-07, GM-08, GM-09, GM-10

Copying to a provider the app writes to, saving a file for one it cannot, the IMAP source, and the count check, all with AI off and no model. The mail is DS-GM-27's Takeout of DS-GM-23's mailbox, or DS-GM-28's IMAP stand-in.

| File | Holds |
| --- | --- |
| [mail.md](mail.md) | Its parts:<br>• Mail copy input classes and edge cases (GM-07)<br>• Moving mail (GM-07)<br>• Checking the move (GM-10)<br>• Mail saved as a file: checks, save-path classes, and typed counts (GM-07, GM-10) |
| [data.md](data.md) | DS-GM-32 (Fastmail) and DS-GM-33 (Proton, as a file); d34, the move from IMAP; the `gmail-move-` states |
| [contacts.md](contacts.md) | Moving contacts (GM-08); moving calendars (GM-09) |

## Rules

The shared rules are in [core.md](../core.md) and [formats.md](../formats.md).


| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-GM-116 | Stand-ins | The provider stand-in is IMAP on loopback taking APPEND (R-GM-61)<br>• with three fault modes: `drop` cuts the connection partway through one named folder<br>• `refuse` answers NO to that folder<br>• and `lose` answers OK to one message and does not keep it | GM-07, GM-10 | 2026-11-13 |
| R-GM-117 | Input shape | Folders are Gmail labels other than Important, Starred, Unread, Opened, All Mail, and the Category labels; mail with no folder label is Archived; Spam and Trash start unticked (D-GM-027) | GM-07 | 2026-11-13 |
| R-GM-118 | State | Both sides' expected counts come from the manifest, never from the app's own counts | GM-07, GM-08, GM-09, GM-10 | 2026-11-13 |
| R-GM-119 | State | Archive hashes (R-GM-94) are also taken before and after every copy, retry, and check, and must match; the Gmail stand-ins log no write (R-GM-33) | GM-07, GM-08, GM-09, GM-10 | 2026-11-13 |
| R-GM-120 | Input shape | The contacts and calendar files it writes parse back as vCard (R-GM-50) and iCalendar (R-GM-51).<br>• Their counts are the manifest's selected counts<br>• Persona name scripts, TZIDs, and all-day dates are unchanged | GM-08, GM-09 | 2026-11-13 |
| R-GM-121 | State | Each message the provider stand-in keeps is matched to the manifest by Message-ID and body canary, so a check finds any message lost, doubled, or changed | GM-07, GM-10 | 2026-11-13 |
| R-GM-122 | Stand-ins | The file path writes only under the dataset's scratch home and starts no provider stand-in; a check finds no file it wrote elsewhere | GM-07, GM-10 | 2026-11-13 |
| R-GM-123 | Stand-ins | Over IMAP, Move reads bodies only with BODY.PEEK or under EXAMINE, and every message's flags afterwards equal those before (RFC 3501 §6.3.2, §6.4.5) | GM-07, GM-26 | 2026-11-13 |
| R-GM-152 | Stand-ins | The provider stand-in gains `refuse-one`: `NO [LIMIT]` (RFC 5530) to one named message's APPEND.<br>• It logs each APPEND by Message-ID and body canary<br>• So a retry's log shows what it resent | GM-07 | 2026-11-13 |
| R-GM-153 | State | A message's expected copies are one per selected folder it is in, from the manifest; "doubled" means twice in one folder | GM-07, GM-10 | 2026-11-13 |
| R-GM-154 | Input shape | DS-GM-32 `oversize` messages are generated at run time, never stored in the repo, at exactly 67,108,864 bytes and one more, measured on the bytes sent | GM-07 | 2026-11-13 |
| R-GM-155 | Shipping | A build check finds the shipped list's write flag set for Fastmail, Zoho, and Mailfence, and unset for Proton and Tuta | GM-07 | 2026-11-13 |
| R-GM-159 | Stand-ins | The provider stand-in gains `hold`.<br>• It delays its reply to the APPEND into one named folder<br>• It does so once its kept count reaches a set share<br>• The share is of the manifest's selected count<br>• It holds until the test releases it<br>• It keeps nothing it has not answered | GM-07 | 2026-11-13 |
| R-GM-160 | State | A held state is frozen by the stand-in, never by a sleep.<br>• Its build checks each named folder row and the progress share<br>• It checks them before the screen is shown<br>• It fails, not the screen, if the app's folder order leaves another status there | GM-07 | 2026-11-13 |
| R-GM-188 | Stand-ins | `full` puts DS-GM-33's save folder on a scratch volume made for each run, capped below the mbox's size; no run fills a real disk | GM-07 | 2026-11-14 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-101 to D-GM-103).
