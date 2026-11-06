# Uplink test data: formats

## Rules

The input and output formats, the public spec for each, and details to confirm by shape check.

- The Takeout archive is a `.zip` or `.tgz`, possibly split into numbered parts. The part naming and the 2 GB or larger split size should be confirmed by shape check. (2026-10-28)
- The Takeout folder layout (`Takeout/Mail/`, `Takeout/Contacts/`, `Takeout/Calendar/`) and its file names should be confirmed by shape check, including localized names when the account language is not English. (2026-10-28)
- Mail is mboxrd-style mbox under RFC 4155. Test `From ` separator lines, `>From ` quoting in bodies, CRLF against LF line endings, and a last message with no trailing newline. (2026-10-28)
- Takeout puts all mail in one mbox, labelled "All mail Including Spam and Trash" or similar. Confirm the name by shape check. (2026-10-28)
- Gmail labels appear in an `X-Gmail-Labels` header, comma-separated, and may be quoted or contain commas, slashes for nesting, and non-ASCII. Confirm the quoting by shape check. (2026-10-28)
- System labels include Inbox, Sent, Drafts, Spam, Trash, Important, Starred, Unread, Opened, Archived, Chat, and the Category labels. Test which of them count as folders for GM-07. (GM-07; 2026-10-28)
- `X-GM-THRID` ties messages to a thread. Test that a thread can span folders. (2026-10-28)
- Messages follow RFC 5322 headers, with RFC 2047 encoded words in headers and RFC 2045 to 2049 MIME bodies: multipart/alternative, multipart/mixed, multipart/related, nested message/rfc822, base64, quoted-printable, 8bit, and charsets other than UTF-8. (2026-10-28)
- Newsletters carry List-Id under RFC 2919 and List-Unsubscribe under RFC 2369, and some carry List-Unsubscribe-Post under RFC 8058. Some newsletters carry none of these and must still be found (GM-13; 2026-10-28).
- Service mail varies in From, Sender, Reply-To, and Return-Path, with subdomains and sending platforms, so grouping by service is tested (GM-14; 2026-10-28).
- Contacts are vCard. Takeout writes version 3.0 under RFC 2426. Version 4.0 under RFC 6350 and a 2.1 card are also included as edge cases. Test folded lines, multiple EMAIL and TEL entries, the `X-` Google properties, CATEGORIES as groups, embedded PHOTO, and non-ASCII names. (2026-10-28)
- The contacts file name and whether groups get separate files should be confirmed by shape check. (2026-10-28)
- Calendars are iCalendar under RFC 5545, one `.ics` per calendar. Test VTIMEZONE, floating and UTC times, all-day events, RRULE with EXDATE and RECURRENCE-ID overrides, attendees, VALARM, long folded lines, and an event with no SUMMARY. (2026-10-28)
- Calendar file names (named after the calendar or its id) should be confirmed by shape check. (2026-10-28)
- Filters may come from Takeout or from Gmail's filter export as an Atom XML feed. Which source, and its exact shape, should be confirmed by shape check (GM-12; 2026-10-28).
- Read-only IMAP follows RFC 9051, with RFC 3501 behavior as the floor, over TLS. It uses Gmail's IMAP extensions (`X-GM-LABELS`, `X-GM-MSGID`, `X-GM-THRID`) from Google's public IMAP extensions page, and the `[Gmail]/` special folders with RFC 6154 special-use flags. (2026-10-28)
- Writing to the new mailbox uses IMAP APPEND under RFC 9051, with flags and internal dates kept. A fake IMAP server must cover quota-full, a folder-name clash, a dropped connection mid-folder, and a rejected message. (2026-10-28)
- Contacts and calendars on the new side may go in by CardDAV under RFC 6352, by CalDAV under RFC 4791, or by a file the user imports. The test data must hold vCard and iCal that work for either path. (2026-10-28)
- The notice is sent by SMTP submission under RFC 6409 and RFC 5321, as an RFC 5322 message from the new address. A fake SMTP server must cover per-recipient rejection, a temporary failure, and an auth failure (GM-20; 2026-10-28).
- Google's forwarding-confirmation mail and the straggler mail arrive at the new address. Their subject and body shape come from Google's public help pages, using synthetic codes (GM-11, GM-21; 2026-10-28).
- The checklist export is a Markdown file under CommonMark, or a CSV file whose quoting follows RFC 4180 (GM-27; 2026-10-28).
- The stories do not set the export's column names, heading layout, byte order mark, or line endings, so test data does not assert them. It checks only what the export contains (GM-27; 2026-10-28).
- A CSV export is checked by parsing it back. Every name and every guide text survives the round trip unchanged, including line breaks and quotes inside a field. The one exception: a value that starts with `=`, `+`, `-`, or `@` reads back with a leading `'`, so a spreadsheet does not run it as a formula. Ken decided this on 2026-10-29 (GM-27; 2026-10-28).
