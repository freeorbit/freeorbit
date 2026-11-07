# Uplink test data: Move mail, contacts, and calendar

Flows: Move mail, contacts, and calendar. Shared rules and personas are in [core.md](core.md).

## Rules

- A provider the app cannot write to is an invented `.test` provider with no fake IMAP server, so every write to it is a file the user imports (GM-07, GM-08; 2026-11-09).

## Datasets

### D06. Contacts

Covers: GM-08, GM-10 (contacts), GM-19.

Starts from: `gmail-move-ready`, `gmail-notify-ready`.

**What it holds.** vCard 3.0 contacts for each profile:

| Trait | Share of contacts |
| --- | --- |
| Two or more EMAIL entries | 30% |
| No EMAIL | 10% |
| A TEL in the fictional ranges | 40% |
| An invented street address in a real city | 15% |
| A birthday | 10% |
| An embedded PHOTO | 5% |
| A NOTE | 5% |
| Google `X-` properties | 2% |

Groups are expressed as CATEGORIES. All names from the mixed-script list appear. 1% are near-duplicates: the same name with a different email.

**A passing run shows:**

- The count shown before the copy matches the manifest.
- Skipping contacts is allowed.
- A failure halfway can be retried without wiping contacts already copied.
- GM-19 lists contacts with a usable email.
- Contacts with no email are not selectable, or are shown as unreachable (see Gaps).

### D07. Calendars

Covers: GM-09, GM-10 (calendars).

Starts from: `gmail-move-ready`.

**What it holds.** Four `.ics` files for Mara:

- **"Mara Lindqvist"**, her own calendar, in Australia/Sydney with VTIMEZONE.
- **"Family"**, shared, with attendees at `example.org`.
- **"Public holidays (synthetic)"**, a subscribed calendar from an invented `.test` source.
- **"Birthdays"**.

The events include:

- all-day and multi-day events;
- floating times and UTC times;
- weekly RRULE events with EXDATE and with RECURRENCE-ID overrides;
- an unbounded RRULE;
- VALARM reminders;
- locations in real cities;
- 80-character folded description lines;
- an event exactly in the Sydney DST gap on 2026-10-04 at 02:30;
- one event with no SUMMARY.

**A passing run shows:**

- The calendar count and event count match the manifest.
- Excluding one calendar lowers the count by its manifest figure.
- A failed calendar can be retried.
- The source archive is unchanged.

### D08. Fake new mailbox (IMAP target)

Covers: GM-07, GM-10.

Starts from: `gmail-move-ready`, `gmail-move-paused`, `gmail-move-folder-failed`, `gmail-move-mismatch`.

**What it holds.** A local fake IMAP server for `mara.lindqvist@newmail.example.net`. It starts empty, apart from its own default folders, and it accepts APPEND under RFC 9051. It has these switchable faults:

- the quota fills at 70% of the mail;
- a folder-name clash: "Sent" already exists, and "Archive" is a special-use folder;
- the connection drops halfway through the third folder;
- one message is rejected as too large;
- authentication fails.

A matching fake CardDAV and CalDAV endpoint covers contacts and calendars. It has the same fault switches: drop, reject, and quota.

**A passing run shows:**

