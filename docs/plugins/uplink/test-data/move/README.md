# Uplink test data: Move mail, contacts, and calendar

Flows: Move mail, contacts, and calendar
Covers: GM-07, GM-08, GM-09, GM-10

Copying to a provider the app writes to, saving a file for one it cannot, the IMAP source, and the count check, all with AI off and no model. The mail is D27's Takeout of D23's mailbox, or D28's IMAP stand-in.

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | Rules R-116 to R-123, R-152 to R-155, R-159, R-160, R-188 |
| [mail-faults.md](mail-faults.md) | Mail copy input classes and edge cases (GM-07) |
| [data.md](data.md) | D32 (Fastmail) and D33 (Proton, as a file) |
| [imap.md](imap.md) | D34, the move from IMAP |
| [states.md](states.md) | The `gmail-move-` states |
| [mail.md](mail.md) | Moving mail (GM-07) |
| [file.md](file.md) | Mail saved as a file: checks, save-path classes, an edge case, and typed counts (GM-07, GM-10) |
| [contacts.md](contacts.md) | Moving contacts (GM-08) |
| [calendar.md](calendar.md) | Moving calendars (GM-09) |
| [check.md](check.md) | Checking the move (GM-10) |
| [gaps.md](gaps.md) | Open questions |
