# Uplink test data: Move mail, contacts, and calendar

Flows: Move mail, contacts, and calendar
Covers: GM-07, GM-08, GM-09, GM-10

Copying to a provider the app writes to, saving a file for one it cannot, the IMAP source, and the count check, all with AI off and no model. The mail is DS-GM-27's Takeout of DS-GM-23's mailbox, or DS-GM-28's IMAP stand-in.

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | Rules R-GM-116 to R-GM-123, R-GM-152 to R-GM-155, R-GM-159, R-GM-160, R-GM-188 |
| [mail-faults.md](mail-faults.md) | Mail copy input classes and edge cases (GM-07) |
| [data.md](data.md) | DS-GM-32 (Fastmail) and DS-GM-33 (Proton, as a file); d34, the move from IMAP |
| [states.md](states.md) | The `gmail-move-` states |
| [mail.md](mail.md) | Moving mail (GM-07); checking the move (GM-10) |
| [file.md](file.md) | Mail saved as a file: checks, save-path classes, an edge case, and typed counts (GM-07, GM-10) |
| [contacts.md](contacts.md) | Moving contacts (GM-08); moving calendars (GM-09) |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-101 to D-GM-103).