- A failed folder is marked failed and the other folders stay copied.
- A retry copies only what is missing, with no duplicates on the new side.
- Flags and internal dates are kept.
- The GM-10 counts state the difference in plain words.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| `mbox-no-trailing-newline` | The last message has no final newline | GM-07, GM-10 | typed at `gmail-prepare-started`, pick the archive, then copy the mail |
| `mbox-from-quoting` | Body lines start with `From ` and `>From `, in mboxrd style | GM-07, GM-10 | typed at `gmail-prepare-started`, pick the archive, then copy the mail |
| `mbox-mixed-line-endings` | CRLF and LF in the same file | GM-07 | typed at `gmail-prepare-started`, pick the archive, then open the folder list |
| `mbox-bad-separator` | A `From ` line with an unreadable date, and one message with no separator before it | GM-07, GM-10 | typed at `gmail-prepare-started`, pick the archive, then copy the mail |
| `mbox-duplicates` | The same message twice, byte for byte, and two different messages sharing one Message-ID | GM-10 | stored in `gmail-move-mismatch` |
| `msg-no-labels` | A message with no `X-Gmail-Labels` header | GM-07 | typed at `gmail-prepare-started`, pick the archive, then open the folder list |
| `msg-spam-trash-only` | Messages only in Spam or only in Trash | GM-07, GM-13 | typed at `gmail-prepare-started`, pick the archive, then open the folder list and run the scan |
| `labels-tricky` | A quoted label with a comma, `a/b/c` nesting, an emoji, Arabic, a 225-character label, a user label named like a system label with a trailing space, and an empty label entry | GM-07, GM-12 | typed at `gmail-prepare-started`, pick the archive, then open the folder list and the filters |
| `thread-across-folders` | One `X-GM-THRID` spread over Inbox, Sent, a user label, and Trash | GM-07, GM-10 | typed at `gmail-prepare-started`, pick the archive, then copy the mail |
| `hdr-encoded-words` | RFC 2047 words with an unknown charset, a broken base64 encoded word, mixed B and Q encodings, and raw 8-bit bytes in Subject | GM-07, GM-13 | typed at `gmail-prepare-started`, pick the archive, then run the scan |
| `charset-mislabeled` | Declared UTF-8, but the bytes are Windows-1252 | GM-07, GM-13 | typed at `gmail-prepare-started`, pick the archive, then run the scan |
| `mime-deep` | message/rfc822 nested five deep, and a multipart with no closing boundary | GM-07 | typed at `gmail-prepare-started`, pick the archive, then copy the mail |
| `msg-giant` | One message with a 45 MB attachment | GM-07 | typed at `gmail-prepare-started`, pick the archive, then copy the mail |
| `date-edges` | No Date header, 1970-01-01, 2031-01-01, a zone of `+2500`, and a time in a DST gap | GM-07, GM-13 | typed at `gmail-prepare-started`, pick the archive, then run the scan |
| `vcard-21` | A vCard 2.1 card with quoted-printable fields | GM-08 | typed at `gmail-prepare-started`, pick the archive, then copy contacts |
| `vcard-40` | A vCard 4.0 card | GM-08 | typed at `gmail-prepare-started`, pick the archive, then copy contacts |
| `vcard-folded` | Lines folded inside a multibyte UTF-8 character | GM-08 | typed at `gmail-prepare-started`, pick the archive, then copy contacts |
| `vcard-no-email-no-name` | One card with no EMAIL, and one card with no FN or N | GM-08, GM-19 | typed at `gmail-prepare-started`, pick the archive, then copy contacts and open Notify |
| `vcard-photo-large` | A 3 MB base64 PHOTO | GM-08 | typed at `gmail-prepare-started`, pick the archive, then copy contacts |
| `vcard-dup` | Two cards with the same name and email | GM-08, GM-10 | typed at `gmail-prepare-started`, pick the archive, then copy contacts |
| `ics-no-summary` | An event with no SUMMARY | GM-09 | typed at `gmail-prepare-started`, pick the archive, then copy calendars |
| `ics-missing-vtimezone` | A TZID referenced but no VTIMEZONE given | GM-09 | typed at `gmail-prepare-started`, pick the archive, then copy calendars |
| `ics-recurrence-overrides` | RRULE with EXDATE, plus a moved instance through RECURRENCE-ID | GM-09, GM-10 | typed at `gmail-prepare-started`, pick the archive, then copy calendars |
| `ics-dst-gap` | An event at 02:30 on 2026-10-04 in Australia/Sydney | GM-09 | typed at `gmail-prepare-started`, pick the archive, then copy calendars |
| `ics-empty` | A calendar with a VCALENDAR wrapper and no events | GM-09, GM-10 | typed at `gmail-prepare-started`, pick the archive, then copy calendars |
| `ics-subscribed` | A read-only subscribed calendar from a `.test` source | GM-09 | typed at `gmail-prepare-started`, pick the archive, then copy calendars |
| `imap-target-faults` | Quota full, a folder clash, a dropped connection mid-folder, and one rejected message | GM-07, GM-10 | stored in `gmail-move-ready`, with each D08 fault switched on in turn, then copy |

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-move-ready` | The new address is accepted, and the folder, contact, and calendar choices are shown. One user label is excluded. |
| `gmail-move-paused` | The mail copy is paused partway through the third folder, against D08 (APP-10, APP-11). |
| `gmail-move-folder-failed` | One folder is marked failed after the D08 drop. The other folders are copied. |
| `gmail-move-mismatch` | The GM-10 counts differ because of `mbox-duplicates`. The user has not acknowledged yet. |
| `gmail-move-contacts-import-waiting` | `gmail-provider-picked`, with an invented `.test` provider the app cannot write to, and `mara.lindqvist@newmail.example.net` accepted. Mail: all 600 messages saved as one file, and marked imported. Contacts: 60 in 3 groups saved as a vCard 3.0 file, waiting for the user's import. Calendar: 2 calendars, not started. Gmail is unchanged (GM-07, GM-08, GM-09; 2026-11-09). |
| `gmail-move-filters-step` | `gmail-move-contacts-import-waiting`, then contacts marked imported and the calendar skipped. The check is done: mail 600 and 600, contacts 60 and 60, the calendar not counted. Forwarding is added and confirmed, keep a copy on. The open step is filters and labels: 5 filters and 12 user labels, none marked (GM-10, GM-11, GM-12; 2026-11-09). |

## Gaps

- **How counts work with labels.** GM-10 does not say whether a message with three labels counts once or three times on each side. It also does not say how exact duplicates count.
